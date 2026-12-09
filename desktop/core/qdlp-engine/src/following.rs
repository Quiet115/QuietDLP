//! Durable subscription state, bounded checks and queue handoff, independent of the UI.
use crate::storage::AtomicStore;
use qdlp_core::{
    follow::{FollowedPage, clamp_days, decode_pages, encode_pages},
    input::{is_local_web_url, web_url},
    selection::PlaylistEntry,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::Path,
    sync::Mutex,
};

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid_follow_state")
}
fn valid_link(url: &str) -> bool {
    url.len() <= 8192 && !url.chars().any(char::is_control) && web_url(url).is_some()
}

const PHOTO_MARK: &str = "photo-sha256:";

pub fn photo_mark(key: &str) -> String {
    format!("{PHOTO_MARK}{:x}", Sha256::digest(key.as_bytes()))
}

pub(crate) fn valid_photo_mark(mark: &str) -> bool {
    mark.strip_prefix(PHOTO_MARK).is_some_and(|digest| {
        digest.len() == 64
            && digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

/// Compare an address with either a legacy URL or a protected photo address mark.
fn has_seen_mark(seen: &BTreeSet<String>, key: &str) -> bool {
    seen.contains(key) || seen.contains(&photo_mark(key))
}

fn remember_identified_photo(seen: &mut BTreeSet<String>, url: &str, identity: &str) {
    // Keep exact replays and address-based fallbacks without persisting a temporary URL.
    seen.remove(url);
    seen.insert(photo_mark(url));
    if let Some(key) = qdlp_core::follow::file_key(url) {
        seen.remove(&key);
        seen.insert(photo_mark(&key));
    }
    seen.insert(identity.to_owned());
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
        "engine_checksum_mismatch",
        "engine_verification_failed",
        "engine_output_too_large",
        "engine_work_path_too_long",
        "engine_output_invalid_utf8",
        "invalid_proxy",
        "invalid_url",
        "probe_busy",
        "follow_source_limit",
        "follow_photo_engine_required",
        "follow_photo_identity_unavailable",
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
type Side<T> = Option<io::Result<T>>;
#[derive(Default)]
struct Discovered {
    entries: Vec<PlaylistEntry>,
    photo_identities: BTreeMap<String, String>,
    replaced_page_entry: Option<(String, Vec<String>)>,
}
impl Discovered {
    fn baseline(&self) -> BTreeSet<String> {
        baseline_marks(&self.entries, &self.photo_identities)
    }
}

fn baseline_marks(
    entries: &[PlaylistEntry],
    identities: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    let mut seen = marks(
        entries
            .iter()
            .filter(|entry| !identities.contains_key(&entry.url))
            .map(|entry| entry.url.clone()),
    );
    for (url, identity) in identities {
        remember_identified_photo(&mut seen, url, identity);
    }
    seen
}
struct Listed {
    title: Option<String>,
    videos: Side<Vec<PlaylistEntry>>,
    photos: Side<Discovered>,
    replaced_page_entry: Option<(String, Vec<String>)>,
}

struct PartialListing {
    warning: &'static str,
    baseline_engine: Option<qdlp_core::follow::FollowEngine>,
}

impl Listed {
    fn partial(&self, needs_baseline: bool) -> Option<PartialListing> {
        use qdlp_core::follow::FollowEngine;
        let (error, surviving_engine, warning) = match (&self.videos, &self.photos) {
            (Some(Ok(_)), Some(Err(error))) => {
                (error, FollowEngine::YtDlp, "follow_photos_unreadable")
            }
            (Some(Err(error)), Some(Ok(_))) => {
                (error, FollowEngine::Gallery, "follow_videos_unreadable")
            }
            _ => return None,
        };
        let reason = probe_failure_key(error);
        if needs_baseline && matches!(reason, "follow_source_limit" | "gallery_no_photos") {
            return Some(PartialListing {
                warning: reason,
                baseline_engine: Some(surviving_engine),
            });
        }
        Some(PartialListing {
            warning,
            baseline_engine: None,
        })
    }

    /// The entries of every side that worked. Fails only when none did.
    fn combined(self, address: &str) -> io::Result<(String, Discovered)> {
        let title = self.title.map_or_else(
            || qdlp_core::follow::gallery_title(address),
            |title| qdlp_core::follow::clean_title(&title),
        );
        let videos = self.videos.map(|result| {
            result.map(|entries| Discovered {
                entries,
                ..Default::default()
            })
        });
        let mut combined = Discovered {
            replaced_page_entry: self.replaced_page_entry,
            ..Default::default()
        };
        let (mut failure, mut worked) = (None, false);
        for side in [videos, self.photos].into_iter().flatten() {
            match side {
                Ok(found) => {
                    worked = true;
                    combined.entries.extend(found.entries);
                    combined.photo_identities.extend(found.photo_identities);
                }
                Err(error) => {
                    failure.get_or_insert(error);
                }
            }
        }
        match failure {
            Some(error) if !worked => Err(error),
            _ => Ok((title, combined)),
        }
    }
}
/// A regular video playlist has priority. A gallery can supply standalone videos
/// when the primary engine only returns the enclosing page or audio files.
async fn list_page(
    probes: &crate::probe::ProbeService,
    address: &str,
    engine: qdlp_core::follow::FollowEngine,
    proxy: Option<&str>,
) -> io::Result<Listed> {
    use qdlp_core::follow::FollowEngine;
    let mut title = None;
    let mut had_page_entry = false;
    let source = web_url(address).ok_or_else(|| io::Error::other("invalid_url"))?;
    let mut videos = if engine == FollowEngine::Gallery {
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
                let mut entries = list.entries;
                entries.retain(|entry| {
                    let is_page = entry.url == source;
                    had_page_entry |= is_page;
                    !is_page
                });
                if entries.is_empty() && had_page_entry {
                    return Err(io::Error::other("probe_invalid_data"));
                }
                Ok(entries)
            });
        if found
            .as_ref()
            .is_err_and(|error| error.to_string() == "probe_busy")
        {
            return Err(io::Error::other("probe_busy"));
        }
        Some(found)
    };
    let can_use_gallery_videos = match videos.as_ref() {
        Some(Ok(entries)) => entries.iter().all(|entry| is_direct_audio(&entry.url)),
        Some(Err(error)) => matches!(
            probe_failure_key(error),
            "errUnsupported" | "probe_invalid_data"
        ),
        None => false,
    };
    let mut replaced_page_entry = None;
    let gallery = if engine == FollowEngine::YtDlp && !can_use_gallery_videos {
        None
    } else {
        let found = probes
            .inspect_follow_gallery(address, proxy)
            .await
            .and_then(|mut selection| {
                if selection.limited {
                    return Err(io::Error::other("follow_source_limit"));
                }
                if can_use_gallery_videos && !selection.videos.is_empty() {
                    let mut entries = videos.take().and_then(Result::ok).unwrap_or_default();
                    if had_page_entry {
                        replaced_page_entry = Some((
                            source,
                            selection
                                .videos
                                .iter()
                                .map(|entry| entry.url.clone())
                                .collect(),
                        ));
                    }
                    entries.append(&mut selection.videos);
                    videos = Some(Ok(entries));
                }
                Ok(selection)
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
        gallery.map(|result| {
            let selection = result?;
            if selection.photos.is_empty() {
                return Err(io::Error::other("gallery_no_photos"));
            }
            Ok(Discovered {
                entries: selection
                    .photos
                    .into_iter()
                    .map(|photo| PlaylistEntry {
                        thumbnail: Some(photo.address.clone()),
                        url: photo.address,
                        title: photo.filename,
                    })
                    .collect(),
                photo_identities: selection.photo_identities,
                ..Default::default()
            })
        })
    };
    Ok(Listed {
        title,
        videos,
        photos,
        replaced_page_entry,
    })
}

fn is_direct_audio(address: &str) -> bool {
    let path = address.split(['?', '#']).next().unwrap_or_default();
    path.rsplit_once('.').is_some_and(|(_, extension)| {
        matches!(
            extension.to_ascii_lowercase().as_str(),
            "mp3" | "m4a" | "opus" | "flac" | "wav" | "ogg" | "oga" | "aac"
        )
    })
}
#[derive(Debug, Clone, PartialEq)]
struct Record {
    page: FollowedPage,
    seen: BTreeSet<String>,
    pending_photo_identities: BTreeMap<String, String>,
    needs_baseline: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireRecord {
    page: serde_json::Value,
    seen: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pending_photo_identities: BTreeMap<String, String>,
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
            || self.seen.iter().any(|key| {
                !valid_link(key)
                    && !key.starts_with("mediapath:")
                    && !crate::gallery::valid_gallery_identity(key)
                    && !valid_photo_mark(key)
            })
            || (self.needs_baseline
                && (!self.seen.is_empty() || !page.pending.is_empty() || page.counter != 0))
        {
            return Err(invalid());
        }
        let mut pending = BTreeSet::new();
        let mut photo_identities = BTreeSet::new();
        for entry in &page.pending {
            if !valid_link(&entry.url) || !pending.insert(&entry.url) {
                return Err(invalid());
            }
            if let Some(identity) = self.pending_photo_identities.get(&entry.url) {
                if qdlp_core::follow::pending_photo(entry).is_none()
                    || !crate::gallery::valid_gallery_identity(identity)
                    || self.seen.contains(identity)
                    || !photo_identities.insert(identity)
                {
                    return Err(invalid());
                }
            } else if has_seen_mark(&self.seen, &entry.url) {
                return Err(invalid());
            }
        }
        if photo_identities.len() != self.pending_photo_identities.len() {
            return Err(invalid());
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
            pending_manual_photos: self.pending_manual_photos(),
        }
    }

    fn can_send_automatically(&self, entry: &PlaylistEntry) -> bool {
        use qdlp_core::follow::{FollowEngine, pending_photo};
        self.page.engine == FollowEngine::YtDlp
            || self.pending_photo_identities.contains_key(&entry.url)
            || (self.page.engine == FollowEngine::Mixed && pending_photo(entry).is_none())
    }

    fn pending_manual_photos(&self) -> bool {
        self.page.auto
            && !self.needs_baseline
            && self
                .page
                .pending
                .iter()
                .any(|entry| !self.can_send_automatically(entry))
    }

    fn selection_key<'a>(&'a self, entry: &'a PlaylistEntry) -> &'a str {
        self.pending_photo_identities
            .get(&entry.url)
            .unwrap_or(&entry.url)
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
            pending_photo_identities: self.pending_photo_identities.clone(),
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
            pending_photo_identities: wire.pending_photo_identities,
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
    pub pending_manual_photos: bool,
}
#[derive(Debug)]
pub struct FollowDelivery {
    pub ids: Vec<String>,
    pub accepted_count: usize,
    pub queue_warning: Option<&'static str>,
    pub deferred_photo_warning: Option<&'static str>,
    pub acknowledgment_pending: bool,
    pub pending_remaining: usize,
    pub overflow: bool,
}

struct ResolvedPhotos {
    source: String,
    unconfirmed: Option<&'static str>,
    photos: BTreeMap<String, crate::gallery::PhotoAsset>,
}

#[derive(Clone, Copy)]
enum FollowSelection<'a> {
    All,
    Addresses(&'a [String]),
    Reviewed(&'a [String]),
}

fn delivery_batch<'a>(
    record: &'a Record,
    selection: FollowSelection<'_>,
    allow_local_address: bool,
) -> io::Result<Vec<&'a PlaylistEntry>> {
    let (selected, reviewed) = match selection {
        FollowSelection::All => (None, false),
        FollowSelection::Addresses(addresses) => (Some(addresses), false),
        FollowSelection::Reviewed(keys) => (Some(keys), true),
    };
    let selection = selected
        .map(|urls| {
            let unique: BTreeSet<_> = urls.iter().map(String::as_str).collect();
            if urls.is_empty()
                || urls.len() > crate::queue::MAX_GROUP_ENTRIES
                || unique.len() != urls.len()
            {
                return Err(io::Error::other("invalid_follow_selection"));
            }
            Ok(unique)
        })
        .transpose()?;
    let chosen: Vec<_> = record
        .page
        .pending
        .iter()
        .filter(|entry| {
            selection.as_ref().is_none_or(|keys| {
                let key = if reviewed {
                    record.selection_key(entry)
                } else {
                    &entry.url
                };
                keys.contains(key)
            })
        })
        .take(crate::queue::MAX_GROUP_ENTRIES)
        .collect();
    if selection
        .as_ref()
        .is_some_and(|urls| urls.len() != chosen.len())
    {
        return Err(io::Error::other("follow_selection_expired"));
    }
    if !allow_local_address && chosen.iter().any(|entry| is_local_web_url(&entry.url)) {
        return Err(io::Error::other(if selected.is_some() {
            "local_address_consent_required"
        } else {
            "follow_local_address_select"
        }));
    }
    Ok(chosen)
}
#[derive(Debug, Serialize)]
pub struct PendingPage {
    pub offset: usize,
    pub total: usize,
    pub entries: Vec<PlaylistEntry>,
    pub photo_identities: Vec<Option<String>>,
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
                pending_photo_identities: BTreeMap::new(),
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
        mut project: impl FnMut(&FollowedPage, bool, bool, &BTreeMap<String, String>) -> T,
    ) -> io::Result<Vec<T>> {
        let book = self
            .book
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?;
        Ok(book
            .records
            .iter()
            .map(|record| {
                project(
                    &record.page,
                    record.needs_baseline,
                    record.pending_manual_photos(),
                    &record.pending_photo_identities,
                )
            })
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
        let entries = &record.page.pending[offset..offset.saturating_add(limit).min(total)];
        Ok(PendingPage {
            offset,
            total,
            entries: entries.to_vec(),
            photo_identities: entries
                .iter()
                .map(|entry| record.pending_photo_identities.get(&entry.url).cloned())
                .collect(),
        })
    }
    fn change<T>(&self, action: impl FnOnce(&mut Book) -> io::Result<T>) -> io::Result<T> {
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
            pending_photo_identities: BTreeMap::new(),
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
        self.record_discoveries(
            id,
            &Discovered {
                entries: listed.to_vec(),
                ..Default::default()
            },
            checked_at,
            None,
        )
    }
    fn record_discoveries(
        &self,
        id: &str,
        found: &Discovered,
        checked_at: i64,
        partial: Option<PartialListing>,
    ) -> io::Result<FollowSnapshot> {
        if checked_at < 0
            || found.entries.iter().any(|e| {
                !valid_link(&e.url) || e.thumbnail.as_deref().is_some_and(|t| !valid_link(t))
            })
        {
            return Err(invalid());
        }
        self.change(|book| {
            let record = book.record_mut(id)?;
            record.page.last_check = record.page.last_check.max(checked_at);
            record.page.last_error = partial.as_ref().map(|side| side.warning.to_owned());
            if record.needs_baseline {
                let baseline_engine = partial.as_ref().and_then(|side| side.baseline_engine);
                if partial.is_none() || (baseline_engine.is_some() && !found.entries.is_empty()) {
                    if let Some(engine) = baseline_engine {
                        record.page.engine = engine;
                    }
                    record.seen = found.baseline();
                    record.needs_baseline = false;
                }
                return Ok(record.snapshot());
            }
            // An earlier build used the page itself to identify these embedded videos.
            // Replace that one legacy mark without treating its files as new downloads.
            if let Some((source, addresses)) = &found.replaced_page_entry {
                if record.seen.remove(source) {
                    record.seen.extend(marks(addresses.iter().cloned()));
                }
                record.page.pending.retain(|entry| {
                    &entry.url != source || qdlp_core::follow::pending_photo(entry).is_some()
                });
            }
            let mut known = record.seen.clone();
            known.extend(marks(record.page.pending.iter().map(|e| e.url.clone())));
            known.extend(record.pending_photo_identities.values().cloned());
            let existing_photos: BTreeSet<_> = record
                .page
                .pending
                .iter()
                .filter(|entry| qdlp_core::follow::pending_photo(entry).is_some())
                .map(|entry| entry.url.as_str())
                .collect();
            let mut fresh = Vec::new();
            for entry in &found.entries {
                let key = qdlp_core::follow::file_key(&entry.url);
                let identity = found
                    .photo_identities
                    .get(&entry.url)
                    .filter(|_| qdlp_core::follow::pending_photo(entry).is_some());
                if let Some(identity) = identity {
                    if record.seen.contains(&entry.url)
                        || key.as_ref().is_some_and(|key| record.seen.contains(key))
                    {
                        known.insert(identity.clone());
                        remember_identified_photo(&mut record.seen, &entry.url, identity);
                        if record.page.thumbnail.as_deref() == Some(entry.url.as_str()) {
                            record.page.thumbnail = None;
                        }
                        continue;
                    }
                    if known.contains(identity) {
                        continue;
                    }
                    if existing_photos.contains(entry.url.as_str())
                        && !record.pending_photo_identities.contains_key(&entry.url)
                    {
                        known.insert(identity.clone());
                        record
                            .pending_photo_identities
                            .insert(entry.url.clone(), identity.clone());
                        continue;
                    }
                }
                if identity.is_none()
                    && (known.contains(&photo_mark(&entry.url))
                        || key.as_ref().is_some_and(|key| has_seen_mark(&known, key)))
                {
                    continue;
                }
                if known.insert(entry.url.clone()) {
                    known.extend(key);
                    if let Some(identity) = identity {
                        known.insert(identity.clone());
                        record
                            .pending_photo_identities
                            .insert(entry.url.clone(), identity.clone());
                    }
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
        let (title, found) = listed.combined(&page.url)?;
        if found.entries.is_empty() {
            return Err(io::Error::other("follow_source_empty"));
        }
        page.title = title;
        page.thumbnail = found
            .entries
            .iter()
            .filter(|entry| !found.photo_identities.contains_key(&entry.url))
            .find_map(|entry| entry.thumbnail.clone());
        page.last_check = checked_at;
        page.last_error = warning.map(str::to_owned);
        page.counter = 0;
        page.pending.clear();
        page.days = clamp_days(page.days);
        let record = Record {
            page,
            seen: found.baseline(),
            pending_photo_identities: BTreeMap::new(),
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
        let snapshot = self.get(id)?;
        let page = snapshot.page;
        let listed = tokio::select! {
            biased;
            error=self.wait_until_removed(id, &mut changes)=>return Err(error),
            result=list_page(probes, &page.url, page.engine, proxy)=>result?,
        };
        // One side failing keeps what the other one found, and the page says so.
        let partial = listed.partial(snapshot.needs_baseline);
        let found = match listed.combined(&page.url) {
            Ok((_, found)) => found,
            Err(error) => {
                let key = probe_failure_key(&error);
                self.record_check_failure(id, checked_at, key)?;
                return Err(io::Error::other(key));
            }
        };
        self.record_discoveries(id, &found, checked_at, partial)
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
        self.acknowledge_delivery(id, urls, &BTreeSet::new())
    }

    /// Earlier builds marked confirmed missing photos as seen. Only a durable
    /// missing receipt can clear that identity, leaving completed photos intact.
    pub fn reconcile_missing_photos(&self, queue: &crate::queue::Queue) -> io::Result<()> {
        let missing = queue.missing_follow_photo_identities()?;
        if missing.is_empty() {
            return Ok(());
        }
        self.change(|book| {
            for record in &mut book.records {
                if let Some(identities) = missing.get(&record.page.id) {
                    record.seen.retain(|key| !identities.contains(key));
                }
            }
            Ok(())
        })
    }

    fn acknowledge_delivery(
        &self,
        id: &str,
        urls: &[String],
        missing_photos: &BTreeSet<&str>,
    ) -> io::Result<FollowSnapshot> {
        self.change(|book| {
            let record = book.record_mut(id)?;
            let accepted: BTreeSet<_> = urls.iter().cloned().collect();
            let pending: BTreeSet<_> = record.page.pending.iter().map(|p| &p.url).collect();
            if accepted
                .iter()
                .any(|url| !pending.contains(url) && !has_seen_mark(&record.seen, url))
            {
                return Err(invalid());
            }
            let new_count = record
                .page
                .pending
                .iter()
                .filter(|entry| {
                    accepted.contains(&entry.url) && !missing_photos.contains(entry.url.as_str())
                })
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
            for url in accepted {
                let identity = record.pending_photo_identities.remove(&url);
                if missing_photos.contains(url.as_str()) {
                    // Allow replays of the acknowledgment, while a later listing
                    // can rediscover this identity with a renewed address.
                    record.seen.insert(photo_mark(&url));
                } else if let Some(identity) = identity {
                    remember_identified_photo(&mut record.seen, &url, &identity);
                } else if !record.seen.contains(&photo_mark(&url)) {
                    record.seen.extend(marks(std::iter::once(url)));
                }
            }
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
        self.deliver(id, FollowSelection::All, queue, settings, false, None)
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
        self.deliver(
            id,
            FollowSelection::Addresses(urls),
            queue,
            settings,
            allow_local_address,
            None,
        )
    }
    pub async fn deliver_with_probe(
        &self,
        id: &str,
        selected: Option<&[String]>,
        queue: &crate::queue::Queue,
        settings: &qdlp_core::settings::Settings,
        allow_local_address: bool,
        probes: &crate::probe::ProbeService,
    ) -> io::Result<FollowDelivery> {
        let selection = selected.map_or(FollowSelection::All, FollowSelection::Addresses);
        self.deliver_resolving_photos(id, selection, queue, settings, allow_local_address, probes)
            .await
    }

    pub async fn deliver_reviewed_with_probe(
        &self,
        id: &str,
        keys: &[String],
        queue: &crate::queue::Queue,
        settings: &qdlp_core::settings::Settings,
        allow_local_address: bool,
        probes: &crate::probe::ProbeService,
    ) -> io::Result<FollowDelivery> {
        self.deliver_resolving_photos(
            id,
            FollowSelection::Reviewed(keys),
            queue,
            settings,
            allow_local_address,
            probes,
        )
        .await
    }

    async fn deliver_resolving_photos(
        &self,
        id: &str,
        selection: FollowSelection<'_>,
        queue: &crate::queue::Queue,
        settings: &qdlp_core::settings::Settings,
        allow_local_address: bool,
        probes: &crate::probe::ProbeService,
    ) -> io::Result<FollowDelivery> {
        let request = {
            let book = self
                .book
                .lock()
                .map_err(|_| io::Error::other("follow_lock_failed"))?;
            let record = book
                .records
                .iter()
                .find(|record| record.page.id == id)
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "follow_not_found"))?;
            let chosen = delivery_batch(record, selection, allow_local_address)?;
            chosen
                .iter()
                .any(|entry| record.pending_photo_identities.contains_key(&entry.url))
                .then(|| {
                    (
                        record.page.url.clone(),
                        chosen
                            .iter()
                            .map(|entry| record.selection_key(entry).to_owned())
                            .collect::<Vec<_>>(),
                    )
                })
        };
        let Some((source, keys)) = request else {
            return self.deliver(id, selection, queue, settings, allow_local_address, None);
        };
        if !allow_local_address && is_local_web_url(&source) {
            return Err(io::Error::other("local_address_consent_required"));
        }
        let mut changes = self.subscribe_changes();
        let proxy = settings.proxy();
        let result = tokio::select! {
            biased;
            error=self.wait_until_removed(id, &mut changes)=>return Err(error),
            result=probes.inspect_gallery(&source, proxy.as_deref())=>result,
        };
        let mut resolved = ResolvedPhotos {
            source,
            unconfirmed: None,
            photos: BTreeMap::new(),
        };
        match result {
            Ok(selection) => {
                if selection.limited {
                    resolved.unconfirmed = Some("follow_source_limit");
                } else if selection.discarded_rows
                    || selection.photo_identities.len() != selection.photos.len()
                {
                    resolved.unconfirmed = Some("follow_photo_identity_unavailable");
                }
                for photo in selection.photos {
                    if let Some(identity) = selection.photo_identities.get(&photo.address) {
                        resolved.photos.entry(identity.clone()).or_insert(photo);
                    }
                }
            }
            Err(error) => resolved.unconfirmed = Some(probe_failure_key(&error)),
        }
        self.deliver(
            id,
            FollowSelection::Reviewed(&keys),
            queue,
            settings,
            allow_local_address,
            Some(&resolved),
        )
    }
    pub(crate) fn automatic_urls(&self, id: &str) -> io::Result<Vec<String>> {
        let book = self
            .book
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?;
        let record = book
            .records
            .iter()
            .find(|record| record.page.id == id)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "follow_not_found"))?;
        Ok(record
            .page
            .pending
            .iter()
            .filter(|entry| record.can_send_automatically(entry))
            .take(crate::queue::MAX_GROUP_ENTRIES)
            .map(|entry| entry.url.clone())
            .collect())
    }
    fn deliver(
        &self,
        id: &str,
        selection: FollowSelection<'_>,
        queue: &crate::queue::Queue,
        settings: &qdlp_core::settings::Settings,
        allow_local_address: bool,
        resolved: Option<&ResolvedPhotos>,
    ) -> io::Result<FollowDelivery> {
        let _handoff = self
            .handoff
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?;
        let record = self
            .book
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?
            .records
            .iter()
            .find(|record| record.page.id == id)
            .cloned()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "follow_not_found"))?;
        let page = &record.page;
        let mut chosen = delivery_batch(&record, selection, allow_local_address)?;
        if chosen.is_empty() {
            return Ok(FollowDelivery {
                ids: vec![],
                accepted_count: 0,
                queue_warning: None,
                deferred_photo_warning: None,
                acknowledgment_pending: false,
                pending_remaining: 0,
                overflow: false,
            });
        }
        let mut deferred_photo_warning = None;
        if let Some(resolved) = resolved {
            if resolved.source != page.url {
                return Err(io::Error::other("follow_selection_expired"));
            }
            if let Some(warning) = resolved.unconfirmed {
                chosen.retain(|entry| {
                    let deferred = record
                        .pending_photo_identities
                        .get(&entry.url)
                        .is_some_and(|identity| !resolved.photos.contains_key(identity));
                    if deferred {
                        deferred_photo_warning = Some(warning);
                    }
                    !deferred
                });
                if chosen.is_empty() {
                    return Err(io::Error::other(warning));
                }
            }
        }
        // The queue's explicit batch limit is 1000. Report the remainder instead of
        // silently discarding it; later calls continue from the same durable page.
        let urls: Vec<_> = chosen.iter().map(|e| e.url.clone()).collect();
        let mut photo_receipts = BTreeMap::new();
        let entries = chosen
            .iter()
            .map(|entry| {
                let photo = (page.engine != qdlp_core::follow::FollowEngine::YtDlp)
                    .then(|| qdlp_core::follow::pending_photo(entry))
                    .flatten();
                let Some((name, extension)) = photo else {
                    if page.engine == qdlp_core::follow::FollowEngine::Gallery {
                        return Err(io::Error::other("invalid_gallery_photo"));
                    }
                    return Ok((
                        crate::queue::GroupEntry {
                            url: entry.url.clone(),
                            title: entry.title.clone(),
                            quality: page.quality.clone(),
                            processing: settings.processing_for_link(
                                &page.quality,
                                None,
                                &entry.url,
                            ),
                        },
                        crate::queue::Job::Download,
                    ));
                };
                let identity = record.pending_photo_identities.get(&entry.url);
                let asset = if let Some((resolved, identity)) = resolved.zip(identity) {
                    photo_receipts.insert(
                        entry.url.clone(),
                        crate::queue::FollowPhotoReceipt {
                            source: page.url.clone(),
                            identity: identity.clone(),
                            address_mark: Some(photo_mark(&entry.url)),
                        },
                    );
                    resolved.photos.get(identity).cloned()
                } else {
                    Some(
                        crate::gallery::PhotoAsset::new(&page.url, &entry.url, name, extension)
                            .ok_or_else(|| io::Error::other("invalid_gallery_photo"))?,
                    )
                };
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
                    crate::queue::Job::Photo { asset },
                ))
            })
            .collect::<io::Result<Vec<_>>>()?;
        let accepted = queue.enqueue_follow_jobs(
            id,
            entries,
            page.title.chars().take(200).collect(),
            &photo_receipts,
        )?;
        let missing_photos = accepted
            .missing_follow_photos
            .iter()
            .map(|&index| urls[index].as_str())
            .collect();
        let confirmation = self.acknowledge_delivery(id, &urls, &missing_photos);
        let acknowledgment_pending = confirmation.is_err();
        let current = self.get(id)?;
        Ok(FollowDelivery {
            accepted_count: accepted.ids.len() - accepted.missing_follow_photos.len(),
            ids: accepted.ids,
            queue_warning: accepted.warning,
            deferred_photo_warning,
            acknowledgment_pending,
            pending_remaining: current.page.pending.len(),
            overflow: current.overflow,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use qdlp_core::{follow::FollowEngine, media::Quality, settings::Settings};

    #[test]
    fn a_gallery_result_for_an_older_photo_cannot_withdraw_its_replacement() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-fixtures")
            .join(format!(
                "follow-stale-photo-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        let store = FollowStore::open(&base.join("follow")).unwrap();
        let source = "https://example.test/gallery";
        let address = "https://example.test/cover2026.gif";
        let page_id = "gallery-test";
        store
            .add(
                FollowedPage {
                    id: page_id.into(),
                    url: source.into(),
                    title: "Synthetic gallery".into(),
                    thumbnail: None,
                    engine: FollowEngine::Gallery,
                    quality: Quality::default(),
                    auto: false,
                    days: 1.0,
                    last_check: 0,
                    last_error: None,
                    counter: 0,
                    pending: vec![],
                },
                &[],
            )
            .unwrap();
        let entry = PlaylistEntry {
            url: address.into(),
            title: "cover2026.gif".into(),
            thumbnail: Some(address.into()),
        };
        let old = "gallery:fixture:1111111111111111111111111111111111111111";
        let new = "gallery:fixture:2222222222222222222222222222222222222222";
        store
            .record_discoveries(
                page_id,
                &Discovered {
                    entries: vec![entry.clone()],
                    photo_identities: BTreeMap::from([(address.into(), old.into())]),
                    ..Default::default()
                },
                1000,
                None,
            )
            .unwrap();
        store
            .acknowledge_accepted(page_id, &[address.into()])
            .unwrap();
        store
            .record_discoveries(
                page_id,
                &Discovered {
                    entries: vec![entry.clone()],
                    photo_identities: BTreeMap::from([(address.into(), new.into())]),
                    ..Default::default()
                },
                2000,
                None,
            )
            .unwrap();
        let resolved = ResolvedPhotos {
            source: source.into(),
            unconfirmed: None,
            photos: BTreeMap::from([(
                old.into(),
                crate::gallery::PhotoAsset::new(source, address, "cover2026", "gif").unwrap(),
            )]),
        };
        let queue = crate::queue::Queue::open(
            base.join("queue"),
            base.join("output"),
            base.join("never-executed.exe"),
            1,
        )
        .unwrap();
        let result = store.deliver(
            page_id,
            FollowSelection::Reviewed(&[old.into()]),
            &queue,
            &Settings::default(),
            false,
            Some(&resolved),
        );
        assert_eq!(result.unwrap_err().to_string(), "follow_selection_expired");
        assert!(queue.items().is_empty());
        assert_eq!(store.get(page_id).unwrap().page.pending, vec![entry]);
    }
}
