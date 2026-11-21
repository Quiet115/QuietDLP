use crate::{
    conversion::{ConversionService, SelectedInput, validate_slideshow_request},
    download_work::DownloadWork,
    engines::{DownloadExecutable, EngineManager},
    gate::{Gate, Permit},
    process::ManagedProcess,
    storage::{
        AtomicStore, OwnedOutput, Publication, publish_recorded_with_source, recover_publication,
    },
};
use qdlp_core::{
    input::web_url,
    media::{Quality, TrimRange},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};
use tokio::sync::{broadcast, mpsc, watch};
#[derive(Clone, Copy)]
struct NetworkPolicy {
    state: qdlp_core::connectivity::NetworkState,
    avoid_metered: bool,
}
impl NetworkPolicy {
    fn waiting_key(self) -> Option<&'static str> {
        self.state.waiting_key(self.avoid_metered)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Queued,
    Downloading,
    Processing,
    Paused,
    Canceled,
    Done,
    Failed,
}
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Job {
    #[default]
    Download,
    Conversion {
        target: String,
    },
    Slideshow {
        photo_count: usize,
        max_audio_seconds: u32,
    },
}
impl Job {
    fn is_local(&self) -> bool {
        !matches!(self, Self::Download)
    }
}

#[derive(Clone)]
enum LocalGrant {
    Conversion(Arc<SelectedInput>),
    Slideshow {
        photos: Arc<[SelectedInput]>,
        audio: Arc<SelectedInput>,
    },
}
impl LocalGrant {
    fn title(&self) -> String {
        match self {
            Self::Conversion(selected) => selected.title(),
            Self::Slideshow { photos, .. } => photos[0].title(),
        }
    }
    fn matches(&self, job: &Job) -> bool {
        match (self, job) {
            (Self::Conversion(_), Job::Conversion { .. }) => true,
            (
                Self::Slideshow { photos, .. },
                Job::Slideshow {
                    photo_count,
                    max_audio_seconds,
                },
            ) => {
                photos.len() == *photo_count
                    && validate_slideshow_request(*photo_count, *max_audio_seconds).is_ok()
            }
            _ => false,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Download {
    #[serde(default)]
    pub fresh: bool,
    #[serde(default)]
    pub follow_id: Option<String>,
    #[serde(default)]
    pub history_hidden: bool,
    pub id: String,
    pub url: String,
    pub title: String,
    pub quality: Quality,
    #[serde(default)]
    pub trim: Option<TrimRange>,
    #[serde(default)]
    pub processing: qdlp_core::options::DownloadOptions,
    #[serde(default)]
    pub group: Option<DownloadGroup>,
    #[serde(default)]
    pub job: Job,
    pub state: State,
    pub progress: f64,
    pub message: Option<String>,
    pub output: Option<OwnedOutput>,
    #[serde(default)]
    pub pending_publication: Option<Publication>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    download_work: Option<DownloadWork>,
}

impl Download {
    /// This phase only accepts already committed, completed downloads.
    fn clean_private_copy(&mut self, stage: &Path) -> bool {
        if self.state != State::Done
            || self.pending_publication.is_some()
            || !matches!(self.job, Job::Download)
        {
            return false;
        }
        let (Some(work), Some(output)) = (&mut self.download_work, &self.output) else {
            return false;
        };
        if work.clean(stage, &self.id, output).is_err() {
            if self.message.is_none() {
                self.message = Some("probe_cleanup_failed".into());
            }
            return true;
        }
        self.download_work = None;
        if self.message.as_deref() == Some("probe_cleanup_failed") {
            self.message = None;
        }
        false
    }
    fn work_quarantined(&self) -> bool {
        self.download_work
            .as_ref()
            .is_some_and(DownloadWork::quarantined)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DownloadGroup {
    pub id: String,
    pub title: String,
    pub index: u32,
}
pub struct GroupEntry {
    pub url: String,
    pub title: String,
    pub quality: Quality,
    pub processing: qdlp_core::options::DownloadOptions,
}
#[derive(Debug, Serialize)]
pub struct GroupAccepted {
    pub ids: Vec<String>,
    pub warning: Option<&'static str>,
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupControl {
    Pause,
    Resume,
    Cancel,
}

#[derive(Default, Serialize)]
pub struct GroupControlOutcome {
    pub requested: usize,
    pub failed: usize,
}

#[derive(PartialEq, Eq)]
enum StartMode {
    New,
    Resume,
    ResumePaused,
}

enum Control {
    Pause,
    Cancel,
}
struct Running {
    sender: mpsc::Sender<Control>,
    cancelled: Arc<AtomicBool>,
}
type SpaceCheck = Arc<dyn Fn(&Path) -> qdlp_core::gate::Space + Send + Sync>;
#[derive(Debug, Clone, Serialize)]
pub struct QueueChange {
    pub sequence: u64,
    pub item: Download,
}
#[derive(Debug, Clone, Serialize)]
pub struct QueueSnapshot {
    pub sequence: u64,
    pub items: Vec<Download>,
}
/// An informational match, never a grant to open, remove or adopt the saved file.
#[derive(Debug, Clone, Serialize)]
pub struct Duplicate {
    pub id: String,
    pub title: String,
    pub active: bool,
}
struct Inner {
    items: Mutex<Vec<Download>>,
    store: AtomicStore,
    stage: PathBuf,
    destination: PathBuf,
    engine: PathBuf,
    managed_engine: Option<Arc<EngineManager>>,
    running: Mutex<HashMap<String, Running>>,
    slots: Gate,
    conversions: Option<ConversionService>,
    inputs: Mutex<HashMap<String, LocalGrant>>,
    space: SpaceCheck,
    recovered: bool,
    cleanup_pending: AtomicBool,
    quarantined_scratch: AtomicBool,
    sequence: AtomicU64,
    events: broadcast::Sender<QueueChange>,
    network: watch::Sender<Option<NetworkPolicy>>,
    stopping: AtomicBool,
    deferred_pause: AtomicBool,
    shutdown: tokio::sync::Mutex<()>,
    group_control: tokio::sync::Mutex<()>,
}
struct StopBatch<'a>(&'a AtomicBool);
impl Drop for StopBatch<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
#[derive(Clone)]
pub struct Queue(Arc<Inner>);
static NEXT: AtomicU64 = AtomicU64::new(1);
impl Queue {
    /// Compatibility layout for standalone fixtures. The app uses explicit state/work roots.
    pub fn open(
        data: PathBuf,
        destination: PathBuf,
        engine: PathBuf,
        parallel: usize,
    ) -> io::Result<Self> {
        Self::open_directories(
            data.clone(),
            data.join("work"),
            destination,
            engine,
            parallel,
        )
    }
    pub fn open_at(
        state_root: PathBuf,
        work_root: PathBuf,
        destination: PathBuf,
        engine: PathBuf,
        parallel: usize,
    ) -> io::Result<Self> {
        let roots = crate::roots::DataRoots {
            state_root,
            work_root,
        }
        .prepare()?;
        let stage = roots.work_dir("downloads")?;
        Self::open_directories(roots.state_root, stage, destination, engine, parallel)
    }
    fn open_directories(
        data: PathBuf,
        stage: PathBuf,
        destination: PathBuf,
        engine: PathBuf,
        parallel: usize,
    ) -> io::Result<Self> {
        fs::create_dir_all(&data)?;
        fs::create_dir_all(&destination)?;
        let store = AtomicStore::new(&data, "queue")?;
        let loaded = store.load::<Vec<Download>>()?;
        let recovered = loaded.as_ref().is_some_and(|v| v.recovered);
        let mut items = loaded.map(|v| v.value).unwrap_or_default();
        fs::create_dir_all(&stage)?;
        let canonical_stage = stage.canonicalize()?;
        let mut cleanup_pending = false;
        let mut quarantined_scratch = false;
        let mut changed = false;
        let mut known = std::collections::HashSet::new();
        let mut follow_receipts = std::collections::HashSet::new();
        for item in &mut items {
            if !qdlp_core::follow::safe_id(&item.id)
                || item
                    .follow_id
                    .as_deref()
                    .is_some_and(|id| !qdlp_core::follow::safe_id(id))
                || !known.insert(item.id.clone())
            {
                return Err(io::Error::other("invalid queue identity"));
            }
            if let Some(page_id) = item.follow_id.as_deref()
                && (!matches!(item.job, Job::Download)
                    || item
                        .group
                        .as_ref()
                        .is_none_or(|group| group.id != format!("follow-{page_id}"))
                    || web_url(&item.url).as_deref() != Some(item.url.as_str())
                    || !follow_receipts.insert((page_id.to_owned(), item.url.clone())))
            {
                return Err(io::Error::other("invalid_follow_receipt"));
            }
            let work = canonical_stage.join(&item.id);
            match fs::symlink_metadata(&work) {
                Ok(metadata) if crate::storage::valid_directory(&work, &metadata)? => {
                    let cache = work.join(".engine-temp");
                    match fs::symlink_metadata(&cache) {
                        Ok(_) => match crate::scratch::ScratchPool::open(cache) {
                            Ok(pool) => {
                                cleanup_pending |= pool.cleanup_pending();
                                quarantined_scratch |= pool.quarantined();
                            }
                            Err(_) => cleanup_pending = true,
                        },
                        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                        Err(_) => cleanup_pending = true,
                    }
                }
                // Do not traverse a replacement even to replay old engine temp records.
                Ok(_) if item.state == State::Done && item.download_work.is_some() => {}
                Ok(_) => return Err(io::Error::other("invalid queue work directory")),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(_) => cleanup_pending = true,
            }
            if let Some(publication) = item.pending_publication.take() {
                changed = true;
                if let Some(output) = recover_publication(&publication, &destination)? {
                    item.state = State::Done;
                    item.progress = 100.0;
                    item.title = output
                        .path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    item.message = output.warning_key().map(str::to_owned);
                    item.output = Some(output);
                } else {
                    item.state = State::Paused;
                    item.message = Some("interrupted".into());
                }
            }
            if matches!(
                item.state,
                State::Queued | State::Downloading | State::Processing
            ) {
                changed = true;
                item.state = State::Paused;
                item.message = Some("interrupted".into());
            }
            if item.job.is_local()
                && item.state == State::Paused
                && item.pending_publication.is_none()
            {
                item.message = Some("local_input_reselect".into());
                changed = true;
            }
        }
        if changed {
            store.save(&items)?;
        }
        // Recovery never cleans a copy until the completed history is durable.
        let mut quarantine_changed = false;
        for item in &mut items {
            let before = item.work_quarantined();
            cleanup_pending |= item.clean_private_copy(&canonical_stage);
            quarantine_changed |= !before && item.work_quarantined();
            quarantined_scratch |= item.work_quarantined();
        }
        if quarantine_changed {
            // A failure here leaves the old proof, which must be revalidated on reopen.
            let _ = store.save(&items);
        }
        let (events, _) = broadcast::channel(64);
        Ok(Self(Arc::new(Inner {
            items: Mutex::new(items),
            store,
            stage: canonical_stage,
            destination,
            engine,
            managed_engine: None,
            running: Mutex::new(HashMap::new()),
            slots: Gate::new(parallel),
            conversions: None,
            inputs: Mutex::new(HashMap::new()),
            space: Arc::new(crate::space::status),
            recovered,
            cleanup_pending: AtomicBool::new(cleanup_pending),
            quarantined_scratch: AtomicBool::new(quarantined_scratch),
            sequence: AtomicU64::new(0),
            events,
            network: watch::channel(None).0,
            stopping: AtomicBool::new(false),
            deferred_pause: AtomicBool::new(false),
            shutdown: tokio::sync::Mutex::new(()),
            group_control: tokio::sync::Mutex::new(()),
        })))
    }
    /// Compatibility layout for standalone fixtures; no production-root discovery.
    pub fn open_with_conversion(
        data: PathBuf,
        destination: PathBuf,
        engine: PathBuf,
        ffmpeg: PathBuf,
        ffprobe: PathBuf,
        parallel: usize,
    ) -> io::Result<Self> {
        let mut queue = Self::open(data.clone(), destination.clone(), engine, parallel)?;
        let inner = Arc::get_mut(&mut queue.0).expect("new queue has one owner");
        inner.conversions = Some(ConversionService::open(
            ffmpeg,
            ffprobe,
            data.join("conversion-work"),
            destination,
            inner.slots.clone(),
        )?);
        Ok(queue)
    }
    pub fn open_with_conversion_at(
        state_root: PathBuf,
        work_root: PathBuf,
        destination: PathBuf,
        engine: PathBuf,
        ffmpeg: PathBuf,
        ffprobe: PathBuf,
        parallel: usize,
    ) -> io::Result<Self> {
        let roots = crate::roots::DataRoots {
            state_root,
            work_root,
        }
        .prepare()?;
        let conversion_work = roots.work_dir("conversions")?;
        let mut queue = Self::open_at(
            roots.state_root,
            roots.work_root,
            destination.clone(),
            engine,
            parallel,
        )?;
        let inner = Arc::get_mut(&mut queue.0).expect("new queue has one owner");
        inner.conversions = Some(ConversionService::open(
            ffmpeg,
            ffprobe,
            conversion_work,
            destination,
            inner.slots.clone(),
        )?);
        Ok(queue)
    }
    pub fn with_managed_engine(mut self, manager: Arc<EngineManager>) -> io::Result<Self> {
        let inner =
            Arc::get_mut(&mut self.0).ok_or_else(|| io::Error::other("queue already shared"))?;
        inner.managed_engine = Some(manager);
        Ok(self)
    }
    pub fn subscribe(&self) -> broadcast::Receiver<QueueChange> {
        self.0.events.subscribe()
    }
    pub fn recovered_from_backup(&self) -> bool {
        self.0.recovered
    }
    pub fn cleanup_pending(&self) -> bool {
        self.0.cleanup_pending.load(Ordering::Relaxed)
            || self
                .0
                .conversions
                .as_ref()
                .is_some_and(ConversionService::cleanup_pending)
    }
    pub fn quarantined_scratch(&self) -> bool {
        self.0.quarantined_scratch.load(Ordering::Relaxed)
            || self
                .0
                .conversions
                .as_ref()
                .is_some_and(ConversionService::quarantined_scratch)
    }
    pub fn set_parallel(&self, parallel: usize) {
        self.0.slots.set_limit(parallel);
    }
    pub fn in_use(&self) -> usize {
        self.0.slots.in_use()
    }
    pub fn items(&self) -> Vec<Download> {
        self.snapshot().items
    }

    /// Read desktop activity without cloning the persisted history.
    pub fn desktop_activity(&self) -> (Option<f64>, bool) {
        let Ok(items) = self.0.items.lock() else {
            return (None, false);
        };
        let mut total = 0.0;
        let mut active = 0;
        let mut downloading = false;
        for item in items
            .iter()
            .filter(|item| matches!(item.state, State::Downloading | State::Processing))
        {
            if item.progress.is_finite() {
                total += item.progress.clamp(0.0, 100.0);
            }
            downloading |= matches!(item.job, Job::Download);
            active += 1;
        }
        ((active > 0).then(|| total / f64::from(active)), downloading)
    }

    /// Read-only lookup for copying a completed path. Ownership-sensitive file
    /// operations require their own retained handle and strong identity checks.
    pub fn verified_output_path(&self, id: &str) -> io::Result<PathBuf> {
        let output = self.owned_completed_output(id)?;
        if !output.matches()? {
            return Err(io::Error::other("history_output_unavailable"));
        }
        Ok(output.path)
    }

    fn owned_completed_output(&self, id: &str) -> io::Result<OwnedOutput> {
        self.0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?
            .iter()
            .find(|item| {
                item.id == id && item.state == State::Done && item.pending_publication.is_none()
            })
            .and_then(|item| item.output.as_ref())
            .filter(|output| output.created_by_app)
            .cloned()
            .ok_or_else(|| io::Error::other("history_output_unavailable"))
    }

    #[cfg(windows)]
    pub fn reveal_output_file(&self, id: &str) -> io::Result<()> {
        self.with_verified_output_file(id, |path, _| crate::explorer::select_file(path))
    }

    #[cfg(windows)]
    pub fn open_output_file(&self, id: &str) -> io::Result<()> {
        self.open_output_with(id, crate::explorer::open_media_file)
    }

    #[cfg(windows)]
    fn open_output_with(
        &self,
        id: &str,
        open: impl FnOnce(&Path) -> io::Result<()>,
    ) -> io::Result<()> {
        use std::{
            io::{Read, Seek},
            path::{Component, Prefix},
        };
        self.with_verified_output_file(id, |path, mut file| {
            let local = matches!(
                path.components().next(),
                Some(Component::Prefix(prefix))
                    if matches!(prefix.kind(), Prefix::VerbatimDisk(_) | Prefix::Disk(_))
            );
            let media = path
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|ext| {
                    matches!(
                        ext.to_ascii_lowercase().as_str(),
                        "mp4"
                            | "m4v"
                            | "mkv"
                            | "webm"
                            | "mov"
                            | "avi"
                            | "flv"
                            | "mp3"
                            | "m4a"
                            | "aac"
                            | "alac"
                            | "opus"
                            | "ogg"
                            | "flac"
                            | "wav"
                            | "wma"
                            | "jpg"
                            | "jpeg"
                            | "png"
                            | "webp"
                            | "gif"
                    )
                });
            let unsupported = || io::Error::other("history_output_unsupported");
            if !local || !media {
                return Err(unsupported());
            }
            let mut magic = [0; 2];
            file.rewind()
                .and_then(|()| file.read_exact(&mut magic))
                .map_err(|_| unsupported())?;
            if magic == *b"MZ" {
                return Err(unsupported());
            }
            open(path)
        })
    }

    #[cfg(windows)]
    fn with_verified_output_file(
        &self,
        id: &str,
        use_file: impl FnOnce(&Path, &fs::File) -> io::Result<()>,
    ) -> io::Result<()> {
        let unavailable = || io::Error::other("history_output_unavailable");
        let output = self.owned_completed_output(id)?;
        let parent = output.path.parent().ok_or_else(unavailable)?;
        let _directory = crate::storage::lock_directory(parent).map_err(|_| unavailable())?;
        let file = output
            .open_strong_match()
            .map_err(|_| unavailable())?
            .ok_or_else(unavailable)?;
        use_file(&output.path, &file)
    }

    #[cfg(not(windows))]
    pub fn reveal_output_file(&self, _id: &str) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn follow_new_entries(
        &self,
    ) -> io::Result<std::collections::BTreeMap<String, std::collections::BTreeSet<String>>> {
        let items = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        let mut entries =
            std::collections::BTreeMap::<String, std::collections::BTreeSet<String>>::new();
        for item in items.iter().filter(|item| item.fresh) {
            if let Some(id) = &item.follow_id {
                entries
                    .entry(id.clone())
                    .or_default()
                    .insert(item.url.clone());
            }
        }
        Ok(entries)
    }
    /// Save the whole page's read markers once, before publishing any changed row.
    pub fn mark_follow_seen(&self, id: &str) -> io::Result<usize> {
        if !qdlp_core::follow::safe_id(id) {
            return Err(io::Error::other("invalid_follow_request"));
        }
        self.mark_follow_seen_scope(Some(id))
    }
    pub fn mark_all_follow_seen(&self) -> io::Result<usize> {
        self.mark_follow_seen_scope(None)
    }
    fn mark_follow_seen_scope(&self, id: Option<&str>) -> io::Result<usize> {
        if self.0.stopping.load(Ordering::Acquire) {
            return Err(io::Error::other("queue_stopping"));
        }
        let mut current = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        let mut next = current.clone();
        let mut changed = Vec::new();
        for item in &mut next {
            if item.fresh
                && item.follow_id.is_some()
                && id.is_none_or(|id| item.follow_id.as_deref() == Some(id))
            {
                item.fresh = false;
                changed.push(item.clone());
            }
        }
        if changed.is_empty() {
            return Ok(0);
        }
        self.0
            .store
            .save(&next)
            .map_err(|_| io::Error::other("history_save_failed"))?;
        *current = next;
        let count = changed.len();
        for item in changed {
            let sequence = self.0.sequence.fetch_add(1, Ordering::Relaxed) + 1;
            let _ = self.0.events.send(QueueChange { sequence, item });
        }
        Ok(count)
    }
    /// Hide a terminal history row without dropping its ownership/recovery metadata.
    pub fn set_history_hidden(&self, id: &str, hidden: bool) -> io::Result<()> {
        let running = self
            .0
            .running
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        if running.contains_key(id) {
            return Err(io::Error::other("history_entry_busy"));
        }
        let items = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        let item = items
            .iter()
            .find(|item| item.id == id)
            .ok_or_else(|| io::Error::other("download not found"))?;
        if !matches!(item.state, State::Done | State::Failed | State::Canceled)
            || item.pending_publication.is_some()
        {
            return Err(io::Error::other("history_entry_busy"));
        }
        if item.history_hidden == hidden {
            return Ok(());
        }
        drop(items);
        self.change(id, |item| item.history_hidden = hidden, true)
    }
    /// Configure the production policy before admitting work. Unconfigured low-level queues
    /// support deterministic injected-engine fixtures without consulting the host network.
    pub fn configure_network(
        &self,
        avoid_metered: bool,
        state: qdlp_core::connectivity::NetworkState,
    ) {
        self.0.network.send_replace(Some(NetworkPolicy {
            state,
            avoid_metered,
        }));
    }
    pub fn update_network(&self, state: qdlp_core::connectivity::NetworkState) {
        self.0.network.send_modify(|policy| {
            if let Some(policy) = policy {
                policy.state = state;
            }
        });
    }
    pub fn set_avoid_metered(&self, avoid_metered: bool) {
        self.0.network.send_modify(|policy| {
            if let Some(policy) = policy {
                policy.avoid_metered = avoid_metered;
            }
        });
    }
    pub fn find_duplicate(
        &self,
        address: &str,
        kind: qdlp_core::media::Kind,
    ) -> io::Result<Option<Duplicate>> {
        self.find_first_duplicate(&[(address.into(), kind)])
    }
    pub fn find_first_duplicate(
        &self,
        sources: &[(String, qdlp_core::media::Kind)],
    ) -> io::Result<Option<Duplicate>> {
        if sources.len() > 1000 {
            return Err(io::Error::other("invalid_group"));
        }
        let mut keys = std::collections::HashSet::with_capacity(sources.len());
        for (address, kind) in sources {
            let address = web_url(address).ok_or_else(|| io::Error::other("invalid_url"))?;
            keys.insert((qdlp_core::selection::duplicate_key(&address), *kind));
        }
        let candidates = {
            let items = self
                .0
                .items
                .lock()
                .map_err(|_| io::Error::other("duplicate_check_failed"))?;
            items
                .iter()
                .filter(|row| {
                    matches!(
                        row.state,
                        State::Queued | State::Downloading | State::Processing | State::Done
                    ) && matches!(row.job, Job::Download)
                        && (row.state != State::Done || row.pending_publication.is_none())
                        && keys.contains(&(
                            qdlp_core::selection::duplicate_key(&row.url),
                            row.quality.kind,
                        ))
                })
                .filter_map(|row| {
                    let active = matches!(
                        row.state,
                        State::Queued | State::Downloading | State::Processing
                    );
                    let path = if active {
                        None
                    } else {
                        Some(row.output.as_ref()?.path.clone())
                    };
                    Some((
                        Duplicate {
                            id: row.id.clone(),
                            title: row.title.clone(),
                            active,
                        },
                        path,
                    ))
                })
                .collect::<Vec<_>>()
        };
        for (duplicate, path) in candidates {
            let Some(path) = path else {
                return Ok(Some(duplicate));
            };
            match fs::metadata(path) {
                Ok(metadata) if metadata.is_file() => return Ok(Some(duplicate)),
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(_) => return Err(io::Error::other("duplicate_check_failed")),
            }
        }
        Ok(None)
    }
    pub fn snapshot(&self) -> QueueSnapshot {
        let items = self.0.items.lock().unwrap_or_else(|e| e.into_inner());
        QueueSnapshot {
            items: items.clone(),
            sequence: self.0.sequence.load(Ordering::Relaxed),
        }
    }
    fn change(
        &self,
        id: &str,
        operation: impl FnOnce(&mut Download),
        persist: bool,
    ) -> io::Result<()> {
        let mut items = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        let index = items
            .iter()
            .position(|item| item.id == id)
            .ok_or_else(|| io::Error::other("download not found"))?;
        let changed = if persist {
            let mut next = items.clone();
            operation(&mut next[index]);
            self.0.store.save(&next)?;
            let changed = next[index].clone();
            *items = next;
            changed
        } else {
            operation(&mut items[index]);
            items[index].clone()
        };
        let sequence = self.0.sequence.fetch_add(1, Ordering::Relaxed) + 1;
        let _ = self.0.events.send(QueueChange {
            sequence,
            item: changed,
        });
        drop(items);
        Ok(())
    }
    pub fn enqueue(&self, url: &str, quality: Quality) -> io::Result<String> {
        self.enqueue_trimmed(url, quality, None)
    }
    pub fn enqueue_trimmed(
        &self,
        url: &str,
        quality: Quality,
        trim: Option<TrimRange>,
    ) -> io::Result<String> {
        self.enqueue_configured(url, quality, trim, Default::default())
    }
    pub fn enqueue_configured(
        &self,
        url: &str,
        quality: Quality,
        trim: Option<TrimRange>,
        processing: qdlp_core::options::DownloadOptions,
    ) -> io::Result<String> {
        let url = web_url(url).ok_or_else(|| io::Error::other("invalid_url"))?;
        quality.arguments().map_err(io::Error::other)?;
        let processing = processing.cleaned().map_err(io::Error::other)?;
        processing.validate_source(&url).map_err(io::Error::other)?;
        processing.validate_timing(trim).map_err(io::Error::other)?;
        processing.arguments(&quality).map_err(io::Error::other)?;
        if let Some(range) = trim {
            range.arguments().map_err(io::Error::other)?;
        }
        if !self.0.engine.is_file() {
            return Err(io::Error::other("engine_missing"));
        }
        self.check_space()?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let id = format!("{now:x}-{}", NEXT.fetch_add(1, Ordering::Relaxed));
        {
            let mut items = self
                .0
                .items
                .lock()
                .map_err(|_| io::Error::other("queue unavailable"))?;
            let mut next = items.clone();
            next.insert(
                0,
                Download {
                    fresh: false,
                    history_hidden: false,
                    follow_id: None,
                    id: id.clone(),
                    title: url.clone(),
                    url,
                    quality,
                    trim,
                    processing,
                    group: None,
                    job: Job::Download,
                    state: State::Queued,
                    progress: 0.0,
                    message: None,
                    output: None,
                    pending_publication: None,
                    download_work: None,
                },
            );
            self.0.store.save(&next)?;
            let added = next[0].clone();
            *items = next;
            let sequence = self.0.sequence.fetch_add(1, Ordering::Relaxed) + 1;
            let _ = self.0.events.send(QueueChange {
                sequence,
                item: added,
            });
        }
        self.start(id.clone(), StartMode::New)?;
        Ok(id)
    }
    /// Commit every validated description before spawning the first worker.
    /// Once committed, return acceptance even if a worker cannot be launched.
    pub fn enqueue_group(
        &self,
        entries: Vec<GroupEntry>,
        title: String,
    ) -> io::Result<GroupAccepted> {
        self.enqueue_group_inner(entries, title, None)
    }
    /// Durable receipt per subscription and canonical source URL. Replays return the
    /// original IDs without restarting, rewriting, or adopting manual downloads.
    pub fn enqueue_follow_group(
        &self,
        page_id: &str,
        entries: Vec<GroupEntry>,
        title: String,
    ) -> io::Result<GroupAccepted> {
        if !qdlp_core::follow::safe_id(page_id) {
            return Err(io::Error::other("invalid_follow_identity"));
        }
        self.enqueue_group_inner(entries, title, Some(page_id))
    }
    fn enqueue_group_inner(
        &self,
        entries: Vec<GroupEntry>,
        title: String,
        follow_id: Option<&str>,
    ) -> io::Result<GroupAccepted> {
        if entries.is_empty()
            || entries.len() > 1000
            || title.chars().count() > 200
            || title.chars().any(char::is_control)
        {
            return Err(io::Error::other("invalid_group"));
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let group_id = follow_id.map_or_else(
            || format!("group-{now:x}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
            |id| format!("follow-{id}"),
        );
        let mut urls = std::collections::HashSet::new();
        let mut added = Vec::with_capacity(entries.len());
        for (index, entry) in entries.into_iter().enumerate() {
            if entry.url.len() > 8192
                || entry.title.chars().count() > 500
                || entry.title.chars().any(char::is_control)
            {
                return Err(io::Error::other("invalid_group"));
            }
            let url = web_url(&entry.url).ok_or_else(|| io::Error::other("invalid_url"))?;
            if !urls.insert(url.clone()) {
                return Err(io::Error::other("duplicate_group_link"));
            }
            entry.quality.arguments().map_err(io::Error::other)?;
            let processing = entry.processing.cleaned().map_err(io::Error::other)?;
            processing.validate_source(&url).map_err(io::Error::other)?;
            processing
                .arguments(&entry.quality)
                .map_err(io::Error::other)?;
            let id = format!("{now:x}-{}", NEXT.fetch_add(1, Ordering::Relaxed));
            added.push(Download {
                fresh: follow_id.is_some(),
                history_hidden: false,
                follow_id: follow_id.map(str::to_owned),
                id,
                url: url.clone(),
                title: if entry.title.trim().is_empty() {
                    url
                } else {
                    entry.title.trim().into()
                },
                quality: entry.quality,
                trim: None,
                processing,
                group: Some(DownloadGroup {
                    id: group_id.clone(),
                    title: title.trim().into(),
                    index: index as u32,
                }),
                job: Job::Download,
                state: State::Queued,
                progress: 0.0,
                message: None,
                output: None,
                pending_publication: None,
                download_work: None,
            });
        }
        let mut ids = Vec::with_capacity(added.len());
        let mut start_ids = Vec::new();
        {
            let mut items = self
                .0
                .items
                .lock()
                .map_err(|_| io::Error::other("queue unavailable"))?;
            let mut fresh = Vec::new();
            let mut last_index = items
                .iter()
                .filter(|item| follow_id.is_some() && item.follow_id.as_deref() == follow_id)
                .filter_map(|item| item.group.as_ref().map(|g| g.index))
                .max();
            for mut item in added {
                if let Some(page_id) = follow_id {
                    let mut receipts = items.iter().filter(|old| {
                        old.follow_id.as_deref() == Some(page_id) && old.url == item.url
                    });
                    if let Some(receipt) = receipts.next() {
                        if receipts.next().is_some() || !matches!(receipt.job, Job::Download) {
                            return Err(io::Error::other("invalid_follow_receipt"));
                        }
                        ids.push(receipt.id.clone());
                        continue;
                    }
                    let index = last_index
                        .map_or(Some(0), |n| n.checked_add(1))
                        .ok_or_else(|| io::Error::other("follow_counter_full"))?;
                    item.group.as_mut().expect("prepared group").index = index;
                    last_index = Some(index);
                }
                ids.push(item.id.clone());
                fresh.push(item);
            }
            if !fresh.is_empty() {
                if !self.0.engine.is_file() {
                    return Err(io::Error::other("engine_missing"));
                }
                self.check_space()?;
                start_ids = fresh.iter().map(|item| item.id.clone()).collect();
                let mut next = fresh.clone();
                next.extend(items.iter().cloned());
                self.0.store.save(&next)?;
                *items = next;
                for item in fresh {
                    let sequence = self.0.sequence.fetch_add(1, Ordering::Relaxed) + 1;
                    let _ = self.0.events.send(QueueChange { sequence, item });
                }
            }
        }
        let mut warning = None;
        for id in &start_ids {
            if let Err(error) = self.start(id.clone(), StartMode::New) {
                warning = Some("group_start_failed");
                self.report_failure(id, &error);
            }
        }
        Ok(GroupAccepted { ids, warning })
    }
    pub fn enqueue_conversion(
        &self,
        selected: impl Into<Arc<SelectedInput>>,
        target_id: &str,
    ) -> io::Result<String> {
        if self.0.conversions.is_none() {
            return Err(io::Error::other("conversion_unavailable"));
        }
        let target = qdlp_core::processing::convert_targets()
            .into_iter()
            .find(|target| target.id == target_id)
            .ok_or_else(|| io::Error::other("invalid_conversion_target"))?;
        self.enqueue_local(
            LocalGrant::Conversion(selected.into()),
            Job::Conversion {
                target: target_id.into(),
            },
            target.quality,
            "quietdlp-convert:",
        )
    }
    pub fn enqueue_slideshow(
        &self,
        photos: impl Into<Arc<[SelectedInput]>>,
        audio: impl Into<Arc<SelectedInput>>,
        max_audio_seconds: u32,
    ) -> io::Result<String> {
        if self.0.conversions.is_none() {
            return Err(io::Error::other("conversion_unavailable"));
        }
        let photos = photos.into();
        let photo_count = photos.len();
        validate_slideshow_request(photo_count, max_audio_seconds)?;
        self.enqueue_local(
            LocalGrant::Slideshow {
                photos,
                audio: audio.into(),
            },
            Job::Slideshow {
                photo_count,
                max_audio_seconds,
            },
            Quality::default(),
            "quietdlp-slideshow:",
        )
    }
    fn enqueue_local(
        &self,
        selected: LocalGrant,
        job: Job,
        quality: Quality,
        source: &str,
    ) -> io::Result<String> {
        self.check_space()?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let id = format!("{now:x}-{}", NEXT.fetch_add(1, Ordering::Relaxed));
        let item = Download {
            fresh: false,
            history_hidden: false,
            follow_id: None,
            id: id.clone(),
            url: source.into(),
            title: selected.title(),
            quality,
            trim: None,
            processing: Default::default(),
            group: None,
            job,
            state: State::Queued,
            progress: 0.0,
            message: None,
            output: None,
            pending_publication: None,
            download_work: None,
        };
        {
            let mut items = self
                .0
                .items
                .lock()
                .map_err(|_| io::Error::other("queue unavailable"))?;
            let mut inputs = self
                .0
                .inputs
                .lock()
                .map_err(|_| io::Error::other("queue unavailable"))?;
            let mut next = items.clone();
            next.insert(0, item.clone());
            self.0.store.save(&next)?;
            inputs.insert(id.clone(), selected);
            *items = next;
            let sequence = self.0.sequence.fetch_add(1, Ordering::Relaxed) + 1;
            let _ = self.0.events.send(QueueChange { sequence, item });
        }
        if let Err(error) = self.start(id.clone(), StartMode::New) {
            self.0
                .inputs
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .remove(&id);
            self.report_failure(&id, &error);
            return Err(error);
        }
        Ok(id)
    }
    /// Replace only an explicit native read grant, never a stored/imported path.
    pub fn reselect_conversion(
        &self,
        id: &str,
        selected: impl Into<Arc<SelectedInput>>,
    ) -> io::Result<()> {
        self.reselect_local(id, LocalGrant::Conversion(selected.into()))
    }
    pub fn reselect_slideshow(
        &self,
        id: &str,
        photos: impl Into<Arc<[SelectedInput]>>,
        audio: impl Into<Arc<SelectedInput>>,
    ) -> io::Result<()> {
        self.reselect_local(
            id,
            LocalGrant::Slideshow {
                photos: photos.into(),
                audio: audio.into(),
            },
        )
    }
    fn reselect_local(&self, id: &str, selected: LocalGrant) -> io::Result<()> {
        let running = self
            .0
            .running
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        if running.contains_key(id) {
            return Err(io::Error::other("already_running"));
        }
        let mut items = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        let mut inputs = self
            .0
            .inputs
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        let index = items
            .iter()
            .position(|item| item.id == id)
            .ok_or_else(|| io::Error::other("download not found"))?;
        if !selected.matches(&items[index].job)
            || !matches!(
                items[index].state,
                State::Paused | State::Failed | State::Canceled
            )
        {
            return Err(io::Error::other("not_resumable"));
        }
        let mut next = items.clone();
        next[index].title = selected.title();
        self.0.store.save(&next)?;
        inputs.insert(id.into(), selected);
        let item = next[index].clone();
        *items = next;
        let sequence = self.0.sequence.fetch_add(1, Ordering::Relaxed) + 1;
        let _ = self.0.events.send(QueueChange { sequence, item });
        Ok(())
    }
    fn start(&self, id: String, mode: StartMode) -> io::Result<()> {
        let (control_tx, control_rx) = mpsc::channel(2);
        let cancelled = Arc::new(AtomicBool::new(false));
        {
            let mut running = self
                .0
                .running
                .lock()
                .map_err(|_| io::Error::other("queue unavailable"))?;
            if self.0.stopping.load(Ordering::Acquire) {
                return Err(io::Error::other("queue_stopping"));
            }
            if running.contains_key(&id) {
                return Err(io::Error::other("already_running"));
            }
            if mode != StartMode::New {
                let item = self
                    .items()
                    .into_iter()
                    .find(|item| item.id == id)
                    .ok_or_else(|| io::Error::other("download not found"))?;
                if !matches!(item.state, State::Paused | State::Canceled | State::Failed) {
                    return Err(io::Error::other("not_resumable"));
                }
                if mode == StartMode::ResumePaused
                    && (item.state != State::Paused || item.pending_publication.is_some())
                {
                    return Err(io::Error::other("not_resumable"));
                }
                if let Some(publication) = item.pending_publication {
                    if let Some(output) = recover_publication(&publication, &self.0.destination)? {
                        self.change(
                            &id,
                            |item| {
                                item.state = State::Done;
                                item.progress = 100.;
                                item.title = output
                                    .path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .into_owned();
                                item.message = output.warning_key().map(str::to_owned);
                                item.output = Some(output);
                                item.pending_publication = None;
                            },
                            true,
                        )?;
                        drop(running);
                        let queue = self.clone();
                        tokio::task::spawn_blocking(move || queue.clean_committed_download(&id));
                        self.0
                            .inputs
                            .lock()
                            .map_err(|_| io::Error::other("queue unavailable"))?
                            .remove(&item.id);
                        return Ok(());
                    }
                    self.change(&id, |item| item.pending_publication = None, true)?;
                }
                if item.job.is_local()
                    && !self
                        .0
                        .inputs
                        .lock()
                        .map_err(|_| io::Error::other("queue unavailable"))?
                        .contains_key(&id)
                {
                    return Err(io::Error::other("local_input_reselect"));
                }
                self.change(
                    &id,
                    |item| {
                        item.state = State::Queued;
                        item.history_hidden = false;
                        item.message = None;
                    },
                    true,
                )?;
            }
            running.insert(
                id.clone(),
                Running {
                    sender: control_tx,
                    cancelled: cancelled.clone(),
                },
            );
        }
        let queue = self.clone();
        tokio::spawn(async move {
            if let Err(error) = queue.run(&id, control_rx).await {
                // Failed local work must not keep an original read-locked.
                // Revoking a grant is safe even after a poisoned selection map.
                queue
                    .0
                    .inputs
                    .lock()
                    .unwrap_or_else(|poison| poison.into_inner())
                    .remove(&id);
                queue.report_failure(&id, &error);
            }
            if let Ok(mut running) = queue.0.running.lock() {
                // Cancel can arrive after Pause was received but before the
                // receiver is dropped. Preserve the intent independently of
                // the channel and reconcile before allowing another worker.
                if cancelled.load(Ordering::Acquire)
                    && queue.items().iter().any(|item| {
                        item.id == id
                            && matches!(item.state, State::Paused | State::Failed)
                            && item.pending_publication.is_none()
                    })
                    && let Err(error) = queue.stop_state(&id, Some(Control::Cancel))
                {
                    queue.report_failure(&id, &error);
                }
                running.remove(&id);
            }
        });
        Ok(())
    }
    fn report_failure(&self, id: &str, error: &io::Error) {
        if self
            .change(
                id,
                |item| {
                    item.state = State::Failed;
                    item.message = Some(qdlp_core::errors::friendly_key(&error.to_string()).into());
                },
                true,
            )
            .is_err()
        {
            // Keep the committed journal on disk for recovery, but never leave
            // the interface showing a running task after its worker has stopped.
            let _ = self.change(
                id,
                |item| {
                    item.state = State::Failed;
                    item.message = Some("history_save_failed".into());
                },
                false,
            );
        }
    }
    async fn run(&self, id: &str, mut control: mpsc::Receiver<Control>) -> io::Result<()> {
        let item = self
            .items()
            .into_iter()
            .find(|v| v.id == id)
            .ok_or_else(|| io::Error::other("download not found"))?;
        if item.job.is_local() {
            let permit = tokio::select! {
                slot=self.0.slots.acquire()=>slot,
                request=control.recv()=>{self.stop_state(id,request)?;return Ok(());}
            };
            self.check_space()?;
            return self.run_local(id, &item.job, permit, control).await;
        }
        let mut network = self.0.network.subscribe();
        let mut retried = 0;
        let mut retry_deadline = None;
        loop {
            let permitted = self
                .download_permit(id, &mut control, &mut network, retry_deadline)
                .await?;
            let Some(permit) = permitted else {
                return Ok(());
            };
            // The deadline bounds waiting after an error, never an active transfer.
            retry_deadline = None;
            self.check_space()?;
            match self
                .run_download(id, &item, &mut control, &mut network, permit)
                .await
            {
                Ok(true) => return Ok(()),
                Ok(false) => {}
                Err(error) => {
                    let enabled = network.borrow().is_some();
                    let delay = enabled
                        .then(|| {
                            qdlp_core::connectivity::network_retry_delay(
                                &error.to_string(),
                                retried,
                            )
                        })
                        .flatten();
                    let Some(delay) = delay else {
                        return Err(error);
                    };
                    retried += 1;
                    retry_deadline = Some(
                        tokio::time::Instant::now()
                            + std::time::Duration::from_secs(
                                qdlp_core::connectivity::NETWORK_RETRY_WAIT_SECONDS,
                            ),
                    );
                    self.waiting_state(id, Some("waiting_retry"))?;
                    tokio::select! {
                        biased;
                        request=control.recv()=>{self.stop_state(id,request)?;return Ok(());},
                        _=tokio::time::sleep(std::time::Duration::from_secs(delay))=>{},
                    }
                }
            }
        }
    }
    async fn download_permit(
        &self,
        id: &str,
        control: &mut mpsc::Receiver<Control>,
        network: &mut watch::Receiver<Option<NetworkPolicy>>,
        deadline: Option<tokio::time::Instant>,
    ) -> io::Result<Option<Permit>> {
        let expired = async {
            match deadline {
                Some(deadline) => tokio::time::sleep_until(deadline).await,
                None => std::future::pending::<()>().await,
            }
        };
        tokio::pin!(expired);
        loop {
            if let Ok(request) = control.try_recv() {
                self.stop_state(id, Some(request))?;
                return Ok(None);
            }
            if deadline.is_some_and(|deadline| tokio::time::Instant::now() >= deadline) {
                return Err(io::Error::other("ERROR: Connection timed out"));
            }
            let reason = network
                .borrow_and_update()
                .and_then(NetworkPolicy::waiting_key);
            if let Some(reason) = reason {
                self.waiting_state(id, Some(reason))?;
                tokio::select! {
                    biased;
                    request=control.recv()=>{self.stop_state(id,request)?;return Ok(None);},
                    _=&mut expired=>return Err(io::Error::other("ERROR: Connection timed out")),
                    changed=network.changed()=>changed.map_err(|_|io::Error::other("network_status_unknown"))?,
                }
                continue;
            }
            self.waiting_state(id, None)?;
            let permit = tokio::select! {
                biased;
                request=control.recv()=>{self.stop_state(id,request)?;return Ok(None);}
                _=&mut expired=>return Err(io::Error::other("ERROR: Connection timed out")),
                changed=network.changed()=>{changed.map_err(|_|io::Error::other("network_status_unknown"))?;continue;},
                slot=self.0.slots.acquire()=>slot,
            };
            if network
                .borrow_and_update()
                .and_then(NetworkPolicy::waiting_key)
                .is_some()
            {
                drop(permit);
                continue;
            }
            return Ok(Some(permit));
        }
    }
    fn waiting_state(&self, id: &str, message: Option<&str>) -> io::Result<()> {
        let (unchanged, state_changed) = {
            let items = self
                .0
                .items
                .lock()
                .map_err(|_| io::Error::other("queue unavailable"))?;
            let item = items
                .iter()
                .find(|item| item.id == id)
                .ok_or_else(|| io::Error::other("download not found"))?;
            (
                item.state == State::Queued && item.message.as_deref() == message,
                item.state != State::Queued,
            )
        };
        if unchanged {
            return Ok(());
        }
        self.change(
            id,
            |item| {
                item.state = State::Queued;
                item.message = message.map(str::to_owned);
            },
            state_changed,
        )
    }
    async fn run_download(
        &self,
        id: &str,
        item: &Download,
        control: &mut mpsc::Receiver<Control>,
        network: &mut watch::Receiver<Option<NetworkPolicy>>,
        _permit: Permit,
    ) -> io::Result<bool> {
        let work = self.0.stage.join(id);
        item.processing
            .validate_timing(item.trim)
            .map_err(io::Error::other)?;
        let url = web_url(&item.url).ok_or_else(|| io::Error::other("invalid_url"))?;
        item.processing
            .validate_source(&url)
            .map_err(io::Error::other)?;
        let executable = tokio::select! {
            biased;
            request = control.recv() => { self.stop_state(id, request)?; return Ok(true); }
            executable = DownloadExecutable::open(&self.0.engine, self.0.managed_engine.as_ref()) => executable?,
        };
        let previous = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?
            .iter()
            .find(|item| item.id == id)
            .and_then(|item| item.download_work.clone());
        let owned_work = DownloadWork::prepare(&self.0.stage, id, previous)?;
        let mut args = crate::probe::media_arguments(&self.0.engine);
        if let Some(range) = item.trim {
            args.extend(range.arguments().map_err(io::Error::other)?);
        }
        args.extend([
            "--no-playlist".into(),
            "--continue".into(),
            "--newline".into(),
            "--progress-template".into(),
            "download:%(progress)j".into(),
            "-o".into(),
            item.processing
                .filename_template(item.trim)
                .map_err(io::Error::other)?,
        ]);
        args.extend(item.quality.arguments().map_err(io::Error::other)?);
        args.extend(
            item.processing
                .arguments(&item.quality)
                .map_err(io::Error::other)?,
        );
        args.extend(["--".into(), url]);
        self.change(
            id,
            |item| {
                item.state = State::Downloading;
                item.message = None;
                item.download_work = Some(owned_work.clone());
            },
            true,
        )?;
        let (lines, mut rx) = mpsc::channel(128);
        let mut child = ManagedProcess::spawn(executable.path(), &args, &work, lines)?;
        let mut last = std::time::Instant::now();
        let mut failure = String::new();
        let mut reading = true;
        let status = loop {
            tokio::select! {
                request=control.recv()=>{child.cancel().await?;self.stop_state(id,request)?;return Ok(true);},
                changed=network.changed()=>{
                    changed.map_err(|_|io::Error::other("network_status_unknown"))?;
                    if network.borrow_and_update().and_then(NetworkPolicy::waiting_key).is_some(){child.cancel().await?;return Ok(false);}
                },
                line=rx.recv(),if reading=>match line {
                    Some(line)=>{
                        if let Ok(progress)=serde_json::from_str::<serde_json::Value>(&line){
                            if let Some(done)=progress["downloaded_bytes"].as_f64()
                                && let Some(total)=progress["total_bytes"].as_f64().or_else(||progress["total_bytes_estimate"].as_f64()).filter(|n|*n>0.0)
                                && last.elapsed().as_millis()>=100 {
                                self.change(id,|item|item.progress=(done/total*100.0).clamp(0.0,100.0),false)?;last=std::time::Instant::now();
                            }
                        }else if line.starts_with("ERROR:"){failure=line.chars().take(500).collect();}
                    },None=>reading=false
                },
                result=child.wait()=>break result?,
            }
        };
        // wait() joins the pipe readers, but their final lines can still be queued.
        // A ready process status must not discard the error behind a diagnostic burst.
        while let Ok(line) = rx.try_recv() {
            if line.starts_with("ERROR:") {
                failure = line.chars().take(500).collect();
            }
        }
        if !status.success() {
            return Err(io::Error::other(if failure.is_empty() {
                "download_failed".into()
            } else {
                failure
            }));
        }
        if !self
            .wait_group_turn(id, item.group.as_ref(), control)
            .await?
        {
            return Ok(true);
        }
        let mut files: Vec<_> = fs::read_dir(&work)?
            .filter_map(Result::ok)
            .filter(|entry| entry.path().is_file())
            .filter(|entry| {
                !matches!(
                    entry.path().extension().and_then(|v| v.to_str()),
                    Some("part" | "ytdl" | "json")
                )
            })
            .collect();
        files.sort_by_key(|entry| entry.file_name());
        if files.len() != 1 {
            return Err(io::Error::other("unexpected_output_count"));
        }
        let source = files.remove(0);
        let name = source.file_name().to_string_lossy().into_owned();
        let output = publish_recorded_with_source(
            &source.path(),
            &self.0.destination,
            &name,
            |publication, identity| {
                let mut proof = owned_work.clone();
                proof.record(name.clone(), identity, &publication.output);
                self.change(
                    id,
                    |item| {
                        item.download_work = Some(proof);
                        item.pending_publication = Some(publication.clone());
                    },
                    true,
                )
            },
        )?;
        self.change(
            id,
            |item| {
                item.title = name;
                item.state = State::Done;
                item.progress = 100.0;
                item.message = output.warning_key().map(str::to_owned);
                item.output = Some(output);
                item.pending_publication = None;
            },
            true,
        )?;
        let queue = self.clone();
        let id = id.to_owned();
        let _ = tokio::task::spawn_blocking(move || queue.clean_committed_download(&id)).await;
        Ok(true)
    }
    fn clean_committed_download(&self, id: &str) {
        let Some(mut row) = self
            .0
            .items
            .lock()
            .ok()
            .and_then(|items| items.iter().find(|item| item.id == id).cloned())
        else {
            return;
        };
        if !row.clean_private_copy(&self.0.stage) {
            if row.download_work.is_none()
                && let Ok(mut items) = self.0.items.lock()
                && let Some(item) = items
                    .iter_mut()
                    .find(|item| item.id == id && item.state == State::Done)
            {
                // Retire the proof in the next normal save. A crash before that
                // still sees the old proof and finds the private file absent.
                item.download_work = None;
            }
            return;
        }
        self.0.cleanup_pending.store(true, Ordering::Relaxed);
        let quarantined = row.work_quarantined();
        if quarantined {
            self.0.quarantined_scratch.store(true, Ordering::Relaxed);
        }
        let _ = self.change(
            id,
            |item| {
                item.download_work = row.download_work;
                item.message = row.message;
            },
            quarantined,
        );
    }
    fn earlier_group_active(&self, group: &DownloadGroup) -> io::Result<bool> {
        // Match start/control's lock order. Read in place rather than cloning history.
        let running = self
            .0
            .running
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        let items = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        Ok(items.iter().any(|row| {
            matches!(row.state, State::Downloading | State::Processing)
                && row
                    .group
                    .as_ref()
                    .is_some_and(|other| other.id == group.id && other.index < group.index)
                && running.contains_key(&row.id)
        }))
    }
    async fn wait_group_turn(
        &self,
        id: &str,
        group: Option<&DownloadGroup>,
        control: &mut mpsc::Receiver<Control>,
    ) -> io::Result<bool> {
        let Some(group) = group.filter(|group| group.index > 0) else {
            return Ok(true);
        };
        // Subscribe before checking so a preceding worker's last event is not lost.
        let mut updates = self.subscribe();
        let mut waiting = false;
        loop {
            match control.try_recv() {
                Ok(request) => {
                    self.stop_state(id, Some(request))?;
                    return Ok(false);
                }
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    self.stop_state(id, None)?;
                    return Ok(false);
                }
                Err(mpsc::error::TryRecvError::Empty) => {}
            }
            if !self.earlier_group_active(group)? {
                if waiting {
                    self.change(id, |row| row.message = None, false)?;
                }
                return Ok(true);
            }
            if !waiting {
                self.change(
                    id,
                    |row| {
                        row.state = State::Processing;
                        row.message = Some("waiting_group_order".into());
                    },
                    true,
                )?;
                waiting = true;
            }
            tokio::select! {
                biased;
                request=control.recv()=>{self.stop_state(id,request)?;return Ok(false);},
                _=updates.recv()=>{},
                // A worker whose final save failed may exit without a terminal event.
                // Recheck its live worker record instead of waiting forever on stale state.
                _=tokio::time::sleep(std::time::Duration::from_secs(1))=>{}
            }
        }
    }
    async fn run_local(
        &self,
        id: &str,
        job: &Job,
        permit: Permit,
        mut control: mpsc::Receiver<Control>,
    ) -> io::Result<()> {
        let service = self
            .0
            .conversions
            .as_ref()
            .ok_or_else(|| io::Error::other("conversion_unavailable"))?;
        let selected = self
            .0
            .inputs
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?
            .get(id)
            .cloned()
            .ok_or_else(|| io::Error::other("local_input_reselect"))?;
        self.change(
            id,
            |item| {
                item.state = State::Processing;
                item.message = None;
            },
            true,
        )?;
        let mut last = std::time::Instant::now();
        let progress = |progress: i32| {
            if last.elapsed().as_millis() >= 100 {
                let _ = self.change(id, |item| item.progress = f64::from(progress.max(0)), false);
                last = std::time::Instant::now();
            }
        };
        let journal = |publication: &Publication| {
            self.change(
                id,
                |item| item.pending_publication = Some(publication.clone()),
                true,
            )
        };
        let process = async {
            match (job, selected) {
                (Job::Conversion { target }, LocalGrant::Conversion(selected)) => {
                    service
                        .convert_reserved(&selected, target, permit, progress, journal)
                        .await
                }
                (
                    Job::Slideshow {
                        max_audio_seconds, ..
                    },
                    LocalGrant::Slideshow { photos, audio },
                ) => {
                    service
                        .slideshow_reserved(
                            &photos,
                            &audio,
                            *max_audio_seconds,
                            permit,
                            progress,
                            journal,
                        )
                        .await
                }
                _ => Err(io::Error::other("local_input_reselect")),
            }
        };
        let output = tokio::select! {
            result = process => result?,
            request = control.recv() => { self.stop_state(id, request)?; return Ok(()); }
        };
        self.change(
            id,
            |item| {
                item.title = output
                    .path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                item.state = State::Done;
                item.progress = 100.0;
                item.message = output
                    .warning_key()
                    .or_else(|| service.cleanup_pending().then_some("probe_cleanup_failed"))
                    .map(str::to_owned);
                item.output = Some(output);
                item.pending_publication = None;
            },
            true,
        )?;
        self.0
            .inputs
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?
            .remove(id);
        Ok(())
    }
    fn stop_state(&self, id: &str, control: Option<Control>) -> io::Result<()> {
        let paused = matches!(control, Some(Control::Pause));
        let deferred = paused && self.0.stopping.load(Ordering::Acquire);
        self.change(
            id,
            |item| {
                item.state = if paused {
                    State::Paused
                } else {
                    State::Canceled
                };
                if !paused && item.message.as_deref() == Some("local_input_held") {
                    item.message = None;
                }
                if matches!(
                    item.message.as_deref(),
                    Some(
                        "waiting_retry"
                            | "waiting_group_order"
                            | "waiting_connection"
                            | "waiting_unmetered"
                            | "network_cost_unknown"
                            | "network_status_unknown"
                    )
                ) {
                    item.message = None;
                }
            },
            !deferred,
        )?;
        if deferred {
            self.0.deferred_pause.store(true, Ordering::Release);
        }
        if !paused {
            self.0
                .inputs
                .lock()
                .map_err(|_| io::Error::other("queue unavailable"))?
                .remove(id);
        }
        Ok(())
    }
    fn check_space(&self) -> io::Result<()> {
        for path in [&self.0.destination, &self.0.stage] {
            match (self.0.space)(path) {
                qdlp_core::gate::Space::Unknown => return Err(io::Error::other("space_unknown")),
                qdlp_core::gate::Space::Low => return Err(io::Error::other("errSpace")),
                qdlp_core::gate::Space::Enough => {}
            }
        }
        Ok(())
    }
    pub async fn pause(&self, id: &str) -> io::Result<()> {
        self.control(id, Control::Pause).await
    }
    pub async fn cancel(&self, id: &str) -> io::Result<()> {
        match self.cancel_stopped(id) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                self.control(id, Control::Cancel).await
            }
            Err(error) => Err(error),
        }
    }
    fn cancel_stopped(&self, id: &str) -> io::Result<()> {
        // Serialize with resume: a new worker cannot start between validating
        // the stopped state and retiring its source grant.
        let _running = self
            .0
            .running
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        let item = self
            .items()
            .into_iter()
            .find(|item| item.id == id)
            .ok_or_else(|| io::Error::other("download not found"))?;
        if matches!(
            item.state,
            State::Queued | State::Downloading | State::Processing
        ) {
            return Err(io::Error::new(io::ErrorKind::WouldBlock, "not_running"));
        }
        if item.pending_publication.is_some() {
            return Err(io::Error::other("publication_pending"));
        }
        if item.state == State::Canceled {
            return Ok(());
        }
        if !matches!(item.state, State::Paused | State::Failed) {
            return Err(io::Error::other("not_running"));
        }
        self.stop_state(id, Some(Control::Cancel))
    }
    async fn control(&self, id: &str, request: Control) -> io::Result<()> {
        let cancelling = matches!(request, Control::Cancel);
        let sender = self
            .0
            .running
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?
            .get(id)
            .map(|worker| {
                if cancelling {
                    worker.cancelled.store(true, Ordering::Release);
                }
                worker.sender.clone()
            });
        let Some(sender) = sender else {
            return if cancelling {
                self.cancel_stopped(id)
            } else {
                Err(io::Error::other("not_running"))
            };
        };
        match sender.send(request).await {
            Ok(()) => Ok(()),
            Err(_) if cancelling => self.cancel_stopped(id),
            Err(_) => Err(io::Error::other("not_running")),
        }
    }
    pub fn resume(&self, id: &str) -> io::Result<()> {
        self.start(id.into(), StartMode::Resume)
    }

    /// Send the existing worker controls only to eligible members of one group.
    pub async fn control_group(
        &self,
        group_id: &str,
        operation: GroupControl,
    ) -> io::Result<GroupControlOutcome> {
        if !qdlp_core::follow::safe_id(group_id) {
            return Err(io::Error::other("invalid_group"));
        }
        let _group = self.0.group_control.lock().await;
        let targets = {
            let items = self
                .0
                .items
                .lock()
                .map_err(|_| io::Error::other("queue unavailable"))?;
            let mut members = items
                .iter()
                .filter(|item| {
                    item.group
                        .as_ref()
                        .is_some_and(|group| group.id == group_id)
                })
                .peekable();
            if members.peek().is_none() {
                return Err(io::Error::other("invalid_group"));
            }
            members
                .filter(|item| {
                    if item.pending_publication.is_some() || !matches!(item.job, Job::Download) {
                        return false;
                    }
                    let active = matches!(
                        item.state,
                        State::Queued | State::Downloading | State::Processing
                    );
                    match operation {
                        GroupControl::Pause => active,
                        GroupControl::Resume => item.state == State::Paused,
                        GroupControl::Cancel => {
                            active || matches!(item.state, State::Paused | State::Failed)
                        }
                    }
                })
                .map(|item| item.id.clone())
                .collect::<Vec<_>>()
        };
        let mut outcome = GroupControlOutcome::default();
        for id in targets {
            let result = match operation {
                GroupControl::Pause => self.pause(&id).await,
                GroupControl::Resume => self.start(id, StartMode::ResumePaused),
                GroupControl::Cancel => self.cancel(&id).await,
            };
            if result.is_ok() {
                outcome.requested += 1;
            } else {
                outcome.failed += 1;
            }
        }
        Ok(outcome)
    }
    pub async fn inspect_conversion(
        &self,
        selected: &SelectedInput,
    ) -> io::Result<qdlp_core::local_media::LocalMediaInfo> {
        self.0
            .conversions
            .as_ref()
            .ok_or_else(|| io::Error::other("conversion_unavailable"))?
            .inspect(selected)
            .await
    }
    pub async fn shutdown(&self) {
        let _ = self.shutdown_checked().await;
    }
    /// Stop workers before committing their pauses together. Journals and cancels
    /// remain immediate; callers can retry a failed final commit without new work.
    pub async fn shutdown_checked(&self) -> io::Result<()> {
        let _shutdown = self.0.shutdown.lock().await;
        self.0.stopping.store(true, Ordering::Release);
        let _batch = StopBatch(&self.0.stopping);
        let controls = self
            .0
            .running
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?
            .values()
            .map(|worker| worker.sender.clone())
            .collect::<Vec<_>>();
        for sender in controls {
            let _ = sender.send(Control::Pause).await;
        }
        for attempt in 0..=100 {
            let stopped = self
                .0
                .running
                .lock()
                .map_err(|_| io::Error::other("queue unavailable"))?
                .is_empty();
            if stopped {
                if self.0.deferred_pause.load(Ordering::Acquire) {
                    let items = self
                        .0
                        .items
                        .lock()
                        .map_err(|_| io::Error::other("history_save_failed"))?;
                    self.0
                        .store
                        .save(&*items)
                        .map_err(|error| io::Error::new(error.kind(), "history_save_failed"))?;
                    self.0.deferred_pause.store(false, Ordering::Release);
                }
                return Ok(());
            }
            if attempt < 100 {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
        }
        Err(io::Error::other("queue_shutdown_busy"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::publish_recorded;
    fn fixture() -> (Queue, PathBuf) {
        let parent = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/test-fixtures");
        fs::create_dir_all(&parent).unwrap();
        let root = loop {
            let root = parent.join(format!(
                "queue-unit-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&root) {
                Ok(()) => break root,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{e}"),
            }
        };
        (
            Queue::open(
                root.join("data"),
                root.join("output"),
                root.join("never-executed.exe"),
                1,
            )
            .unwrap(),
            root,
        )
    }
    fn sample() -> Download {
        Download {
            fresh: false,
            history_hidden: false,
            follow_id: None,
            id: "test-id".into(),
            url: "https://example.test/a".into(),
            title: "T".into(),
            quality: Quality::default(),
            trim: None,
            processing: Default::default(),
            group: None,
            job: Job::Download,
            state: State::Downloading,
            progress: 99.,
            message: None,
            output: None,
            pending_publication: None,
            download_work: None,
        }
    }

    #[cfg(windows)]
    #[test]
    fn opening_history_only_dispatches_the_registered_local_media_file() {
        let (queue, root) = fixture();
        let source = root.join("source");
        fs::write(&source, b"synthetic media").unwrap();
        let output = crate::storage::publish(&source, &queue.0.destination, "Muestra.MP4").unwrap();
        let mut row = sample();
        row.state = State::Done;
        row.output = Some(output.clone());
        *queue.0.items.lock().unwrap() = vec![row];

        queue
            .open_output_with("test-id", |path| {
                assert_eq!(path, output.path);
                assert_eq!(fs::read(path).unwrap(), b"synthetic media");
                assert!(fs::rename(path, root.join("blocked")).is_err());
                Ok(())
            })
            .unwrap();

        let executable =
            crate::storage::publish(&source, &queue.0.destination, "Unsupported.exe").unwrap();
        queue.0.items.lock().unwrap()[0].output = Some(executable);
        assert_eq!(
            queue
                .open_output_with("test-id", |_| panic!(
                    "unsupported suffix reached the shell"
                ))
                .unwrap_err()
                .to_string(),
            "history_output_unsupported"
        );

        fs::write(&source, b"MZ synthetic marker").unwrap();
        let disguised =
            crate::storage::publish(&source, &queue.0.destination, "Wrong.mp4").unwrap();
        queue.0.items.lock().unwrap()[0].output = Some(disguised);
        assert_eq!(
            queue
                .open_output_with("test-id", |_| panic!(
                    "unrecognized content reached the shell"
                ))
                .unwrap_err()
                .to_string(),
            "history_output_unsupported"
        );

        queue.0.items.lock().unwrap()[0].output = Some(output.clone());
        let original = root.join("original");
        fs::rename(&output.path, &original).unwrap();
        fs::copy(&original, &output.path).unwrap();
        assert_eq!(
            queue
                .open_output_with("test-id", |_| panic!("replacement reached the shell"))
                .unwrap_err()
                .to_string(),
            "history_output_unavailable"
        );
        assert!(
            queue
                .open_output_with("missing-id", |_| panic!(
                    "unregistered job reached the shell"
                ))
                .is_err()
        );
        assert_eq!(fs::read(&original).unwrap(), b"synthetic media");
        assert_eq!(fs::read(&output.path).unwrap(), b"synthetic media");
    }

    #[test]
    fn taskbar_progress_averages_running_jobs_and_ignores_history_and_pauses() {
        let (queue, _) = fixture();
        assert_eq!(queue.desktop_activity(), (None, false));
        let states = [
            (State::Queued, 0.0),
            (State::Downloading, 20.0),
            (State::Processing, 60.0),
            (State::Paused, 90.0),
            (State::Done, 100.0),
            (State::Failed, 90.0),
            (State::Canceled, 80.0),
        ];
        *queue.0.items.lock().unwrap() = states
            .into_iter()
            .enumerate()
            .map(|(index, (state, progress))| Download {
                id: format!("taskbar-{index}"),
                state,
                progress,
                ..sample()
            })
            .collect();
        assert_eq!(queue.desktop_activity(), (Some(40.0), true));
        let mut items = queue.0.items.lock().unwrap();
        items[1].state = State::Paused;
        items[2].job = Job::Conversion {
            target: "mp3".into(),
        };
        drop(items);
        assert_eq!(queue.desktop_activity(), (Some(60.0), false));
        let mut items = queue.0.items.lock().unwrap();
        items[2].state = State::Done;
        drop(items);
        assert_eq!(queue.desktop_activity(), (None, false));
    }

    #[cfg(windows)]
    fn committed_copy_fixture(
        journal_pending: bool,
        legacy_work: bool,
    ) -> (PathBuf, PathBuf, OwnedOutput) {
        let (queue, root) = fixture();
        let mut row = sample();
        if legacy_work {
            fs::create_dir(queue.0.stage.join(&row.id)).unwrap();
        }
        let mut work = DownloadWork::prepare(&queue.0.stage, &row.id, None).unwrap();
        let private = queue.0.stage.join(&row.id).join("clip.bin");
        fs::write(&private, b"synthetic media").unwrap();
        let output = publish_recorded_with_source(
            &private,
            &queue.0.destination,
            "clip.bin",
            |publication, identity| {
                work.record("clip.bin".into(), identity, &publication.output);
                row.pending_publication = Some(publication.clone());
                Ok(())
            },
        )
        .unwrap();
        row.download_work = Some(work);
        if !journal_pending {
            row.state = State::Done;
            row.pending_publication = None;
            row.output = Some(output.clone());
        }
        queue.0.store.save(&[row]).unwrap();
        (root, private, output)
    }

    #[cfg(windows)]
    fn reopen_download_fixture(root: &Path) -> io::Result<Queue> {
        Queue::open(
            root.join("data"),
            root.join("output"),
            root.join("never-executed.exe"),
            1,
        )
    }

    #[cfg(windows)]
    #[test]
    fn existing_unregistered_work_never_gains_authority_to_remove_the_private_file() {
        let (root, private, output) = committed_copy_fixture(false, true);
        let queue = reopen_download_fixture(&root).unwrap();
        assert_eq!(queue.items()[0].state, State::Done);
        assert!(queue.cleanup_pending());
        assert!(!queue.quarantined_scratch());
        assert_eq!(fs::read(&private).unwrap(), b"synthetic media");
        assert!(output.strong_matches().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn recovery_never_cleans_a_private_copy_before_saving_completed_history() {
        use std::os::windows::fs::OpenOptionsExt;
        let (root, private, output) = committed_copy_fixture(true, false);
        let partial = private.with_file_name("paused.part");
        let foreign = private.with_file_name("foreign.bin");
        fs::write(&partial, b"retain partial").unwrap();
        fs::write(&foreign, b"unregistered neighbor").unwrap();
        let history = root.join("data/queue.json");
        let before = fs::read(&history).unwrap();
        let locked = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&history)
            .unwrap();
        assert!(reopen_download_fixture(&root).is_err());
        assert_eq!(fs::read(&history).unwrap(), before);
        assert_eq!(fs::read(&private).unwrap(), b"synthetic media");
        drop(locked);
        let queue = reopen_download_fixture(&root).unwrap();
        assert_eq!(queue.items()[0].state, State::Done);
        assert!(queue.items()[0].pending_publication.is_none());
        assert!(!queue.cleanup_pending());
        assert!(!private.exists());
        assert_eq!(fs::read(partial).unwrap(), b"retain partial");
        assert_eq!(fs::read(foreign).unwrap(), b"unregistered neighbor");
        assert!(output.strong_matches().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn changed_private_or_published_content_keeps_the_copy_and_the_completed_state() {
        for change_private in [true, false] {
            let (root, private, output) = committed_copy_fixture(false, false);
            let changed = if change_private {
                &private
            } else {
                &output.path
            };
            fs::write(changed, b"different bytes").unwrap();
            let queue = reopen_download_fixture(&root).unwrap();
            assert!(queue.cleanup_pending());
            assert!(!queue.quarantined_scratch());
            let row = &queue.items()[0];
            assert_eq!(row.state, State::Done);
            assert_eq!(row.message.as_deref(), Some("probe_cleanup_failed"));
            assert_eq!(fs::read(changed).unwrap(), b"different bytes");
            assert!(private.exists());
            drop(queue);
            fs::write(changed, b"synthetic media").unwrap();
            let queue = reopen_download_fixture(&root).unwrap();
            assert!(!queue.cleanup_pending());
            assert!(!private.exists());
            assert!(output.strong_matches().unwrap());
        }
    }

    #[cfg(windows)]
    #[test]
    fn replacement_at_the_private_path_quarantines_only_the_record() {
        let (root, private, output) = committed_copy_fixture(false, false);
        let original = private.with_file_name("original.bin");
        fs::rename(&private, &original).unwrap();
        fs::write(&private, b"synthetic media").unwrap();
        let queue = reopen_download_fixture(&root).unwrap();
        assert!(queue.cleanup_pending());
        assert!(queue.quarantined_scratch());
        assert!(queue.items()[0].work_quarantined());
        assert_eq!(fs::read(&private).unwrap(), b"synthetic media");
        assert_eq!(fs::read(&original).unwrap(), b"synthetic media");
        assert!(output.strong_matches().unwrap());
        drop(queue);
        fs::rename(&private, private.with_file_name("replacement.bin")).unwrap();
        fs::rename(&original, &private).unwrap();
        let queue = reopen_download_fixture(&root).unwrap();
        assert!(queue.quarantined_scratch());
        assert_eq!(fs::read(&private).unwrap(), b"synthetic media");
    }

    #[cfg(windows)]
    #[test]
    fn a_locked_private_copy_stays_pending_until_reopened_after_release() {
        use std::os::windows::fs::OpenOptionsExt;
        let (root, private, output) = committed_copy_fixture(false, false);
        let locked = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&private)
            .unwrap();
        let queue = reopen_download_fixture(&root).unwrap();
        assert_eq!(queue.items()[0].state, State::Done);
        assert!(queue.cleanup_pending());
        assert!(!queue.quarantined_scratch());
        assert!(private.exists());
        drop(queue);
        drop(locked);
        let queue = reopen_download_fixture(&root).unwrap();
        assert!(!queue.cleanup_pending());
        assert!(!private.exists());
        assert!(output.strong_matches().unwrap());
    }
    #[test]
    fn history_visibility_preserves_an_unresolved_publication_journal() {
        let (queue, root) = fixture();
        let mut row = sample();
        row.state = State::Failed;
        row.pending_publication = Some(Publication {
            output: OwnedOutput {
                path: root.join("output/clip.bin"),
                sha256: "0".repeat(64),
                bytes: 1,
                identity: None,
                created_by_app: true,
            },
            staging: root.join("output/private-stage"),
        });
        queue.0.items.lock().unwrap().push(row);
        queue.0.store.save(&queue.items()).unwrap();
        let before = fs::read(root.join("data/queue.json")).unwrap();
        assert_eq!(
            queue
                .set_history_hidden("test-id", true)
                .unwrap_err()
                .to_string(),
            "history_entry_busy"
        );
        assert!(!queue.items()[0].history_hidden);
        assert!(queue.items()[0].pending_publication.is_some());
        assert_eq!(fs::read(root.join("data/queue.json")).unwrap(), before);
        assert!(!root.join("output/clip.bin").exists());
    }
    #[tokio::test]
    async fn cancelling_stopped_work_never_discards_a_pending_publication() {
        let (queue, root) = fixture();
        let source = root.join("synthetic.mp4");
        fs::write(&source, b"synthetic media").unwrap();
        let output = publish_recorded(&source, &root.join("output"), "clip.mp4", |publication| {
            let mut item = sample();
            item.state = State::Failed;
            item.pending_publication = Some(publication.clone());
            queue.0.items.lock().unwrap().push(item);
            queue.0.store.save(&queue.items())
        })
        .unwrap();
        assert_eq!(
            queue.cancel("test-id").await.unwrap_err().to_string(),
            "publication_pending"
        );
        assert_eq!(queue.items()[0].state, State::Failed);
        assert!(queue.items()[0].pending_publication.is_some());
        assert!(output.strong_matches().unwrap());
        queue.resume("test-id").unwrap();
        assert_eq!(queue.items()[0].state, State::Done);
        assert!(queue.items()[0].pending_publication.is_none());
        assert_eq!(queue.items()[0].output.as_ref().unwrap().path, output.path);
    }
    #[tokio::test]
    async fn queued_and_progress_events_carry_only_the_changed_item() {
        let (mut queue, _) = fixture();
        fs::write(&queue.0.engine, b"not executed").unwrap();
        Arc::get_mut(&mut queue.0).unwrap().space = Arc::new(|_| qdlp_core::gate::Space::Enough);
        let held = queue.0.slots.try_acquire().unwrap();
        let mut events = queue.subscribe();
        let id = queue
            .enqueue("https://example.test/a", Quality::default())
            .unwrap();
        let event = events.try_recv().unwrap();
        assert_eq!(event.item.id, id);
        assert_eq!(event.item.state, State::Queued);
        assert_eq!(event.sequence, 1);
        queue
            .change(&id, |item| item.progress = 25., false)
            .unwrap();
        let event = events.try_recv().unwrap();
        assert_eq!(event.item.id, id);
        assert_eq!(event.item.progress, 25.);
        assert_eq!(event.sequence, 2);
        assert_eq!(queue.snapshot().sequence, event.sequence);
        queue.shutdown().await;
        drop(held);
    }
    #[tokio::test]
    async fn unknown_or_low_space_does_not_enter_the_queue_or_launch_a_process() {
        for (status, key) in [
            (qdlp_core::gate::Space::Unknown, "space_unknown"),
            (qdlp_core::gate::Space::Low, "errSpace"),
        ] {
            let (mut queue, _) = fixture();
            fs::write(&queue.0.engine, b"not executed").unwrap();
            Arc::get_mut(&mut queue.0).unwrap().space = Arc::new(move |_| status);
            assert_eq!(
                queue
                    .enqueue("https://example.test/a", Quality::default())
                    .unwrap_err()
                    .to_string(),
                key
            );
            assert!(queue.items().is_empty());
            assert!(queue.0.store.load::<Vec<Download>>().unwrap().is_none());
            assert!(queue.0.running.lock().unwrap().is_empty());
        }
    }
    #[tokio::test]
    async fn retry_recovers_a_published_file_before_starting_another_download() {
        let (queue, root) = fixture();
        let source = root.join("source.mp4");
        fs::write(&source, b"synthetic media").unwrap();
        let output = publish_recorded(&source, &root.join("output"), "clip.mp4", |publication| {
            let mut row = sample();
            row.pending_publication = Some(publication.clone());
            let mut rows = queue.0.items.lock().unwrap();
            rows.push(row);
            queue.0.store.save(&*rows)
        })
        .unwrap();
        queue.0.items.lock().unwrap()[0].state = State::Failed;
        queue.resume("test-id").unwrap();
        let rows = queue.items();
        assert_eq!(rows[0].state, State::Done);
        assert_eq!(rows[0].output.as_ref().unwrap().path, output.path);
        assert!(rows[0].pending_publication.is_none());
        assert!(queue.0.running.lock().unwrap().is_empty());
        assert_eq!(fs::read_dir(root.join("output")).unwrap().count(), 1);
        assert_eq!(
            queue
                .0
                .store
                .load::<Vec<Download>>()
                .unwrap()
                .unwrap()
                .value[0]
                .state,
            State::Done
        );
    }
    #[tokio::test]
    async fn space_is_checked_again_after_waiting_and_both_volumes_must_be_known() {
        use qdlp_core::gate::Space;
        let (mut queue, _) = fixture();
        fs::write(&queue.0.engine, b"not executed").unwrap();
        let low = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = low.clone();
        Arc::get_mut(&mut queue.0).unwrap().space = Arc::new(move |_| {
            if flag.load(Ordering::Relaxed) {
                Space::Low
            } else {
                Space::Enough
            }
        });
        let held = queue.0.slots.try_acquire().unwrap();
        let id = queue
            .enqueue("https://example.test/a", Quality::default())
            .unwrap();
        low.store(true, Ordering::Relaxed);
        drop(held);
        for _ in 0..100 {
            if queue.items()[0].state == State::Failed {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert_eq!(queue.items()[0].id, id);
        assert_eq!(queue.items()[0].state, State::Failed);
        assert_eq!(queue.items()[0].message.as_deref(), Some("errSpace"));
        queue.shutdown().await;
        let (mut queue, _) = fixture();
        fs::write(&queue.0.engine, b"not executed").unwrap();
        Arc::get_mut(&mut queue.0).unwrap().space = Arc::new(|path| {
            if path.ends_with("work") {
                Space::Unknown
            } else {
                Space::Enough
            }
        });
        assert_eq!(
            queue
                .enqueue("https://example.test/a", Quality::default())
                .unwrap_err()
                .to_string(),
            "space_unknown"
        );
        assert!(queue.items().is_empty());
    }
    #[cfg(windows)]
    #[test]
    fn failure_to_save_failure_is_visible_while_preserving_the_last_committed_journal() {
        use std::os::windows::fs::OpenOptionsExt;
        let (queue, root) = fixture();
        queue.0.items.lock().unwrap().push(sample());
        queue.0.store.save(&queue.items()).unwrap();
        let mut events = queue.subscribe();
        let locked = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(root.join("data/queue.json"))
            .unwrap();
        queue.report_failure("test-id", &io::Error::other("synthetic failure"));
        assert_eq!(queue.items()[0].state, State::Failed);
        assert_eq!(
            queue.items()[0].message.as_deref(),
            Some("history_save_failed")
        );
        assert_eq!(events.try_recv().unwrap().item.state, State::Failed);
        drop(locked);
        assert_eq!(
            queue
                .0
                .store
                .load::<Vec<Download>>()
                .unwrap()
                .unwrap()
                .value[0]
                .state,
            State::Downloading
        );
        let reopened = Queue::open(
            root.join("data"),
            root.join("output"),
            root.join("never-executed.exe"),
            1,
        )
        .unwrap();
        assert_eq!(reopened.items()[0].state, State::Paused);
    }
}
