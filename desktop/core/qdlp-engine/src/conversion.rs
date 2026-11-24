//! Native-only read grants. An imported history path is never a grant.
use crate::{
    capture,
    gate::{Gate, Permit},
    storage::{FileIdentity, handle_identity},
};
use qdlp_core::{
    gate::MIN_FREE_BYTES,
    local_media::{LOCAL_FORMATS, LocalMediaInfo},
    media::Kind,
    processing::{
        SLIDESHOW_MAX_IMAGE_PIXELS, SLIDESHOW_MAX_IMAGES, SLIDESHOW_SONG_LENGTHS, conversion_name,
        convert_targets, cuts_song, ffmpeg_done, ffmpeg_percent, seconds_per_image,
        slideshow_command, slideshow_image_input_options, slideshow_name, slideshow_total_ms,
    },
};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

/// Construct only after an explicit native picker/drop selection. Never deserialize from IPC.
#[derive(Debug, Clone)]
pub struct SelectedInput {
    path: PathBuf,
    source: InputSource,
    bytes: u64,
    modified: SystemTime,
}
#[derive(Debug, Clone)]
enum InputSource {
    Tracked(FileIdentity),
    Held(Arc<Mutex<File>>),
    #[cfg(windows)]
    Published(crate::storage::OwnedOutput),
}
enum LockedInput {
    Tracked(File),
    Held {
        file: Arc<Mutex<File>>,
        bytes: u64,
        modified: SystemTime,
    },
}
impl LockedInput {
    fn copy_to(&mut self, output: &mut impl Write) -> io::Result<u64> {
        match self {
            Self::Tracked(file) => io::copy(file, output),
            Self::Held {
                file,
                bytes,
                modified,
            } => {
                // A cloned File shares its cursor. Lock and rewind inside the
                // blocking copy task, never hold a mutex across an await.
                let mut file = file
                    .lock()
                    .map_err(|_| io::Error::other("invalid_local_input"))?;
                let metadata = file.metadata()?;
                if metadata.len() != *bytes || metadata.modified()? != *modified {
                    return Err(io::Error::other("local_input_changed"));
                }
                file.seek(SeekFrom::Start(0))?;
                io::copy(&mut *file, output)
            }
        }
    }
    fn copy_to_file(&mut self, path: &Path, expected_bytes: u64) -> io::Result<()> {
        let mut output = OpenOptions::new().write(true).create_new(true).open(path)?;
        if self.copy_to(&mut output)? != expected_bytes {
            return Err(io::Error::other("local_input_changed"));
        }
        output.sync_all()
    }
}
fn read_locked(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // Share read access with the engine; deny writes and replacement while processing.
        options.share_mode(1).custom_flags(0x00200000);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() || std::fs::symlink_metadata(path)?.file_type().is_symlink() {
        return Err(io::Error::other("invalid_local_input"));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if file.metadata()?.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other("invalid_local_input"));
        }
    }
    Ok(file)
}
impl SelectedInput {
    pub fn title(&self) -> String {
        self.path
            .file_stem()
            .and_then(|v| v.to_str())
            .unwrap_or("untitled")
            .to_owned()
    }
    pub fn from_native_selection(path: &Path) -> io::Result<Self> {
        Self::capture(path, handle_identity)
    }
    #[cfg(windows)]
    pub(crate) fn from_published_photo(output: crate::storage::OwnedOutput) -> io::Result<Self> {
        let mut file = open_published_output(&output)?;
        photo_format(&mut file)?;
        Self::from_published(output, file)
    }
    #[cfg(windows)]
    pub(crate) fn from_published_audio(output: crate::storage::OwnedOutput) -> io::Result<Self> {
        let file = open_published_output(&output)?;
        Self::from_published(output, file)
    }
    #[cfg(windows)]
    fn from_published(output: crate::storage::OwnedOutput, file: File) -> io::Result<Self> {
        Ok(Self {
            path: output.path.clone(),
            bytes: output.bytes,
            modified: file.metadata()?.modified()?,
            source: InputSource::Published(output),
        })
    }
    pub fn warning_key(&self) -> Option<&'static str> {
        matches!(self.source, InputSource::Held(_)).then_some("local_input_held")
    }
    fn capture(
        path: &Path,
        identify: impl FnOnce(&File) -> io::Result<Option<FileIdentity>>,
    ) -> io::Result<Self> {
        if !path.is_absolute() || std::fs::symlink_metadata(path)?.file_type().is_symlink() {
            return Err(io::Error::other("invalid_local_input"));
        }
        let path = path.canonicalize()?;
        if path.to_str().is_none() {
            return Err(io::Error::other("invalid_local_input"));
        }
        let file = read_locked(&path)?;
        let metadata = file.metadata()?;
        let source = match identify(&file)
            .ok()
            .flatten()
            .filter(FileIdentity::can_track_rename)
        {
            Some(identity) => InputSource::Tracked(identity),
            // This grants reading the already selected handle, never reopening
            // its path or granting destructive actions without an identity.
            None => InputSource::Held(Arc::new(Mutex::new(file))),
        };
        Ok(Self {
            path,
            source,
            bytes: metadata.len(),
            modified: metadata.modified()?,
        })
    }
    fn lock(&self) -> io::Result<LockedInput> {
        let identity = match &self.source {
            InputSource::Held(file) => {
                return Ok(LockedInput::Held {
                    file: file.clone(),
                    bytes: self.bytes,
                    modified: self.modified,
                });
            }
            #[cfg(windows)]
            InputSource::Published(output) => {
                return open_published_output(output)
                    .map(LockedInput::Tracked)
                    .map_err(|_| io::Error::other("local_input_changed"));
            }
            InputSource::Tracked(identity) => identity,
        };
        let file = read_locked(&self.path)?;
        let metadata = file.metadata()?;
        if !handle_identity(&file)?.is_some_and(|current| identity.same_file(&current))
            || metadata.len() != self.bytes
            || metadata.modified()? != self.modified
        {
            return Err(io::Error::other("local_input_changed"));
        }
        Ok(LockedInput::Tracked(file))
    }
}

