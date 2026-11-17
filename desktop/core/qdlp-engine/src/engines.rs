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
pub struct EngineManager {
    root: PathBuf,
    active: Arc<Mutex<usize>>,
}
pub struct EngineLease {
    active: Arc<Mutex<usize>>,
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
            active: Arc::new(Mutex::new(0)),
        })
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
        Ok(AtomicStore::new(&self.root, "engine")?
            .load()?
            .map(|v| v.value))
    }
    pub fn install(
        &self,
        version: &str,
        bytes: &[u8],
        expected_sha256: &str,
        probe: impl FnOnce(&Path) -> io::Result<()>,
    ) -> io::Result<()> {
        if !qdlp_core::follow::safe_id(version) {
            return Err(io::Error::other("invalid engine version"));
        }
        let active = self
            .active
            .lock()
            .map_err(|_| io::Error::other("engine unavailable"))?;
        if *active > 0 {
            return Err(io::Error::other("engine in use; update deferred"));
        }
        verify_sha256(bytes, expected_sha256)?;
        let directory = self.root.join(version);
        fs::create_dir(&directory)?;
        let candidate = directory.join("engine.exe");
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&candidate)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        probe(&candidate)?;
        let previous = self.pointer()?.map(|p| p.current);
        AtomicStore::new(&self.root, "engine")?.save(&EnginePointer {
            current: version.into(),
            previous,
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
}
