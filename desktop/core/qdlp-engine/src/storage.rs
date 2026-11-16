use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static TEMP_ID: AtomicU64 = AtomicU64::new(1);
fn temporary(root: &Path, name: &str) -> PathBuf {
    root.join(format!(
        ".{name}-{}-{}.new",
        std::process::id(),
        TEMP_ID.fetch_add(1, Ordering::Relaxed)
    ))
}
fn replace(from: &Path, to: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::{
            Win32::Storage::FileSystem::{
                MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
            },
            core::PCWSTR,
        };
        let source: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
        let target: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
        unsafe {
            MoveFileExW(
                PCWSTR(source.as_ptr()),
                PCWSTR(target.as_ptr()),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
            .map_err(io::Error::other)
        }
    }
    #[cfg(not(windows))]
    {
        fs::rename(from, to)
    }
}

pub struct Loaded<T> {
    pub value: T,
    pub recovered: bool,
}
pub struct AtomicStore {
    root: PathBuf,
    name: String,
}
impl AtomicStore {
    pub fn new(root: &Path, name: &str) -> io::Result<Self> {
        if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return Err(io::Error::other("invalid store name"));
        }
        fs::create_dir_all(root)?;
        if fs::symlink_metadata(root)?.file_type().is_symlink() {
            return Err(io::Error::other("store directory is a link"));
        }
        Ok(Self {
            root: root.canonicalize()?,
            name: name.into(),
        })
    }
    fn path(&self, extension: &str) -> PathBuf {
        self.root.join(format!("{}.{extension}", self.name))
    }
    fn read<T: DeserializeOwned>(&self, path: &Path) -> io::Result<T> {
        if fs::symlink_metadata(path)?.file_type().is_symlink() {
            return Err(io::Error::other("store file is a link"));
        }
        let file = File::open(path)?;
        if file.metadata()?.len() > 32_000_000 {
            return Err(io::Error::other("store is too large"));
        }
        let envelope: serde_json::Value =
            serde_json::from_reader(file).map_err(io::Error::other)?;
        if envelope["version"] != 1 {
            return Err(io::Error::other("unsupported store version"));
        }
        serde_json::from_value(envelope["value"].clone()).map_err(io::Error::other)
    }
    pub fn load<T: DeserializeOwned>(&self) -> io::Result<Option<Loaded<T>>> {
        match self.read(&self.path("json")) {
            Ok(value) => Ok(Some(Loaded {
                value,
                recovered: false,
            })),
            Err(primary) => match self.read(&self.path("bak")) {
                Ok(value) => Ok(Some(Loaded {
                    value,
                    recovered: true,
                })),
                Err(backup) => {
                    if primary.kind() == io::ErrorKind::NotFound
                        && backup.kind() == io::ErrorKind::NotFound
                    {
                        Ok(None)
                    } else {
                        Err(primary)
                    }
                }
            },
        }
    }
    pub fn save<T: Serialize>(&self, value: &T) -> io::Result<()> {
        self.save_with(value, || Ok(()))
    }
    pub fn save_with<T: Serialize>(
        &self,
        value: &T,
        before_commit: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        let bytes = serde_json::to_vec(&serde_json::json!({"version":1,"value":value}))
            .map_err(io::Error::other)?;
        if bytes.len() > 32_000_000 {
            return Err(io::Error::other("store is too large"));
        }
        let next = temporary(&self.root, &self.name);
        let mut created = false;
        let result = (|| {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&next)?;
            created = true;
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            let primary = self.path("json");
            if primary.exists() {
                // Never promote a damaged primary over the last valid backup.
                if self.read::<serde_json::Value>(&primary).is_ok() {
                    let backup = temporary(&self.root, "backup");
                    copy_new(&primary, &backup)?;
                    replace(&backup, &self.path("bak"))?;
                }
            }
            before_commit()?;
            replace(&next, &primary)
        })();
        if created && next.exists() {
            let _ = fs::remove_file(&next);
        }
        result
    }
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct OwnedOutput {
    pub path: PathBuf,
    pub sha256: String,
    pub bytes: u64,
}
pub fn hash_file(path: &Path) -> io::Result<(String, u64)> {
    if fs::symlink_metadata(path)?.file_type().is_symlink() {
        return Err(io::Error::other("output is a link"));
    }
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    let mut size = 0;
    let mut buffer = [0_u8; 65536];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        size += n as u64;
    }
    Ok((format!("{:x}", hash.finalize()), size))
}
impl OwnedOutput {
    pub fn matches(&self) -> io::Result<bool> {
        let (hash, size) = hash_file(&self.path)?;
        Ok(hash == self.sha256 && size == self.bytes)
    }
}
pub fn publish(source: &Path, destination: &Path, name: &str) -> io::Result<OwnedOutput> {
    fs::create_dir_all(destination)?;
    if fs::symlink_metadata(destination)?.file_type().is_symlink() {
        return Err(io::Error::other("destination is a link"));
    }
    let destination = destination.canonicalize()?;
    let name = qdlp_core::names::windows_name(name);
    let original = Path::new(&name);
    let stem = original
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("untitled");
    let extension = original.extension().and_then(|s| s.to_str()).unwrap_or("");
    let _ = hash_file(source)?;
    let staging = temporary(&destination, "publish");
    copy_new(source, &staging)?;
    let (hash, size) = hash_file(&staging)?;
    for index in 1..=1000 {
        let candidate = destination.join(if index == 1 {
            name.clone()
        } else if extension.is_empty() {
            format!("{stem} ({index})")
        } else {
            format!("{stem} ({index}).{extension}")
        });
        // Windows move without REPLACE_EXISTING atomically refuses occupied output names.
        match move_new(&staging, &candidate) {
            Ok(()) => {
                return Ok(OwnedOutput {
                    path: candidate,
                    sha256: hash,
                    bytes: size,
                });
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists || candidate.exists() => {
                continue;
            }
            Err(error) => {
                let _ = fs::remove_file(&staging);
                return Err(error);
            }
        }
    }
    let _ = fs::remove_file(staging);
    Err(io::Error::other("too many output name collisions"))
}

fn copy_new(source: &Path, destination: &Path) -> io::Result<()> {
    let mut input = File::open(source)?;
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)?;
    let result = io::copy(&mut input, &mut output).and_then(|_| output.sync_all());
    drop(output);
    if result.is_err() {
        let _ = fs::remove_file(destination);
    }
    result
}

fn move_new(from: &Path, to: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::{
            Win32::Storage::FileSystem::{MOVEFILE_WRITE_THROUGH, MoveFileExW},
            core::PCWSTR,
        };
        let source: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
        let destination: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
        unsafe {
            MoveFileExW(
                PCWSTR(source.as_ptr()),
                PCWSTR(destination.as_ptr()),
                MOVEFILE_WRITE_THROUGH,
            )
            .map_err(io::Error::other)
        }
    }
    #[cfg(not(windows))]
    {
        fs::hard_link(from, to)?;
        fs::remove_file(from)
    }
}