#[cfg(windows)]
fn open_published_output(output: &crate::storage::OwnedOutput) -> io::Result<File> {
    let unavailable = || io::Error::other("history_output_unavailable");
    let parent = output.path.parent().ok_or_else(unavailable)?;
    let _directory = crate::storage::lock_directory(parent).map_err(|_| unavailable())?;
    let mut file = output
        .open_strong_match()
        .map_err(|_| unavailable())?
        .ok_or_else(unavailable)?;
    file.rewind()?;
    Ok(file)
}
fn local_input_arguments(input: &str) -> Vec<String> {
    [
        "-protocol_whitelist",
        "file,pipe",
        "-format_whitelist",
        LOCAL_FORMATS,
        "-i",
        input,
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}
async fn inspect_snapshot(
    ffprobe: &Path,
    input: &str,
    work: &Path,
    budget: Duration,
) -> io::Result<LocalMediaInfo> {
    let mut args = [
        "-v",
        "error",
        "-show_format",
        "-show_streams",
        "-of",
        "json",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    args.extend(local_input_arguments(input));
    let (status, text) = capture::metadata(ffprobe, &args, work, budget, |_| {}).await?;
    if !status.success() {
        return Err(io::Error::other("unsupported_local_media"));
    }
    let root = serde_json::from_str(&text).map_err(|_| io::Error::other("probe_invalid_data"))?;
    LocalMediaInfo::parse(&root).ok_or_else(|| io::Error::other("unsupported_local_media"))
}

struct ConversionInner {
    ffmpeg: PathBuf,
    ffprobe: PathBuf,
    scratch: crate::scratch::ScratchPool,
    work: PathBuf,
    destination: PathBuf,
    slots: Gate,
    inspections: Gate,
}
#[derive(Clone)]
pub struct ConversionService(Arc<ConversionInner>);
struct Snapshot {
    directory: crate::scratch::ScratchDirectory,
    _permit: Permit,
    input: String,
    title: String,
}
struct SlideshowSnapshot {
    directory: crate::scratch::ScratchDirectory,
    _permit: Permit,
    photos: Vec<String>,
    audio: String,
    title: String,
}
pub(crate) const SLIDESHOW_MAX_INPUT_BYTES: u64 = 256 * 1024 * 1024;

pub(crate) fn validate_slideshow_request(
    photo_count: usize,
    max_audio_seconds: u32,
) -> io::Result<()> {
    if !(1..=SLIDESHOW_MAX_IMAGES).contains(&photo_count)
        || !SLIDESHOW_SONG_LENGTHS
            .iter()
            .any(|&(seconds, _)| seconds == max_audio_seconds)
    {
        return Err(io::Error::other("invalid_slideshow"));
    }
    Ok(())
}

fn snapshot_path(path: &Path) -> io::Result<String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| io::Error::other("invalid_local_input"))
}

