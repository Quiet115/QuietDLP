use crate::{
    conversion::{ConversionService, SelectedInput, validate_slideshow_request},
    download_work::DownloadWork,
    engines::{DownloadExecutable, EngineManager},
    gallery::PhotoAsset,
    gate::{Gate, Permit},
    probe::GallerySelection,
    process::ManagedProcess,
    storage::{
        AtomicStore, ChapterOutputs, OwnedOutput, Publication, publish_recorded_with_source,
        recover_publication,
    },
};
use qdlp_core::{
    input::web_url,
    media::{Kind, Quality, TrimRange},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};
use tokio::sync::{broadcast, mpsc, watch};

pub(crate) const MAX_GROUP_ENTRIES: usize = 1_000;
const SUBTITLE_SELECTION_PREFIX: &str = "qdlp-subtitles:";

fn subtitle_selection_omits_tracks(line: &str, expected: usize) -> bool {
    line.strip_prefix(SUBTITLE_SELECTION_PREFIX)
        .is_some_and(|selected| {
            selected.len() == expected
                && selected.bytes().all(|flag| matches!(flag, b'0' | b'1'))
                && selected.contains('0')
        })
}

#[cfg(windows)]
#[derive(Debug)]
pub struct GallerySlideshowInputs {
    pub photos: Vec<SelectedInput>,
    pub original_audio: Option<SelectedInput>,
}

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

#[cfg(windows)]
pub(crate) struct PhoneJob {
    pub state: State,
    pub progress: Option<u8>,
    pub error: Option<&'static str>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Job {
    #[default]
    Download,
    Photo {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        asset: Option<PhotoAsset>,
    },
    Imported {
        source_id: String,
    },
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
        matches!(self, Self::Conversion { .. } | Self::Slideshow { .. })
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
pub(crate) struct FollowPhotoReceipt {
    pub source: String,
    pub identity: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address_mark: Option<String>,
}

impl FollowPhotoReceipt {
    fn valid(&self) -> bool {
        self.source.len() <= 8192
            && web_url(&self.source).as_deref() == Some(self.source.as_str())
            && crate::gallery::valid_gallery_identity(&self.identity)
            && self
                .address_mark
                .as_deref()
                .is_none_or(crate::following::valid_photo_mark)
    }
}

/// A row is keyed by photo identity when known, otherwise by address. The optional mark
/// lets older pending rows without an identity match a photo receipt during recovery.
pub type FollowNewEntries = BTreeMap<String, Option<String>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Download {
    #[serde(default)]
    pub fresh: bool,
    #[serde(default)]
    pub follow_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    follow_photo: Option<FollowPhotoReceipt>,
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
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub subtitles_missing: bool,
    pub output: Option<OwnedOutput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chapters: Option<ChapterOutputs>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recycled_output: Option<RecycledOutput>,
    #[serde(default)]
    pub pending_publication: Option<Publication>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    download_work: Option<DownloadWork>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    phone_finished_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    phone_approved_url: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    use_site_session: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecycledOutput {
    InProgress,
    Recycled,
    Review,
}

struct PhoneQueueOrigin<'a> {
    id: &'a str,
    private_destination_approved: bool,
}

impl Download {
    fn follow_key(&self) -> &str {
        self.follow_photo
            .as_ref()
            .map_or(&self.url, |photo| photo.identity.as_str())
    }

    fn source_url(&self) -> &str {
        self.follow_photo
            .as_ref()
            .map_or(&self.url, |photo| photo.source.as_str())
    }

    fn follow_address_mark(&self) -> Option<&str> {
        self.follow_photo.as_ref()?.address_mark.as_deref()
    }

    fn same_follow_address(&self, other: &Self) -> bool {
        use crate::following::photo_mark;
        if self.follow_photo.is_some() && other.follow_photo.is_some() {
            return false;
        }
        match (self.follow_address_mark(), other.follow_address_mark()) {
            (Some(_), Some(_)) => false,
            (Some(mark), None) => mark == photo_mark(&other.url),
            (None, Some(mark)) => mark == photo_mark(&self.url),
            (None, None) => self.url == other.url,
        }
    }

    fn is_missing_follow_photo(&self) -> bool {
        self.state == State::Failed
            && self.follow_photo.is_some()
            && matches!(self.job, Job::Photo { asset: None })
    }

    fn is_fresh(&self) -> bool {
        self.fresh && !self.is_missing_follow_photo()
    }

    #[cfg(windows)]
    fn is_original_audio(&self) -> bool {
        matches!(self.job, Job::Download)
            && self.trim.is_none()
            && self.quality.kind == Kind::Audio
            && self.quality.audio_format == "best"
            && self.quality.audio_bitrate == 0
    }

    fn update_phone_finish_time(&mut self) -> bool {
        if !self.id.starts_with("phone-") {
            return false;
        }
        let old = self.phone_finished_at;
        if matches!(self.state, State::Done | State::Failed | State::Canceled) {
            self.phone_finished_at.get_or_insert_with(|| {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs()
            });
        } else {
            self.phone_finished_at = None;
        }
        old != self.phone_finished_at
    }

    fn profile_record(&self) -> Option<qdlp_core::history::HistoryItem> {
        use qdlp_core::history::{HistoryItem, HistoryState};
        let state = match self.state {
            State::Done => HistoryState::Done,
            State::Failed => HistoryState::Failed,
            State::Canceled => HistoryState::Canceled,
            _ => return None,
        };
        if self.pending_publication.is_some() {
            return None;
        }
        let address = if self.job.is_local() {
            "quietdlp-convert:"
        } else {
            self.source_url()
        };
        let source_id = match &self.job {
            Job::Imported { source_id } => source_id,
            _ => &self.id,
        };
        let mut record = HistoryItem::new(
            source_id.clone(),
            address,
            self.title.clone(),
            self.quality.clone(),
            state,
        );
        record.details.photo_video = matches!(self.job, Job::Slideshow { .. });
        record.details.trim = self.trim;
        record.details.subs = self.processing.subtitles.clone();
        record.details.cover = self.processing.cover;
        record.details.sponsor = self.processing.sponsor.clone();
        if self.processing.split_chapters {
            record.details.chapters = "split".into();
        } else if self.processing.embed_chapters {
            record.details.chapters = "embed".into();
        }
        if let Some(group) = &self.group {
            record.details.group_id = Some(group.id.clone());
            record.details.group_title = Some(group.title.clone());
            record.details.group_index = i32::try_from(group.index).unwrap_or_default();
        }
        record.details.follow_id = self.follow_id.clone();
        record.details.fresh = self.is_fresh();
        Some(record)
    }

    fn remove_photo_address(&mut self) {
        if let Job::Photo { asset } = &mut self.job {
            *asset = None;
        }
    }

