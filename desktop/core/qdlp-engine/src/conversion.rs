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
    processing::{conversion_name, convert_targets, ffmpeg_done, ffmpeg_percent},
};
use std::{
    fs::{File, OpenOptions},
    io,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, SystemTime},
};

/// Construct only after an explicit native picker/drop selection. Never deserialize from IPC.
#[derive(Debug)]
pub struct SelectedInput {
    path: PathBuf,
    identity: FileIdentity,
    bytes: u64,
    modified: SystemTime,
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
        if !path.is_absolute() || std::fs::symlink_metadata(path)?.file_type().is_symlink() {
            return Err(io::Error::other("invalid_local_input"));
        }
        let path = path.canonicalize()?;
        if path.to_str().is_none() {
            return Err(io::Error::other("invalid_local_input"));
        }
        let file = read_locked(&path)?;
        let metadata = file.metadata()?;
        Ok(Self {
            path,
            identity: handle_identity(&file)?
                .filter(|id| id.can_track_rename())
                .ok_or_else(|| io::Error::other("input_identity_unavailable"))?,
            bytes: metadata.len(),
            modified: metadata.modified()?,
        })
    }
    fn lock(&self) -> io::Result<File> {
        let file = read_locked(&self.path)?;
        let metadata = file.metadata()?;
        if !handle_identity(&file)?.is_some_and(|current| self.identity.same_file(&current))
            || metadata.len() != self.bytes
            || metadata.modified()? != self.modified
        {
            return Err(io::Error::other("local_input_changed"));
        }
        Ok(file)
    }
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
            let mut output = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?;
            io::copy(&mut input, &mut output)?;
            output.sync_all()?;
            drop(output);
            Ok(Snapshot {
                directory,
                _permit: permit,
                input: path
                    .to_str()
                    .ok_or_else(|| io::Error::other("invalid_local_input"))?
                    .into(),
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
        snapshot
            .directory
            .finish()
            .map_err(|_| io::Error::other("probe_cleanup_failed"))?;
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
        snapshot
            .directory
            .finish()
            .map_err(|_| io::Error::other("probe_cleanup_failed"))?;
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
        let (sender, mut lines) = tokio::sync::mpsc::channel(32);
        let mut child = crate::process::ManagedProcess::spawn(
            &self.0.ffmpeg,
            &args,
            snapshot.directory.path(),
            sender,
        )?;
        let mut reading = true;
        let mut last = -2;
        let mut on_line = |line: &str| {
            if let Some(done) = ffmpeg_done(line) {
                let percent = ffmpeg_percent(
                    done,
                    info.duration_ms
                        .and_then(|v| i64::try_from(v).ok())
                        .unwrap_or(0),
                );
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
        if !status.success() {
            return Err(io::Error::other("conversion_failed"));
        }
        ensure_space(&self.0.destination, std::fs::metadata(&output)?.len())?;
        // The caller must durably save this journal before the destination move.
        let result =
            crate::storage::publish_recorded(&output, &self.0.destination, &name, before_move)?;
        progress(100);
        Ok(result)
    }
}