fn photo_extension(path: &Path) -> io::Result<&'static str> {
    photo_format(File::open(path)?)
}

fn photo_format(mut input: impl Read) -> io::Result<&'static str> {
    let mut header = [0; 12];
    input
        .read_exact(&mut header)
        .map_err(|_| io::Error::other("slideshow_invalid_photo"))?;
    if header.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Ok("png");
    }
    if header.starts_with(&[0xff, 0xd8, 0xff]) {
        return Ok("jpg");
    }
    if header.starts_with(b"RIFF") && &header[8..] == b"WEBP" {
        return Ok("webp");
    }
    if header.starts_with(b"BM") {
        return Ok("bmp");
    }
    Err(io::Error::other("slideshow_invalid_photo"))
}

pub(crate) async fn photo_dimensions(
    ffprobe: &Path,
    photo: &str,
    work: &Path,
) -> io::Result<(u32, u32)> {
    let mut args = vec![
        "-v".into(),
        "error".into(),
        "-select_streams".into(),
        "v:0".into(),
        "-show_entries".into(),
        "stream=width,height".into(),
        "-of".into(),
        "json".into(),
    ];
    args.extend(slideshow_image_input_options());
    args.extend(["-i".into(), photo.into()]);
    let (status, text) =
        capture::metadata(ffprobe, &args, work, Duration::from_secs(30), |_| {}).await?;
    if !status.success() {
        return Err(io::Error::other("slideshow_invalid_photo"));
    }
    let result: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| io::Error::other("slideshow_invalid_photo"))?;
    let dimension = |key| {
        result["streams"][0][key]
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
            .filter(|&v| v > 0)
    };
    match (dimension("width"), dimension("height")) {
        (Some(w), Some(h))
            if w.checked_mul(h)
                .is_some_and(|size| size <= SLIDESHOW_MAX_IMAGE_PIXELS) =>
        {
            Ok((w, h))
        }
        _ => Err(io::Error::other("slideshow_invalid_photo")),
    }
}
fn ensure_space(path: &Path, needed: u64) -> io::Result<()> {
    match crate::space::available_bytes(path) {
        None => Err(io::Error::other("space_unknown")),
        Some(bytes) if bytes < needed.saturating_add(MIN_FREE_BYTES) => {
            Err(io::Error::other("errSpace"))
        }
        Some(_) => Ok(()),
    }
}
impl ConversionService {
    pub fn open(
        ffmpeg: PathBuf,
        ffprobe: PathBuf,
        work: PathBuf,
        destination: PathBuf,
        slots: Gate,
    ) -> io::Result<Self> {
        std::fs::create_dir_all(&destination)?;
        if std::fs::symlink_metadata(&destination)?
            .file_type()
            .is_symlink()
        {
            return Err(io::Error::other("invalid_destination"));
        }
        let scratch = crate::scratch::ScratchPool::open(work.clone())?;
        Ok(Self(Arc::new(ConversionInner {
            ffmpeg,
            ffprobe,
            scratch,
            work: work.canonicalize()?,
            destination: destination.canonicalize()?,
            slots,
            inspections: Gate::new(1),
        })))
    }
    pub fn busy(&self) -> bool {
        self.0.slots.in_use() > 0
    }
    pub fn cleanup_pending(&self) -> bool {
        self.0.scratch.cleanup_pending()
    }
    pub fn quarantined_scratch(&self) -> bool {
        self.0.scratch.quarantined()
    }
    async fn snapshot(&self, selected: &SelectedInput) -> io::Result<Snapshot> {
        let permit = self
            .0
            .inspections
            .try_acquire()
            .ok_or_else(|| io::Error::other("conversion_busy"))?;
        self.snapshot_reserved(selected, permit).await
    }
    async fn snapshot_reserved(
        &self,
        selected: &SelectedInput,
        permit: Permit,
    ) -> io::Result<Snapshot> {
        let mut input = selected.lock()?;
        let expected_bytes = selected.bytes;
        ensure_space(&self.0.work, selected.bytes)?;
        ensure_space(&self.0.destination, 0)?;
        let directory = self.0.scratch.create()?;
        let title = selected
            .path
            .file_stem()
            .and_then(|v| v.to_str())
            .unwrap_or("untitled")
            .to_owned();
        // Copy from the verified open handle, never reopen a mutable user path in an engine.
        // The blocking task owns cleanup and the permit even if its awaiting future is aborted.
        tokio::task::spawn_blocking(move || {
            let path = directory.path().join("input.media");
            input.copy_to_file(&path, expected_bytes)?;
            Ok(Snapshot {
                directory,
                _permit: permit,
                input: snapshot_path(&path)?,
                title,
            })
        })
        .await
        .map_err(io::Error::other)?
    }
    pub async fn inspect(&self, selected: &SelectedInput) -> io::Result<LocalMediaInfo> {
        let snapshot = self.snapshot(selected).await?;
        let result = inspect_snapshot(
            &self.0.ffprobe,
            &snapshot.input,
            snapshot.directory.path(),
            Duration::from_secs(60),
        )
        .await;
        // Scratch keeps its ownership record and pending flag if cleanup fails.
        // A cleanup warning must not replace the inspection's actual result.
        let _ = snapshot.directory.finish();
        result
    }
    pub async fn convert(
        &self,
        selected: &SelectedInput,
        target_id: &str,
        progress: impl FnMut(i32),
        before_move: impl FnMut(&crate::storage::Publication) -> io::Result<()>,
    ) -> io::Result<crate::storage::OwnedOutput> {
        let permit = self
            .0
            .slots
            .try_acquire()
            .ok_or_else(|| io::Error::other("conversion_busy"))?;
        self.convert_reserved(selected, target_id, permit, progress, before_move)
            .await
    }
    pub async fn slideshow(
        &self,
        photos: &[SelectedInput],
        audio: &SelectedInput,
        max_audio_seconds: u32,
        progress: impl FnMut(i32),
        before_move: impl FnMut(&crate::storage::Publication) -> io::Result<()>,
    ) -> io::Result<crate::storage::OwnedOutput> {
        validate_slideshow_request(photos.len(), max_audio_seconds)?;
        let permit = self
            .0
            .slots
            .try_acquire()
            .ok_or_else(|| io::Error::other("conversion_busy"))?;
        self.slideshow_reserved(
            photos,
            audio,
            max_audio_seconds,
            permit,
            progress,
            before_move,
        )
        .await
    }

