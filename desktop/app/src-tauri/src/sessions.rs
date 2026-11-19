//! The native picker grants one reviewed import. IPC carries metadata and a token.
use qdlp_engine::sessions::{CookieImport, SessionInfo, SessionStore};
use serde::Serialize;
use std::{
    fs::File,
    io::Read,
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
#[derive(Default)]
struct Pending {
    picking: bool,
    value: Option<(String, CookieImport)>,
}
#[derive(Default)]
pub struct PendingImports {
    pending: Mutex<Pending>,
    next: AtomicU64,
}
#[derive(Serialize)]
pub struct ImportPreview {
    pub token: String,
    pub info: SessionInfo,
}
pub struct Picking<'a>(&'a PendingImports);
impl Drop for Picking<'_> {
    fn drop(&mut self) {
        if let Ok(mut pending) = self.0.pending.lock() {
            pending.picking = false;
        }
    }
}
impl PendingImports {
    pub fn begin_pick(&self) -> Result<Picking<'_>, String> {
        let mut pending = self.pending.lock().map_err(|_| "session_unavailable")?;
        if pending.picking {
            return Err("session_import_busy".into());
        }
        pending.picking = true;
        pending.value = None;
        Ok(Picking(self))
    }
    pub fn commit(&self, token: &str, store: &SessionStore) -> Result<SessionInfo, String> {
        let mut pending = self.pending.lock().map_err(|_| "session_unavailable")?;
        if pending.picking {
            return Err("session_import_busy".into());
        }
        let prepared = pending
            .value
            .as_ref()
            .filter(|(current, _)| current == token)
            .ok_or("session_selection_expired")?;
        let info = store
            .commit_import(&prepared.1)
            .map_err(|error| error.to_string())?;
        pending.value = None;
        Ok(info)
    }
    pub fn clear(&self, token: &str) -> Result<(), String> {
        let mut pending = self.pending.lock().map_err(|_| "session_unavailable")?;
        if pending
            .value
            .as_ref()
            .is_some_and(|(current, _)| current == token)
        {
            pending.value = None;
        }
        Ok(())
    }
}
/// Called only with the path returned by the native file dialog.
pub fn read_selected(path: &Path) -> Result<CookieImport, String> {
    let file = File::open(path).map_err(|_| "session_file_unavailable")?;
    if !file
        .metadata()
        .map_err(|_| "session_file_unavailable")?
        .is_file()
    {
        return Err("session_invalid_data".into());
    }
    let mut bytes = Vec::new();
    file.take(1_000_001)
        .read_to_end(&mut bytes)
        .map_err(|_| "session_file_unavailable")?;
    if bytes.len() > 1_000_000 {
        return Err("session_too_large".into());
    }
    let text = std::str::from_utf8(&bytes).map_err(|_| "session_invalid_data")?;
    CookieImport::parse(text).map_err(|error| error.to_string())
}
impl Picking<'_> {
    pub fn review(&self, prepared: CookieImport) -> Result<ImportPreview, String> {
        let info = prepared.metadata();
        let token = format!("session-{}", self.0.next.fetch_add(1, Ordering::Relaxed));
        self.0
            .pending
            .lock()
            .map_err(|_| "session_unavailable")?
            .value = Some((token.clone(), prepared));
        Ok(ImportPreview { token, info })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use qdlp_engine::sessions::SessionStore;
    use std::{fs, path::PathBuf};
    fn directory() -> PathBuf {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-fixtures/session-imports")
            .join(format!(
                "{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        fs::create_dir_all(&root).unwrap();
        root
    }
    const COOKIES: &str = "# Netscape HTTP Cookie File\n.example.invalid\tTRUE\t/\tTRUE\t0\tsynthetic_name\tsynthetic_value\n";
    #[test]
    fn cancelled_or_replaced_previews_cannot_save_and_stale_clear_cannot_revoke_the_new_one() {
        let root = directory();
        let store = SessionStore::open(&root).unwrap();
        let pending = PendingImports::default();
        let first = {
            let picking = pending.begin_pick().unwrap();
            assert!(pending.begin_pick().is_err());
            picking
                .review(CookieImport::parse(COOKIES).unwrap())
                .unwrap()
        };
        let picking = pending.begin_pick().unwrap();
        assert!(pending.commit(&first.token, &store).is_err());
        drop(picking);
        assert!(pending.commit(&first.token, &store).is_err());
        let second = pending
            .begin_pick()
            .unwrap()
            .review(CookieImport::parse(COOKIES).unwrap())
            .unwrap();
        assert_ne!(first.token, second.token);
        pending.clear(&first.token).unwrap();
        assert!(pending.commit(root.to_str().unwrap(), &store).is_err());
        assert_eq!(pending.commit(&second.token, &store).unwrap(), second.info);
        let third = pending
            .begin_pick()
            .unwrap()
            .review(CookieImport::parse(COOKIES).unwrap())
            .unwrap();
        let before = fs::read(root.join("sessions.json")).unwrap();
        pending.clear(&third.token).unwrap();
        assert!(pending.commit(&third.token, &store).is_err());
        assert_eq!(fs::read(root.join("sessions.json")).unwrap(), before);
    }
    #[test]
    fn failed_save_retains_the_same_review_for_retry_and_preserves_previous_credentials() {
        let root = directory();
        let store = SessionStore::open(&root).unwrap();
        let before = store.import_cookies(COOKIES).unwrap();
        let bytes = fs::read(root.join("sessions.json")).unwrap();
        let pending = PendingImports::default();
        let preview = pending
            .begin_pick()
            .unwrap()
            .review(
                CookieImport::parse(&COOKIES.replace("example.invalid", "new.invalid")).unwrap(),
            )
            .unwrap();
        fs::create_dir(root.join("sessions.bak")).unwrap();
        assert_eq!(
            pending.commit(&preview.token, &store).unwrap_err(),
            "session_save_failed"
        );
        assert_eq!(store.metadata().unwrap(), before);
        assert_eq!(fs::read(root.join("sessions.json")).unwrap(), bytes);
        fs::remove_dir(root.join("sessions.bak")).unwrap();
        assert_eq!(
            pending.commit(&preview.token, &store).unwrap(),
            preview.info
        );
        assert_eq!(
            SessionStore::open(&root)
                .unwrap()
                .metadata()
                .unwrap()
                .domains,
            ["new.invalid"]
        );
    }
    #[test]
    fn selected_files_are_bounded_and_rejected_errors_do_not_echo_paths_or_content() {
        let root = directory();
        let path = root.join("cookies.txt");
        for (bytes, expected) in [
            (vec![b'x'; 1_000_001], "session_too_large"),
            (vec![255], "session_invalid_data"),
            (b"# empty".to_vec(), "session_empty"),
            (
                b"synthetic private malformed value".to_vec(),
                "session_invalid_data",
            ),
        ] {
            fs::write(&path, &bytes).unwrap();
            assert_eq!(read_selected(&path).err().unwrap(), expected);
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
        assert_eq!(
            read_selected(&root.join("missing.txt")).err().unwrap(),
            "session_file_unavailable"
        );
        assert!(!root.join("sessions.json").exists());
    }
    #[test]
    fn native_preview_is_read_only_and_confirm_saves_exactly_the_reviewed_file() {
        let root = directory();
        let store = SessionStore::open(&root).unwrap();
        let path = root.join("cookies.txt");
        fs::write(&path, COOKIES).unwrap();
        let pending = PendingImports::default();
        let picking = pending.begin_pick().unwrap();
        let preview = picking.review(read_selected(&path).unwrap()).unwrap();
        assert_eq!(preview.info.cookie_count, 1);
        let wire = serde_json::to_string(&preview).unwrap();
        for secret in ["synthetic_name", "synthetic_value", path.to_str().unwrap()] {
            assert!(!wire.contains(secret));
        }
        assert!(!root.join("sessions.json").exists());
        assert_eq!(store.metadata().unwrap().cookie_count, 0);
        fs::write(&path, "changed after review").unwrap();
        assert!(pending.commit(&preview.token, &store).is_err());
        drop(picking);
        assert_eq!(
            pending.commit(&preview.token, &store).unwrap(),
            preview.info
        );
        assert!(pending.commit(&preview.token, &store).is_err());
        assert_eq!(
            SessionStore::open(&root).unwrap().metadata().unwrap(),
            preview.info
        );
        assert_eq!(fs::read_to_string(path).unwrap(), "changed after review");
    }
}
