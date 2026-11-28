//! Durable subscription state, bounded checks and queue handoff, independent of the UI.
use crate::storage::AtomicStore;
use qdlp_core::{
    follow::{FollowedPage, clamp_days, decode_pages, encode_pages},
    input::{is_local_web_url, web_url},
    selection::PlaylistEntry,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{collections::BTreeSet, io, path::Path, sync::Mutex};

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid_follow_state")
}
fn valid_link(url: &str) -> bool {
    url.len() <= 8192 && !url.chars().any(char::is_control) && web_url(url).is_some()
}
pub(crate) fn probe_failure_key(error: &io::Error) -> &'static str {
    let message = error.to_string();
    [
        "errNetwork",
        "errLogin",
        "errRateLimit",
        "errUnavailable",
        "errUnsupported",
        "errBlocked",
        "errExtractor",
        "errPageMissing",
        "errSpace",
        "errCover",
        "probe_timeout",
        "probe_invalid_data",
        "probe_cleanup_failed",
        "engine_missing",
        "engine_output_too_large",
        "engine_work_path_too_long",
        "engine_output_invalid_utf8",
        "invalid_proxy",
        "probe_busy",
        "follow_source_limit",
        "follow_photo_engine_required",
        "follow_photos_unreadable",
        "follow_videos_unreadable",
        "gallery_no_photos",
        "gallery_probe_failed",
        "follow_counter_full",
        "follow_local_address_select",
        "space_unknown",
    ]
    .into_iter()
    .find(|key| *key == message)
    .unwrap_or("follow_check_failed")
}
/// Everything that identifies what was already handled: addresses and file keys.
fn marks(addresses: impl Iterator<Item = String>) -> BTreeSet<String> {
    addresses
        .flat_map(|url| {
            let key = qdlp_core::follow::file_key(&url);
            [Some(url), key].into_iter().flatten()
        })
        .collect()
}
type Side = Option<io::Result<Vec<PlaylistEntry>>>;
struct Listed {
    title: Option<String>,
    videos: Side,
    photos: Side,
}
impl Listed {
    /// The entries of every side that worked. Fails only when none did.
    fn combined(self, address: &str) -> io::Result<(String, Vec<PlaylistEntry>)> {
        let title = self.title.map_or_else(
            || qdlp_core::follow::gallery_title(address),
            |title| qdlp_core::follow::clean_title(&title),
        );
        let (mut entries, mut failure, mut worked) = (Vec::new(), None, false);
        for side in [self.videos, self.photos].into_iter().flatten() {
            match side {
                Ok(found) => {
                    worked = true;
                    entries.extend(found);
                }
                Err(error) => {
                    failure.get_or_insert(error);
                }
            }
        }
        match failure {
            Some(error) if !worked => Err(error),
            _ => Ok((title, entries)),
        }
    }
}
/// Videos come from the video program and photos from the gallery program, so
/// nothing is listed twice. A busy probe is returned at once and changes nothing.
async fn list_page(
    probes: &crate::probe::ProbeService,
    address: &str,
    engine: qdlp_core::follow::FollowEngine,
    proxy: Option<&str>,
) -> io::Result<Listed> {
    use qdlp_core::follow::FollowEngine;
    let mut title = None;
    let videos = if engine == FollowEngine::Gallery {
        None
    } else {
        let found = probes
            .inspect_with_proxy(address, crate::probe::ProbeMode::Follow, proxy)
            .await
            .and_then(|result| {
                let list = result
                    .playlist
                    .ok_or_else(|| io::Error::other("probe_invalid_data"))?;
                if list.overflow {
                    return Err(io::Error::other("follow_source_limit"));
                }
                title = Some(list.title);
                Ok(list.entries)
            });
        if found
            .as_ref()
            .is_err_and(|error| error.to_string() == "probe_busy")
        {
            return Err(io::Error::other("probe_busy"));
        }
        Some(found)
    };
    let photos = if engine == FollowEngine::YtDlp {
        None
    } else {
        let found = probes
            .inspect_gallery(address, proxy)
            .await
            .map(|selection| {
                selection
                    .photos
                    .iter()
                    .map(|photo| PlaylistEntry {
                        url: photo.address.clone(),
                        title: photo.filename.clone(),
                        thumbnail: Some(photo.address.clone()),
                    })
                    .collect()
            });
        if found
            .as_ref()
            .is_err_and(|error| error.to_string() == "probe_busy")
        {
            return Err(io::Error::other("probe_busy"));
        }
        Some(found)
    };
    Ok(Listed {
        title,
        videos,
        photos,
    })
}
#[derive(Debug, Clone, PartialEq)]
struct Record {
    page: FollowedPage,
    seen: BTreeSet<String>,
    needs_baseline: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireRecord {
    page: serde_json::Value,
    seen: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    needs_baseline: bool,
}
impl Record {
    fn validate(&self) -> io::Result<()> {
        let page = &self.page;
        if !qdlp_core::follow::safe_id(&page.id)
            || !valid_link(&page.url)
            || !page.days.is_finite()
            || clamp_days(page.days) != page.days
            || page.last_check < 0
            || page.counter < 0
            || self
                .seen
                .iter()
                .any(|url| !valid_link(url) && !url.starts_with("mediapath:"))
            || (self.needs_baseline
                && (!self.seen.is_empty() || !page.pending.is_empty() || page.counter != 0))
        {
            return Err(invalid());
        }
        let mut pending = BTreeSet::new();
        for entry in &page.pending {
            if !valid_link(&entry.url)
                || self.seen.contains(&entry.url)
                || !pending.insert(&entry.url)
            {
                return Err(invalid());
            }
        }
        // Reuse the portable codec, but reject normalization/omission in durable data.
        // Silently repairing a pending row here could acknowledge a link never queued.
        let text = encode_pages(std::slice::from_ref(page)).map_err(|_| invalid())?;
        let decoded = decode_pages(&text).map_err(|_| invalid())?;
        if decoded.omitted != 0 || decoded.pages.as_slice() != std::slice::from_ref(page) {
            return Err(invalid());
        }
        Ok(())
    }
    fn snapshot(&self) -> FollowSnapshot {
        FollowSnapshot {
            page: self.page.clone(),
            seen_count: self.seen.len(),
            overflow: self.page.pending_overflow(),
            needs_baseline: self.needs_baseline,
        }
    }
}
impl Serialize for Record {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.validate().map_err(serde::ser::Error::custom)?;
        let text = encode_pages(std::slice::from_ref(&self.page))
            .map_err(|_| serde::ser::Error::custom("invalid_follow_state"))?;
        let mut pages: Vec<serde_json::Value> =
            serde_json::from_str(&text).map_err(serde::ser::Error::custom)?;
        WireRecord {
            page: pages.remove(0),
            seen: self.seen.clone(),
            needs_baseline: self.needs_baseline,
        }
        .serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for Record {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = WireRecord::deserialize(deserializer)?;
        let text = serde_json::to_string(&vec![&wire.page]).map_err(serde::de::Error::custom)?;
        let decoded =
            decode_pages(&text).map_err(|_| serde::de::Error::custom("invalid_follow_state"))?;
        let mut pages = decoded.pages;
        if decoded.omitted != 0 || pages.len() != 1 {
            return Err(serde::de::Error::custom("invalid_follow_state"));
        }
        let record = Record {
            page: pages.remove(0),
            seen: wire.seen,
            needs_baseline: wire.needs_baseline,
        };
        record.validate().map_err(serde::de::Error::custom)?;
        let canonical: Vec<serde_json::Value> = serde_json::from_str(
            &encode_pages(std::slice::from_ref(&record.page))
                .map_err(|_| serde::de::Error::custom("invalid_follow_state"))?,
        )
        .map_err(serde::de::Error::custom)?;
        if canonical[0] != wire.page {
            return Err(serde::de::Error::custom("noncanonical_follow_state"));
        }
        Ok(record)
    }
}
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(try_from = "WireBook")]
struct Book {
    records: Vec<Record>,
    retired: BTreeSet<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireBook {
    records: Vec<Record>,
    #[serde(default)]
    retired: BTreeSet<String>,
}
impl TryFrom<WireBook> for Book {
    type Error = io::Error;
    fn try_from(wire: WireBook) -> io::Result<Self> {
        let book = Self {
            records: wire.records,
            retired: wire.retired,
        };
        book.validate()?;
        Ok(book)
    }
}
impl Book {
    fn validate(&self) -> io::Result<()> {
        if self
            .retired
            .iter()
            .any(|id| !qdlp_core::follow::safe_id(id))
        {
            return Err(invalid());
        }
        let mut ids = BTreeSet::new();
        for record in &self.records {
            if self.retired.contains(&record.page.id) || !ids.insert(&record.page.id) {
                return Err(invalid());
            }
            record.validate()?;
        }
        Ok(())
    }
    fn record_mut(&mut self, id: &str) -> io::Result<&mut Record> {
        self.records
            .iter_mut()
            .find(|r| r.page.id == id)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "follow_not_found"))
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct FollowSnapshot {
    pub page: FollowedPage,
    pub seen_count: usize,
    pub overflow: bool,
    pub needs_baseline: bool,
}
#[derive(Debug)]
pub struct FollowDelivery {
    pub ids: Vec<String>,
    pub queue_warning: Option<&'static str>,
    pub acknowledgment_pending: bool,
    pub pending_remaining: usize,
    pub overflow: bool,
}
#[derive(Debug, Serialize)]
pub struct PendingPage {
    pub offset: usize,
    pub total: usize,
    pub entries: Vec<PlaylistEntry>,
}
pub struct FollowStore {
    store: AtomicStore,
    book: Mutex<Book>,
    recovered: bool,
    changed: tokio::sync::watch::Sender<u64>,
    handoff: Mutex<()>,
}
impl FollowStore {
    pub fn merge_profile_pages(&self, pages: &[FollowedPage]) -> io::Result<usize> {
        use sha2::{Digest, Sha256};
        let mut current = self
            .book
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?;
        let mut next = current.clone();
        let mut urls: BTreeSet<_> = current
            .records
            .iter()
            .map(|record| record.page.url.clone())
            .collect();
        let first_count = next.records.len();
        for page in pages {
            if !urls.insert(page.url.clone()) {
                continue;
            }
            let mut page = page.clone();
            let hash = format!("{:x}", Sha256::digest(page.url.as_bytes()));
            page.id = format!("import-{}", &hash[..56]);
            if next.retired.contains(&page.id) {
                continue;
            }
            // An imported description does not authorize a background probe or a download.
            page.auto = false;
            page.last_check = 0;
            page.last_error = None;
            page.counter = 0;
            page.pending.clear();
            next.records.push(Record {
                page,
                seen: BTreeSet::new(),
                needs_baseline: true,
            });
        }
        let added = next.records.len() - first_count;
        if added != 0 {
            next.validate()?;
            self.store.save(&next)?;
            *current = next;
            self.changed
                .send_modify(|sequence| *sequence = sequence.wrapping_add(1));
        }
        Ok(added)
    }

