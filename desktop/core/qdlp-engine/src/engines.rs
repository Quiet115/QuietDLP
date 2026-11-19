use crate::storage::AtomicStore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub fn verify_sha256(bytes: &[u8], expected: &str) -> io::Result<()> {
    if expected.len() != 64
        || !expected.bytes().all(|c| c.is_ascii_hexdigit())
        || !format!("{:x}", Sha256::digest(bytes)).eq_ignore_ascii_case(expected)
    {
        return Err(io::Error::other("checksum mismatch"));
    }
    Ok(())
}

/// Keep the same read-locked file that was hashed. On Windows it cannot be
/// rewritten, removed or renamed while a bundled executable may be launched.
pub struct VerifiedBinary {
    path: PathBuf,
    _file: std::fs::File,
}
impl VerifiedBinary {
    pub fn open(path: &Path, expected: &str) -> io::Result<Self> {
        if expected.len() != 64 || !expected.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(io::Error::other("engine_checksum_mismatch"));
        }
        let mut file = crate::storage::verification_file(path)?;
        if !crate::storage::hash_reader(&mut file)?
            .0
            .eq_ignore_ascii_case(expected)
        {
            return Err(io::Error::other("engine_checksum_mismatch"));
        }
        Ok(Self {
            path: path.canonicalize()?,
            _file: file,
        })
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EnginePointer {
    pub current: String,
    pub previous: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct StoredSelection {
    #[serde(flatten)]
    pointer: EnginePointer,
    #[serde(default)]
    checksum: Option<String>,
}

struct CachedSelection {
    version: String,
    checksum: String,
    binary: Arc<VerifiedBinary>,
}

pub struct EngineManager {
    root: PathBuf,
    bundled_version: Option<String>,
    active: Arc<Mutex<usize>>,
    cached: Mutex<Option<CachedSelection>>,
}
pub struct EngineLease {
    active: Arc<Mutex<usize>>,
}

pub struct SelectedEngine {
    version: String,
    binary: Arc<VerifiedBinary>,
    _lease: EngineLease,
}
impl SelectedEngine {
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn path(&self) -> &Path {
        self.binary.path()
    }
}

pub(crate) enum DownloadExecutable {
    Bundled {
        path: PathBuf,
        _lease: Option<EngineLease>,
    },
    Updated(SelectedEngine),
}
impl DownloadExecutable {
    pub(crate) fn path(&self) -> &Path {
        match self {
            Self::Bundled { path, .. } => path,
            Self::Updated(engine) => engine.path(),
        }
    }
    pub(crate) async fn open(
        bundled: &Path,
        manager: Option<&Arc<EngineManager>>,
    ) -> io::Result<Self> {
        let path = bundled.to_path_buf();
        let Some(manager) = manager.cloned() else {
            return Ok(Self::Bundled { path, _lease: None });
        };
        tokio::task::spawn_blocking(move || {
            // Even use of the packaged engine prevents switching during the job.
            let lease = manager.lease()?;
            match manager.lease_current()? {
                Some(engine) => Ok(Self::Updated(engine)),
                None => Ok(Self::Bundled {
                    path,
                    _lease: Some(lease),
                }),
            }
        })
        .await
        .map_err(|_| io::Error::other("engine_verification_failed"))?
    }
}

fn valid_version(version: &str) -> bool {
    version.len() <= 64
        && version.split('.').all(qdlp_core::follow::safe_id)
        && version
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && version
            .as_bytes()
            .last()
            .is_some_and(u8::is_ascii_alphanumeric)
        && qdlp_core::names::windows_name(version) == version
}

fn stage_candidate(directory: &Path, candidate: &Path, bytes: &[u8]) -> io::Result<()> {
    // A process interrupted while writing leaves only an unselected .new file.
    for _ in 0..1000 {
        let pending = crate::storage::temporary(directory, "engine-download");
        let mut file = match OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&pending)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        return crate::storage::move_new(&pending, candidate);
    }
    Err(io::Error::other("engine staging names exhausted"))
}
impl Drop for EngineLease {
    fn drop(&mut self) {
        if let Ok(mut n) = self.active.lock() {
            *n = n.saturating_sub(1);
        }
    }
}
impl EngineManager {
    pub fn new(root: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&root)?;
        Ok(Self {
            root: root.canonicalize()?,
            bundled_version: None,
            active: Arc::new(Mutex::new(0)),
            cached: Mutex::new(None),
        })
    }
    pub fn with_bundled_version(mut self, version: &str) -> io::Result<Self> {
        if !valid_version(version)
            || version.split('.').count() != 3
            || !version
                .bytes()
                .all(|byte| byte.is_ascii_digit() || byte == b'.')
        {
            return Err(io::Error::other("invalid bundled engine version"));
        }
        self.bundled_version = Some(version.into());
        Ok(self)
    }
    pub fn lease(&self) -> io::Result<EngineLease> {
        let mut n = self
            .active
            .lock()
            .map_err(|_| io::Error::other("engine unavailable"))?;
        *n += 1;
        Ok(EngineLease {
            active: self.active.clone(),
        })
    }
    pub fn pointer(&self) -> io::Result<Option<EnginePointer>> {
        self.selection()
            .map(|value| value.map(|selection| selection.pointer))
    }

