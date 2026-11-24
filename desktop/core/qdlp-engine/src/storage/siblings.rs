use super::*;
use std::os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle};
use windows::Win32::{
    Foundation::{GENERIC_READ, HANDLE},
    Storage::FileSystem::{
        DELETE, FILE_DISPOSITION_INFO, FILE_RENAME_INFO, FileDispositionInfo, FileRenameInfo,
        SetFileInformationByHandle,
    },
};

pub(crate) const MAX_CHAPTERS: usize = 999;

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub(crate) struct Siblings {
    directory: FileIdentity,
    files: Vec<StagedFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chapter_folder: Option<FileIdentity>,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub(crate) struct StagedFile {
    pub(super) stage: PathBuf,
    pub(crate) output: OwnedOutput,
}

impl Siblings {
    pub(crate) fn outputs(&self) -> impl Iterator<Item = &OwnedOutput> {
        self.files.iter().map(|file| &file.output)
    }

    pub(crate) fn chapter_folder(&self) -> Option<FileIdentity> {
        self.chapter_folder
    }

    pub(super) fn recover(&self, publication: &Publication, destination: &Path) -> io::Result<()> {
        let staging = publication.staging.parent().ok_or_else(review)?;
        if staging.parent() != Some(destination)
            || !staging
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(".publish-set-") && name.ends_with(".new"))
            || self.files.is_empty()
            || self.files.len() > self.chapter_folder.map_or(8, |_| MAX_CHAPTERS - 1)
        {
            return Err(review());
        }
        let guard = match open_stage(staging) {
            Ok(file) if handle_identity(&file)?.is_some_and(|id| self.directory.same_file(&id)) => {
                Some(file)
            }
            Ok(_) => return Err(review()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        let output_folder = publication.output.path.parent().ok_or_else(review)?;
        let _target = if let Some(folder) = self.chapter_folder {
            if output_folder.parent() != Some(destination) || output_folder == staging {
                return Err(review());
            }
            let opened = lock_directory(output_folder)?;
            if !handle_identity(&opened)?.is_some_and(|identity| folder.same_file(&identity)) {
                return Err(review());
            }
            Some(opened)
        } else {
            if output_folder != destination {
                return Err(review());
            }
            None
        };
        let mut completed = Vec::new();
        let mut pending = Vec::new();
        let video_stem = publication
            .output
            .path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(review)?;
        let mut destinations = std::collections::HashSet::new();
        let mut numbers = std::collections::HashSet::new();
        let members = std::iter::once((&publication.staging, &publication.output))
            .chain(self.files.iter().map(|file| (&file.stage, &file.output)));
        for (index, (stage, output)) in members.enumerate() {
            let leaf = output
                .path
                .file_name()
                .and_then(|leaf| leaf.to_str())
                .ok_or_else(review)?;
            let valid_name = if self.chapter_folder.is_some() {
                chapter_name(leaf) && numbers.insert(&leaf[..3]) && output.bytes > 0
            } else {
                index == 0 || subtitle_sibling(leaf, video_stem)
            };
            if *stage != staging.join(format!("{index}.media"))
                || output.path.parent() != Some(output_folder)
                || leaf.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|'])
                || leaf.ends_with(['.', ' '])
                || leaf.chars().any(char::is_control)
                || !destinations.insert(leaf.to_ascii_lowercase())
                || !valid_name
                || !output.created_by_app
                || !output.identity.is_some_and(|id| id.can_track_rename())
            {
                return Err(review());
            }
            if present(&output.path)? {
                completed.push(output.open_strong_match()?.ok_or_else(review)?);
                continue;
            }
            if guard.is_none() {
                return Err(review());
            }
            let staged = OwnedOutput {
                path: stage.clone(),
                ..output.clone()
            };
            let file = staged
                .open_match_with(open_movable_file)?
                .ok_or_else(review)?;
            pending.push((file, &output.path));
        }
        if let Some(guard) = guard {
            if fs::read_dir(staging)?.count() != pending.len() {
                return Err(review());
            }
            // All existing and staged files are locked before the first move. If a
            // name is claimed afterwards the no-replace move preserves that file.
            for (file, target) in pending {
                rename_new(&file, target)?;
                completed.push(file);
            }
            delete_open(&guard)?;
        }
        Ok(())
    }
}

pub(crate) fn chapter_name(leaf: &str) -> bool {
    let Some((number, title)) = leaf.split_once(' ') else {
        return false;
    };
    number.len() == 3
        && number.bytes().all(|byte| byte.is_ascii_digit())
        && number != "000"
        && title.rsplit_once('.').is_some_and(|(name, extension)| {
            !name.trim().is_empty()
                && [
                    "mp4", "m4v", "mkv", "webm", "mov", "avi", "flv", "ts", "3gp", "mpeg", "mpg",
                    "ogv",
                ]
                .iter()
                .any(|allowed| extension.eq_ignore_ascii_case(allowed))
        })
        && qdlp_core::names::windows_name(leaf) == leaf
}

fn subtitle_sibling(leaf: &str, stem: &str) -> bool {
    leaf.strip_prefix(stem)
        .and_then(|suffix| suffix.strip_prefix('.'))
        .and_then(|suffix| suffix.strip_suffix(".srt"))
        .is_some_and(|code| {
            !code.is_empty()
                && code.len() <= 64
                && code.as_bytes()[0].is_ascii_alphanumeric()
                && code
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        })
}

pub(crate) fn publish_with_subtitles(
    media: &Path,
    subtitles: &[(PathBuf, String)],
    destination: &Path,
    mut record: impl FnMut(&Publication, &[Option<FileIdentity>]) -> io::Result<()>,
) -> io::Result<OwnedOutput> {
    let root = destination.canonicalize()?;
    let _directory = lock_directory(&root)?;
    let source_name = media
        .file_name()
        .and_then(|leaf| leaf.to_str())
        .ok_or_else(review)?;
    let name = qdlp_core::names::windows_name(source_name);
    let media_name = Path::new(&name);
    let basename = media_name
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(review)?;
    let extension = media_name
        .extension()
        .and_then(|ext| ext.to_str())
        .ok_or_else(review)?;
    let mut names = Vec::new();
    for index in 1..=1000 {
        let stem = if index == 1 {
            basename.to_owned()
        } else {
            format!("{basename} ({index})")
        };
        names = std::iter::once(format!("{stem}.{extension}"))
            .chain(
                subtitles
                    .iter()
                    .map(|(_, code)| format!("{stem}.{code}.srt")),
            )
            .map(|leaf| root.join(leaf))
            .collect();
        let mut occupied = false;
        for path in &names {
            occupied |= present(path)?;
        }
        if !occupied {
            break;
        }
        names.clear();
    }
    if names.is_empty() {
        return Err(io::Error::other("too many output name collisions"));
    }
    let sources = std::iter::once(media).chain(subtitles.iter().map(|(path, _)| path.as_path()));
    publish_set(&root, sources.zip(names), None, &mut record).map(|publication| publication.output)
}

pub(crate) fn publish_with_chapters(
    chapters: &[PathBuf],
    destination: &Path,
    title: &str,
    mut record: impl FnMut(&Publication) -> io::Result<()>,
) -> io::Result<Publication> {
    if !(2..=MAX_CHAPTERS).contains(&chapters.len()) {
        return Err(review());
    }
    let mut numbers = std::collections::HashSet::new();
    let mut sources = Vec::with_capacity(chapters.len());
    for source in chapters {
        let leaf = source
            .file_name()
            .and_then(|leaf| leaf.to_str())
            .ok_or_else(review)?;
        if !chapter_name(leaf) || !numbers.insert(&leaf[..3]) {
            return Err(review());
        }
        sources.push((source.as_path(), leaf));
    }
    sources.sort_unstable_by_key(|(_, leaf)| *leaf);
    let root = destination.canonicalize()?;
    let _directory = lock_directory(&root)?;
    let (folder, reserved, identity) = reserve_chapter_folder(&root, title)?;
    let copies = sources
        .into_iter()
        .map(|(src, leaf)| (src, folder.join(leaf)));
    publish_set(
        &root,
        copies,
        Some((reserved, identity)),
        |publication, _| record(publication),
    )
}

fn reserve_chapter_folder(root: &Path, title: &str) -> io::Result<(PathBuf, File, FileIdentity)> {
    let title = qdlp_core::names::windows_name(&qdlp_core::names::folder_name(title));
    let temporary = temporary(root, "chapter-folder");
    fs::create_dir(&temporary)?;
    let file = open_stage(&temporary)?;
    let result = (|| {
        let identity = handle_identity(&file)?
            .filter(FileIdentity::can_track_rename)
            .ok_or_else(review)?;
        for index in 1..=1000 {
            let path = root.join(if index == 1 {
                title.clone()
            } else {
                format!("{title} ({index})")
            });
            if present(&path)? {
                continue;
            }
            match rename_new(&file, &path) {
                Ok(()) => return Ok((path, identity)),
                Err(error) if !present(&path)? => return Err(error),
                Err(_) => {}
            }
        }
        Err(io::Error::other("too many output name collisions"))
    })();
    match result {
        Ok((path, identity)) => Ok((path, file, identity)),
        Err(error) => {
            let _ = delete_open(&file);
            Err(error)
        }
    }
}

fn publish_set<'a>(
    root: &Path,
    sources: impl IntoIterator<Item = (&'a Path, PathBuf)>,
    mut reserved: Option<(File, FileIdentity)>,
    mut record: impl FnMut(&Publication, &[Option<FileIdentity>]) -> io::Result<()>,
) -> io::Result<Publication> {
    let result = stage_set(
        root,
        sources,
        reserved.as_ref().map(|(_, id)| *id),
        &mut record,
    );
    let (publication, stage) = match result {
        Ok(success) => success,
        Err(error) => {
            if let Some((reserved, _)) = reserved.take() {
                let _ = delete_open(&reserved);
            }
            return Err(error);
        }
    };
    drop(reserved);
    drop(stage);
    publication
        .siblings
        .as_ref()
        .expect("prepared output set")
        .recover(&publication, root)
        .map_err(|_| review())?;
    Ok(publication)
}

fn stage_set<'a>(
    root: &Path,
    sources: impl IntoIterator<Item = (&'a Path, PathBuf)>,
    chapter_folder: Option<FileIdentity>,
    mut record: impl FnMut(&Publication, &[Option<FileIdentity>]) -> io::Result<()>,
) -> io::Result<(Publication, File)> {
    let staging = temporary(root, "publish-set");
    fs::create_dir(&staging)?;
    let stage = open_stage(&staging)?;
    let Some(directory) = handle_identity(&stage)?.filter(FileIdentity::can_track_rename) else {
        let _ = delete_open(&stage);
        return Err(review());
    };
    let mut copied = Vec::new();
    let mut original_ids = Vec::new();
    let prepared = (|| -> io::Result<()> {
        for (index, (source, path)) in sources.into_iter().enumerate() {
            let mut input = verification_file(source)?;
            original_ids.push(handle_identity(&input)?);
            let staged = staging.join(format!("{index}.media"));
            let (sha256, bytes, identity) = copy_new_hashed(&mut input, &staged)?;
            copied.push(StagedFile {
                stage: staged,
                output: OwnedOutput {
                    path,
                    sha256,
                    bytes,
                    identity,
                    created_by_app: true,
                },
            });
        }
        Ok(())
    })();
    if let Err(error) = prepared {
        discard_staged(
            &stage,
            copied.iter().map(|file| (&file.stage, &file.output)),
        );
        return Err(error);
    }
    let primary = copied.remove(0);
    let publication = Publication {
        output: primary.output,
        staging: primary.stage,
        siblings: Some(Siblings {
            directory,
            files: copied,
            chapter_folder,
        }),
    };
    let siblings = publication.siblings.as_ref().expect("prepared output set");
    if let Err(error) = record(&publication, &original_ids) {
        discard_staged(
            &stage,
            std::iter::once((&publication.staging, &publication.output)).chain(
                siblings
                    .files
                    .iter()
                    .map(|file| (&file.stage, &file.output)),
            ),
        );
        return Err(error);
    }
    Ok((publication, stage))
}

fn review() -> io::Error {
    io::Error::other("publication_review_required")
}

fn present(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn open_movable_file(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.access_mode(GENERIC_READ.0 | DELETE.0);
    open_verification_file(path, options, 1)
}

fn open_stage(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .access_mode(GENERIC_READ.0 | DELETE.0)
        .share_mode(3)
        .custom_flags(0x0200_0000 | 0x0020_0000)
        .open(path)?;
    if !valid_directory(path, &file.metadata()?)? {
        return Err(review());
    }
    Ok(file)
}

fn discard_staged<'a>(
    stage: &File,
    members: impl IntoIterator<Item = (&'a PathBuf, &'a OwnedOutput)>,
) {
    for (path, output) in members {
        let file = OwnedOutput {
            path: path.clone(),
            ..output.clone()
        };
        let _ = remove_staged_publication(&file);
    }
    let _ = delete_open(stage);
}

fn delete_open(file: &File) -> io::Result<()> {
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    unsafe {
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileDispositionInfo,
            (&raw const disposition).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    }
    .map_err(io::Error::other)
}

fn rename_new(file: &File, target: &Path) -> io::Result<()> {
    let name: Vec<u16> = target.as_os_str().encode_wide().chain(Some(0)).collect();
    let bytes = std::mem::offset_of!(FILE_RENAME_INFO, FileName) + size_of_val(name.as_slice());
    let mut buffer = vec![0_usize; bytes.div_ceil(size_of::<usize>())];
    let header = buffer.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    // Aligned, zeroed native header. The replace flag and root handle remain zero.
    unsafe {
        (*header).FileNameLength = ((name.len() - 1) * size_of::<u16>()) as u32;
        std::ptr::copy_nonoverlapping(
            name.as_ptr(),
            std::ptr::addr_of_mut!((*header).FileName).cast(),
            name.len(),
        );
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileRenameInfo,
            header.cast(),
            bytes as u32,
        )
    }
    .map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chapter_folder_recovers_only_into_the_reserved_directory() {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-fixtures");
        fs::create_dir_all(&parent).unwrap();
        let root = temporary(&parent, "chapter-recovery");
        fs::create_dir(&root).unwrap();
        let destination = root.join("outputs");
        fs::create_dir_all(destination.join("Clip")).unwrap();
        fs::write(destination.join("Clip/keep.mp4"), b"unrelated file").unwrap();
        let first = root.join("001 Introduction.mp4");
        let second = root.join("002 Conclusion.mp4");
        fs::write(&first, b"first chapter fixture").unwrap();
        fs::write(&second, b"second chapter fixture").unwrap();
        let store = AtomicStore::new(&root, "publication").unwrap();
        let folder = destination.join("Clip (2)");
        let result = publish_with_chapters(&[first, second], &destination, "Clip", |entry| {
            store.save(entry)?;
            fs::write(folder.join("002 Conclusion.mp4"), b"second chapter fixture")
        });
        assert_eq!(
            result.unwrap_err().to_string(),
            "publication_review_required"
        );

        let journal: Publication = store.load().unwrap().unwrap().value;
        assert!(recover_publication(&journal, &destination).is_err());
        assert!(!journal.output.path.exists());
        let opened = open_movable_file(&journal.staging).unwrap();
        rename_new(&opened, &journal.output.path).unwrap();
        drop(opened);
        let other_folder = destination.join("unrelated");
        fs::rename(&folder, &other_folder).unwrap();
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("unrelated.mp4"), b"replacement folder fixture").unwrap();
        assert!(recover_publication(&journal, &destination).is_err());
        assert_eq!(
            fs::read(folder.join("unrelated.mp4")).unwrap(),
            b"replacement folder fixture"
        );

        fs::rename(&folder, destination.join("replacement")).unwrap();
        fs::rename(&other_folder, &folder).unwrap();
        fs::rename(folder.join("002 Conclusion.mp4"), root.join("foreign.mp4")).unwrap();
        for _ in 0..2 {
            assert!(
                recover_publication(&journal, &destination)
                    .unwrap()
                    .unwrap()
                    .strong_matches()
                    .unwrap()
            );
            assert_eq!(
                fs::read(folder.join("001 Introduction.mp4")).unwrap(),
                b"first chapter fixture"
            );
            assert_eq!(
                fs::read(folder.join("002 Conclusion.mp4")).unwrap(),
                b"second chapter fixture"
            );
        }
        assert_eq!(
            fs::read(destination.join("Clip/keep.mp4")).unwrap(),
            b"unrelated file"
        );
    }

    #[test]
    fn a_recorded_set_recovers_after_one_move_and_preserves_a_foreign_same_bytes_caption() {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-fixtures");
        fs::create_dir_all(&parent).unwrap();
        let root = temporary(&parent, "subtitle-recovery");
        fs::create_dir(&root).unwrap();
        let destination = root.join("outputs");
        fs::create_dir(&destination).unwrap();
        let media = root.join("Video.mp4");
        let english = root.join("Video.en.srt");
        let spanish = root.join("Video.es.srt");
        fs::write(&media, b"video fixture").unwrap();
        fs::write(&english, b"English fixture").unwrap();
        fs::write(&spanish, b"Spanish fixture").unwrap();
        let store = AtomicStore::new(&root, "publication").unwrap();
        let occupied = destination.join("Video.es.srt");
        let result = publish_with_subtitles(
            &media,
            &[(english, "en".into()), (spanish, "es".into())],
            &destination,
            |publication, _| {
                store.save(publication)?;
                let file = open_movable_file(&publication.staging)?;
                rename_new(&file, &publication.output.path)?;
                fs::write(&occupied, b"Spanish fixture")
            },
        );
        assert_eq!(
            result.unwrap_err().to_string(),
            "publication_review_required"
        );
        let occupant = identity(&occupied).unwrap();
        let journal: Publication = store.load().unwrap().unwrap().value;
        assert!(recover_publication(&journal, &destination).is_err());
        assert_eq!(identity(&occupied).unwrap(), occupant);
        assert!(journal.output.strong_matches().unwrap());
        assert!(!destination.join("Video.en.srt").exists());

        fs::remove_file(&occupied).unwrap();
        for _ in 0..2 {
            let recovered = recover_publication(&journal, &destination)
                .unwrap()
                .unwrap();
            assert!(recovered.strong_matches().unwrap());
            assert!(
                journal
                    .siblings
                    .as_ref()
                    .unwrap()
                    .outputs()
                    .all(|output| output.strong_matches().unwrap())
            );
            assert_eq!(
                fs::read(destination.join("Video.en.srt")).unwrap(),
                b"English fixture"
            );
            assert_eq!(fs::read(&occupied).unwrap(), b"Spanish fixture");
            assert_eq!(fs::read_dir(&destination).unwrap().count(), 3);
        }
    }
}
