//! Ownership evidence for a single completed media file in private download work.
use crate::storage::{self, FileIdentity, OwnedOutput};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct DownloadWork {
    directory: Option<FileIdentity>,
    copy: Option<PrivateCopy>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PrivateCopy {
    leaf: String,
    identity: Option<FileIdentity>,
    sha256: String,
    bytes: u64,
    #[serde(default)]
    quarantined: bool,
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid_download_work_owner")
}

impl DownloadWork {
    pub(crate) fn prepare(stage: &Path, id: &str, previous: Option<Self>) -> io::Result<Self> {
        let work = stage.join(id);
        let created = match fs::create_dir(&work) {
            Ok(()) => true,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => false,
            Err(error) => return Err(error),
        };
        let metadata = fs::symlink_metadata(&work)?;
        if !valid_directory(&work, &metadata)? {
            return Err(invalid());
        }
        let identity = storage::identity(&work)
            .ok()
            .flatten()
            .filter(FileIdentity::can_track_rename);
        let directory = if created {
            identity
        } else if let (Some(current), Some(recorded)) =
            (identity, previous.and_then(|previous| previous.directory))
        {
            if !recorded.same_file(&current) {
                return Err(invalid());
            }
            Some(recorded)
        } else {
            // Older work and existing unregistered directories may resume. They
            // never gain authority to delete pre-existing files.
            None
        };
        Ok(Self {
            directory,
            copy: None,
        })
    }

    pub(crate) fn record(
        &mut self,
        leaf: String,
        identity: Option<FileIdentity>,
        output: &OwnedOutput,
    ) {
        self.copy = Some(PrivateCopy {
            leaf,
            identity,
            sha256: output.sha256.clone(),
            bytes: output.bytes,
            quarantined: false,
        });
    }

    /// Only call after the history and publication journal have been committed.
    pub(crate) fn clean(&mut self, stage: &Path, id: &str, output: &OwnedOutput) -> io::Result<()> {
        let Some(copy) = &mut self.copy else {
            return Ok(());
        };
        if copy.quarantined {
            return Err(invalid());
        }
        let result = copy.remove(stage, id, self.directory, output);
        if let Err(error) = &result
            && error.kind() == io::ErrorKind::InvalidData
        {
            copy.quarantined = true;
        }
        result
    }

    pub(crate) fn quarantined(&self) -> bool {
        self.copy.as_ref().is_some_and(|copy| copy.quarantined)
    }
}

fn is_reparse(metadata: &fs::Metadata) -> bool {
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

impl PrivateCopy {
    fn remove(
        &self,
        stage: &Path,
        id: &str,
        directory: Option<FileIdentity>,
        output: &OwnedOutput,
    ) -> io::Result<()> {
        let leaf = Path::new(&self.leaf);
        if !qdlp_core::follow::safe_id(id)
            || leaf.file_name() != Some(leaf.as_os_str())
            || self.leaf.contains(['/', '\\', ':'])
            || self.leaf.ends_with(['.', ' '])
            || self.leaf.chars().any(char::is_control)
            || leaf
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|ext| {
                    ["part", "ytdl", "json"]
                        .iter()
                        .any(|reserved| ext.eq_ignore_ascii_case(reserved))
                })
        {
            return Err(invalid());
        }
        let work = stage.join(id);
        match fs::symlink_metadata(&work) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
            Ok(metadata) if !valid_directory(&work, &metadata)? => return Err(invalid()),
            Ok(_) => {}
        }
        let private = work.join(leaf);
        match fs::symlink_metadata(&private) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
            Ok(metadata) if !metadata.is_file() || is_reparse(&metadata) => return Err(invalid()),
            Ok(_) => {}
        }
        let weak = || io::Error::other("download_cleanup_pending");
        let directory = directory
            .filter(FileIdentity::can_track_rename)
            .ok_or_else(weak)?;
        let identity = self
            .identity
            .filter(FileIdentity::can_track_rename)
            .ok_or_else(weak)?;
        if !output.created_by_app || output.sha256 != self.sha256 || output.bytes != self.bytes {
            return Err(weak());
        }
        #[cfg(windows)]
        {
            let _stage = lock_dir(stage)?;
            let work_guard = lock_dir(&work)?;
            if !storage::handle_identity(&work_guard)?
                .is_some_and(|current| directory.same_file(&current))
            {
                return Err(invalid());
            }
            let _published = output.open_strong_match()?.ok_or_else(weak)?;
            remove_verified(&private, identity, &self.sha256, self.bytes)
        }
        #[cfg(not(windows))]
        {
            let _ = (identity, directory);
            Err(weak())
        }
    }
}

#[cfg(windows)]
fn lock_dir(path: &Path) -> io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    let file = fs::OpenOptions::new()
        .read(true)
        .share_mode(3)
        .custom_flags(0x0200_0000 | 0x0020_0000)
        .open(path)?;
    let metadata = file.metadata()?;
    if !valid_directory(path, &metadata)? {
        return Err(invalid());
    }
    Ok(file)
}

#[cfg(windows)]
fn remove_verified(
    path: &Path,
    identity: FileIdentity,
    sha256: &str,
    bytes: u64,
) -> io::Result<()> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows::Win32::{
        Foundation::HANDLE,
        Storage::FileSystem::{
            DELETE, FILE_DISPOSITION_INFO, FileDispositionInfo, SetFileInformationByHandle,
        },
    };
    // Read and delete through the same handle, denying concurrent writes and renames.
    let file = fs::OpenOptions::new()
        .access_mode(0x8000_0000 | DELETE.0)
        .share_mode(1)
        .custom_flags(0x0020_0000)
        .open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file()
        || is_reparse(&metadata)
        || !storage::handle_identity(&file)?.is_some_and(|current| identity.same_file(&current))
    {
        return Err(invalid());
    }
    let (actual_sha, actual_bytes) = storage::hash_reader(&file)?;
    if actual_sha != sha256 || actual_bytes != bytes {
        return Err(io::Error::other("download_cleanup_pending"));
    }
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    // The verified open handle and the disposition buffer remain live for this call.
    unsafe {
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileDispositionInfo,
            (&disposition as *const FILE_DISPOSITION_INFO).cast(),
            std::mem::size_of_val(&disposition) as u32,
        )
    }
    .map_err(io::Error::other)
}
