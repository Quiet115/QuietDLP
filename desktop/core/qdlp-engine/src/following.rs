//! Durable subscription state. No polling, process launch, queue admission or UI access.
use crate::storage::AtomicStore;
use qdlp_core::{
    follow::{FollowedPage, clamp_days, decode_pages, encode_pages},
    input::web_url,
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
#[derive(Debug, Clone, PartialEq)]
struct Record {
    page: FollowedPage,
    seen: BTreeSet<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireRecord {
    page: serde_json::Value,
    seen: BTreeSet<String>,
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
            || self.seen.iter().any(|url| !valid_link(url))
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
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireBook {
    records: Vec<Record>,
}
impl TryFrom<WireBook> for Book {
    type Error = io::Error;
    fn try_from(wire: WireBook) -> io::Result<Self> {
        let book = Self {
            records: wire.records,
        };
        book.validate()?;
        Ok(book)
    }
}
impl Book {
    fn validate(&self) -> io::Result<()> {
        let mut ids = BTreeSet::new();
        for record in &self.records {
            if !ids.insert(&record.page.id) {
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
}
pub struct FollowStore {
    store: AtomicStore,
    book: Mutex<Book>,
    recovered: bool,
}
impl FollowStore {
    pub fn open(root: &Path) -> io::Result<Self> {
        let store = AtomicStore::new(root, "follows")?;
        let loaded = store.load::<Book>()?;
        let recovered = loaded.as_ref().is_some_and(|v| v.recovered);
        Ok(Self {
            store,
            book: Mutex::new(loaded.map(|v| v.value).unwrap_or_default()),
            recovered,
        })
    }
    pub fn recovered_from_backup(&self) -> bool {
        self.recovered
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
        }
        Ok(result)
    }
    /// The caller supplies the initial baseline explicitly; it is never guessed from pending.
    pub fn add(&self, page: FollowedPage, baseline: &[String]) -> io::Result<()> {
        let record = Record {
            page,
            seen: baseline.iter().cloned().collect(),
        };
        record.validate()?;
        self.change(|book| {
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
            let mut known = record.seen.clone();
            known.extend(record.page.pending.iter().map(|e| e.url.clone()));
            for entry in listed {
                if known.insert(entry.url.clone()) {
                    record.page.pending.push(entry.clone());
                }
            }
            record.page.last_check = record.page.last_check.max(checked_at);
            record.page.last_error = None;
            Ok(record.snapshot())
        })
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
            record
                .page
                .pending
                .retain(|entry| !accepted.contains(&entry.url));
            record.seen.extend(accepted);
            Ok(record.snapshot())
        })
    }
}
