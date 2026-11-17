//! Private, registered scratch directories. Ownership records live beside the directory,
//! so a partially failed cleanup keeps its recovery record. No path comes from media data.
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};
const MAGIC: &str = "QuietDLP-probe";
#[derive(serde::Serialize, serde::Deserialize)]
struct Owner {
    app: String,
    format: u32,
    identity: crate::storage::FileIdentity,
}
static NEXT: AtomicU64 = AtomicU64::new(1);
pub struct ScratchPool {
    root: PathBuf,
    pending: Arc<AtomicBool>,
    quarantined: Arc<AtomicBool>,
}
pub struct ScratchDirectory {
    root: PathBuf,
    id: String,
    path: PathBuf,
    record: Option<File>,
    pending: Arc<AtomicBool>,
    quarantined: Arc<AtomicBool>,
    finished: bool,
}
fn options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0).custom_flags(0x00200000);
    }
    options
}
impl ScratchPool {
    pub fn open(root: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&root)?;
        if fs::symlink_metadata(&root)?.file_type().is_symlink() {
            return Err(io::Error::other("invalid scratch root"));
        }
        let root = root.canonicalize()?;
        let pool = Self {
            root,
            pending: Arc::new(AtomicBool::new(false)),
            quarantined: Arc::new(AtomicBool::new(false)),
        };
        for entry in fs::read_dir(&pool.root)? {
            let entry = entry?;
            let name = entry.file_name();
            if name
                .to_str()
                .is_some_and(|name| name.starts_with(".quarantine-probe-"))
            {
                pool.quarantined.store(true, Ordering::Relaxed);
                continue;
            }
            let Some(id) = name
                .to_str()
                .and_then(|n| n.strip_suffix(".owner"))
                .filter(|id| id.starts_with("probe-") && qdlp_core::follow::safe_id(id))
            else {
                continue;
            };
            if let Err(error) = cleanup(&pool.root, id, true) {
                if error.kind() == io::ErrorKind::InvalidData && quarantine(&pool.root, id).is_ok()
                {
                    pool.quarantined.store(true, Ordering::Relaxed);
                } else {
                    pool.pending.store(true, Ordering::Relaxed);
                }
            }
        }
        Ok(pool)
    }
    pub fn cleanup_pending(&self) -> bool {
        self.pending.load(Ordering::Relaxed)
    }
    pub fn quarantined(&self) -> bool {
        self.quarantined.load(Ordering::Relaxed)
    }
    pub fn create(&self) -> io::Result<ScratchDirectory> {
        loop {
            let time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(io::Error::other)?
                .as_nanos();
            let id = format!(
                "probe-{:x}-{:x}-{:x}",
                std::process::id(),
                time,
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            let path = self.root.join(&id);
            match fs::create_dir(&path) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
            let mut record = match options()
                .create_new(true)
                .open(self.root.join(format!("{id}.owner")))
            {
                Ok(file) => file,
                Err(error) => {
                    let _ = fs::remove_dir(&path);
                    return Err(error);
                }
            };
            let owner = Owner {
                app: MAGIC.into(),
                format: 1,
                identity: crate::storage::identity(&path)?
                    .filter(|id| id.can_track_rename())
                    .ok_or_else(|| {
                        io::Error::new(io::ErrorKind::Unsupported, "scratch identity unavailable")
                    })?,
            };
            record.write_all(&serde_json::to_vec(&owner).map_err(io::Error::other)?)?;
            record.sync_all()?;
            return Ok(ScratchDirectory {
                root: self.root.clone(),
                id,
                path,
                record: Some(record),
                pending: self.pending.clone(),
                quarantined: self.quarantined.clone(),
                finished: false,
            });
        }
    }
}
impl ScratchDirectory {
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn finish(mut self) -> io::Result<()> {
        self.clean()
    }
    fn clean(&mut self) -> io::Result<()> {
        if self.finished {
            return Ok(());
        }
        drop(self.record.take());
        match cleanup(&self.root, &self.id, false) {
            Ok(()) => {
                self.finished = true;
                Ok(())
            }
            Err(error) => {
                if error.kind() == io::ErrorKind::InvalidData
                    && quarantine(&self.root, &self.id).is_ok()
                {
                    self.quarantined.store(true, Ordering::Relaxed);
                    self.finished = true;
                } else {
                    self.pending.store(true, Ordering::Relaxed);
                }
                Err(error)
            }
        }
    }
}
impl Drop for ScratchDirectory {
    fn drop(&mut self) {
        let _ = self.clean();
    }
}
fn cleanup(root: &Path, id: &str, skip_active: bool) -> io::Result<()> {
    if root.canonicalize()? != root {
        return Err(io::Error::other("scratch root changed"));
    }
    let owner = root.join(format!("{id}.owner"));
    let metadata = match fs::symlink_metadata(&owner) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    if !metadata.file_type().is_file() || metadata.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid scratch record",
        ));
    }
    let mut record = match options().open(&owner) {
        Ok(record) => record,
        Err(error) if skip_active && matches!(error.raw_os_error(), Some(32 | 33)) => return Ok(()),
        Err(error) => return Err(error),
    };
    let mut bytes = Vec::new();
    (&mut record).take(4097).read_to_end(&mut bytes)?;
    if bytes.len() > 4096 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "scratch record too large",
        ));
    }
    let ownership: Owner = serde_json::from_slice(&bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "unreadable scratch record"))?;
    if ownership.app != MAGIC || ownership.format != 1 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "scratch ownership record changed",
        ));
    }
    let path = root.join(id);
    match fs::symlink_metadata(&path) {
        Ok(metadata) => {
            if !metadata.is_dir()
                || metadata.file_type().is_symlink()
                || path.canonicalize()?.parent() != Some(root)
                || !crate::storage::identity(&path)?
                    .is_some_and(|current| ownership.identity.same_file(&current))
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid scratch directory",
                ));
            }
            fs::remove_dir_all(&path)?;
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    drop(record);
    match fs::remove_file(owner) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}
/// Move only the untrusted record aside; its associated directory is never touched.
fn quarantine(root: &Path, id: &str) -> io::Result<()> {
    if root.canonicalize()? != root {
        return Err(io::Error::other("scratch root changed"));
    }
    let source = root.join(format!("{id}.owner"));
    for _ in 0..1000 {
        let destination = root.join(format!(
            ".quarantine-{id}-{}",
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match crate::storage::move_new(&source, &destination) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("scratch quarantine collisions"))
}
