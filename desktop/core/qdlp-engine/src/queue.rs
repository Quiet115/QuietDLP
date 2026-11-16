use crate::{
    process::ManagedProcess,
    storage::{AtomicStore, OwnedOutput, publish},
};
use qdlp_core::{input::web_url, media::Quality};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs, io,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
use tokio::sync::{Semaphore, broadcast, mpsc};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Queued,
    Downloading,
    Paused,
    Canceled,
    Done,
    Failed,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Download {
    pub id: String,
    pub url: String,
    pub title: String,
    pub quality: Quality,
    pub state: State,
    pub progress: f64,
    pub message: Option<String>,
    pub output: Option<OwnedOutput>,
}
enum Control {
    Pause,
    Cancel,
}
struct Inner {
    items: Mutex<Vec<Download>>,
    store: AtomicStore,
    stage: PathBuf,
    destination: PathBuf,
    engine: PathBuf,
    running: Mutex<HashMap<String, mpsc::Sender<Control>>>,
    slots: Arc<Semaphore>,
    events: broadcast::Sender<Vec<Download>>,
}
#[derive(Clone)]
pub struct Queue(Arc<Inner>);
static NEXT: AtomicU64 = AtomicU64::new(1);
impl Queue {
    pub fn open(
        data: PathBuf,
        destination: PathBuf,
        engine: PathBuf,
        parallel: usize,
    ) -> io::Result<Self> {
        fs::create_dir_all(&data)?;
        fs::create_dir_all(&destination)?;
        let store = AtomicStore::new(&data, "queue")?;
        let mut items = store
            .load::<Vec<Download>>()?
            .map(|v| v.value)
            .unwrap_or_default();
        for item in &mut items {
            if matches!(item.state, State::Queued | State::Downloading) {
                item.state = State::Paused;
                item.message = Some("interrupted".into());
            }
        }
        let stage = data.join("work");
        fs::create_dir_all(&stage)?;
        let (events, _) = broadcast::channel(64);
        Ok(Self(Arc::new(Inner {
            items: Mutex::new(items),
            store,
            stage,
            destination,
            engine,
            running: Mutex::new(HashMap::new()),
            slots: Arc::new(Semaphore::new(parallel.clamp(1, 8))),
            events,
        })))
    }
    pub fn subscribe(&self) -> broadcast::Receiver<Vec<Download>> {
        self.0.events.subscribe()
    }
    pub fn items(&self) -> Vec<Download> {
        self.0
            .items
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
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
        let mut next = items.clone();
        let item = next
            .iter_mut()
            .find(|item| item.id == id)
            .ok_or_else(|| io::Error::other("download not found"))?;
        operation(item);
        if persist {
            self.0.store.save(&next)?;
        }
        *items = next.clone();
        drop(items);
        let _ = self.0.events.send(next);
        Ok(())
    }
    pub fn enqueue(&self, url: &str, quality: Quality) -> io::Result<String> {
        let url = web_url(url).ok_or_else(|| io::Error::other("invalid_url"))?;
        quality.arguments().map_err(io::Error::other)?;
        if !self.0.engine.is_file() {
            return Err(io::Error::other("engine_missing"));
        }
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
                    id: id.clone(),
                    title: url.clone(),
                    url,
                    quality,
                    state: State::Queued,
                    progress: 0.0,
                    message: None,
                    output: None,
                },
            );
            self.0.store.save(&next)?;
            *items = next;
        }
        self.start(id.clone())?;
        Ok(id)
    }
    fn start(&self, id: String) -> io::Result<()> {
        let (control_tx, control_rx) = mpsc::channel(2);
        {
            let mut running = self
                .0
                .running
                .lock()
                .map_err(|_| io::Error::other("queue unavailable"))?;
            if running.contains_key(&id) {
                return Err(io::Error::other("already_running"));
            }
            running.insert(id.clone(), control_tx);
        }
        let queue = self.clone();
        tokio::spawn(async move {
            if let Err(error) = queue.run(&id, control_rx).await {
                let _ = queue.change(
                    &id,
                    |item| {
                        item.state = State::Failed;
                        item.message = Some(error.to_string());
                    },
                    true,
                );
            }
            if let Ok(mut running) = queue.0.running.lock() {
                running.remove(&id);
            }
        });
        Ok(())
    }
    async fn run(&self, id: &str, mut control: mpsc::Receiver<Control>) -> io::Result<()> {
        let permit = tokio::select! {
            slot=self.0.slots.clone().acquire_owned()=>slot.map_err(io::Error::other)?,
            request=control.recv()=>{self.stop_state(id,request)?;return Ok(());}
        };
        let item = self
            .items()
            .into_iter()
            .find(|v| v.id == id)
            .ok_or_else(|| io::Error::other("download not found"))?;
        let work = self.0.stage.join(id);
        fs::create_dir_all(&work)?;
        let mut args: Vec<String> = vec![
            "--ignore-config".into(),
            "--no-cache-dir".into(),
            "--no-playlist".into(),
            "--continue".into(),
            "--newline".into(),
            "--progress-template".into(),
            "download:%(progress)j".into(),
            "-o".into(),
            "%(title).100B [%(id)s].%(ext)s".into(),
        ];
        args.extend(item.quality.arguments().map_err(io::Error::other)?);
        args.extend(["--".into(), item.url]);
        let (lines, mut rx) = mpsc::channel(128);
        let mut child = ManagedProcess::spawn(&self.0.engine, &args, &work, lines)?;
        self.change(
            id,
            |item| {
                item.state = State::Downloading;
                item.message = None;
            },
            true,
        )?;
        let mut last = std::time::Instant::now();
        let mut failure = String::new();
        let mut reading = true;
        let status = loop {
            tokio::select! {
                request=control.recv()=>{child.cancel().await?;self.stop_state(id,request)?;return Ok(());},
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
        drop(permit);
        if !status.success() {
            return Err(io::Error::other(if failure.is_empty() {
                "download_failed".into()
            } else {
                failure
            }));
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
        let output = publish(&source.path(), &self.0.destination, &name)?;
        self.change(
            id,
            |item| {
                item.title = name;
                item.state = State::Done;
                item.progress = 100.0;
                item.output = Some(output);
            },
            true,
        )
    }
    fn stop_state(&self, id: &str, control: Option<Control>) -> io::Result<()> {
        self.change(
            id,
            |item| {
                item.state = if matches!(control, Some(Control::Pause)) {
                    State::Paused
                } else {
                    State::Canceled
                };
            },
            true,
        )
    }
    pub async fn pause(&self, id: &str) -> io::Result<()> {
        self.control(id, Control::Pause).await
    }
    pub async fn cancel(&self, id: &str) -> io::Result<()> {
        self.control(id, Control::Cancel).await
    }
    async fn control(&self, id: &str, request: Control) -> io::Result<()> {
        let sender = self
            .0
            .running
            .lock()
            .map_err(|_| io::Error::other("queue unavailable"))?
            .get(id)
            .cloned()
            .ok_or_else(|| io::Error::other("not_running"))?;
        sender.send(request).await.map_err(io::Error::other)
    }
    pub fn resume(&self, id: &str) -> io::Result<()> {
        let item = self
            .items()
            .into_iter()
            .find(|item| item.id == id)
            .ok_or_else(|| io::Error::other("download not found"))?;
        if !matches!(item.state, State::Paused | State::Canceled | State::Failed) {
            return Err(io::Error::other("not_resumable"));
        }
        self.change(
            id,
            |item| {
                item.state = State::Queued;
                item.message = None;
            },
            true,
        )?;
        self.start(id.into())
    }
    pub async fn shutdown(&self) {
        let controls = self
            .0
            .running
            .lock()
            .map(|r| r.values().cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        for sender in controls {
            let _ = sender.send(Control::Pause).await;
        }
        for _ in 0..100 {
            if self.0.running.lock().map(|r| r.is_empty()).unwrap_or(true) {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    }
}
