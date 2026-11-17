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
        let version = envelope["version"]
            .as_u64()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid store envelope"))?;
        if version != 1 {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "unsupported store version",
            ));
        }
        serde_json::from_value(envelope["value"].clone()).map_err(io::Error::other)
    }
    pub fn load<T: DeserializeOwned>(&self) -> io::Result<Option<Loaded<T>>> {
        match self.read(&self.path("json")) {
            Ok(value) => Ok(Some(Loaded {
                value,
                recovered: false,
            })),
            Err(primary) if primary.kind() == io::ErrorKind::Unsupported => Err(primary),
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
                if let Err(error) = self.read::<serde_json::Value>(&primary)
                    && error.kind() == io::ErrorKind::Unsupported
                {
                    return Err(error);
                }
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
    #[serde(default)]
    pub identity: Option<FileIdentity>,
}
#[derive(Debug, Clone, Copy, Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct FileIdentity {
    pub volume: u32,
    pub index: u64,
}
pub(crate) fn identity(path: &Path) -> io::Result<Option<FileIdentity>> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // Allow directory identity checks and do not follow a reparse point.
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(0x02000000 | 0x00200000)
            .open(path)?;
        handle_identity(&file)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Ok(None)
    }
}
pub(crate) fn handle_identity(file: &File) -> io::Result<Option<FileIdentity>> {
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::{
            Foundation::HANDLE,
            Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle},
        };
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        unsafe {
            GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info)
                .map_err(io::Error::other)?;
        }
        Ok(Some(FileIdentity {
            volume: info.dwVolumeSerialNumber,
            index: ((info.nFileIndexHigh as u64) << 32) | info.nFileIndexLow as u64,
        }))
    }
    #[cfg(not(windows))]
    {
        let _ = file;
        Ok(None)
    }
}
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct Publication {
    pub output: OwnedOutput,
    pub staging: PathBuf,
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
        Ok(hash == self.sha256
            && size == self.bytes
            && (self.identity.is_none() || identity(&self.path)? == self.identity))
    }
    pub fn strong_matches(&self) -> io::Result<bool> {
        if self.identity.is_none() {
            return Ok(false);
        }
        match self.matches() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            result => result,
        }
    }
}
pub fn publish(source: &Path, destination: &Path, name: &str) -> io::Result<OwnedOutput> {
    publish_recorded(source, destination, name, |_| Ok(()))
}
pub fn publish_recorded(
    source: &Path,
    destination: &Path,
    name: &str,
    mut before_move: impl FnMut(&Publication) -> io::Result<()>,
) -> io::Result<OwnedOutput> {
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
    if !fs::symlink_metadata(source)?.file_type().is_file() {
        return Err(io::Error::other("source is not a regular file"));
    }
    let staging = temporary(&destination, "publish");
    copy_new(source, &staging)?;
    let (hash, size) = hash_file(&staging)?;
    let identity = identity(&staging)?;
    for index in 1..=1000 {
        let candidate = destination.join(if index == 1 {
            name.clone()
        } else if extension.is_empty() {
            format!("{stem} ({index})")
        } else {
            format!("{stem} ({index}).{extension}")
        });
        let output = OwnedOutput {
            path: candidate.clone(),
            sha256: hash.clone(),
            bytes: size,
            identity,
        };
        if let Err(error) = before_move(&Publication {
            output: output.clone(),
            staging: staging.clone(),
        }) {
            let _ = fs::remove_file(&staging);
            return Err(error);
        }
        // Ownership is recorded before the no-replace move. File identity disambiguates a
        // pre-existing file with identical content if the process stops before the move.
        match move_new(&staging, &candidate) {
            Ok(()) => {
                return Ok(output);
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

pub fn recover_publication(
    publication: &Publication,
    destination: &Path,
) -> io::Result<Option<OwnedOutput>> {
    let root = destination.canonicalize()?;
    for path in [&publication.staging, &publication.output.path] {
        if path
            .parent()
            .ok_or_else(|| io::Error::other("invalid publication path"))?
            .canonicalize()?
            != root
        {
            return Err(io::Error::other("publication outside its destination"));
        }
    }
    if !publication
        .staging
        .file_name()
        .and_then(|s| s.to_str())
        .is_some_and(|n| n.starts_with(".publish-") && n.ends_with(".new"))
    {
        return Err(io::Error::other("invalid publication staging name"));
    }
    if publication.output.strong_matches()? {
        return Ok(Some(publication.output.clone()));
    }
    let staged = OwnedOutput {
        path: publication.staging.clone(),
        ..publication.output.clone()
    };
    if staged.strong_matches()? {
        fs::remove_file(staged.path)?;
    }
    Ok(None)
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

pub(crate) fn move_new(from: &Path, to: &Path) -> io::Result<()> {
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
