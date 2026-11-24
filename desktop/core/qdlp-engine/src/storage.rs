use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufReader, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

#[cfg(windows)]
mod siblings;
#[cfg(windows)]
pub(crate) use siblings::{
    MAX_CHAPTERS, chapter_name, publish_with_chapters, publish_with_subtitles,
};

static TEMP_ID: AtomicU64 = AtomicU64::new(1);

/// Publish a portable settings-only profile at the exact native save selection.
pub fn write_new_profile(path: &Path, settings: &qdlp_core::settings::Settings) -> io::Result<()> {
    write_new_profile_with_records(path, settings, &[], &[])
}

pub fn write_new_profile_with_records(
    path: &Path,
    settings: &qdlp_core::settings::Settings,
    history: &[qdlp_core::history::HistoryItem],
    follows: &[qdlp_core::follow::FollowedPage],
) -> io::Result<()> {
    use qdlp_core::profile::{Profile, ProfileError};
    if !path.is_absolute()
        || !path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "profile_export_name",
        ));
    }
    let profile =
        Profile::encode_records(settings.values(), history, follows).map_err(|error| {
            io::Error::other(match error {
                ProfileError::TooLarge => "profile_export_too_large",
                _ => "profile_export_failed",
            })
        })?;
    let parent = path
        .parent()
        .ok_or(io::ErrorKind::InvalidInput)?
        .canonicalize()?;
    let _directory = lock_directory(&parent)?;
    let destination = parent.join(path.file_name().ok_or(io::ErrorKind::InvalidInput)?);
    let (staging, mut file) = create_temporary_file(&parent, "quietdlp-profile")?;
    let write_result = file
        .write_all(profile.as_bytes())
        .and_then(|()| file.sync_all());
    drop(file);
    let result = write_result.and_then(|()| move_new(&staging, &destination));
    if result.is_err() {
        let _ = fs::remove_file(staging);
    }
    result
}

pub(crate) fn temporary(root: &Path, name: &str) -> PathBuf {
    root.join(format!(
        ".{name}-{}-{}.new",
        std::process::id(),
        TEMP_ID.fetch_add(1, Ordering::Relaxed)
    ))
}