    fn selection(&self) -> io::Result<Option<StoredSelection>> {
        let selection = AtomicStore::new(&self.root, "engine")?
            .load::<StoredSelection>()?
            .map(|v| v.value);
        if let Some(StoredSelection { pointer, .. }) = &selection
            && (!valid_version(&pointer.current)
                || pointer
                    .previous
                    .as_deref()
                    .is_some_and(|previous| !valid_version(previous)))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid engine version",
            ));
        }
        Ok(selection)
    }

    /// Open the digest verified in the committed pointer and pin the binary for a worker.
    pub fn lease_current(&self) -> io::Result<Option<SelectedEngine>> {
        let mut active = self
            .active
            .lock()
            .map_err(|_| io::Error::other("engine unavailable"))?;
        let _root_guard = crate::storage::lock_directory(&self.root)?;
        let Some(selection) = self.selection()? else {
            return Ok(None);
        };
        let version = selection.pointer.current;
        if self
            .bundled_version
            .as_deref()
            .is_some_and(|bundled| !qdlp_core::releases::newer(&version, bundled))
        {
            return Ok(None);
        }
        let checksum = selection
            .checksum
            .ok_or_else(|| io::Error::other("engine_checksum_unavailable"))?;
        let mut cached = self
            .cached
            .lock()
            .map_err(|_| io::Error::other("engine unavailable"))?;
        let binary = if let Some(current) = cached
            .as_ref()
            .filter(|current| current.version == version && current.checksum == checksum)
        {
            current.binary.clone()
        } else {
            let directory = self.root.join(&version);
            let _version_guard = crate::storage::lock_directory(&directory)?;
            let binary = Arc::new(VerifiedBinary::open(
                &directory.join("engine.exe"),
                &checksum,
            )?);
            *cached = Some(CachedSelection {
                version: version.clone(),
                checksum,
                binary: binary.clone(),
            });
            binary
        };
        *active += 1;
        Ok(Some(SelectedEngine {
            version,
            binary,
            _lease: EngineLease {
                active: self.active.clone(),
            },
        }))
    }
    pub fn install(
        &self,
        version: &str,
        bytes: &[u8],
        expected_sha256: &str,
        probe: impl FnOnce(&Path) -> io::Result<()>,
    ) -> io::Result<()> {
        self.install_with_policy(version, bytes, expected_sha256, None, |verified| {
            probe(verified.path())
        })
    }

    #[cfg(windows)]
    pub(crate) fn install_upgrade(
        &self,
        version: &str,
        bytes: &[u8],
        expected_sha256: &str,
        baseline: &str,
        probe: impl FnOnce(&VerifiedBinary) -> io::Result<()>,
    ) -> io::Result<()> {
        self.install_with_policy(version, bytes, expected_sha256, Some(baseline), probe)
    }

    fn install_with_policy(
        &self,
        version: &str,
        bytes: &[u8],
        expected_sha256: &str,
        baseline: Option<&str>,
        probe: impl FnOnce(&VerifiedBinary) -> io::Result<()>,
    ) -> io::Result<()> {
        if !valid_version(version) {
            return Err(io::Error::other("invalid engine version"));
        }
        let active = self
            .active
            .lock()
            .map_err(|_| io::Error::other("engine unavailable"))?;
        if *active > 0 {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "engine in use; update deferred",
            ));
        }
        verify_sha256(bytes, expected_sha256)?;
        let _root_guard = crate::storage::lock_directory(&self.root)?;
        let current = self.selection()?;
        let previous = current
            .as_ref()
            .map(|selection| selection.pointer.current.as_str());
        if let Some(baseline) = baseline
            && (!qdlp_core::releases::newer(version, baseline)
                || previous.is_some_and(|selected| !qdlp_core::releases::newer(version, selected)))
        {
            return Err(io::Error::other("engine_update_not_newer"));
        }
        let directory = self.root.join(version);
        match fs::create_dir(&directory) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
        let _version_guard = crate::storage::lock_directory(&directory)?;
        let candidate = directory.join("engine.exe");
        match fs::symlink_metadata(&candidate) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                stage_candidate(&directory, &candidate, bytes)?;
            }
            Ok(_) => {}
            Err(error) => return Err(error),
        }
        // A candidate left before the pointer commit may be reused only after
        // independent verification of its actual bytes. Never replace it.
        let verified = VerifiedBinary::open(&candidate, expected_sha256)?;
        probe(&verified)?;
        let checksum = expected_sha256.to_ascii_lowercase();
        let pointer = if let Some(current) = current
            .as_ref()
            .filter(|state| state.pointer.current == version)
        {
            if current.checksum.as_deref() == Some(&checksum) {
                return Ok(());
            }
            current.pointer.clone()
        } else {
            EnginePointer {
                current: version.into(),
                previous: previous.map(str::to_owned),
            }
        };
        AtomicStore::new(&self.root, "engine")?.save(&StoredSelection {
            pointer,
            checksum: Some(checksum),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn manager() -> EngineManager {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let root = std::env::current_dir()
            .unwrap()
            .join("../../test-data")
            .join(format!(
                "engines-{}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        EngineManager::new(root).unwrap()
    }
    #[test]
    fn checksum_failure_and_broken_probe_leave_the_old_engine_selected() {
        let m = manager();
        let bytes = b"synthetic binary";
        let hash = format!("{:x}", Sha256::digest(bytes));
        m.install("v1", bytes, &hash, |_| Ok(())).unwrap();
        assert!(m.install("v2", bytes, "bad", |_| Ok(())).is_err());
        assert!(
            m.install("v3", bytes, &hash, |_| Err(io::Error::other(
                "injected broken engine"
            )))
            .is_err()
        );
        assert_eq!(m.pointer().unwrap().unwrap().current, "v1");
    }
    #[test]
    fn interrupted_stage_is_ignored_and_an_active_engine_defers_switching() {
        let m = manager();
        let bytes = b"synthetic binary";
        let hash = format!("{:x}", Sha256::digest(bytes));
        m.install("v1", bytes, &hash, |_| Ok(())).unwrap();
        fs::create_dir(m.root.join("interrupted")).unwrap();
        fs::write(m.root.join("interrupted/engine.exe"), b"partial").unwrap();
        let lease = m.lease().unwrap();
        assert!(m.install("v2", bytes, &hash, |_| Ok(())).is_err());
        drop(lease);
        m.install("v2", bytes, &hash, |_| Ok(())).unwrap();
        assert_eq!(
            m.pointer().unwrap().unwrap(),
            EnginePointer {
                current: "v2".into(),
                previous: Some("v1".into())
            }
        );
    }

    #[test]
    fn dotted_release_versions_install_without_accepting_windows_path_aliases() {
        let m = manager();
        let bytes = b"synthetic engine";
        let hash = format!("{:x}", Sha256::digest(bytes));
        for invalid in ["../elsewhere", ".hidden", "v2..3", "v2.", "NUL.bin", "AUX"] {
            assert!(
                m.install(invalid, bytes, &hash, |_| panic!(
                    "invalid version was probed"
                ))
                .is_err()
            );
        }
        assert_eq!(m.pointer().unwrap(), None);
        m.install("2026.10.26", bytes, &hash, |path| {
            assert_eq!(fs::read(path)?, bytes);
            Ok(())
        })
        .unwrap();
        assert_eq!(m.pointer().unwrap().unwrap().current, "2026.10.26");
    }

    #[test]
    fn interrupted_staging_is_retryable_but_foreign_final_bytes_are_preserved() {
        let m = manager();
        let after = b"new synthetic engine";
        let hash = format!("{:x}", Sha256::digest(after));
        let interrupted = m.root.join("v2");
        fs::create_dir(&interrupted).unwrap();
        let partial = interrupted.join(".engine-download-interrupted.new");
        fs::write(&partial, b"partial").unwrap();
        let foreign = m.root.join("v3");
        fs::create_dir(&foreign).unwrap();
        fs::write(foreign.join("engine.exe"), b"different synthetic bytes").unwrap();
        assert!(
            m.install("v3", after, &hash, |_| panic!(
                "unverified candidate was probed"
            ))
            .is_err()
        );
        assert_eq!(m.pointer().unwrap(), None);
        m.install("v2", after, &hash, |path| {
            assert_eq!(fs::read(path)?, after);
            Ok(())
        })
        .unwrap();
        assert_eq!(m.pointer().unwrap().unwrap().current, "v2");
        assert_eq!(fs::read(partial).unwrap(), b"partial");
        assert_eq!(
            fs::read(foreign.join("engine.exe")).unwrap(),
            b"different synthetic bytes"
        );
    }

    #[cfg(windows)]
    #[test]
    fn a_failed_pointer_commit_can_retry_the_same_verified_version_without_overwriting_it() {
        use std::os::windows::fs::OpenOptionsExt;
        let m = manager();
        let before = b"old synthetic engine";
        let after = b"new synthetic engine";
        let old_hash = format!("{:x}", Sha256::digest(before));
        let new_hash = format!("{:x}", Sha256::digest(after));
        m.install("v1", before, &old_hash, |_| Ok(())).unwrap();
        let lock = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(m.root.join("engine.json"))
            .unwrap();
        assert!(m.install("v2", after, &new_hash, |_| Ok(())).is_err());
        assert_eq!(m.pointer().unwrap().unwrap().current, "v1");
        drop(lock);
        let known = m.root.join("v2/engine.exe");
        let identity = crate::storage::identity(&known).unwrap().unwrap();
        m.install("v2", after, &new_hash, |path| {
            assert_eq!(fs::read(path)?, after);
            Ok(())
        })
        .unwrap();
        assert!(identity.same_file(&crate::storage::identity(&known).unwrap().unwrap()));
        assert_eq!(fs::read(m.root.join("v1/engine.exe")).unwrap(), before);
        assert_eq!(
            m.pointer().unwrap().unwrap(),
            EnginePointer {
                current: "v2".into(),
                previous: Some("v1".into())
            }
        );
    }

    #[cfg(windows)]
    #[test]
    fn a_prepared_update_cannot_downgrade_a_version_already_selected() {
        let m = manager();
        let bytes = b"synthetic bytes never executed";
        let hash = format!("{:x}", Sha256::digest(bytes));
        m.install("2026.11.01", bytes, &hash, |_| Ok(())).unwrap();
        let error = m
            .install_upgrade("2026.10.26", bytes, &hash, "2026.09.30", |_| {
                panic!("stale engine must not be probed")
            })
            .unwrap_err();
        assert_eq!(error.to_string(), "engine_update_not_newer");
        assert!(!m.root.join("2026.10.26").exists());
        assert_eq!(m.pointer().unwrap().unwrap().current, "2026.11.01");
    }
}