    pub fn open(root: &Path) -> io::Result<Self> {
        let store = AtomicStore::new(root, "follows")?;
        let loaded = store.load::<Book>()?;
        let recovered = loaded.as_ref().is_some_and(|v| v.recovered);
        Ok(Self {
            store,
            book: Mutex::new(loaded.map(|v| v.value).unwrap_or_default()),
            recovered,
            changed: tokio::sync::watch::channel(0).0,
            handoff: Mutex::new(()),
        })
    }
    pub fn recovered_from_backup(&self) -> bool {
        self.recovered
    }
    pub fn subscribe_changes(&self) -> tokio::sync::watch::Receiver<u64> {
        self.changed.subscribe()
    }
    pub fn snapshot(&self) -> io::Result<Vec<FollowSnapshot>> {
        Ok(self
            .book
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?
            .records
            .iter()
            .map(Record::snapshot)
            .collect())
    }

    /// Build an owned view without copying pending entries. The callback runs
    /// under the store lock and must only read the supplied page.
    pub fn project_pages<T>(
        &self,
        mut project: impl FnMut(&FollowedPage, bool) -> T,
    ) -> io::Result<Vec<T>> {
        let book = self
            .book
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?;
        Ok(book
            .records
            .iter()
            .map(|record| project(&record.page, record.needs_baseline))
            .collect())
    }