    fn finish_publication(&mut self, output: OwnedOutput, chapters: Option<ChapterOutputs>) {
        self.state = State::Done;
        self.remove_photo_address();
        self.progress = 100.0;
        let title = if chapters.is_some() {
            output.path.parent().and_then(Path::file_name)
        } else {
            output.path.file_name()
        };
        self.title = title.unwrap_or_default().to_string_lossy().into_owned();
        self.message = output.warning_key().map(str::to_owned).or_else(|| {
            (chapters.is_none() && self.processing.split_chapters)
                .then(|| "chapters_unavailable".into())
        });
        self.output = Some(output);
        self.chapters = chapters;
        self.pending_publication = None;
    }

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
        if work
            .clean(stage, &self.id, output, self.chapters.as_ref())
            .is_err()
        {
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
    #[serde(skip)]
    pub(crate) missing_follow_photos: Vec<usize>,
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

#[derive(Clone, Serialize)]
pub struct QueueChangeUi {
    pub sequence: u64,
    pub item: DownloadUi,
}

#[derive(Clone, Serialize)]
pub struct QueueSnapshotUi {
    pub sequence: u64,
    pub items: Vec<DownloadUi>,
}

#[derive(Clone, Serialize)]
pub struct DownloadUi {
    pub id: String,
    pub url: String,
    pub title: String,
    pub quality: Quality,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trim: Option<TrimRange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processing: Option<qdlp_core::options::DownloadOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<DownloadGroup>,
    pub job: Job,
    pub state: State,
    pub progress: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub subtitles_missing: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub fresh: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow_id: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub history_hidden: bool,
    pub output: Option<OutputUi>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub chapter_files: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recycled_output: Option<RecycledOutput>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub pending_publication: bool,
}

#[derive(Clone, Serialize)]
pub struct OutputUi {
    pub created_by_app: bool,
}

impl From<&Download> for DownloadUi {
    fn from(row: &Download) -> Self {
        let chapter_files = row
            .chapters
            .as_ref()
            .filter(|_| row.state == State::Done && row.pending_publication.is_none())
            .map(|chapters| {
                row.output
                    .iter()
                    .chain(&chapters.additional)
                    .filter_map(|output| output.path.file_name()?.to_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        Self {
            id: row.id.clone(),
            url: row.source_url().to_owned(),
            title: row.title.clone(),
            quality: row.quality.clone(),
            trim: row.trim,
            processing: (row.processing != qdlp_core::options::DownloadOptions::default())
                .then(|| row.processing.clone()),
            group: row.group.clone(),
            job: match &row.job {
                Job::Photo { .. } => Job::Photo { asset: None },
                job => job.clone(),
            },
            state: row.state.clone(),
            progress: row.progress,
            message: row.message.clone(),
            subtitles_missing: row.subtitles_missing,
            fresh: row.is_fresh(),
            follow_id: row.follow_id.clone(),
            history_hidden: row.history_hidden,
            output: row
                .output
                .as_ref()
                .filter(|_| row.recycled_output.is_none() && row.chapters.is_none())
                .map(|output| OutputUi {
                    created_by_app: output.created_by_app,
                }),
            chapter_files,
            recycled_output: row.recycled_output,
            pending_publication: row.pending_publication.is_some(),
        }
    }
}

impl From<Download> for DownloadUi {
    fn from(row: Download) -> Self {
        Self::from(&row)
    }
}

impl QueueChange {
    pub fn for_ui(self) -> QueueChangeUi {
        QueueChangeUi {
            sequence: self.sequence,
            item: self.item.into(),
        }
    }
}
impl QueueSnapshot {
    pub fn for_ui(self) -> QueueSnapshotUi {
        QueueSnapshotUi {
            sequence: self.sequence,
            items: self.items.iter().map(Into::into).collect(),
        }
    }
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
    site_sessions: Option<Arc<crate::sessions::SessionStore>>,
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
    #[cfg(windows)]
    recycling: Mutex<()>,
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
    pub fn merge_profile_history(
        &self,
        records: &[qdlp_core::history::HistoryItem],
    ) -> io::Result<usize> {
        use qdlp_core::history::HistoryState;
        use sha2::{Digest, Sha256};
        let mut items = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        let mut known: std::collections::HashSet<_> =
            items.iter().map(|row| row.id.clone()).collect();
        let mut added = Vec::new();
        for record in records {
            if !qdlp_core::follow::safe_id(&record.id) {
                return Err(io::Error::other("invalid history identity"));
            }
            let state = match record.state {
                HistoryState::Done => State::Done,
                HistoryState::Canceled => State::Canceled,
                _ => State::Failed,
            };
            let url = if record.is_conversion() {
                "quietdlp-convert:".into()
            } else {
                web_url(&record.url).ok_or_else(|| io::Error::other("invalid_url"))?
            };
            let hash = format!("{:x}", Sha256::digest(record.id.as_bytes()));
            let id = format!("import-{}", &hash[..56]);
            if known.contains(&record.id) || !known.insert(id.clone()) {
                continue;
            }
            let title: String = record
                .title
                .chars()
                .filter(|character| !character.is_control())
                .take(500)
                .collect();
            let title = if title.trim().is_empty() {
                url.clone()
            } else {
                title
            };
            added.push(Download {
                id,
                url,
                title,
                quality: record.quality.clone(),
                state,
                progress: f64::from(record.progress),
                message: None,
                subtitles_missing: false,
                output: None,
                chapters: None,
                fresh: false,
                follow_id: None,
                follow_photo: None,
                history_hidden: false,
                recycled_output: None,
                trim: record.details.trim,
                processing: qdlp_core::options::DownloadOptions {
                    cover: record.details.cover,
                    subtitles: record.details.subs.clone(),
                    sponsor: record.details.sponsor.clone(),
                    embed_chapters: record.details.chapters == "embed",
                    split_chapters: record.details.chapters == "split",
                    ..Default::default()
                },
                group: None,
                job: Job::Imported {
                    source_id: record.id.clone(),
                },
                pending_publication: None,
                download_work: None,
                phone_finished_at: None,
                phone_approved_url: None,
                use_site_session: false,
            });
        }
        let count = added.len();
        if count != 0 {
            let mut next = items.clone();
            next.extend(added);
            self.0.store.save(&next)?;
            *items = next;
        }
        Ok(count)
    }

    pub fn profile_history(&self) -> io::Result<Vec<qdlp_core::history::HistoryItem>> {
        Ok(self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?
            .iter()
            .filter_map(Download::profile_record)
            .collect())
    }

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
            if let Job::Imported { source_id } = &item.job {
                if !qdlp_core::follow::safe_id(source_id)
                    || !matches!(item.state, State::Done | State::Failed | State::Canceled)
                    || item.output.is_some()
                    || item.pending_publication.is_some()
                    || item.download_work.is_some()
                    || item.follow_id.is_some()
                    || item.group.is_some()
                {
                    return Err(io::Error::other("invalid imported history record"));
                }
                continue;
            }
            if let Some(page_id) = item.follow_id.as_deref()
                && (!match &item.job {
                    Job::Download => item.follow_photo.is_none(),
                    Job::Photo { asset } => {
                        item.quality.kind == Kind::Photo
                            && match (&item.follow_photo, asset) {
                                (Some(receipt), Some(photo)) => {
                                    receipt.valid() && photo.is_allowed_from(&receipt.source)
                                }
                                (Some(receipt), None) => {
                                    receipt.valid()
                                        && (item.state == State::Done
                                            || (item.state == State::Failed
                                                && item.message.as_deref()
                                                    == Some("follow_photo_missing")))
                                }
                                (None, Some(photo)) => photo.address == item.url,
                                (None, None) => item.state == State::Done,
                            }
                    }
                    _ => false,
                } || item
                    .group
                    .as_ref()
                    .is_none_or(|group| group.id != format!("follow-{page_id}"))
                    || web_url(&item.url).as_deref() != Some(item.url.as_str())
                    || (item.follow_address_mark().is_some() && item.url != item.source_url())
                    || !follow_receipts.insert((page_id.to_owned(), item.follow_key().to_owned())))
            {
                return Err(io::Error::other("invalid_follow_receipt"));
            }
            if item.follow_id.is_none() && item.follow_photo.is_some() {
                return Err(io::Error::other("invalid_follow_receipt"));
            }
            let work = canonical_stage.join(&item.id);
            match fs::symlink_metadata(&work) {
                Ok(metadata) if crate::storage::valid_directory(&work, &metadata)? => {
                    for leaf in [".engine-temp", ".chapter-work"] {
                        let cache = work.join(leaf);
                        match fs::symlink_metadata(&cache) {
                            Ok(metadata) if crate::storage::valid_directory(&cache, &metadata)? => {
                                match crate::scratch::ScratchPool::open(cache) {
                                    Ok(pool) => {
                                        cleanup_pending |= pool.cleanup_pending();
                                        quarantined_scratch |= pool.quarantined();
                                    }
                                    Err(_) => cleanup_pending = true,
                                }
                            }
                            Ok(_) => quarantined_scratch = true,
                            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                            Err(_) => cleanup_pending = true,
                        }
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
                let recovered = match recover_publication(&publication, &destination) {
                    Ok(result) => result,
                    Err(_) if publication.is_set() => {
                        item.pending_publication = Some(publication);
                        item.state = State::Paused;
                        item.message = Some("publication_review_required".into());
                        continue;
                    }
                    Err(error) => return Err(error),
                };
                if let Some(output) = recovered {
                    item.finish_publication(output, publication.chapters());
                } else {
                    item.state = State::Paused;
                    item.message = Some("interrupted".into());
                }
            }
            if item.recycled_output == Some(RecycledOutput::InProgress) {
                item.recycled_output = Some(RecycledOutput::Review);
                changed = true;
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
            changed |= item.update_phone_finish_time();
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
            site_sessions: None,
            running: Mutex::new(HashMap::new()),
            slots: Gate::new(parallel),
            conversions: None,
            inputs: Mutex::new(HashMap::new()),
            space: Arc::new(crate::space::status),
            #[cfg(windows)]
            recycling: Mutex::new(()),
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
    pub fn with_site_sessions(
        mut self,
        sessions: Arc<crate::sessions::SessionStore>,
    ) -> io::Result<Self> {
        let inner =
            Arc::get_mut(&mut self.0).ok_or_else(|| io::Error::other("queue already shared"))?;
        inner.site_sessions = Some(sessions);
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
            downloading |= !item.job.is_local();
            active += 1;
        }
        ((active > 0).then(|| total / f64::from(active)), downloading)
    }

    /// Read-only lookup for copying a completed path. Ownership-sensitive file
    /// operations require their own retained handle and strong identity checks.
    pub fn verified_output_path(&self, id: &str) -> io::Result<PathBuf> {
        let output = self.owned_completed_output(id, None)?;
        if !output.matches()? {
            return Err(io::Error::other("history_output_unavailable"));
        }
        Ok(output.path)
    }

    fn owned_completed_output(
        &self,
        id: &str,
        recycled: Option<RecycledOutput>,
    ) -> io::Result<OwnedOutput> {
        self.0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?
            .iter()
            .find(|item| {
                item.id == id
                    && item.state == State::Done
                    && item.pending_publication.is_none()
                    && item.recycled_output == recycled
                    && item.chapters.is_none()
                    && !matches!(item.job, Job::Imported { .. })
            })
            .and_then(|item| item.output.as_ref())
            .filter(|output| output.created_by_app)
            .cloned()
            .ok_or_else(|| io::Error::other("history_output_unavailable"))
    }

    /// Read grants for a complete gallery in source order and its original song,
    /// when a completed original audio download exists for the exact same link.
    #[cfg(windows)]
    pub fn gallery_slideshow_inputs(&self, id: &str) -> io::Result<GallerySlideshowInputs> {
        use crate::conversion::SLIDESHOW_MAX_INPUT_BYTES;

        let unavailable = || io::Error::other("history_output_unavailable");
        let (mut outputs, original_audio) = {
            let items = self.0.items.lock().map_err(|_| unavailable())?;
            let photo = items
                .iter()
                .find(|item| item.id == id && matches!(item.job, Job::Photo { .. }))
                .ok_or_else(unavailable)?;
            let group = photo.group.as_ref().ok_or_else(unavailable)?;
            let members = items.iter().filter_map(|item| {
                let member = item.group.as_ref()?;
                (member.id == group.id).then_some((member.index, item))
            });
            let mut outputs = Vec::new();
            for (index, item) in members {
                if item.url == photo.url && item.is_original_audio() {
                    continue;
                }
                validate_slideshow_request(outputs.len() + 1, 0)?;
                let output = item
                    .output
                    .as_ref()
                    .filter(|output| {
                        output.created_by_app
                            && item.state == State::Done
                            && item.pending_publication.is_none()
                            && item.recycled_output.is_none()
                            && matches!(item.job, Job::Photo { .. })
                            && item.url == photo.url
                    })
                    .ok_or_else(unavailable)?;
                outputs.push((index, output.clone()));
            }
            let original_audio = items
                .iter()
                .find_map(|item| {
                    if item.url != photo.url
                        || item.state != State::Done
                        || item.history_hidden
                        || item.pending_publication.is_some()
                        || item.recycled_output.is_some()
                        || !item.is_original_audio()
                    {
                        return None;
                    }
                    item.output.as_ref().filter(|output| output.created_by_app)
                })
                .cloned();
            (outputs, original_audio)
        };
        outputs.sort_unstable_by_key(|(index, _)| *index);
        if outputs
            .iter()
            .enumerate()
            .any(|(index, (recorded, _))| usize::try_from(*recorded).ok() != Some(index))
        {
            return Err(unavailable());
        }
        let bytes = outputs.iter().fold(0u64, |total, (_, output)| {
            total.saturating_add(output.bytes)
        });
        if bytes > SLIDESHOW_MAX_INPUT_BYTES {
            return Err(io::Error::other("slideshow_inputs_too_large"));
        }
        let photos = outputs
            .into_iter()
            .map(|(_, output)| SelectedInput::from_published_photo(output))
            .collect::<io::Result<_>>()?;
        let original_audio = original_audio
            .filter(|output| output.bytes <= SLIDESHOW_MAX_INPUT_BYTES - bytes)
            .and_then(|output| SelectedInput::from_published_audio(output).ok());
        Ok(GallerySlideshowInputs {
            photos,
            original_audio,
        })
    }

    #[cfg(windows)]
    pub fn reveal_output_file(&self, id: &str) -> io::Result<()> {
        self.with_verified_output_file(id, None, |path, _| crate::explorer::select_file(path))
    }

    #[cfg(windows)]
    pub fn open_chapter_folder(&self, id: &str) -> io::Result<()> {
        self.with_chapter_folder(id, crate::explorer::open_chapter_folder)
    }

    #[cfg(windows)]
    fn with_chapter_folder(
        &self,
        id: &str,
        open: impl FnOnce(&Path) -> io::Result<()>,
    ) -> io::Result<()> {
        let unavailable = || io::Error::other("history_output_unavailable");
        let (output, chapters) = {
            let items = self.0.items.lock().map_err(|_| unavailable())?;
            let row = items
                .iter()
                .find(|row| {
                    row.id == id
                        && row.state == State::Done
                        && row.pending_publication.is_none()
                        && matches!(row.job, Job::Download)
                })
                .ok_or_else(unavailable)?;
            (
                row.output.clone().ok_or_else(unavailable)?,
                row.chapters.clone().ok_or_else(unavailable)?,
            )
        };
        let folder = output.path.parent().ok_or_else(unavailable)?;
        let destination = self
            .0
            .destination
            .canonicalize()
            .map_err(|_| unavailable())?;
        if folder.parent() != Some(destination.as_path()) || chapters.additional.is_empty() {
            return Err(unavailable());
        }
        let _root = crate::storage::lock_directory(&destination).map_err(|_| unavailable())?;
        let opened = crate::storage::lock_directory(folder).map_err(|_| unavailable())?;
        if !crate::storage::handle_identity(&opened)?
            .is_some_and(|current| chapters.folder.same_file(&current))
        {
            return Err(unavailable());
        }
        open(folder).map_err(|_| io::Error::other("chapter_folder_open_failed"))
    }

    #[cfg(windows)]
    pub fn open_output_file(&self, id: &str) -> io::Result<()> {
        self.open_output_with(id, crate::explorer::open_media_file)
    }

    #[cfg(windows)]
    pub fn recycle_output_file(&self, id: &str) -> io::Result<()> {
        self.recycle_output_with(id, crate::explorer::recycle_file)
    }

    #[cfg(windows)]
    pub fn verify_restored_output(&self, id: &str) -> io::Result<()> {
        let unavailable = || io::Error::other("history_output_restore_unconfirmed");
        let _operation = self.0.recycling.try_lock().map_err(|_| unavailable())?;
        self.with_verified_output_file(id, Some(RecycledOutput::Recycled), |_, _| {
            self.change(id, |item| item.recycled_output = None, true)
                .map_err(|_| io::Error::other("history_output_restore_save_failed"))
        })
        .map_err(|error| match error.to_string().as_str() {
            "history_output_restore_save_failed" => error,
            _ => unavailable(),
        })
    }

    #[cfg(windows)]
    fn recycle_output_with(
        &self,
        id: &str,
        recycle: impl FnOnce(&Path) -> io::Result<Option<crate::storage::FileIdentity>>,
    ) -> io::Result<()> {
        let unavailable = || io::Error::other("history_output_unavailable");
        let review = || io::Error::other("history_output_recycle_review");
        let _operation = self.0.recycling.try_lock().map_err(|_| unavailable())?;
        let output = self.owned_completed_output(id, None)?;
        let parent = output.path.parent().ok_or_else(unavailable)?;
        let _directory = crate::storage::lock_directory(parent).map_err(|_| unavailable())?;
        let file = output
            .open_recycle_match()
            .map_err(|_| unavailable())?
            .ok_or_else(unavailable)?;
        let original = crate::storage::handle_identity(&file)
            .map_err(|_| unavailable())?
            .ok_or_else(unavailable)?;
        self.change(
            id,
            |item| item.recycled_output = Some(RecycledOutput::InProgress),
            true,
        )?;
        let path_still_matches = || {
            crate::storage::identity(&output.path)
                .is_ok_and(|current| current.is_some_and(|current| original.same_file(&current)))
        };
        if !path_still_matches() {
            self.change(id, |item| item.recycled_output = None, true)
                .map_err(|_| review())?;
            return Err(unavailable());
        }
        let result = recycle(&output.path);
        let (state, outcome) = match result {
            Ok(Some(moved)) if original.same_file(&moved) => {
                (Some(RecycledOutput::Recycled), Ok(()))
            }
            Err(error) if path_still_matches() => (None, Err(error)),
            _ => (Some(RecycledOutput::Review), Err(review())),
        };
        if self
            .change(id, |item| item.recycled_output = state, true)
            .is_err()
        {
            // The durable in-progress record will become Review on reopen.
            let _ = self.change(
                id,
                |item| item.recycled_output = Some(RecycledOutput::Review),
                false,
            );
            return Err(review());
        }
        drop(file);
        outcome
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
        self.with_verified_output_file(id, None, |path, mut file| {
            let local = matches!(
                path.components().next(),
                Some(Component::Prefix(prefix))
                    if matches!(prefix.kind(), Prefix::VerbatimDisk(_) | Prefix::Disk(_))
            );
            let media = path
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|ext| {
                    let extension = ext.to_ascii_lowercase();
                    matches!(
                        extension.as_str(),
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
                    ) || crate::gallery::is_photo_extension(&extension)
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
        recycled: Option<RecycledOutput>,
        use_file: impl FnOnce(&Path, &fs::File) -> io::Result<()>,
    ) -> io::Result<()> {
        let unavailable = || io::Error::other("history_output_unavailable");
        let output = self.owned_completed_output(id, recycled)?;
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

    pub fn follow_new_entries(&self) -> io::Result<BTreeMap<String, FollowNewEntries>> {
        let items = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        let mut entries = BTreeMap::<String, FollowNewEntries>::new();
        for item in items.iter().filter(|item| item.is_fresh()) {
            if let Some(id) = &item.follow_id {
                let mark = item.follow_photo.as_ref().map(|receipt| {
                    receipt
                        .address_mark
                        .clone()
                        .unwrap_or_else(|| crate::following::photo_mark(&item.url))
                });
                entries
                    .entry(id.clone())
                    .or_default()
                    .insert(item.follow_key().to_owned(), mark);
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

    pub(crate) fn missing_follow_photo_identities(
        &self,
    ) -> io::Result<BTreeMap<String, BTreeSet<String>>> {
        let items = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        let mut missing = BTreeMap::<_, BTreeSet<_>>::new();
        for row in items.iter().filter(|row| row.is_missing_follow_photo()) {
            if let (Some(page), Some(photo)) = (&row.follow_id, &row.follow_photo) {
                missing
                    .entry(page.clone())
                    .or_default()
                    .insert(photo.identity.clone());
            }
        }
        Ok(missing)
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
            if item.is_fresh()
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
        self.find_download_duplicate(sources, false)
    }

    #[cfg(windows)]
    pub(crate) fn phone_link_duplicate(&self, url: &str, kind: Kind) -> io::Result<bool> {
        self.find_download_duplicate(&[(url.into(), kind)], true)
            .map(|duplicate| duplicate.is_some())
    }

    fn find_download_duplicate(
        &self,
        sources: &[(String, Kind)],
        include_paused: bool,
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
                    (matches!(
                        row.state,
                        State::Queued | State::Downloading | State::Processing | State::Done
                    ) || (include_paused && row.state == State::Paused))
                        && matches!(row.job, Job::Download)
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
                    ) || (include_paused && row.state == State::Paused);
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
    pub fn snapshot_ui(&self) -> QueueSnapshotUi {
        let items = self.0.items.lock().unwrap_or_else(|e| e.into_inner());
        QueueSnapshotUi {
            items: items.iter().map(Into::into).collect(),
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
            next[index].update_phone_finish_time();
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
        self.enqueue_configured_with_id(url, quality, trim, processing, None, false)
    }

    /// Direct requests from the PC can use the private browser session for this origin.
    #[cfg(windows)]
    pub fn enqueue_from_pc(
        &self,
        url: &str,
        quality: Quality,
        trim: Option<TrimRange>,
        processing: qdlp_core::options::DownloadOptions,
    ) -> io::Result<String> {
        let use_site_session = match (&self.0.site_sessions, crate::sessions::session_site(url)) {
            (Some(sessions), Some(site)) => !sessions.browser_cookies_for_site(&site)?.is_empty(),
            _ => false,
        };
        if use_site_session {
            if processing.proxy.is_some() {
                return Err(io::Error::other("session_proxy_conflict"));
            }
            if trim.is_some() || processing.sponsor.is_some() {
                return Err(io::Error::other("session_download_options"));
            }
        }
        self.enqueue_configured_with_id(url, quality, trim, processing, None, use_site_session)
    }

    #[cfg(windows)]
    pub(crate) fn enqueue_phone_link(
        &self,
        id: &str,
        url: &str,
        quality: Quality,
        processing: qdlp_core::options::DownloadOptions,
        private_destination_approved: bool,
    ) -> io::Result<String> {
        self.enqueue_configured_with_id(
            url,
            quality,
            None,
            processing,
            Some(PhoneQueueOrigin {
                id,
                private_destination_approved,
            }),
            false,
        )
    }

    #[cfg(windows)]
    pub(crate) fn phone_job(&self, id: &str) -> io::Result<Option<PhoneJob>> {
        let items = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        Ok(items.iter().find(|item| item.id == id).map(|item| {
            let progress = item
                .progress
                .is_finite()
                .then(|| item.progress.clamp(0.0, 100.0).round() as u8);
            let error = (item.state == State::Failed).then(|| phone_error(item.message.as_deref()));
            PhoneJob {
                state: item.state.clone(),
                progress,
                error,
            }
        }))
    }

    #[cfg(windows)]
    pub(crate) fn finished_phone_jobs(&self) -> io::Result<HashMap<String, u64>> {
        let items = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        Ok(items
            .iter()
            .filter_map(|item| {
                item.phone_finished_at
                    .map(|finished| (item.id.clone(), finished))
            })
            .collect())
    }

    #[cfg(windows)]
    pub(crate) fn unsettled_phone_job_ids(&self) -> io::Result<Vec<String>> {
        let items = self
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?;
        Ok(items
            .iter()
            .filter(|item| {
                matches!(item.job, Job::Download)
                    && item.id.strip_prefix("phone-").is_some_and(|value| {
                        value.len() == 43
                            && value.bytes().all(|byte| {
                                byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')
                            })
                    })
                    && (matches!(
                        item.state,
                        State::Queued | State::Paused | State::Downloading | State::Processing
                    ) || item.message.as_deref() == Some("history_save_failed"))
            })
            .map(|item| item.id.clone())
            .collect())
    }

    fn enqueue_configured_with_id(
        &self,
        url: &str,
        quality: Quality,
        trim: Option<TrimRange>,
        processing: qdlp_core::options::DownloadOptions,
        phone: Option<PhoneQueueOrigin<'_>>,
        use_site_session: bool,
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
        let id = match phone.as_ref().map(|origin| origin.id) {
            Some(id) if id.starts_with("phone-") && qdlp_core::follow::safe_id(id) => id.into(),
            Some(_) => return Err(io::Error::other("invalid_phone_job")),
            None => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_err(io::Error::other)?
                    .as_nanos();
                format!("{now:x}-{}", NEXT.fetch_add(1, Ordering::Relaxed))
            }
        };
        {
            let mut items = self
                .0
                .items
                .lock()
                .map_err(|_| io::Error::other("queue unavailable"))?;
            if phone.is_some()
                && let Some(existing) = items.iter().find(|item| item.id == id)
            {
                return if existing.url == url && matches!(existing.job, Job::Download) {
                    Ok(id)
                } else {
                    Err(io::Error::other("invalid_phone_job"))
                };
            }
            if !self.0.engine.is_file() {
                return Err(io::Error::other("engine_missing"));
            }
            self.check_space()?;
            let phone_approved_url = phone
                .as_ref()
                .filter(|origin| origin.private_destination_approved)
                .map(|_| url.clone());
            let mut next = items.clone();
            next.insert(
                0,
                Download {
                    fresh: false,
                    history_hidden: false,
                    recycled_output: None,
                    follow_id: None,
                    follow_photo: None,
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
                    subtitles_missing: false,
                    output: None,
                    chapters: None,
                    pending_publication: None,
                    download_work: None,
                    phone_finished_at: None,
                    phone_approved_url,
                    use_site_session,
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
        if let Err(error) = self.start(id.clone(), StartMode::New) {
            if phone.is_none() {
                return Err(error);
            }
            self.report_failure(&id, &error);
        }
        Ok(id)
    }
    /// Commit every validated description before spawning the first worker.
    /// Once committed, return acceptance even if a worker cannot be launched.
    pub fn enqueue_group(
        &self,
        entries: Vec<GroupEntry>,
        title: String,
    ) -> io::Result<GroupAccepted> {
        self.enqueue_group_inner(
            entries
                .into_iter()
                .map(|entry| (entry, Job::Download))
                .collect(),
            title,
            None,
            &BTreeMap::new(),
        )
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
        self.enqueue_group_inner(
            entries
                .into_iter()
                .map(|entry| (entry, Job::Download))
                .collect(),
            title,
            Some(page_id),
            &BTreeMap::new(),
        )
    }
    /// Followed pages that mix videos and photos: each entry says how it is fetched.
    pub(crate) fn enqueue_follow_jobs(
        &self,
        page_id: &str,
        entries: Vec<(GroupEntry, Job)>,
        title: String,
        photo_receipts: &BTreeMap<String, FollowPhotoReceipt>,
    ) -> io::Result<GroupAccepted> {
        if !qdlp_core::follow::safe_id(page_id) {
            return Err(io::Error::other("invalid_follow_identity"));
        }
        self.enqueue_group_inner(entries, title, Some(page_id), photo_receipts)
    }
    pub fn enqueue_gallery(
        &self,
        selection: &GallerySelection,
        count: usize,
    ) -> io::Result<GroupAccepted> {
        self.enqueue_gallery_jobs(selection, count, false)
    }

    pub fn enqueue_gallery_with_original_audio(
        &self,
        selection: &GallerySelection,
        count: usize,
    ) -> io::Result<GroupAccepted> {
        if !selection.can_include_original_audio {
            return Err(io::Error::other("gallery_original_audio_unavailable"));
        }
        if count >= MAX_GROUP_ENTRIES {
            return Err(io::Error::other("gallery_original_audio_limit"));
        }
        self.enqueue_gallery_jobs(selection, count, true)
    }

    fn enqueue_gallery_jobs(
        &self,
        selection: &GallerySelection,
        count: usize,
        include_original_audio: bool,
    ) -> io::Result<GroupAccepted> {
        if count == 0 || count > selection.photos.len() {
            return Err(io::Error::other("gallery_invalid_count"));
        }
        let title = qdlp_core::input::host_of(&selection.address)
            .ok_or_else(|| io::Error::other("invalid_url"))?;
        let processing = qdlp_core::options::DownloadOptions {
            proxy: selection.proxy.clone(),
            ..Default::default()
        };
        let mut entries: Vec<_> = selection.photos[..count]
            .iter()
            .map(|photo| {
                let entry = GroupEntry {
                    url: selection.address.clone(),
                    title: photo.filename.clone(),
                    quality: Quality {
                        kind: Kind::Photo,
                        ..Quality::default()
                    },
                    processing: processing.clone(),
                };
                (
                    entry,
                    Job::Photo {
                        asset: Some(photo.clone()),
                    },
                )
            })
            .collect();
        if include_original_audio {
            entries.push((
                GroupEntry {
                    url: selection.address.clone(),
                    title: title.clone(),
                    quality: Quality {
                        kind: Kind::Audio,
                        audio_format: "best".into(),
                        ..Quality::default()
                    },
                    processing,
                },
                Job::Download,
            ));
        }
        self.enqueue_group_inner(
            entries,
            title.chars().take(200).collect(),
            None,
            &BTreeMap::new(),
        )
    }
    fn enqueue_group_inner(
        &self,
        entries: Vec<(GroupEntry, Job)>,
        title: String,
        follow_id: Option<&str>,
        photo_receipts: &BTreeMap<String, FollowPhotoReceipt>,
    ) -> io::Result<GroupAccepted> {
        if entries.is_empty()
            || entries.len() > MAX_GROUP_ENTRIES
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
        for (index, (entry, job)) in entries.into_iter().enumerate() {
            if entry.url.len() > 8192
                || entry.title.chars().count() > 500
                || entry.title.chars().any(char::is_control)
            {
                return Err(io::Error::other("invalid_group"));
            }
            let url = web_url(&entry.url).ok_or_else(|| io::Error::other("invalid_url"))?;
            let follow_photo = photo_receipts.get(&url).cloned();
            let missing_photo =
                matches!(&job, Job::Photo { asset: None }) && follow_photo.is_some();
            let description_url = follow_photo
                .as_ref()
                .filter(|receipt| receipt.address_mark.is_some())
                .map_or(url.as_str(), |receipt| receipt.source.as_str())
                .to_owned();
            let identity = if let Some(receipt) = &follow_photo {
                if !receipt.valid() || !matches!(&job, Job::Photo { .. }) {
                    return Err(io::Error::other("invalid_follow_receipt"));
                }
                if let Job::Photo { asset: Some(photo) } = &job
                    && !photo.is_allowed_from(&receipt.source)
                {
                    return Err(io::Error::other("invalid_gallery_photo"));
                }
                receipt.identity.clone()
            } else if let Job::Photo { asset } = &job {
                let photo = asset
                    .as_ref()
                    .filter(|photo| photo.is_allowed_from(&url))
                    .ok_or_else(|| io::Error::other("invalid_gallery_photo"))?;
                photo.address.clone()
            } else {
                url.clone()
            };
            if !urls.insert(identity) {
                return Err(io::Error::other("duplicate_group_link"));
            }
            let processing = if matches!(job, Job::Download) {
                entry.quality.arguments().map_err(io::Error::other)?;
                let processing = entry.processing.cleaned().map_err(io::Error::other)?;
                processing.validate_source(&url).map_err(io::Error::other)?;
                processing
                    .arguments(&entry.quality)
                    .map_err(io::Error::other)?;
                processing
            } else {
                entry.processing.cleaned().map_err(io::Error::other)?
            };
            let id = format!("{now:x}-{}", NEXT.fetch_add(1, Ordering::Relaxed));
            added.push(Download {
                fresh: follow_id.is_some() && !missing_photo,
                history_hidden: false,
                recycled_output: None,
                follow_id: follow_id.map(str::to_owned),
                follow_photo,
                id,
                url: description_url.clone(),
                title: if entry.title.trim().is_empty() {
                    description_url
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
                job,
                state: if missing_photo {
                    State::Failed
                } else {
                    State::Queued
                },
                progress: 0.0,
                message: missing_photo.then(|| "follow_photo_missing".to_owned()),
                subtitles_missing: false,
                output: None,
                chapters: None,
                pending_publication: None,
                download_work: None,
                phone_finished_at: None,
                phone_approved_url: None,
                use_site_session: false,
            });
        }
        let mut ids = Vec::with_capacity(added.len());
        let mut missing_follow_photos = Vec::new();
        let mut start_ids = Vec::new();
        {
            let mut items = self
                .0
                .items
                .lock()
                .map_err(|_| io::Error::other("queue unavailable"))?;
            let mut fresh = Vec::new();
            let mut replaced = BTreeMap::new();
            let mut last_index = items
                .iter()
                .filter(|item| follow_id.is_some() && item.follow_id.as_deref() == follow_id)
                .filter_map(|item| item.group.as_ref().map(|g| g.index))
                .max();
            for mut item in added {
                if let Some(page_id) = follow_id {
                    let mut receipts = items.iter().enumerate().filter(|(_, old)| {
                        old.follow_id.as_deref() == Some(page_id)
                            && (old.follow_key() == item.follow_key()
                                || old.same_follow_address(&item))
                    });
                    if let Some((position, receipt)) = receipts.next() {
                        if receipts.next().is_some()
                            || std::mem::discriminant(&receipt.job)
                                != std::mem::discriminant(&item.job)
                        {
                            return Err(io::Error::other("invalid_follow_receipt"));
                        }
                        if receipt.is_missing_follow_photo() {
                            if item.follow_photo.is_some()
                                && receipt.follow_key() == item.follow_key()
                                && !item.is_missing_follow_photo()
                            {
                                item.id.clone_from(&receipt.id);
                                item.group.clone_from(&receipt.group);
                                item.history_hidden = receipt.history_hidden;
                                replaced.insert(position, item);
                            } else {
                                missing_follow_photos.push(ids.len());
                            }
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
                if item.is_missing_follow_photo() {
                    missing_follow_photos.push(ids.len());
                }
                ids.push(item.id.clone());
                fresh.push(item);
            }
            if !fresh.is_empty() || !replaced.is_empty() {
                if fresh.iter().any(|item| matches!(item.job, Job::Download))
                    && !self.0.engine.is_file()
                {
                    return Err(io::Error::other("engine_missing"));
                }
                start_ids = fresh
                    .iter()
                    .chain(replaced.values())
                    .filter(|item| item.state == State::Queued)
                    .map(|item| item.id.clone())
                    .collect();
                if !start_ids.is_empty() {
                    self.check_space()?;
                }
                let mut next = Vec::with_capacity(fresh.len() + items.len());
                next.extend(fresh.iter().cloned());
                next.extend(
                    items
                        .iter()
                        .enumerate()
                        .map(|(position, old)| replaced.get(&position).unwrap_or(old).clone()),
                );
                self.0.store.save(&next)?;
                *items = next;
                for item in fresh.into_iter().chain(replaced.into_values()) {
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
        Ok(GroupAccepted {
            ids,
            warning,
            missing_follow_photos,
        })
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
            recycled_output: None,
            follow_id: None,
            follow_photo: None,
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
            subtitles_missing: false,
            output: None,
            chapters: None,
            pending_publication: None,
            download_work: None,
            phone_finished_at: None,
            phone_approved_url: None,
            use_site_session: false,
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
                if matches!(item.job, Job::Imported { .. } | Job::Photo { asset: None }) {
                    return Err(io::Error::other("not_resumable"));
                }
                if !matches!(item.state, State::Paused | State::Canceled | State::Failed) {
                    return Err(io::Error::other("not_resumable"));
                }
                if mode == StartMode::ResumePaused
                    && (item.state != State::Paused || item.pending_publication.is_some())
                {
                    return Err(io::Error::other("not_resumable"));
                }
                if let Some(publication) = item.pending_publication {
                    let recovered = recover_publication(&publication, &self.0.destination)
                        .map_err(|error| {
                            if publication.is_set() {
                                io::Error::other("publication_review_required")
                            } else {
                                error
                            }
                        })?;
                    if let Some(output) = recovered {
                        self.change(
                            &id,
                            |item| item.finish_publication(output, publication.chapters()),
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
        let raw_error = error.to_string();
        let key = qdlp_core::errors::friendly_key(&raw_error);
        #[cfg(windows)]
        let key = if matches!(key, "errUnsupported" | "download_failed")
            && qdlp_core::errors::no_video(&raw_error)
            && self.0.items.lock().is_ok_and(|items| {
                items
                    .iter()
                    .find(|item| item.id == id && item.is_original_audio())
                    .is_some_and(|audio| {
                        let Some(group) = &audio.group else {
                            return false;
                        };
                        items.iter().any(|photo| {
                            matches!(photo.job, Job::Photo { .. })
                                && photo.url == audio.url
                                && photo
                                    .group
                                    .as_ref()
                                    .is_some_and(|other| other.id == group.id)
                        })
                    })
            }) {
            "gallery_original_audio_missing"
        } else {
            key
        };
        if self
            .change(
                id,
                |item| {
                    item.state = State::Failed;
                    item.message = Some(key.into());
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
            .0
            .items
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?
            .iter()
            .find(|item| item.id == id)
            .cloned()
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
            let result = if let Job::Photo { asset } = &item.job {
                let asset = asset
                    .as_ref()
                    .ok_or_else(|| io::Error::other("invalid_gallery_photo"))?;
                let result = self
                    .run_photo(&item, asset, &mut control, &mut network)
                    .await;
                drop(permit);
                result
            } else {
                self.run_download(id, &item, &mut control, &mut network, permit)
                    .await
            };
            match result {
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
    async fn run_photo(
        &self,
        item: &Download,
        asset: &PhotoAsset,
        control: &mut mpsc::Receiver<Control>,
        network: &mut watch::Receiver<Option<NetworkPolicy>>,
    ) -> io::Result<bool> {
        let id = &item.id;
        self.change(
            id,
            |row| {
                row.state = State::Downloading;
                row.message = None;
            },
            true,
        )?;
        let transfer = crate::gallery::fetch_photo(
            item.source_url(),
            asset,
            item.processing.proxy.as_deref(),
            self.0.site_sessions.as_deref(),
        );
        tokio::pin!(transfer);
        let bytes = loop {
            tokio::select! {
                biased;
                request = control.recv() => {
                    self.stop_state(id, request)?;
                    return Ok(true);
                }
                changed = network.changed() => {
                    changed.map_err(io::Error::other)?;
                    if network.borrow().and_then(NetworkPolicy::waiting_key).is_some() {
                        return Ok(false);
                    }
                }
                response = &mut transfer => break response?,
            }
        };
        if !self
            .wait_group_turn(id, item.group.as_ref(), control)
            .await?
        {
            return Ok(true);
        }
        match control.try_recv() {
            Ok(request) => {
                self.stop_state(id, Some(request))?;
                return Ok(true);
            }
            Err(mpsc::error::TryRecvError::Disconnected) => {
                self.stop_state(id, None)?;
                return Ok(true);
            }
            Err(mpsc::error::TryRecvError::Empty) => {}
        }
        let queue = self.clone();
        let id = id.clone();
        let name = asset.filename.clone();
        tokio::task::spawn_blocking(move || queue.publish_photo(&id, &name, &bytes))
            .await
            .map_err(io::Error::other)??;
        Ok(true)
    }
    fn publish_photo(&self, id: &str, name: &str, bytes: &[u8]) -> io::Result<()> {
        let output = crate::storage::publish_reader_recorded(
            bytes,
            &self.0.destination,
            name,
            |publication| {
                self.change(
                    id,
                    |row| row.pending_publication = Some(publication.clone()),
                    true,
                )
            },
        )?;
        let published_name = output
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(name)
            .to_owned();
        self.change(
            id,
            |row| {
                row.title = published_name;
                row.state = State::Done;
                row.remove_photo_address();
                row.progress = 100.0;
                row.message = output.warning_key().map(str::to_owned);
                row.output = Some(output);
                row.pending_publication = None;
            },
            true,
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
        let from_phone = cfg!(windows) && id.starts_with("phone-");
        #[cfg(windows)]
        if from_phone
            && (item.use_site_session
                || item.processing.proxy.is_some()
                || !qdlp_core::phone_link::LinkRequest::has_valid_destination(&url))
        {
            return Err(io::Error::other("phone_destination_blocked"));
        }
        #[cfg(windows)]
        let site_session = if item.use_site_session {
            if item.processing.proxy.is_some() {
                return Err(io::Error::other("session_proxy_conflict"));
            }
            if item.trim.is_some() || item.processing.sponsor.is_some() {
                return Err(io::Error::other("session_download_options"));
            }
            let site = crate::sessions::session_site(&url)
                .ok_or_else(|| io::Error::other("session_site_changed"))?;
            let cookies = self
                .0
                .site_sessions
                .as_ref()
                .ok_or_else(|| io::Error::other("errLogin"))?
                .browser_cookies_for_site(&site)?;
            if cookies.is_empty() {
                return Err(io::Error::other("errLogin"));
            }
            let jar = crate::probe::cookie_jar(&cookies)?;
            Some((
                site,
                crate::private_input::PrivateInput::open_repeated(jar)?,
            ))
        } else {
            None
        };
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
        args.extend(
            if item.use_site_session {
                item.quality.direct_https_arguments()
            } else {
                item.quality.arguments()
            }
            .map_err(io::Error::other)?,
        );
        args.extend(
            item.processing
                .arguments(&item.quality)
                .map_err(io::Error::other)?,
        );
        #[cfg(windows)]
        let chapter_scratch = if item.processing.split_chapters {
            let root = work.join(".chapter-work");
            match fs::create_dir(&root) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
            let guard = crate::storage::lock_directory(&root)?;
            let pool = crate::scratch::ScratchPool::open(root)?;
            if pool.cleanup_pending() {
                return Err(io::Error::other("probe_cleanup_failed"));
            }
            let scratch = pool.create()?;
            let relative = scratch
                .path()
                .strip_prefix(&work)
                .map_err(io::Error::other)?;
            args.extend([
                "--windows-filenames".into(),
                "-o".into(),
                format!(
                    "chapter:{}/%(section_number)03d %(section_title).60B.%(ext)s",
                    relative.display()
                ),
            ]);
            Some((scratch, guard))
        } else {
            None
        };
        #[cfg(not(windows))]
        if item.processing.split_chapters {
            return Err(io::Error::other("invalid_video_options"));
        }
        let mut expected_subtitles = 0;
        if let Some(subtitles) = &item.processing.subtitles {
            expected_subtitles = subtitles.codes.len();
            // The validated language codes select one bit per track. Keep URLs and
            // other extractor metadata out of the process output.
            let mut template = format!("before_dl:{SUBTITLE_SELECTION_PREFIX}");
            for code in &subtitles.codes {
                template.push_str(&format!("%(requested_subtitles.{code}.ext&1|0)s"));
            }
            args.extend([
                "--print".into(),
                template,
                "--no-simulate".into(),
                "--no-quiet".into(),
                "--progress".into(),
            ]);
        }
        #[cfg(windows)]
        if from_phone {
            if item.phone_approved_url.as_deref() != Some(url.as_str()) {
                let review = tokio::select! {
                    biased;
                    request = control.recv() => { self.stop_state(id, request)?; return Ok(true); }
                    review = crate::phone_receiver::review_phone_url(&url, true) => review,
                };
                if review.is_some() {
                    return Err(io::Error::other("phone_destination_blocked"));
                }
            }
            if network
                .borrow_and_update()
                .and_then(NetworkPolicy::waiting_key)
                .is_some()
            {
                return Ok(false);
            }
        }
        // Everything a phone download asks the network for goes through its own gate.
        #[cfg(windows)]
        let gate = if from_phone {
            let approved = item
                .phone_approved_url
                .as_deref()
                .filter(|approved| *approved == url)
                .and_then(crate::phone_gate::ApprovedDestination::from_url);
            let gate = crate::phone_gate::PhoneGate::start(approved)
                .await
                .map_err(|_| io::Error::other("phone_destination_blocked"))?;
            args.extend(gate.engine_arguments());
            Some(gate)
        } else if let Some((site, input)) = &site_session {
            let gate = crate::phone_gate::PhoneGate::start_for_site(site)
                .await
                .map_err(|_| io::Error::other("session_transport_unavailable"))?;
            args.extend([
                "--proxy".into(),
                gate.proxy_url().into(),
                "--cookies".into(),
                input.address().into(),
                "--downloader".into(),
                "native".into(),
            ]);
            Some(gate)
        } else {
            None
        };
        #[cfg(windows)]
        let phone_route = match &gate {
            Some(gate) => Some(crate::process::PhoneRoute {
                proxy: gate.proxy_url(),
                tools: self
                    .0
                    .engine
                    .parent()
                    .ok_or_else(|| io::Error::other("engine_missing"))?,
            }),
            None => None,
        };
        #[cfg(not(windows))]
        let phone_route = None;
        args.extend(["--".into(), url]);
        self.change(
            id,
            |item| {
                item.state = State::Downloading;
                item.message = None;
                item.subtitles_missing = false;
                item.download_work = Some(owned_work.clone());
            },
            true,
        )?;
        let (lines, mut rx) = mpsc::channel(128);
        let mut child =
            ManagedProcess::spawn_download(executable.path(), &args, &work, lines, phone_route)?;
        #[cfg(windows)]
        let (input, reader) = (
            site_session.map(|(_, input)| input),
            child.private_input_client(),
        );
        let delivery = async move {
            #[cfg(windows)]
            if let Some(input) = input {
                return input.deliver_repeated(reader).await;
            }
            std::future::pending::<io::Result<()>>().await
        };
        tokio::pin!(delivery);
        let mut last = std::time::Instant::now();
        let mut failure = String::new();
        let mut subtitles_missing = false;
        let mut reading = true;
        let status = loop {
            tokio::select! {
                request=control.recv()=>{child.cancel().await?;self.stop_state(id,request)?;return Ok(true);},
                changed=network.changed()=>{
                    changed.map_err(|_|io::Error::other("network_status_unknown"))?;
                    if network.borrow_and_update().and_then(NetworkPolicy::waiting_key).is_some(){child.cancel().await?;return Ok(false);}
                },
                result=&mut delivery=>{
                    child.cancel().await?;
                    return result.and(Err(io::Error::other("session_transport_unavailable")));
                },
                line=rx.recv(),if reading=>match line {
                    Some(line)=>{
                        if let Ok(progress)=serde_json::from_str::<serde_json::Value>(&line){
                            if let Some(done)=progress["downloaded_bytes"].as_f64()
                                && let Some(total)=progress["total_bytes"].as_f64().or_else(||progress["total_bytes_estimate"].as_f64()).filter(|n|*n>0.0)
                                && last.elapsed().as_millis()>=100 {
                                self.change(id,|item|item.progress=(done/total*100.0).clamp(0.0,100.0),false)?;last=std::time::Instant::now();
                            }
                        }else if line.starts_with("ERROR:"){failure=line;}
                        else{ subtitles_missing |= subtitle_selection_omits_tracks(&line, expected_subtitles); }
                    },None=>reading=false
                },
                result=child.wait()=>break result?,
            }
        };
        // wait() joins the pipe readers, but their final lines can still be queued.
        // A ready process status must not discard the error behind a diagnostic burst.
        while let Ok(line) = rx.try_recv() {
            if line.starts_with("ERROR:") {
                failure = line.clone();
            }
            subtitles_missing |= subtitle_selection_omits_tracks(&line, expected_subtitles);
        }
        // Checked before the exit code: an engine may carry on after a refusal and report success.
        #[cfg(windows)]
        if let Some(gate) = &gate {
            if gate.refused() {
                return Err(io::Error::other(if item.use_site_session {
                    "session_site_changed"
                } else {
                    "phone_destination_blocked"
                }));
            }
            failure = gate.redact(&failure);
        }
        failure = failure.chars().take(500).collect();
        if !status.success() {
            if item.use_site_session {
                let reason = if failure
                    .to_ascii_lowercase()
                    .contains("requested format is not available")
                {
                    "session_direct_media_unavailable"
                } else {
                    qdlp_core::errors::friendly_key(&failure)
                };
                return Err(io::Error::other(reason));
            }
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
        #[cfg(windows)]
        let separate = match &item.processing.subtitles {
            Some(choice) if choice.mode == "file" => {
                let (tracks, media): (Vec<_>, Vec<_>) = files.into_iter().partition(|entry| {
                    entry
                        .path()
                        .extension()
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("srt"))
                });
                files = media;
                if files.len() != 1 {
                    return Err(io::Error::other("unexpected_output_count"));
                }
                let primary = files[0].path();
                let stem = primary
                    .file_stem()
                    .and_then(|name| name.to_str())
                    .ok_or_else(|| io::Error::other("unexpected_output_count"))?;
                let mut codes = std::collections::HashSet::new();
                let mut subtitles = Vec::with_capacity(tracks.len());
                for subtitle in tracks {
                    let path = subtitle.path();
                    let leaf = subtitle.file_name();
                    let code = choice
                        .codes
                        .iter()
                        .find(|code| {
                            leaf.to_str()
                                .is_some_and(|leaf| leaf == format!("{stem}.{code}.srt"))
                        })
                        .filter(|code| codes.insert(code.as_str()))
                        .ok_or_else(|| io::Error::other("unexpected_output_count"))?;
                    subtitles.push((path, code.clone()));
                }
                subtitles_missing |= subtitles.len() != expected_subtitles;
                subtitles
            }
            _ => Vec::new(),
        };
        if files.len() != 1 {
            return Err(io::Error::other("unexpected_output_count"));
        }
        let source = files.remove(0);
        let name = source.file_name().to_string_lossy().into_owned();
        let record = |publication: &Publication, proof| {
            self.change(
                id,
                |item| {
                    item.download_work = Some(proof);
                    item.pending_publication = Some(publication.clone());
                    item.subtitles_missing = subtitles_missing;
                },
                true,
            )
        };
        let single = || {
            publish_recorded_with_source(
                &source.path(),
                &self.0.destination,
                &name,
                |publication, identity| {
                    let mut proof = owned_work.clone();
                    proof.record(name.clone(), identity, &publication.output);
                    record(publication, proof)
                },
            )
        };
        #[cfg(windows)]
        let chapters = if let Some((scratch, _guard)) = &chapter_scratch {
            let mut files = Vec::new();
            for entry in fs::read_dir(scratch.path())? {
                let entry = entry?;
                if files.len() == crate::storage::MAX_CHAPTERS
                    || !entry
                        .file_name()
                        .to_str()
                        .is_some_and(crate::storage::chapter_name)
                    || !entry.file_type()?.is_file()
                    || entry.metadata()?.len() == 0
                {
                    return Err(io::Error::other("invalid_chapter_outputs"));
                }
                files.push(entry.path());
            }
            if files.len() > 1 {
                let mut proof = owned_work.clone();
                proof.record_unsplit(&source.path())?;
                let stem = Path::new(&name)
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or(&name);
                Some(crate::storage::publish_with_chapters(
                    &files,
                    &self.0.destination,
                    stem,
                    |publication| record(publication, proof.clone()),
                )?)
            } else {
                None
            }
        } else {
            None
        };
        #[cfg(windows)]
        let (output, published_chapters) = if let Some(publication) = chapters {
            let result = publication.chapters();
            (publication.output, result)
        } else if separate.is_empty() {
            (single()?, None)
        } else {
            (
                crate::storage::publish_with_subtitles(
                    &source.path(),
                    &separate,
                    &self.0.destination,
                    |publication, identities| {
                        let mut proof = owned_work.clone();
                        proof.record(name.clone(), identities[0], &publication.output);
                        if let Some(siblings) = &publication.siblings {
                            for (((path, _), identity), output) in separate
                                .iter()
                                .zip(&identities[1..])
                                .zip(siblings.outputs())
                            {
                                let leaf = path
                                    .file_name()
                                    .and_then(|name| name.to_str())
                                    .ok_or_else(|| io::Error::other("unexpected_output_count"))?;
                                proof.record_subtitle(leaf.into(), *identity, output);
                            }
                        }
                        record(publication, proof)
                    },
                )?,
                None,
            )
        };
        #[cfg(not(windows))]
        let (output, published_chapters) = (single()?, None);
        #[cfg(windows)]
        if let Some((scratch, _guard)) = chapter_scratch
            && scratch.finish().is_err()
        {
            self.0.cleanup_pending.store(true, Ordering::Relaxed);
        }
        self.change(
            id,
            |item| {
                let chapter_request = item.processing.split_chapters;
                item.finish_publication(output, published_chapters);
                #[cfg(windows)]
                let subtitles_published = !separate.is_empty();
                #[cfg(not(windows))]
                let subtitles_published = false;
                if !chapter_request && !subtitles_published {
                    item.title = name;
                }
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
        if matches!(item.job, Job::Imported { .. } | Job::Photo { asset: None }) {
            return Err(io::Error::other("not_running"));
        }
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
                    if item.pending_publication.is_some()
                        || item.job.is_local()
                        || matches!(item.job, Job::Photo { asset: None })
                    {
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

#[cfg(windows)]
fn phone_error(message: Option<&str>) -> &'static str {
    let raw = message.unwrap_or_default();
    [
        "errBlocked",
        "errCover",
        "errExtractor",
        "errLogin",
        "errNetwork",
        "errPageMissing",
        "errRateLimit",
        "errSpace",
        "errUnavailable",
        "errUnsupported",
        "history_save_failed",
        "phone_destination_blocked",
    ]
    .into_iter()
    .find(|key| *key == raw)
    .unwrap_or_else(|| qdlp_core::errors::friendly_key(raw))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::publish_recorded;

    #[cfg(windows)]
    #[tokio::test]
    async fn single_pc_download_requires_the_same_saved_session_after_admission() {
        use std::time::Duration;

        let (queue, root) = fixture();
        let sessions = Arc::new(crate::sessions::SessionStore::open(&root.join("data")).unwrap());
        let queue = queue.with_site_sessions(sessions.clone()).unwrap();
        let site = "https://media.example.test/private/video.mp4";
        let value = "syntheticCredentialValue";
        sessions
            .save_browser_session(
                site,
                vec![crate::secrets::Cookie {
                    domain: "media.example.test".into(),
                    subdomains: false,
                    path: "/private".into(),
                    secure: true,
                    expires: 0,
                    name: "session".into(),
                    value: value.into(),
                }],
            )
            .unwrap();
        fs::write(&queue.0.engine, []).unwrap();
        let id = queue
            .enqueue_from_pc(site, Quality::default(), None, Default::default())
            .unwrap();
        let public = queue
            .enqueue_from_pc(
                "https://other.example.test/private/video.mp4",
                Quality::default(),
                None,
                Default::default(),
            )
            .unwrap();
        let rows = queue.items();
        assert!(
            rows.iter()
                .find(|row| row.id == id)
                .unwrap()
                .use_site_session
        );
        assert!(
            !rows
                .iter()
                .find(|row| row.id == public)
                .unwrap()
                .use_site_session
        );
        assert!(!serde_json::to_string(&rows).unwrap().contains(value));

        sessions.remove_browser_session(site).unwrap();
        tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                let rows = queue.items();
                let row = rows.iter().find(|row| row.id == id).unwrap();
                if row.state == State::Failed {
                    assert_eq!(row.message.as_deref(), Some("errLogin"));
                    assert!(row.download_work.is_none());
                    break;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .unwrap();
        queue.shutdown_checked().await.unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn an_unsupported_gallery_audio_request_has_its_own_error_without_changing_the_photo() {
        let (queue, _) = fixture();
        let mut audio = sample();
        audio.id = "gallery-audio".into();
        audio.quality.kind = Kind::Audio;
        audio.quality.audio_format = "best".into();
        audio.quality.audio_bitrate = 0;
        audio.group = Some(DownloadGroup {
            id: "gallery".into(),
            title: "Fixture".into(),
            index: 1,
        });
        let mut photo = audio.clone();
        photo.id = "gallery-photo".into();
        photo.job = Job::Photo { asset: None };
        photo.quality.kind = Kind::Photo;
        photo.group.as_mut().unwrap().index = 0;
        photo.state = State::Done;
        let mut manual = audio.clone();
        manual.id = "manual-audio".into();
        manual.group = None;
        *queue.0.items.lock().unwrap() = vec![photo, audio, manual];

        let unsupported = io::Error::other("ERROR: Unsupported URL");
        queue.report_failure("gallery-audio", &unsupported);
        queue.report_failure("manual-audio", &unsupported);
        let rows = queue.items();
        assert_eq!(rows[0].state, State::Done);
        assert_eq!(
            rows[1].message.as_deref(),
            Some("gallery_original_audio_missing")
        );
        assert_eq!(rows[2].message.as_deref(), Some("errUnsupported"));

        queue.report_failure(
            "gallery-audio",
            &io::Error::other("ERROR: Connection timed out"),
        );
        assert_eq!(queue.items()[1].message.as_deref(), Some("errNetwork"));
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn an_old_phone_approval_for_port_zero_never_starts_a_download() {
        let (queue, root) = fixture();
        let mut row = sample();
        row.id = "phone-invalid-port".into();
        row.url = "http://127.0.0.1:0/video".into();
        row.phone_approved_url = Some(row.url.clone());
        row.state = State::Paused;
        let id = row.id.clone();
        queue.0.store.save(&vec![row]).unwrap();
        drop(queue);
        let queue = Queue::open(
            root.join("data"),
            root.join("output"),
            root.join("never-executed.exe"),
            1,
        )
        .unwrap();
        let mut events = queue.subscribe();
        queue.resume(&id).unwrap();
        let failed = tokio::time::timeout(std::time::Duration::from_secs(5), async {
            loop {
                let item = events.recv().await.unwrap().item;
                assert_ne!(item.state, State::Downloading);
                if item.state == State::Failed {
                    break item;
                }
            }
        })
        .await
        .unwrap();
        assert_eq!(failed.message.as_deref(), Some("phone_destination_blocked"));
        assert!(!root.join("data/work").join(id).exists());
        queue.shutdown().await;
    }

    #[cfg(windows)]
    #[test]
    fn reopened_chapter_history_rejects_a_replacement_folder_even_with_the_same_names() {
        let (queue, root) = fixture();
        let first = root.join("001 First.mp4");
        let second = root.join("002 Second.mp4");
        fs::write(&first, b"first fixture").unwrap();
        fs::write(&second, b"second fixture").unwrap();
        let target = root.join("output");
        let output =
            crate::storage::publish_with_chapters(&[first, second], &target, "Demo", |journal| {
                let mut row = sample();
                row.processing.split_chapters = true;
                row.pending_publication = Some(journal.clone());
                queue.0.store.save(&vec![row])
            })
            .unwrap();
        drop(queue);
        let reopened = Queue::open(
            root.join("data"),
            target.clone(),
            root.join("never-run.exe"),
            1,
        )
        .unwrap();
        let ui = reopened.snapshot().for_ui();
        assert_eq!(
            ui.items[0].chapter_files,
            ["001 First.mp4", "002 Second.mp4"]
        );
        assert!(ui.items[0].output.is_none());
        assert!(reopened.recycle_output_file("test-id").is_err());
        let folder = output.output.path.parent().unwrap();
        reopened
            .with_chapter_folder("test-id", |path| {
                assert_eq!(path, folder);
                Ok(())
            })
            .unwrap();
        fs::rename(folder, target.join("displaced")).unwrap();
        fs::create_dir(folder).unwrap();
        fs::write(folder.join("001 First.mp4"), b"first fixture").unwrap();
        assert!(
            reopened
                .with_chapter_folder("test-id", |_| panic!(
                    "a replacement is not an output folder"
                ))
                .is_err()
        );
    }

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
            recycled_output: None,
            follow_id: None,
            follow_photo: None,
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
            subtitles_missing: false,
            output: None,
            chapters: None,
            pending_publication: None,
            download_work: None,
            phone_finished_at: None,
            phone_approved_url: None,
            use_site_session: false,
        }
    }

    #[test]
    fn desktop_queue_updates_disclose_actions_without_file_authority() {
        let mut row = sample();
        let owned: OwnedOutput = serde_json::from_value(serde_json::json!({
            "path":"private-local-output.mp4","sha256":"test-fingerprint","bytes":4,
            "created_by_app":true,
        }))
        .unwrap();
        let journal: Publication = serde_json::from_value(serde_json::json!({
            "output":owned,"staging":"private-temporary-work.mp4",
        }))
        .unwrap();
        row.state = State::Done;
        row.output = Some(owned);
        row.pending_publication = Some(journal);
        row.phone_approved_url = Some("https://example.test/private-approval".into());
        row.phone_finished_at = Some(42);
        let disk = serde_json::to_string(&row).unwrap();
        let change = QueueChange {
            sequence: 12,
            item: row.clone(),
        }
        .for_ui();
        let snapshot = QueueSnapshot {
            sequence: 12,
            items: vec![row],
        }
        .for_ui();
        let wire = serde_json::to_value(change).unwrap();
        let snapshot = serde_json::to_value(snapshot).unwrap();
        let (queue, _) = fixture();
        *queue.0.items.lock().unwrap() = vec![serde_json::from_str(&disk).unwrap()];
        queue.0.sequence.store(12, Ordering::Relaxed);
        assert_eq!(serde_json::to_value(queue.snapshot_ui()).unwrap(), snapshot);
        assert_eq!(wire["item"], snapshot["items"][0]);
        assert_eq!(
            wire["item"]["output"],
            serde_json::json!({"created_by_app":true})
        );
        assert_eq!(wire["item"]["pending_publication"], true);
        let wire_text = wire.to_string();
        for private in [
            "private-local-output.mp4",
            "private-temporary-work.mp4",
            "test-fingerprint",
            "private-approval",
            "phone_finished_at",
        ] {
            assert!(disk.contains(private), "{private}");
            assert!(!wire_text.contains(private), "{private}");
        }
    }

    #[test]
    fn profile_history_maps_terminal_jobs_without_output_or_photo_capabilities() {
        use qdlp_core::{history::HistoryState, profile::Profile, settings::Settings};
        let (queue, _) = fixture();
        let mut photo = sample();
        photo.id = "photo".into();
        photo.quality.kind = Kind::Photo;
        photo.state = State::Failed;
        photo.job = Job::Photo {
            asset: PhotoAsset::new(
                &photo.url,
                "https://cdn.example.test/image?proof=synthetic-private",
                "example",
                "png",
            ),
        };
        photo.processing.proxy = Some("http://synthetic-proxy.test:81/".into());
        let mut slideshow = sample();
        slideshow.id = "slideshow".into();
        slideshow.state = State::Done;
        slideshow.url = "quietdlp-slideshow:".into();
        slideshow.job = Job::Slideshow {
            photo_count: 3,
            max_audio_seconds: 10,
        };
        *queue.0.items.lock().unwrap() = vec![sample(), photo, slideshow];

        let records = queue.profile_history().unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].state, HistoryState::Failed);
        assert_eq!(records[1].state, HistoryState::Done);
        assert!(records[1].details.photo_video);
        let exported =
            Profile::encode_records(Settings::default().values(), &records, &[]).unwrap();
        assert!(!exported.contains("synthetic-private"));
        assert!(!exported.contains("synthetic-proxy"));
        let profile = Profile::check(&exported).unwrap();
        assert_eq!(profile.history[0]["kind"], "PHOTO");
        assert_eq!(profile.history[1]["url"], "quietdlp-convert:");
        assert_eq!(profile.history[1]["photoVideo"], true);
    }

    #[cfg(windows)]
    #[test]
    fn photo_output_opening_accepts_the_formats_supported_by_the_gallery() {
        let (queue, root) = fixture();
        let source = root.join("source-image");
        fs::write(&source, b"BMsynthetic-bitmap").unwrap();
        let output =
            crate::storage::publish(&source, &queue.0.destination, "Synthetic.BMP").unwrap();
        let mut row = sample();
        row.state = State::Done;
        row.quality.kind = Kind::Photo;
        row.job = Job::Photo { asset: None };
        row.output = Some(output.clone());
        *queue.0.items.lock().unwrap() = vec![row];
        queue
            .open_output_with("test-id", |path| {
                assert_eq!(path, output.path);
                assert_eq!(fs::read(path).unwrap(), b"BMsynthetic-bitmap");
                Ok(())
            })
            .unwrap();
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn a_gallery_only_reuses_verified_original_audio_from_its_own_source() {
        let (queue, root) = fixture();
        let publish = |name: &str, bytes: &[u8]| {
            let source = root.join(format!("source-{name}"));
            fs::write(&source, bytes).unwrap();
            crate::storage::publish(&source, &queue.0.destination, name).unwrap()
        };
        let mut photo = sample();
        photo.id = "photo".into();
        photo.state = State::Done;
        photo.quality.kind = Kind::Photo;
        photo.job = Job::Photo { asset: None };
        photo.group = Some(DownloadGroup {
            id: "test-gallery".into(),
            title: "Gallery".into(),
            index: 0,
        });
        photo.output = Some(publish("photo.png", b"\x89PNG\r\n\x1a\nsynthetic"));
        let mut original = sample();
        original.id = "original-audio".into();
        original.state = State::Done;
        original.quality.kind = Kind::Audio;
        original.quality.audio_format = "best".into();
        let bytes = b"RIFF\x24\x00\x00\x00WAVE";
        original.output = Some(publish("original.wav", bytes));
        let original_path = original.output.as_ref().unwrap().path.clone();
        let mut different = original.clone();
        different.id = "unrelated-audio".into();
        different.url = "https://example.test/another-post".into();
        different.output = Some(publish("unrelated.wav", bytes));
        let mut converted = original.clone();
        converted.id = "converted-audio".into();
        converted.quality.audio_format = "wav".into();
        converted.output = Some(publish("converted.wav", bytes));
        *queue.0.items.lock().unwrap() = vec![photo, original, different, converted];

        let selection = queue.gallery_slideshow_inputs("photo").unwrap();
        assert_eq!(selection.photos[0].title(), "photo");
        assert_eq!(selection.original_audio.unwrap().title(), "original");

        {
            let mut rows = queue.0.items.lock().unwrap();
            rows[1].history_hidden = true;
        }
        assert!(
            queue
                .gallery_slideshow_inputs("photo")
                .unwrap()
                .original_audio
                .is_none()
        );
        {
            let mut rows = queue.0.items.lock().unwrap();
            rows[1].history_hidden = false;
            rows[1].recycled_output = Some(RecycledOutput::Review);
        }
        assert!(
            queue
                .gallery_slideshow_inputs("photo")
                .unwrap()
                .original_audio
                .is_none()
        );
        queue.0.items.lock().unwrap()[1].recycled_output = None;
        fs::write(&original_path, b"RIFF\x24\x00\x00\x00WavE").unwrap();
        assert!(
            queue
                .gallery_slideshow_inputs("photo")
                .unwrap()
                .original_audio
                .is_none()
        );
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn a_gallery_supplies_registered_photos_in_order_and_rejects_changed_members() {
        let (queue, root) = fixture();
        let make_row = |id: &str, index: u32| {
            let source = root.join(format!("source-{id}"));
            fs::write(&source, b"\x89PNG\r\n\x1a\nsynthetic").unwrap();
            let output =
                crate::storage::publish(&source, &queue.0.destination, &format!("{id}.png"))
                    .unwrap();
            let mut row = sample();
            row.id = id.into();
            row.state = State::Done;
            row.quality.kind = Kind::Photo;
            row.job = Job::Photo { asset: None };
            row.group = Some(DownloadGroup {
                id: "test-gallery".into(),
                title: "Gallery".into(),
                index,
            });
            row.output = Some(output);
            row
        };
        let second = make_row("second", 1);
        let first = make_row("first", 0);
        let first_path = first.output.as_ref().unwrap().path.clone();
        *queue.0.items.lock().unwrap() = vec![second, first];

        let photos = queue.gallery_slideshow_inputs("second").unwrap().photos;
        assert_eq!(
            photos.iter().map(SelectedInput::title).collect::<Vec<_>>(),
            ["first", "second"]
        );
        assert!(queue.gallery_slideshow_inputs("unrelated").is_err());
        queue.0.items.lock().unwrap()[0].state = State::Paused;
        assert!(queue.gallery_slideshow_inputs("first").is_err());
        queue.0.items.lock().unwrap()[0].state = State::Done;
        queue.0.items.lock().unwrap()[1].recycled_output = Some(RecycledOutput::Recycled);
        assert!(queue.gallery_slideshow_inputs("second").is_err());
        queue.0.items.lock().unwrap()[1].recycled_output = None;
        fs::write(first_path, b"\x89PNG\r\n\x1a\naltered").unwrap();
        assert_eq!(
            queue
                .gallery_slideshow_inputs("second")
                .unwrap_err()
                .to_string(),
            "history_output_unavailable"
        );
        let song = root.join("song.wav");
        fs::write(&song, b"must never reach the engine").unwrap();
        let engine = root.join("must-not-start.exe");
        let conversion = ConversionService::open(
            engine.clone(),
            engine,
            root.join("slideshow-work"),
            root.join("slideshow-output"),
            Gate::new(1),
        )
        .unwrap();
        let error = conversion
            .slideshow(
                &photos,
                &SelectedInput::from_native_selection(&song).unwrap(),
                0,
                |_| {},
                |_| panic!("changed gallery must never publish"),
            )
            .await
            .unwrap_err();
        assert_eq!(error.to_string(), "local_input_changed");
        assert_eq!(
            fs::read_dir(root.join("slideshow-output")).unwrap().count(),
            0
        );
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
    #[tokio::test]
    async fn a_colliding_subtitle_journal_pauses_one_job_and_recovers_on_retry() {
        let (queue, root) = fixture();
        let media = root.join("Video.mp4");
        let subtitle = root.join("Video.es.srt");
        let destination = root.join("output");
        let collision = destination.join("Video.es.srt");
        fs::write(&media, b"video fixture").unwrap();
        fs::write(&subtitle, b"spanish fixture").unwrap();
        let mut interrupted = sample();
        interrupted.state = State::Processing;
        let mut completed = sample();
        completed.id = "other-job".into();
        completed.state = State::Done;
        let result = crate::storage::publish_with_subtitles(
            &media,
            &[(subtitle, "es".into())],
            &destination,
            |journal, _| {
                interrupted.pending_publication = Some(journal.clone());
                queue
                    .0
                    .store
                    .save(&[interrupted.clone(), completed.clone()])?;
                fs::write(&collision, b"unrelated fixture")
            },
        );
        assert!(result.is_err());
        drop(queue);
        let reopened = reopen_download_fixture(&root).unwrap();
        let rows = reopened.items();
        assert_eq!(rows[0].state, State::Paused);
        assert_eq!(
            rows[0].message.as_deref(),
            Some("publication_review_required")
        );
        assert!(rows[0].pending_publication.is_some());
        assert_eq!(rows[1].state, State::Done);
        assert_eq!(fs::read(&collision).unwrap(), b"unrelated fixture");
        assert!(!destination.join("Video.mp4").exists());

        fs::remove_file(&collision).unwrap();
        reopened.resume(&rows[0].id).unwrap();
        assert_eq!(reopened.items()[0].state, State::Done);
        assert!(reopened.items()[0].pending_publication.is_none());
        assert_eq!(
            fs::read(destination.join("Video.mp4")).unwrap(),
            b"video fixture"
        );
        assert_eq!(fs::read(collision).unwrap(), b"spanish fixture");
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
            #[cfg(windows)]
            siblings: None,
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
    async fn unknown_output_space_preserves_a_follow_entry_until_it_can_be_admitted() {
        use crate::following::FollowStore;
        use qdlp_core::{
            connectivity::NetworkState,
            follow::{FollowEngine, FollowedPage},
            gate::Space,
            selection::PlaylistEntry,
            settings::Settings,
        };

        let (mut queue, root) = fixture();
        fs::write(&queue.0.engine, b"not executed").unwrap();
        let missing = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let space_unknown = missing.clone();
        let destination = queue.0.destination.clone();
        Arc::get_mut(&mut queue.0).unwrap().space = Arc::new(move |path| {
            if space_unknown.load(Ordering::Relaxed) && path == destination {
                Space::Unknown
            } else {
                Space::Enough
            }
        });
        queue.configure_network(true, NetworkState::Offline);

        let path = root.join("following");
        let store = FollowStore::open(&path).unwrap();
        let page = FollowedPage {
            id: "synthetic-subscription".into(),
            url: "https://example.test/gallery".into(),
            title: "Synthetic gallery".into(),
            thumbnail: None,
            engine: FollowEngine::Gallery,
            quality: Quality::default(),
            auto: false,
            days: 1.0,
            last_check: 0,
            last_error: None,
            counter: 0,
            pending: vec![],
        };
        let id = page.id.clone();
        store.add(page, &[]).unwrap();
        let address = "https://example.test/new-photo.gif";
        let checked = store
            .discover(
                &id,
                &[PlaylistEntry {
                    url: address.into(),
                    title: "new-photo.gif".into(),
                    thumbnail: Some(address.into()),
                }],
                1000,
            )
            .unwrap();
        assert_eq!(checked.page.pending.len(), 1);
        let settings = Settings::default();
        let error = store.deliver_pending(&id, &queue, &settings).unwrap_err();
        assert_eq!(error.to_string(), "space_unknown");
        assert_eq!(queue.snapshot().sequence, 0);
        assert!(queue.items().is_empty());
        drop(store);

        let reopened = FollowStore::open(&path).unwrap();
        assert_eq!(reopened.get(&id).unwrap(), checked);
        missing.store(false, Ordering::Relaxed);
        let accepted = reopened.deliver_pending(&id, &queue, &settings).unwrap();
        assert_eq!(accepted.accepted_count, 1);
        assert_eq!(accepted.pending_remaining, 0);
        assert_eq!(queue.items().len(), 1);
        queue.shutdown().await;
    }

    #[tokio::test]
    async fn a_published_follow_photo_keeps_its_new_marker_and_receipt_after_reopening() {
        let (queue, root) = fixture();
        queue.configure_network(true, qdlp_core::connectivity::NetworkState::Offline);
        let page = "https://example.test/gallery";
        let earlier_address = "https://example.test/earlier.gif";
        let renewed_address = "https://example.test/renewed.gif";
        let photo = PhotoAsset::new(page, renewed_address, "photo", "gif").unwrap();
        let entry = || {
            (
                GroupEntry {
                    url: earlier_address.into(),
                    title: photo.filename.clone(),
                    quality: Quality {
                        kind: Kind::Photo,
                        ..Quality::default()
                    },
                    processing: Default::default(),
                },
                Job::Photo {
                    asset: Some(photo.clone()),
                },
            )
        };
        let receipts = BTreeMap::from([(
            earlier_address.into(),
            FollowPhotoReceipt {
                source: page.into(),
                identity: "gallery:fixture:1111111111111111111111111111111111111111".into(),
                address_mark: Some(crate::following::photo_mark(earlier_address)),
            },
        )]);
        let existing = root.join("output").join(&photo.filename);
        fs::write(&existing, b"existing fixture").unwrap();
        let accepted = queue
            .enqueue_group_inner(vec![entry()], "Gallery".into(), Some("page-1"), &receipts)
            .unwrap();
        assert_eq!(queue.follow_new_entries().unwrap()["page-1"].len(), 1);
        queue.shutdown_checked().await.unwrap();
        queue
            .publish_photo(&accepted.ids[0], &photo.filename, b"GIF89aabcdef")
            .unwrap();
        drop(queue);

        let reopened = Queue::open(
            root.join("data"),
            root.join("output"),
            root.join("never-executed.exe"),
            1,
        )
        .unwrap();
        let row = reopened.items().remove(0);
        assert_eq!(row.state, State::Done);
        assert!(matches!(row.job, Job::Photo { asset: None }));
        let output = row.output.unwrap().path;
        assert_eq!(output.file_name().unwrap(), "photo (2).gif");
        assert_eq!(fs::read(output).unwrap(), b"GIF89aabcdef");
        assert_eq!(fs::read(existing).unwrap(), b"existing fixture");
        assert_eq!(reopened.follow_new_entries().unwrap()["page-1"].len(), 1);

        let replay = reopened
            .enqueue_group_inner(vec![entry()], "Gallery".into(), Some("page-1"), &receipts)
            .unwrap();
        assert_eq!(replay.ids, accepted.ids);
        assert!(replay.missing_follow_photos.is_empty());
        assert_eq!(reopened.items().len(), 1);
        assert_eq!(reopened.mark_follow_seen("page-1").unwrap(), 1);
        assert!(reopened.follow_new_entries().unwrap().is_empty());
        reopened.shutdown_checked().await.unwrap();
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
    #[cfg(windows)]
    #[test]
    fn recycling_marks_a_mismatched_result_for_review_and_never_calls_the_shell_twice() {
        let (queue, root) = fixture();
        let source = root.join("owned-source.mp4");
        fs::write(&source, b"owned fixture content").unwrap();
        let output = crate::storage::publish(&source, &root.join("output"), "owned.mp4").unwrap();
        let other = crate::storage::publish(&source, &root.join("output"), "other.mp4").unwrap();
        let mut row = sample();
        row.state = State::Done;
        row.output = Some(output.clone());
        queue.0.items.lock().unwrap().push(row);
        queue.0.store.save(&queue.items()).unwrap();

        let error = queue
            .recycle_output_with("test-id", |path| {
                assert_eq!(path, output.path);
                let journal = queue.0.store.load::<Vec<Download>>().unwrap().unwrap();
                assert_eq!(
                    journal.value[0].recycled_output,
                    Some(RecycledOutput::InProgress)
                );
                Ok(other.identity)
            })
            .unwrap_err();
        assert_eq!(error.to_string(), "history_output_recycle_review");
        assert!(output.strong_matches().unwrap());
        assert!(other.strong_matches().unwrap());
        let journal = queue.0.store.load::<Vec<Download>>().unwrap().unwrap();
        assert_eq!(
            journal.value[0].recycled_output,
            Some(RecycledOutput::Review)
        );
        assert!(
            queue
                .recycle_output_with("test-id", |_| panic!("a review must stop the shell"))
                .is_err()
        );
    }

    #[cfg(windows)]
    #[test]
    fn recycling_rejects_an_identical_copy_with_a_different_identity() {
        let (queue, root) = fixture();
        let source = root.join("original.mp4");
        let bytes = b"identical fixture bytes";
        fs::write(&source, bytes).unwrap();
        let output = crate::storage::publish(&source, &root.join("output"), "owned.mp4").unwrap();
        let mut row = sample();
        row.state = State::Done;
        row.output = Some(output.clone());
        queue.0.items.lock().unwrap().push(row);
        queue.0.store.save(&queue.items()).unwrap();
        let retained = root.join("retained.mp4");
        fs::rename(&output.path, &retained).unwrap();
        fs::copy(&retained, &output.path).unwrap();

        let result =
            queue.recycle_output_with("test-id", |_| panic!("replacement reached the Shell"));
        assert_eq!(
            result.unwrap_err().to_string(),
            "history_output_unavailable"
        );
        assert_eq!(fs::read(&retained).unwrap(), bytes);
        assert_eq!(fs::read(&output.path).unwrap(), bytes);
        assert_eq!(queue.items()[0].recycled_output, None);
    }

    #[cfg(windows)]
    #[test]
    fn a_restored_history_file_regains_its_actions_only_with_the_original_identity_and_bytes() {
        let (queue, root) = fixture();
        let source = root.join("original.mp4");
        let moved = root.join("synthetic-recycle.mp4");
        let bytes = b"QuietDLP synthetic restore fixture";
        fs::write(&source, bytes).unwrap();
        let output =
            crate::storage::publish(&source, &root.join("output"), "restorable.mp4").unwrap();
        let mut row = sample();
        row.state = State::Done;
        row.output = Some(output.clone());
        queue.0.items.lock().unwrap().push(row);
        queue.0.store.save(&queue.items()).unwrap();

        queue
            .recycle_output_with("test-id", |path| {
                fs::rename(path, &moved)?;
                crate::storage::identity(&moved)
            })
            .unwrap();
        let check_unavailable = || {
            assert_eq!(
                queue
                    .verify_restored_output("test-id")
                    .unwrap_err()
                    .to_string(),
                "history_output_restore_unconfirmed"
            );
            assert_eq!(
                queue.items()[0].recycled_output,
                Some(RecycledOutput::Recycled)
            );
        };
        check_unavailable();
        fs::write(&output.path, bytes).unwrap();
        check_unavailable();
        fs::rename(&output.path, root.join("foreign-identical.mp4")).unwrap();
        fs::rename(&moved, &output.path).unwrap();
        fs::write(&output.path, b"changed in place").unwrap();
        check_unavailable();
        fs::write(&output.path, bytes).unwrap();

        queue.verify_restored_output("test-id").unwrap();
        assert_eq!(queue.verified_output_path("test-id").unwrap(), output.path);
        let reopened = Queue::open(
            root.join("data"),
            root.join("output"),
            root.join("never-run.exe"),
            1,
        )
        .unwrap();
        assert_eq!(reopened.items()[0].recycled_output, None);
        assert_eq!(
            reopened.verified_output_path("test-id").unwrap(),
            output.path
        );
        assert_eq!(fs::read(root.join("foreign-identical.mp4")).unwrap(), bytes);
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "puts one newly generated fixture file in the Windows Recycle Bin"]
    fn windows_shell_recycles_a_verified_history_file_and_reopens_the_result() {
        let (queue, root) = fixture();
        let source = root.join("original.mp4");
        fs::write(&source, b"QuietDLP synthetic recycle test").unwrap();
        let output =
            crate::storage::publish(&source, &root.join("output"), "quietdlp-recycle-test.mp4")
                .unwrap();
        let mut row = sample();
        row.state = State::Done;
        row.output = Some(output.clone());
        queue.0.items.lock().unwrap().push(row);
        queue.0.store.save(&queue.items()).unwrap();
        queue.recycle_output_file("test-id").unwrap();
        assert!(!output.path.exists());
        assert_eq!(
            fs::read(&source).unwrap(),
            b"QuietDLP synthetic recycle test"
        );
        drop(queue);

        let reopened = Queue::open(
            root.join("data"),
            root.join("output"),
            root.join("never-run.exe"),
            1,
        )
        .unwrap();
        let items = reopened.items();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].recycled_output, Some(RecycledOutput::Recycled));
        assert!(reopened.recycle_output_file("test-id").is_err());
    }
}
