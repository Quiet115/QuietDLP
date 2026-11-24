//! Ownership evidence for completed media files in private download work.
use crate::storage::{
    self, ChapterOutputs, FileIdentity, OwnedOutput, is_reparse, valid_directory,
};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct DownloadWork {
    directory: Option<FileIdentity>,
    copy: Option<PrivateCopy>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    subtitles: Vec<(PrivateCopy, OwnedOutput)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unsplit: Option<PrivateCopy>,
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
            subtitles: Vec::new(),
            unsplit: None,
        })
    }

    pub(crate) fn record(
        &mut self,
        leaf: String,
        identity: Option<FileIdentity>,
        output: &OwnedOutput,
    ) {
        self.copy = Some(PrivateCopy::record(leaf, identity, output));
    }

    #[cfg(windows)]
    pub(crate) fn record_subtitle(
        &mut self,
        leaf: String,
        identity: Option<FileIdentity>,
        output: &OwnedOutput,
    ) {
        self.subtitles
            .push((PrivateCopy::record(leaf, identity, output), output.clone()));
    }

    #[cfg(windows)]
    pub(crate) fn record_unsplit(&mut self, source: &Path) -> io::Result<()> {
        let file = storage::verification_file(source)?;
        let identity = storage::handle_identity(&file)?;
        let (sha256, bytes) = storage::hash_reader(&file)?;
        self.unsplit = Some(PrivateCopy {
            leaf: source
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(invalid)?
                .to_owned(),
            identity,
            sha256,
            bytes,
            quarantined: false,
        });
        Ok(())
    }

    /// Only call after the history and publication journal have been committed.
    pub(crate) fn clean(
        &mut self,
        stage: &Path,
        id: &str,
        output: &OwnedOutput,
        chapters: Option<&ChapterOutputs>,
    ) -> io::Result<()> {
        if let Some(copy) = &mut self.copy {
            copy.clean(stage, id, self.directory, Some(output))?;
        }
        for (copy, output) in &mut self.subtitles {
            copy.clean(stage, id, self.directory, Some(output))?;
        }
        if let Some(copy) = &mut self.unsplit {
            let weak = || io::Error::other("download_cleanup_pending");
            let chapters = chapters
                .filter(|set| !set.additional.is_empty())
                .ok_or_else(weak)?;
            let folder = output.path.parent().ok_or_else(weak)?;
            let opened = storage::lock_directory(folder)?;
            if !storage::handle_identity(&opened)?
                .is_some_and(|identity| chapters.folder.same_file(&identity))
            {
                return Err(weak());
            }
            let mut retained = Vec::with_capacity(chapters.additional.len() + 1);
            for part in std::iter::once(output).chain(&chapters.additional) {
                if part.path.parent() != Some(folder) || !part.created_by_app {
                    return Err(weak());
                }
                retained.push(part.open_strong_match()?.ok_or_else(weak)?);
            }
            copy.clean(stage, id, self.directory, None)?;
        }
        Ok(())
    }

    pub(crate) fn quarantined(&self) -> bool {
        self.copy.as_ref().is_some_and(|copy| copy.quarantined)
            || self.subtitles.iter().any(|(copy, _)| copy.quarantined)
            || self.unsplit.as_ref().is_some_and(|copy| copy.quarantined)
    }
}

impl PrivateCopy {
    fn record(leaf: String, identity: Option<FileIdentity>, output: &OwnedOutput) -> Self {
        Self {
            leaf,
            identity,
            sha256: output.sha256.clone(),
            bytes: output.bytes,
            quarantined: false,
        }
    }

    fn clean(
        &mut self,
        stage: &Path,
        id: &str,
        directory: Option<FileIdentity>,
        output: Option<&OwnedOutput>,
    ) -> io::Result<()> {
        if self.quarantined {
            return Err(invalid());
        }
        let result = self.remove(stage, id, directory, output);
        if let Err(error) = &result
            && error.kind() == io::ErrorKind::InvalidData
        {
            self.quarantined = true;
        }
        result
    }

    fn remove(
        &self,
        stage: &Path,
        id: &str,
        directory: Option<FileIdentity>,
        output: Option<&OwnedOutput>,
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
        if output.is_some_and(|output| {
            !output.created_by_app || output.sha256 != self.sha256 || output.bytes != self.bytes
        }) {
            return Err(weak());
        }
        #[cfg(windows)]
        {
            let _stage = storage::lock_directory(stage)?;
            let work_guard = storage::lock_directory(&work)?;
            if !storage::handle_identity(&work_guard)?
                .is_some_and(|current| directory.same_file(&current))
            {
                return Err(invalid());
            }
            let _published = output
                .map(|output| output.open_strong_match()?.ok_or_else(weak))
                .transpose()?;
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