fn create_temporary_file(root: &Path, name: &str) -> io::Result<(PathBuf, File)> {
    for _ in 0..1000 {
        let path = temporary(root, name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "temporary file names exhausted",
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
        let mut envelope: serde_json::Value =
            serde_json::from_reader(BufReader::new(file)).map_err(io::Error::other)?;
        let version = envelope["version"]
            .as_u64()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid store envelope"))?;
        if version != 1 {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "unsupported store version",
            ));
        }
        serde_json::from_value(envelope["value"].take()).map_err(io::Error::other)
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
    pub fn save<T: Serialize + DeserializeOwned>(&self, value: &T) -> io::Result<()> {
        self.save_with(value, || Ok(()))
    }
    pub fn save_with<T: Serialize + DeserializeOwned>(
        &self,
        value: &T,
        before_commit: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        self.save_inner(value, before_commit, false)
    }

    #[cfg(windows)]
    pub(crate) fn save_without_stale_backup<T: Serialize + DeserializeOwned>(
        &self,
        value: &T,
    ) -> io::Result<()> {
        self.save_inner(value, || Ok(()), true)
    }

    fn save_inner<T: Serialize + DeserializeOwned>(
        &self,
        value: &T,
        before_commit: impl FnOnce() -> io::Result<()>,
        replace_backup: bool,
    ) -> io::Result<()> {
        let bytes = serde_json::to_vec(&serde_json::json!({"version":1,"value":value}))
            .map_err(io::Error::other)?;
        if bytes.len() > 32_000_000 {
            return Err(io::Error::other("store is too large"));
        }
        let (next, mut file) = create_temporary_file(&self.root, &self.name)?;
        let result = (|| {
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            let primary = self.path("json");
            if primary.exists() {
                // A parseable envelope can still contain the wrong record type.
                // Preserve a recovered backup until a typed primary is committed.
                let current = self.read::<T>(&primary);
                if let Err(error) = &current
                    && error.kind() == io::ErrorKind::Unsupported
                {
                    return Err(io::Error::new(error.kind(), "unsupported store version"));
                }
                if current.is_ok() {
                    let backup_source = if replace_backup { &next } else { &primary };
                    let backup = copy_temporary_backup(backup_source, &self.root)?;
                    replace(&backup, &self.path("bak"))?;
                }
            }
            before_commit()?;
            replace(&next, &primary)
        })();
        if next.exists() {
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
    #[serde(default)]
    pub created_by_app: bool,
}
#[derive(Debug, Clone, Copy, Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct FileIdentity {
    pub volume: u32,
    pub index: u64,
    #[serde(default)]
    pub wide: Option<WideIdentity>,
    #[serde(default)]
    pub filesystem: IdentityFilesystem,
}
#[derive(Debug, Clone, Copy, Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct WideIdentity {
    pub volume: u64,
    pub id: [u8; 16],
}
#[derive(Debug, Default, Clone, Copy, Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum IdentityFilesystem {
    #[default]
    Legacy,
    Ntfs,
    Refs,
    Other,
}
impl FileIdentity {
    pub fn can_track_rename(&self) -> bool {
        match self.filesystem {
            IdentityFilesystem::Ntfs => self.index != 0 || self.wide.is_some(),
            IdentityFilesystem::Refs => self.wide.is_some(),
            _ => false,
        }
    }
    pub fn same_file(&self, current: &Self) -> bool {
        if !current.can_track_rename() {
            return false;
        }
        if let (Some(a), Some(b)) = (self.wide, current.wide) {
            return self.can_track_rename() && a == b;
        }
        matches!(
            self.filesystem,
            IdentityFilesystem::Legacy | IdentityFilesystem::Ntfs
        ) && current.filesystem == IdentityFilesystem::Ntfs
            && self.index != 0
            && self.volume == current.volume
            && self.index == current.index
    }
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
            Storage::FileSystem::{
                BY_HANDLE_FILE_INFORMATION, FILE_ID_INFO, FileIdInfo, GetFileInformationByHandle,
                GetFileInformationByHandleEx, GetVolumeInformationByHandleW,
            },
        };
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        let handle = HANDLE(file.as_raw_handle());
        let mut extended = FILE_ID_INFO::default();
        let mut filesystem = [0_u16; 64];
        if unsafe { GetFileInformationByHandle(handle, &mut info) }.is_err() {
            return Ok(None);
        }
        let wide = unsafe {
            GetFileInformationByHandleEx(
                handle,
                FileIdInfo,
                &mut extended as *mut _ as _,
                std::mem::size_of_val(&extended) as u32,
            )
        }
        .ok()
        .filter(|_| extended.FileId.Identifier.iter().any(|byte| *byte != 0))
        .map(|_| WideIdentity {
            volume: extended.VolumeSerialNumber,
            id: extended.FileId.Identifier,
        });
        let filesystem = if unsafe {
            GetVolumeInformationByHandleW(handle, None, None, None, None, Some(&mut filesystem))
        }
        .is_ok()
        {
            let name = String::from_utf16_lossy(
                &filesystem[..filesystem
                    .iter()
                    .position(|v| *v == 0)
                    .unwrap_or(filesystem.len())],
            );
            match name.to_ascii_uppercase().as_str() {
                "NTFS" => IdentityFilesystem::Ntfs,
                "REFS" => IdentityFilesystem::Refs,
                _ => IdentityFilesystem::Other,
            }
        } else {
            IdentityFilesystem::Other
        };
        Ok(Some(FileIdentity {
            volume: info.dwVolumeSerialNumber,
            index: ((info.nFileIndexHigh as u64) << 32) | info.nFileIndexLow as u64,
            wide,
            filesystem,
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
    #[cfg(windows)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) siblings: Option<siblings::Siblings>,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub(crate) struct ChapterOutputs {
    pub(crate) folder: FileIdentity,
    pub(crate) additional: Vec<OwnedOutput>,
}

impl Publication {
    pub(crate) fn chapters(&self) -> Option<ChapterOutputs> {
        #[cfg(windows)]
        {
            let siblings = self.siblings.as_ref()?;
            Some(ChapterOutputs {
                folder: siblings.chapter_folder()?,
                additional: siblings.outputs().cloned().collect(),
            })
        }
        #[cfg(not(windows))]
        None
    }
    pub(crate) fn is_set(&self) -> bool {
        #[cfg(windows)]
        {
            self.siblings.is_some()
        }
        #[cfg(not(windows))]
        {
            false
        }
    }
}
pub fn hash_file(path: &Path) -> io::Result<(String, u64)> {
    hash_reader(verification_file(path)?)
}
pub(crate) fn is_reparse(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    metadata.file_type().is_symlink()
}
pub(crate) fn valid_directory(path: &Path, metadata: &fs::Metadata) -> io::Result<bool> {
    Ok(metadata.is_dir() && !is_reparse(metadata) && path.canonicalize()? == path)
}
/// Keep a canonical directory open without granting replacement on Windows.
pub(crate) fn lock_directory(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options
            .share_mode(3)
            .custom_flags(0x0200_0000 | 0x0020_0000);
    }
    let file = options.open(path)?;
    if !valid_directory(path, &file.metadata()?)? {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "directory changed",
        ));
    }
    Ok(file)
}
pub(crate) fn verification_file(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    open_verification_file(path, options, 1)
}

