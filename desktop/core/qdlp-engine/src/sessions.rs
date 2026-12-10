//! Imported credentials stay encrypted at rest; only metadata is a UI value.
use crate::{
    secrets::{self, Cookie},
    storage::AtomicStore,
};
use qdlp_core::sites::{SiteCredentials, valid_site_keys};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::Path,
    sync::Mutex,
};

const MAX_PLAINTEXT: usize = 512_000;
const SESSION_WITHOUT_EXPIRY_SECONDS: i64 = 30 * 24 * 60 * 60;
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
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    site_keys: BTreeMap<String, StoredSiteKey>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    browser_sessions: BTreeMap<String, Vec<Cookie>>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredSiteKey {
    user: String,
    key: String,
}

/// The user selects a single HTTPS host. Subdomains and alternate ports have
/// independent scope, and no credentials or paths are used to derive the host.
pub fn session_site(address: &str) -> Option<url::Url> {
    if address.len() > 8192 || address.chars().any(char::is_control) {
        return None;
    }
    let url = url::Url::parse(&qdlp_core::input::web_url(address)?).ok()?;
    let url::Host::Domain(host) = url.host()? else {
        return None;
    };
    (url.scheme() == "https"
        && url.port().is_none()
        && host.len() <= 253
        && host.split('.').all(|label| !label.is_empty())
        && !qdlp_core::input::is_local_web_url(url.as_str()))
    .then_some(url)
}

fn site_host(address: &str) -> Option<String> {
    Some(session_site(address)?.host_str()?.to_owned())
}

impl Book {
    fn info(&self) -> SessionInfo {
        let cookies = || {
            self.imported
                .iter()
                .chain(self.browser_sessions.values().flatten())
        };
        SessionInfo {
            cookie_count: cookies().count(),
            domains: cookies()
                .map(|cookie| cookie.domain.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
            site_key_hosts: self.site_keys.keys().cloned().collect(),
            browser_session_hosts: self.browser_sessions.keys().cloned().collect(),
        }
    }
    fn validate(&self) -> io::Result<()> {
        for cookie in &self.imported {
            secrets::validate_cookie(cookie).map_err(|_| invalid())?;
        }
        for (host, credential) in &self.site_keys {
            if site_host(&format!("https://{host}/")).as_deref() != Some(host.as_str())
                || !valid_site_keys(&credential.user, &credential.key)
            {
                return Err(invalid());
            }
        }
        for (host, cookies) in &self.browser_sessions {
            if site_host(&format!("https://{host}/")).as_deref() != Some(host.as_str())
                || cookies.iter().any(|cookie| {
                    &cookie.domain != host
                        || cookie.subdomains
                        || !cookie.secure
                        || secrets::validate_cookie(cookie).is_err()
                })
            {
                return Err(invalid());
            }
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
    pub site_key_hosts: Vec<String>,
    pub browser_session_hosts: Vec<String>,
}
/// A read-only preview owns exactly the credentials that confirmation will save.
pub struct CookieImport(Book);
impl CookieImport {
    pub fn parse(text: &str) -> io::Result<Self> {
        let imported = secrets::parse_cookies(text).map_err(|_| invalid())?;
        if imported.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "session_empty"));
        }
        let book = Book {
            imported,
            ..Book::default()
        };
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
        self.change(|next| next.imported.clone_from(&prepared.0.imported))
    }
    pub fn save_site_key(&self, site: &str, user: &str, key: &str) -> io::Result<SessionInfo> {
        let host = site_host(site).ok_or_else(invalid)?;
        if !valid_site_keys(user, key) {
            return Err(invalid());
        }
        self.change(|next| {
            next.site_keys.insert(
                host,
                StoredSiteKey {
                    user: user.into(),
                    key: key.into(),
                },
            );
        })
    }
    pub fn remove_site_key(&self, site: &str) -> io::Result<SessionInfo> {
        let host = site_host(site).ok_or_else(invalid)?;
        self.change(|next| {
            next.site_keys.remove(&host);
        })
    }
    pub fn site_key_for(&self, address: &str) -> io::Result<Option<SiteCredentials>> {
        let Some(host) = site_host(address) else {
            return Ok(None);
        };
        let current = self
            .book
            .lock()
            .map_err(|_| io::Error::other("session_lock_failed"))?;
        Ok(current.site_keys.get(&host).map(|stored| SiteCredentials {
            user: stored.user.clone(),
            key: stored.key.clone(),
        }))
    }

    #[cfg(windows)]
    pub(crate) fn browser_cookies_for_site(&self, site: &url::Url) -> io::Result<Vec<Cookie>> {
        let Some(host) = site_host(site.as_str()) else {
            return Ok(Vec::new());
        };
        let now = std::time::SystemTime::UNIX_EPOCH
            .elapsed()
            .map_err(io::Error::other)?
            .as_secs() as i64;
        let current = self
            .book
            .lock()
            .map_err(|_| io::Error::other("session_lock_failed"))?;
        Ok(current
            .browser_sessions
            .get(&host)
            .into_iter()
            .flatten()
            .filter(|cookie| cookie.expires > now)
            .cloned()
            .collect())
    }

    pub fn save_browser_session(
        &self,
        site: &str,
        mut cookies: Vec<Cookie>,
    ) -> io::Result<SessionInfo> {
        let host = site_host(site).ok_or_else(invalid)?;
        if cookies.is_empty() {
            return Err(io::Error::other("session_empty"));
        }
        if cookies.iter().any(|cookie| cookie.expires == 0) {
            let now = std::time::UNIX_EPOCH
                .elapsed()
                .map_err(|_| io::Error::other("session_save_failed"))?
                .as_secs() as i64;
            for cookie in cookies.iter_mut().filter(|cookie| cookie.expires == 0) {
                cookie.expires = now.saturating_add(SESSION_WITHOUT_EXPIRY_SECONDS);
            }
        }
        self.change(|next| {
            next.browser_sessions.insert(host, cookies);
        })
    }
    pub fn remove_browser_session(&self, site: &str) -> io::Result<SessionInfo> {
        let host = site_host(site).ok_or_else(invalid)?;
        self.change(|next| {
            next.browser_sessions.remove(&host);
        })
    }
    fn change(&self, update: impl FnOnce(&mut Book)) -> io::Result<SessionInfo> {
        let mut current = self
            .book
            .lock()
            .map_err(|_| io::Error::other("session_lock_failed"))?;
        let mut next = current.clone();
        update(&mut next);
        if *current != next {
            next.validate()?;
            self.store
                .save(&Protected(next.clone()))
                .map_err(|e| mapped(e, "session_save_failed"))?;
            *current = next;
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
        let browser = current
            .browser_sessions
            .get(&host)
            .map_or(&[][..], Vec::as_slice);
        let mut browser = secrets::cookies_for(browser, &host, https, path, now);
        // A legacy session without an expiry has no reliable capture time.
        browser.retain(|cookie| cookie.expires != 0);
        let mut selected = secrets::cookies_for(&current.imported, &host, https, path, now);
        selected.retain(|cookie| {
            !browser.iter().any(|active| {
                active.domain == cookie.domain
                    && active.path == cookie.path
                    && active.name == cookie.name
            })
        });
        Ok(selected.into_iter().chain(browser).cloned().collect())
    }
}