    pub fn has_pages(&self) -> bool {
        self.book.lock().is_ok_and(|book| !book.records.is_empty())
    }

    pub fn get(&self, id: &str) -> io::Result<FollowSnapshot> {
        self.book
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?
            .records
            .iter()
            .find(|record| record.page.id == id)
            .map(Record::snapshot)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "follow_not_found"))
    }
    pub fn pending_page(&self, id: &str, offset: usize, limit: usize) -> io::Result<PendingPage> {
        if !(1..=100).contains(&limit) {
            return Err(io::Error::other("invalid_follow_selection"));
        }
        let current = self
            .book
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?;
        let record = current
            .records
            .iter()
            .find(|record| record.page.id == id)
            .ok_or_else(|| io::Error::other("follow_not_found"))?;
        let total = record.page.pending.len();
        if offset > total {
            return Err(io::Error::other("follow_selection_expired"));
        }
        Ok(PendingPage {
            offset,
            total,
            entries: record.page.pending[offset..offset.saturating_add(limit).min(total)].to_vec(),
        })
    }
    fn change(
        &self,
        action: impl FnOnce(&mut Book) -> io::Result<FollowSnapshot>,
    ) -> io::Result<FollowSnapshot> {
        let mut current = self
            .book
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?;
        let mut next = current.clone();
        let result = action(&mut next)?;
        next.validate()?;
        if next != *current {
            self.store.save(&next)?;
            *current = next;
            self.changed
                .send_modify(|sequence| *sequence = sequence.wrapping_add(1));
        }
        Ok(result)
    }
    /// The caller supplies the initial baseline explicitly; it is never guessed from pending.
    pub fn add(&self, page: FollowedPage, baseline: &[String]) -> io::Result<()> {
        let record = Record {
            page,
            seen: baseline.iter().cloned().collect(),
            needs_baseline: false,
        };
        record.validate()?;
        self.change(|book| {
            if book.retired.contains(&record.page.id) {
                return Err(io::Error::other("follow_id_retired"));
            }
            if book.records.iter().any(|r| r.page.id == record.page.id) {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "follow_already_exists",
                ));
            }
            let result = record.snapshot();
            book.records.push(record);
            Ok(result)
        })
        .map(|_| ())
    }
    /// After this commit no handoff may admit work under the retired receipt scope.
    /// Existing queue entries and their files are independent and remain untouched.
    pub fn remove(&self, id: &str) -> io::Result<()> {
        let _handoff = self
            .handoff
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?;
        self.change(|book| {
            let index = book
                .records
                .iter()
                .position(|record| record.page.id == id)
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "follow_not_found"))?;
            let removed = book.records.remove(index);
            book.retired.insert(removed.page.id.clone());
            Ok(removed.snapshot())
        })
        .map(|_| ())
    }
    pub fn discover(
        &self,
        id: &str,
        listed: &[PlaylistEntry],
        checked_at: i64,
    ) -> io::Result<FollowSnapshot> {
        if checked_at < 0
            || listed.iter().any(|e| {
                !valid_link(&e.url) || e.thumbnail.as_deref().is_some_and(|t| !valid_link(t))
            })
        {
            return Err(invalid());
        }
        self.change(|book| {
            let record = book.record_mut(id)?;
            record.page.last_check = record.page.last_check.max(checked_at);
            record.page.last_error = None;
            if record.needs_baseline {
                record.seen = marks(listed.iter().map(|entry| entry.url.clone()));
                record.needs_baseline = false;
                return Ok(record.snapshot());
            }
            let mut known = record.seen.clone();
            known.extend(marks(record.page.pending.iter().map(|e| e.url.clone())));
            let mut fresh = Vec::new();
            for entry in listed {
                let key = qdlp_core::follow::file_key(&entry.url);
                if key.as_ref().is_some_and(|key| known.contains(key)) {
                    continue;
                }
                if known.insert(entry.url.clone()) {
                    known.extend(key);
                    fresh.push(entry.clone());
                }
            }
            fresh.append(&mut record.page.pending);
            record.page.pending = fresh;
            Ok(record.snapshot())
        })
    }
    pub fn set_automatic(&self, id: &str, automatic: bool) -> io::Result<FollowSnapshot> {
        self.change(|book| {
            let record = book.record_mut(id)?;
            record.page.auto = automatic;
            Ok(record.snapshot())
        })
    }
    pub fn set_quality(
        &self,
        id: &str,
        quality: qdlp_core::media::Quality,
    ) -> io::Result<FollowSnapshot> {
        quality.arguments().map_err(|_| invalid())?;
        if quality.kind == qdlp_core::media::Kind::Photo {
            return Err(io::Error::other("follow_photo_engine_required"));
        }
        self.change(|book| {
            let record = book.record_mut(id)?;
            if record.page.engine == qdlp_core::follow::FollowEngine::Gallery {
                return Err(io::Error::other("follow_photo_engine_required"));
            }
            record.page.quality = quality;
            Ok(record.snapshot())
        })
    }
    pub fn set_interval(&self, id: &str, days: f64) -> io::Result<FollowSnapshot> {
        self.change(|book| {
            let record = book.record_mut(id)?;
            record.page.days = clamp_days(days);
            Ok(record.snapshot())
        })
    }
    /// Establish a baseline before subscribing; existing entries are never pending.
    pub async fn subscribe_with_probe(
        &self,
        mut page: FollowedPage,
        checked_at: i64,
        probes: &crate::probe::ProbeService,
        proxy: Option<&str>,
    ) -> io::Result<FollowSnapshot> {
        if checked_at < 0 || !valid_link(&page.url) || !qdlp_core::follow::safe_id(&page.id) {
            return Err(invalid());
        }
        let duplicate = |record: &Record| record.page.id == page.id || record.page.url == page.url;
        if self
            .book
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?
            .retired
            .contains(&page.id)
        {
            return Err(io::Error::other("follow_id_retired"));
        }
        if self
            .book
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?
            .records
            .iter()
            .any(duplicate)
        {
            return Err(io::Error::other("follow_already_exists"));
        }
        let listed = list_page(probes, &page.url, page.engine, proxy).await?;
        // What can be read decides what is followed; the page says what was left out.
        let warning = match (page.engine, &listed.videos, &listed.photos) {
            (qdlp_core::follow::FollowEngine::Mixed, Some(Ok(_)), Some(Err(_))) => {
                page.engine = qdlp_core::follow::FollowEngine::YtDlp;
                Some("follow_photos_unreadable")
            }
            (qdlp_core::follow::FollowEngine::Mixed, Some(Err(_)), Some(Ok(_))) => {
                page.engine = qdlp_core::follow::FollowEngine::Gallery;
                Some("follow_videos_unreadable")
            }
            _ => None,
        };
        let (title, entries) = listed.combined(&page.url)?;
        if entries.is_empty() {
            return Err(io::Error::other("follow_source_empty"));
        }
        page.title = title;
        page.thumbnail = entries.iter().find_map(|entry| entry.thumbnail.clone());
        page.last_check = checked_at;
        page.last_error = warning.map(str::to_owned);
        page.counter = 0;
        page.pending.clear();
        page.days = clamp_days(page.days);
        let record = Record {
            page,
            seen: marks(entries.into_iter().map(|entry| entry.url)),
            needs_baseline: false,
        };
        record.validate()?;
        self.change(|book| {
            if book.retired.contains(&record.page.id) {
                return Err(io::Error::other("follow_id_retired"));
            }
            if book.records.iter().any(|current| {
                current.page.id == record.page.id || current.page.url == record.page.url
            }) {
                return Err(io::Error::other("follow_already_exists"));
            }
            let snapshot = record.snapshot();
            book.records.push(record);
            Ok(snapshot)
        })
    }
    /// A probe only discovers pending work. Queue admission remains a separate commit.
    pub async fn check_with_probe(
        &self,
        id: &str,
        checked_at: i64,
        probes: &crate::probe::ProbeService,
        proxy: Option<&str>,
    ) -> io::Result<FollowSnapshot> {
        if checked_at < 0 {
            return Err(invalid());
        }
        let mut changes = self.subscribe_changes();
        let page = self.get(id)?.page;
        let listed = tokio::select! {
            biased;
            error=self.wait_until_removed(id, &mut changes)=>return Err(error),
            result=list_page(probes, &page.url, page.engine, proxy)=>result?,
        };
        // One side failing keeps what the other one found, and the page says so.
        let partial = match (&listed.videos, &listed.photos) {
            (Some(Ok(_)), Some(Err(_))) => Some("follow_photos_unreadable"),
            (Some(Err(_)), Some(Ok(_))) => Some("follow_videos_unreadable"),
            _ => None,
        };
        let entries = match listed.combined(&page.url) {
            Ok((_, entries)) => entries,
            Err(error) => {
                let key = probe_failure_key(&error);
                self.record_check_failure(id, checked_at, key)?;
                return Err(io::Error::other(key));
            }
        };
        let found = self.discover(id, &entries, checked_at)?;
        match partial {
            Some(key) => {
                self.record_check_failure(id, checked_at, key)?;
                self.get(id)
            }
            None => Ok(found),
        }
    }
    async fn wait_until_removed(
        &self,
        id: &str,
        changes: &mut tokio::sync::watch::Receiver<u64>,
    ) -> io::Error {
        loop {
            if let Err(error) = self.get(id) {
                return error;
            }
            if changes.changed().await.is_err() {
                return io::Error::other("follow_store_unavailable");
            }
        }
    }
    fn record_check_failure(&self, id: &str, checked_at: i64, key: &'static str) -> io::Result<()> {
        self.change(|book| {
            let record = book.record_mut(id)?;
            record.page.last_check = record.page.last_check.max(checked_at);
            record.page.last_error = Some(key.into());
            Ok(record.snapshot())
        })
        .map(|_| ())
    }
    /// Storage primitive only: the engine caller must prove durable queue admission first.
    /// Queue idempotency/reconciliation is deliberately required before any automatic handoff.
    pub fn acknowledge_accepted(&self, id: &str, urls: &[String]) -> io::Result<FollowSnapshot> {
        self.change(|book| {
            let record = book.record_mut(id)?;
            let accepted: BTreeSet<_> = urls.iter().cloned().collect();
            let pending: BTreeSet<_> = record.page.pending.iter().map(|p| &p.url).collect();
            if accepted
                .iter()
                .any(|url| !pending.contains(url) && !record.seen.contains(url))
            {
                return Err(invalid());
            }
            let new_count = record
                .page
                .pending
                .iter()
                .filter(|entry| accepted.contains(&entry.url))
                .count();
            record.page.counter = record
                .page
                .counter
                .checked_add(i32::try_from(new_count).map_err(|_| invalid())?)
                .ok_or_else(invalid)?;
            record
                .page
                .pending
                .retain(|entry| !accepted.contains(&entry.url));
            record.seen.extend(marks(accepted.into_iter()));
            Ok(record.snapshot())
        })
    }
    /// Queue admission is committed first. A failed follow commit leaves pending intact;
    /// replay uses durable queue receipts, so it cannot create a second download.
    pub fn deliver_pending(
        &self,
        id: &str,
        queue: &crate::queue::Queue,
        settings: &qdlp_core::settings::Settings,
    ) -> io::Result<FollowDelivery> {
        self.deliver(id, None, queue, settings, false)
    }
    pub fn deliver_selected(
        &self,
        id: &str,
        urls: &[String],
        queue: &crate::queue::Queue,
        settings: &qdlp_core::settings::Settings,
    ) -> io::Result<FollowDelivery> {
        self.deliver_selected_with_local_consent(id, urls, queue, settings, false)
    }
    pub fn deliver_selected_with_local_consent(
        &self,
        id: &str,
        urls: &[String],
        queue: &crate::queue::Queue,
        settings: &qdlp_core::settings::Settings,
        allow_local_address: bool,
    ) -> io::Result<FollowDelivery> {
        self.deliver(id, Some(urls), queue, settings, allow_local_address)
    }
    fn deliver(
        &self,
        id: &str,
        selected: Option<&[String]>,
        queue: &crate::queue::Queue,
        settings: &qdlp_core::settings::Settings,
        allow_local_address: bool,
    ) -> io::Result<FollowDelivery> {
        let _handoff = self
            .handoff
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?;
        let snapshot = self.get(id)?;
        let selected = selected
            .map(|urls| {
                let unique: BTreeSet<_> = urls.iter().collect();
                if urls.is_empty() || urls.len() > 1000 || unique.len() != urls.len() {
                    return Err(io::Error::other("invalid_follow_selection"));
                }
                Ok(unique)
            })
            .transpose()?;
        let chosen: Vec<_> = snapshot
            .page
            .pending
            .iter()
            .filter(|entry| {
                selected
                    .as_ref()
                    .is_none_or(|urls| urls.contains(&entry.url))
            })
            .take(1000)
            .collect();
        if selected
            .as_ref()
            .is_some_and(|urls| urls.len() != chosen.len())
        {
            return Err(io::Error::other("follow_selection_expired"));
        }
        if !allow_local_address && chosen.iter().any(|entry| is_local_web_url(&entry.url)) {
            let key = if selected.is_some() {
                "local_address_consent_required"
            } else {
                "follow_local_address_select"
            };
            return Err(io::Error::other(key));
        }
        if snapshot.page.pending.is_empty() {
            return Ok(FollowDelivery {
                ids: vec![],
                queue_warning: None,
                acknowledgment_pending: false,
                pending_remaining: 0,
                overflow: false,
            });
        }
        // The queue's explicit batch limit is 1000. Report the remainder instead of
        // silently discarding it; later calls continue from the same durable page.
        let urls: Vec<_> = chosen.iter().map(|e| e.url.clone()).collect();
        let entries = chosen
            .iter()
            .map(|entry| {
                let photo = (snapshot.page.engine != qdlp_core::follow::FollowEngine::YtDlp)
                    .then(|| qdlp_core::follow::pending_photo(entry))
                    .flatten();
                let Some((name, extension)) = photo else {
                    if snapshot.page.engine == qdlp_core::follow::FollowEngine::Gallery {
                        return Err(io::Error::other("invalid_gallery_photo"));
                    }
                    return Ok((
                        crate::queue::GroupEntry {
                            url: entry.url.clone(),
                            title: entry.title.clone(),
                            quality: snapshot.page.quality.clone(),
                            processing: settings.processing_for_link(
                                &snapshot.page.quality,
                                None,
                                &entry.url,
                            ),
                        },
                        crate::queue::Job::Download,
                    ));
                };
                let asset = crate::gallery::PhotoAsset::new(
                    &snapshot.page.url,
                    &entry.url,
                    name,
                    extension,
                )
                .ok_or_else(|| io::Error::other("invalid_gallery_photo"))?;
                Ok((
                    crate::queue::GroupEntry {
                        url: entry.url.clone(),
                        title: entry.title.clone(),
                        quality: qdlp_core::media::Quality {
                            kind: qdlp_core::media::Kind::Photo,
                            ..Default::default()
                        },
                        processing: qdlp_core::options::DownloadOptions {
                            proxy: settings.proxy(),
                            ..Default::default()
                        },
                    },
                    crate::queue::Job::Photo { asset: Some(asset) },
                ))
            })
            .collect::<io::Result<Vec<_>>>()?;
        let accepted = queue.enqueue_follow_jobs(
            id,
            entries,
            snapshot.page.title.chars().take(200).collect(),
        )?;
        let confirmation = self.acknowledge_accepted(id, &urls);
        let acknowledgment_pending = confirmation.is_err();
        let current = self.get(id)?;
        Ok(FollowDelivery {
            ids: accepted.ids,
            queue_warning: accepted.warning,
            acknowledgment_pending,
            pending_remaining: current.page.pending.len(),
            overflow: current.overflow,
        })
    }
}
