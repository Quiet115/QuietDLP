//! Imported credentials stay encrypted at rest; only metadata is a UI value.
use crate::{
    secrets::{self, Cookie},
    storage::AtomicStore,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{collections::BTreeSet, io, path::Path, sync::Mutex};

const MAX_PLAINTEXT: usize = 512_000;
fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "session_invalid_data")
}
fn mapped(error: io::Error, key: &'static str) -> io::Error {
    io::Error::new(error.kind(), key)
}
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    imported: Vec<Cookie>,
}
impl Book {
    fn info(&self) -> SessionInfo {
        SessionInfo {
            cookie_count: self.imported.len(),
            domains: self
                .imported
                .iter()
                .map(|cookie| cookie.domain.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
        }
    }
    fn validate(&self) -> io::Result<()> {
        for cookie in &self.imported {
            secrets::validate_cookie(cookie).map_err(|_| invalid())?;
        }
        if serde_json::to_vec(self).map_err(|_| invalid())?.len() > MAX_PLAINTEXT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "session_too_large",
            ));
        }
        Ok(())
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire {
    dpapi: Vec<u8>,
}
struct Protected(Book);
impl Serialize for Protected {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.validate().map_err(serde::ser::Error::custom)?;
        let plain = serde_json::to_vec(&self.0).map_err(serde::ser::Error::custom)?;
        let dpapi = secrets::protect(&plain)
            .map_err(|_| serde::ser::Error::custom("session_protection_failed"))?;
        Wire { dpapi }.serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for Protected {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = Wire::deserialize(deserializer)?;
        let plain = secrets::unprotect(&wire.dpapi)
            .map_err(|_| serde::de::Error::custom("session_unavailable"))?;
        if plain.len() > MAX_PLAINTEXT {
            return Err(serde::de::Error::custom("session_too_large"));
        }
        let book: Book = serde_json::from_slice(&plain)
            .map_err(|_| serde::de::Error::custom("session_invalid_data"))?;
        book.validate().map_err(serde::de::Error::custom)?;
        Ok(Self(book))
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SessionInfo {
    pub cookie_count: usize,
    pub domains: Vec<String>,
}
/// A read-only preview owns exactly the credentials that confirmation will save.
pub struct CookieImport(Book);
impl CookieImport {
    pub fn parse(text: &str) -> io::Result<Self> {
        let imported = secrets::parse_cookies(text).map_err(|_| invalid())?;
        if imported.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "session_empty"));
        }
        let book = Book { imported };
        book.validate()?;
        Ok(Self(book))
    }
    pub fn metadata(&self) -> SessionInfo {
        self.0.info()
    }
}
pub struct SessionStore {
    store: AtomicStore,
    book: Mutex<Book>,
    recovered: bool,
}
impl SessionStore {
    pub fn open(root: &Path) -> io::Result<Self> {
        let store =
            AtomicStore::new(root, "sessions").map_err(|e| mapped(e, "session_unavailable"))?;
        let loaded = store
            .load::<Protected>()
            .map_err(|e| mapped(e, "session_unavailable"))?;
        let recovered = loaded.as_ref().is_some_and(|value| value.recovered);
        Ok(Self {
            store,
            book: Mutex::new(loaded.map(|value| value.value.0).unwrap_or_default()),
            recovered,
        })
    }
    pub fn recovered_from_backup(&self) -> bool {
        self.recovered
    }
    pub fn metadata(&self) -> io::Result<SessionInfo> {
        Ok(self
            .book
            .lock()
            .map_err(|_| io::Error::other("session_lock_failed"))?
            .info())
    }
    /// Replaces only the explicitly imported jar. It never opens a browser profile.
    pub fn import_cookies(&self, text: &str) -> io::Result<SessionInfo> {
        self.commit_import(&CookieImport::parse(text)?)
    }
    pub fn commit_import(&self, prepared: &CookieImport) -> io::Result<SessionInfo> {
        let next = &prepared.0;
        let mut current = self
            .book
            .lock()
            .map_err(|_| io::Error::other("session_lock_failed"))?;
        if *current != *next {
            self.store
                .save(&Protected(next.clone()))
                .map_err(|e| mapped(e, "session_save_failed"))?;
            *current = next.clone();
        }
        Ok(current.info())
    }
    /// Backend-only selection. Expiration is in Unix seconds; path excludes query/fragment.
    pub fn cookies_for(
        &self,
        host: &str,
        https: bool,
        path: &str,
        now: i64,
    ) -> io::Result<Vec<Cookie>> {
        let host = host.to_ascii_lowercase();
        if host.len() > 253
            || now < 0
            || !path.starts_with('/')
            || path.contains(['?', '#'])
            || path.chars().any(char::is_control)
            || qdlp_core::input::host_of(&format!("https://{host}")).as_deref()
                != Some(host.as_str())
        {
            return Err(invalid());
        }
        let current = self
            .book
            .lock()
            .map_err(|_| io::Error::other("session_lock_failed"))?;
        Ok(
            secrets::cookies_for(&current.imported, &host, https, path, now)
                .into_iter()
                .cloned()
                .collect(),
        )
    }
}