fn open_verification_file(path: &Path, options: OpenOptions, share_mode: u32) -> io::Result<File> {
    if fs::symlink_metadata(path)?.file_type().is_symlink() {
        return Err(io::Error::other("output is a link"));
    }
    #[cfg(windows)]
    let options = {
        use std::os::windows::fs::OpenOptionsExt;
        let mut options = options;
        options.share_mode(share_mode).custom_flags(0x00200000);
        options
    };
    #[cfg(not(windows))]
    let _ = share_mode;
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("output is not a regular file"));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if file.metadata()?.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other("output is a reparse point"));
        }
    }
    Ok(file)
}
pub(crate) fn hash_reader(mut file: impl Read) -> io::Result<(String, u64)> {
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
    pub fn warning_key(&self) -> Option<&'static str> {
        (!self.identity.is_some_and(|id| id.can_track_rename())).then_some("file_identity_limited")
    }
    pub fn matches(&self) -> io::Result<bool> {
        let file = verification_file(&self.path)?;
        let current = handle_identity(&file)?;
        let (hash, size) = hash_reader(file)?;
        if hash != self.sha256 || size != self.bytes {
            return Ok(false);
        }
        if let (Some(recorded), Some(current)) = (self.identity, current)
            && recorded.same_file(&current)
        {
            return Ok(true);
        }
        // This recognizes content only. It never grants cleanup or destructive file actions.
        Ok(self.created_by_app && self.warning_key().is_some())
    }
    pub fn strong_matches(&self) -> io::Result<bool> {
        self.open_strong_match().map(|file| file.is_some())
    }
    /// Keep the verified file open so Windows denies replacement while the caller uses it.
    pub(crate) fn open_strong_match(&self) -> io::Result<Option<File>> {
        self.open_match_with(verification_file)
    }

    #[cfg(windows)]
    pub(crate) fn open_recycle_match(&self) -> io::Result<Option<File>> {
        use windows::Win32::Storage::FileSystem::{FILE_SHARE_DELETE, FILE_SHARE_READ};
        self.open_match_with(|path| {
            let mut options = OpenOptions::new();
            options.read(true);
            open_verification_file(path, options, (FILE_SHARE_READ | FILE_SHARE_DELETE).0)
        })
    }

    fn open_match_with(
        &self,
        open: impl FnOnce(&Path) -> io::Result<File>,
    ) -> io::Result<Option<File>> {
        let Some(recorded) = self.identity else {
            return Ok(None);
        };
        let verify = || -> io::Result<Option<File>> {
            let file = open(&self.path)?;
            if !handle_identity(&file)?.is_some_and(|current| recorded.same_file(&current)) {
                return Ok(None);
            }
            let (hash, bytes) = hash_reader(&file)?;
            Ok((hash == self.sha256 && bytes == self.bytes).then_some(file))
        };
        match verify() {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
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
    publish_recorded_with_source(source, destination, name, |publication, _| {
        before_move(publication)
    })
}

pub(crate) fn publish_recorded_with_source(
    source: &Path,
    destination: &Path,
    name: &str,
    mut before_move: impl FnMut(&Publication, Option<FileIdentity>) -> io::Result<()>,
) -> io::Result<OwnedOutput> {
    if !fs::symlink_metadata(source)?.file_type().is_file() {
        return Err(io::Error::other("source is not a regular file"));
    }
    let input = verification_file(source)?;
    let source_identity = handle_identity(&input)?;
    publish_reader_recorded(input, destination, name, |publication| {
        before_move(publication, source_identity)
    })
}

pub(crate) fn publish_reader_recorded(
    mut input: impl Read,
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
    let staging = temporary(&destination, "publish");
    let (hash, size, identity) = copy_new_hashed(&mut input, &staging)?;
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
            created_by_app: true,
        };
        if let Err(error) = before_move(&Publication {
            output: output.clone(),
            staging: staging.clone(),
            #[cfg(windows)]
            siblings: None,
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
            Err(error)
                if error.kind() == io::ErrorKind::AlreadyExists
                    || fs::symlink_metadata(&candidate).is_ok() =>
            {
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
    let _directory = lock_directory(&root)?;
    #[cfg(windows)]
    if let Some(siblings) = &publication.siblings {
        siblings.recover(publication, &root)?;
        return Ok(Some(publication.output.clone()));
    }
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
    #[cfg(windows)]
    {
        let staged = OwnedOutput {
            path: publication.staging.clone(),
            ..publication.output.clone()
        };
        remove_staged_publication(&staged)?;
    }
    Ok(None)
}

#[cfg(windows)]
fn remove_staged_publication(staged: &OwnedOutput) -> io::Result<()> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows::Win32::{
        Foundation::{GENERIC_READ, HANDLE},
        Storage::FileSystem::{
            DELETE, FILE_DISPOSITION_INFO, FileDispositionInfo, SetFileInformationByHandle,
        },
    };

    let Some(file) = staged.open_match_with(|path| {
        let mut options = OpenOptions::new();
        options.access_mode(GENERIC_READ.0 | DELETE.0);
        open_verification_file(path, options, 1)
    })?
    else {
        return Ok(());
    };
    // Keep the handle that proved ownership through the removal request.
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    unsafe {
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileDispositionInfo,
            (&raw const disposition).cast(),
            std::mem::size_of_val(&disposition) as u32,
        )
    }
    .map_err(io::Error::other)
}

fn copy_new_hashed(
    input: &mut impl Read,
    destination: &Path,
) -> io::Result<(String, u64, Option<FileIdentity>)> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0);
    }
    let mut output = options.open(destination)?;
    let result = (|| {
        let mut hash = Sha256::new();
        let mut bytes = 0_u64;
        let mut buffer = [0_u8; 65536];
        loop {
            let count = input.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            output.write_all(&buffer[..count])?;
            hash.update(&buffer[..count]);
            bytes += count as u64;
        }
        output.sync_all()?;
        Ok((
            format!("{:x}", hash.finalize()),
            bytes,
            handle_identity(&output)?,
        ))
    })();
    drop(output);
    if result.is_err() {
        let _ = fs::remove_file(destination);
    }
    result
}
fn copy_temporary_backup(source: &Path, root: &Path) -> io::Result<PathBuf> {
    let mut input = File::open(source)?;
    let (destination, mut output) = create_temporary_file(root, "backup")?;
    let result = io::copy(&mut input, &mut output).and_then(|_| output.sync_all());
    drop(output);
    if result.is_err() {
        let _ = fs::remove_file(&destination);
    }
    result.map(|()| destination)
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
            .map_err(|error| match error.code().0 as u32 {
                0x8007_0050 => io::Error::from_raw_os_error(80), // ERROR_FILE_EXISTS
                0x8007_00b7 => io::Error::from_raw_os_error(183), // ERROR_ALREADY_EXISTS
                _ => io::Error::other(error),
            })
        }
    }
    #[cfg(not(windows))]
    {
        fs::hard_link(from, to)?;
        fs::remove_file(from)
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn saving_a_store_recovers_from_occupied_staging_names() {
        // Use a fresh copy of this test executable to control the sequence of
        // allocated names without changing it under other tests.
        const CHILD: &str = "QDLP_TEST_STORE_STAGING_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let run = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "storage::tests::saving_a_store_recovers_from_occupied_staging_names",
                ])
                .env(CHILD, "1")
                .output()
                .unwrap();
            assert!(
                run.status.success(),
                "{}",
                String::from_utf8_lossy(&run.stdout)
            );
            return;
        }
        let parent = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/test-fixtures");
        fs::create_dir_all(&parent).unwrap();
        let root = loop {
            let root = temporary(&parent, "store-name-collision");
            match fs::create_dir(&root) {
                Ok(()) => break root,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("{error}"),
            }
        };
        let store = AtomicStore::new(&root, "settings").unwrap();
        let first = TEMP_ID.load(Ordering::Relaxed);
        let neighbor = |name: &str, sequence: u64| {
            root.join(format!(".{name}-{}-{sequence}.new", std::process::id()))
        };
        let occupied_primary = neighbor("settings", first);
        fs::write(&occupied_primary, b"existing staging file").unwrap();
        store.save(&vec![1_u8]).unwrap();
        assert_eq!(
            fs::read(&occupied_primary).unwrap(),
            b"existing staging file"
        );

        let occupied_backup = neighbor("backup", TEMP_ID.load(Ordering::Relaxed) + 1);
        fs::write(&occupied_backup, b"existing backup staging file").unwrap();
        store.save(&vec![2_u8]).unwrap();
        assert_eq!(store.load::<Vec<u8>>().unwrap().unwrap().value, [2]);
        assert_eq!(
            fs::read(&occupied_backup).unwrap(),
            b"existing backup staging file"
        );

        fs::write(root.join("settings.json"), b"damaged primary fixture").unwrap();
        let backup = store.load::<Vec<u8>>().unwrap().unwrap();
        assert!(backup.recovered);
        assert_eq!(backup.value, [1]);

        let occupied_profile = neighbor("quietdlp-profile", TEMP_ID.load(Ordering::Relaxed));
        fs::write(&occupied_profile, b"existing profile staging file").unwrap();
        let profile_path = root.join("profile.json");
        write_new_profile(&profile_path, &qdlp_core::settings::Settings::default()).unwrap();
        assert!(
            qdlp_core::profile::Profile::check(&fs::read_to_string(profile_path).unwrap()).is_ok()
        );
        assert_eq!(
            fs::read(&occupied_profile).unwrap(),
            b"existing profile staging file"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_verified_open_output_cannot_be_changed_or_replaced_until_released() {
        let parent = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/test-fixtures");
        fs::create_dir_all(&parent).unwrap();
        let root = temporary(&parent, "verified-output");
        fs::create_dir(&root).unwrap();
        let source = root.join("source.bin");
        fs::write(&source, b"synthetic media").unwrap();
        let output = publish(&source, &root.join("outputs"), "clip.bin").unwrap();
        let verified = output.open_strong_match().unwrap().unwrap();
        assert!(fs::write(&output.path, b"replacement").is_err());
        assert!(fs::rename(&output.path, root.join("moved.bin")).is_err());
        assert_eq!(fs::read(&output.path).unwrap(), b"synthetic media");
        drop(verified);
        fs::write(&output.path, b"replacement").unwrap();
        assert!(output.open_strong_match().unwrap().is_none());
    }

    #[test]
    fn the_windows_null_device_has_no_file_identity() {
        let file = File::open("NUL").unwrap();
        assert!(handle_identity(&file).unwrap().is_none());
    }

    #[test]
    fn windows_move_reports_an_existing_destination_as_a_collision() {
        let parent = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/test-fixtures");
        fs::create_dir_all(&parent).unwrap();
        let root = temporary(&parent, "move-collision");
        fs::create_dir(&root).unwrap();
        let source = root.join("source.bin");
        let destination = root.join("destination.bin");
        fs::write(&source, b"source").unwrap();
        fs::write(&destination, b"existing").unwrap();
        let error = move_new(&source, &destination).unwrap_err();
        assert_eq!(fs::read(&source).unwrap(), b"source");
        assert_eq!(fs::read(&destination).unwrap(), b"existing");
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    }
}