    pub(crate) async fn slideshow_reserved(
        &self,
        photos: &[SelectedInput],
        audio: &SelectedInput,
        max_audio_seconds: u32,
        permit: Permit,
        mut progress: impl FnMut(i32),
        before_move: impl FnMut(&crate::storage::Publication) -> io::Result<()>,
    ) -> io::Result<crate::storage::OwnedOutput> {
        validate_slideshow_request(photos.len(), max_audio_seconds)?;
        let snapshot = self.slideshow_snapshot(photos, audio, permit).await?;
        let result = self
            .render_slideshow(&snapshot, max_audio_seconds, &mut progress, before_move)
            .await;
        let _ = snapshot.directory.finish();
        result
    }

    async fn slideshow_snapshot(
        &self,
        photos: &[SelectedInput],
        audio: &SelectedInput,
        permit: Permit,
    ) -> io::Result<SlideshowSnapshot> {
        let bytes = photos.iter().fold(audio.bytes, |total, photo| {
            total.saturating_add(photo.bytes)
        });
        if bytes > SLIDESHOW_MAX_INPUT_BYTES {
            return Err(io::Error::other("slideshow_inputs_too_large"));
        }
        ensure_space(&self.0.work, bytes)?;
        ensure_space(&self.0.destination, 0)?;
        let title = photos[0].title();
        let photographs = photos.to_vec();
        let audio = audio.clone();
        let directory = self.0.scratch.create()?;
        tokio::task::spawn_blocking(move || {
            let mut photos = Vec::with_capacity(photographs.len());
            for (index, photo) in photographs.into_iter().enumerate() {
                let path = directory.path().join(format!("photo-{index}.media"));
                photo.lock()?.copy_to_file(&path, photo.bytes)?;
                let extension = photo_extension(&path)?;
                let image = path.with_extension(extension);
                std::fs::rename(path, &image)?;
                photos.push(snapshot_path(&image)?);
            }
            let audio_path = directory.path().join("audio.media");
            audio.lock()?.copy_to_file(&audio_path, audio.bytes)?;
            Ok(SlideshowSnapshot {
                directory,
                _permit: permit,
                photos,
                audio: snapshot_path(&audio_path)?,
                title,
            })
        })
        .await
        .map_err(io::Error::other)?
    }
    async fn render_slideshow(
        &self,
        snapshot: &SlideshowSnapshot,
        max_audio_seconds: u32,
        progress: &mut impl FnMut(i32),
        before_move: impl FnMut(&crate::storage::Publication) -> io::Result<()>,
    ) -> io::Result<crate::storage::OwnedOutput> {
        let directory = snapshot.directory.path();
        let mut dimensions = None;
        for photo in &snapshot.photos {
            let size = photo_dimensions(&self.0.ffprobe, photo, directory).await?;
            dimensions.get_or_insert(size);
        }
        let (width, height) = dimensions.ok_or_else(|| io::Error::other("invalid_slideshow"))?;
        let (width, height) = qdlp_core::media::slideshow_canvas(width, height);
        let audio = inspect_snapshot(
            &self.0.ffprobe,
            &snapshot.audio,
            directory,
            Duration::from_secs(60),
        )
        .await?;
        let audio_ms = audio
            .duration_ms
            .and_then(|ms| i64::try_from(ms).ok())
            .filter(|&ms| ms > 0)
            .filter(|_| audio.has_audio)
            .ok_or_else(|| io::Error::other("slideshow_invalid_audio"))?;
        let seconds = seconds_per_image(audio_ms, snapshot.photos.len(), max_audio_seconds);
        let duration = slideshow_total_ms(snapshot.photos.len(), seconds)
            .ok_or_else(|| io::Error::other("invalid_slideshow"))?;
        let output = directory.join("slideshow.mp4");
        let args = slideshow_command(
            &snapshot.photos,
            &snapshot.audio,
            &snapshot_path(&output)?,
            width,
            height,
            seconds,
            cuts_song(audio_ms, duration),
        )
        .map_err(io::Error::other)?;
        if !run_ffmpeg(&self.0.ffmpeg, &args, directory, duration, progress).await? {
            return Err(io::Error::other("slideshow_failed"));
        }
        self.publish_result(
            &output,
            &slideshow_name(&snapshot.title),
            progress,
            before_move,
        )
    }
    pub(crate) async fn convert_reserved(
        &self,
        selected: &SelectedInput,
        target_id: &str,
        permit: Permit,
        mut progress: impl FnMut(i32),
        before_move: impl FnMut(&crate::storage::Publication) -> io::Result<()>,
    ) -> io::Result<crate::storage::OwnedOutput> {
        let target = convert_targets()
            .into_iter()
            .find(|target| target.id == target_id)
            .ok_or_else(|| io::Error::other("invalid_conversion_target"))?;
        let snapshot = self.snapshot_reserved(selected, permit).await?;
        let result = self
            .convert_snapshot(&snapshot, target, &mut progress, before_move)
            .await;
        // Publication has already happened on success; retain that result even
        // when an antivirus holds a private file. Scratch records pending cleanup.
        let _ = snapshot.directory.finish();
        result
    }
    async fn convert_snapshot(
        &self,
        snapshot: &Snapshot,
        target: qdlp_core::processing::ConvertTarget,
        progress: &mut impl FnMut(i32),
        before_move: impl FnMut(&crate::storage::Publication) -> io::Result<()>,
    ) -> io::Result<crate::storage::OwnedOutput> {
        let info = inspect_snapshot(
            &self.0.ffprobe,
            &snapshot.input,
            snapshot.directory.path(),
            Duration::from_secs(60),
        )
        .await?;
        if (target.quality.kind == Kind::Audio && !info.has_audio)
            || (target.quality.kind != Kind::Audio && info.kind != Kind::Video)
        {
            return Err(io::Error::other("incompatible_conversion_target"));
        }
        let name = conversion_name(&snapshot.title, &target);
        let output = snapshot
            .directory
            .path()
            .join(format!("result.{}", target.ext));
        let mut args = ["-hide_banner", "-nostdin", "-y", "-loglevel", "warning"]
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        args.extend(local_input_arguments(&snapshot.input));
        args.extend(target.arguments);
        args.extend([
            "-progress".into(),
            "pipe:1".into(),
            "-nostats".into(),
            output
                .to_str()
                .ok_or_else(|| io::Error::other("invalid_destination"))?
                .into(),
        ]);
        let duration = info
            .duration_ms
            .and_then(|v| i64::try_from(v).ok())
            .unwrap_or(0);
        if !run_ffmpeg(
            &self.0.ffmpeg,
            &args,
            snapshot.directory.path(),
            duration,
            progress,
        )
        .await?
        {
            return Err(io::Error::other("conversion_failed"));
        }
        self.publish_result(&output, &name, progress, before_move)
    }
    fn publish_result(
        &self,
        output: &Path,
        name: &str,
        progress: &mut impl FnMut(i32),
        before_move: impl FnMut(&crate::storage::Publication) -> io::Result<()>,
    ) -> io::Result<crate::storage::OwnedOutput> {
        ensure_space(&self.0.destination, std::fs::metadata(output)?.len())?;
        // The caller must durably save this journal before the destination move.
        let result =
            crate::storage::publish_recorded(output, &self.0.destination, name, before_move)?;
        progress(100);
        Ok(result)
    }
}
async fn run_ffmpeg(
    executable: &Path,
    args: &[String],
    directory: &Path,
    duration_ms: i64,
    progress: &mut impl FnMut(i32),
) -> io::Result<bool> {
    let (sender, mut lines) = tokio::sync::mpsc::channel(32);
    let mut child = crate::process::ManagedProcess::spawn(executable, args, directory, sender)?;
    let mut reading = true;
    let mut last = -2;
    let mut on_line = |line: &str| {
        if let Some(done) = ffmpeg_done(line) {
            let percent = ffmpeg_percent(done, duration_ms);
            if percent != last {
                last = percent;
                progress(percent);
            }
        }
    };
    let status = loop {
        tokio::select! {
            line = lines.recv(), if reading => if let Some(line) = line { on_line(&line); } else { reading = false; },
            result = child.wait() => break result?,
        }
    };
    while let Ok(line) = lines.try_recv() {
        on_line(&line);
    }
    Ok(status.success())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn source() -> (PathBuf, PathBuf) {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let parent = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/test-fixtures");
        std::fs::create_dir_all(&parent).unwrap();
        let root = loop {
            let path = parent.join(format!(
                "held-input-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => break path,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("{error}"),
            }
        };
        let path = root.join("Synthetic ü 🦀.mp4");
        std::fs::write(&path, b"synthetic read grant").unwrap();
        (root, path)
    }
    #[test]
    fn unstable_identity_keeps_a_read_only_handle_and_rewinds_each_snapshot() {
        for id in [
            None,
            Some(FileIdentity {
                volume: 1,
                index: 2,
                wide: None,
                filesystem: crate::storage::IdentityFilesystem::Other,
            }),
        ] {
            let (root, path) = source();
            let mut selected = SelectedInput::capture(&path, |_| Ok(id)).unwrap();
            assert_eq!(selected.warning_key(), Some("local_input_held"));
            #[cfg(windows)]
            {
                assert!(std::fs::write(&path, b"replacement").is_err());
                assert!(std::fs::remove_file(&path).is_err());
                assert!(std::fs::rename(&path, root.join("moved.mp4")).is_err());
            }
            // Simulate its descriptive path resolving to another file. The
            // retained read authority must still read the originally held file.
            let foreign = root.join("foreign.mp4");
            std::fs::write(&foreign, b"do not read this replacement").unwrap();
            selected.path = foreign.clone();
            for _ in 0..2 {
                let mut bytes = Vec::new();
                assert_eq!(selected.lock().unwrap().copy_to(&mut bytes).unwrap(), 20);
                assert_eq!(bytes, b"synthetic read grant");
            }
            drop(selected);
            assert_eq!(
                std::fs::read(foreign).unwrap(),
                b"do not read this replacement"
            );
            std::fs::write(&path, b"replacement after release").unwrap();
        }
    }
    #[tokio::test]
    async fn cancelling_held_input_releases_the_original_without_reopening_or_executing_it() {
        let (root, path) = source();
        let selected = Arc::new(
            SelectedInput::capture(&path, |_| {
                Err(io::Error::other("simulated identity unavailable"))
            })
            .unwrap(),
        );
        let weak = Arc::downgrade(&selected);
        assert_eq!(selected.warning_key(), Some("local_input_held"));
        let missing = root.join("never-executed.exe");
        let queue = crate::queue::Queue::open_with_conversion(
            root.join("data"),
            root.join("outputs"),
            missing.clone(),
            missing.clone(),
            missing,
            1,
        )
        .unwrap();
        let id = queue.enqueue_conversion(selected, "a-mp3-192").unwrap();
        queue.pause(&id).await.unwrap();
        queue.cancel(&id).await.unwrap();
        queue.shutdown().await;
        tokio::time::timeout(Duration::from_secs(3), async {
            while queue.in_use() > 0 {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        assert_eq!(queue.items()[0].state, crate::queue::State::Canceled);
        assert_eq!(queue.items()[0].message, None);
        assert!(weak.upgrade().is_none());
        assert_eq!(std::fs::read(&path).unwrap(), b"synthetic read grant");
        std::fs::write(&path, b"editable after cancellation").unwrap();
    }
    #[tokio::test]
    async fn a_failed_conversion_retires_its_held_read_grant() {
        let (root, path) = source();
        let selected = Arc::new(SelectedInput::capture(&path, |_| Ok(None)).unwrap());
        let weak = Arc::downgrade(&selected);
        let missing = root.join("never-executed.exe");
        let queue = crate::queue::Queue::open_with_conversion(
            root.join("data"),
            root.join("outputs"),
            missing.clone(),
            missing.clone(),
            missing,
            1,
        )
        .unwrap();
        let id = queue.enqueue_conversion(selected, "a-mp3-192").unwrap();
        tokio::time::timeout(Duration::from_secs(3), async {
            while queue.items()[0].state != crate::queue::State::Failed {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        queue.shutdown().await;
        assert_eq!(queue.in_use(), 0);
        assert!(weak.upgrade().is_none());
        assert_eq!(
            queue.resume(&id).unwrap_err().to_string(),
            "local_input_reselect"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"synthetic read grant");
        std::fs::write(&path, b"editable after failure").unwrap();
    }
}
