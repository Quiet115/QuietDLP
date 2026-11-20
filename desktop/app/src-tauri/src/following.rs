//! Native lifecycle for the engine controller; no UI or direct network transport.

use qdlp_core::{connectivity::NetworkState, settings::Settings};
use qdlp_engine::{
    engine_schedule::{UpdatePolicy, UpdateStatus, run_download_engine_updates},
    engines::EngineManager,
    follow_scheduler::{FollowScheduler, TickReport},
    following::FollowStore,
    probe::ProbeService,
    queue::Queue,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use tauri::Emitter;
use tokio::sync::watch;

pub fn request_exit(app: tauri::AppHandle, worker: Arc<Worker>) {
    if worker.closed() {
        app.exit(0);
        return;
    }
    if !worker.begin_shutdown() {
        return;
    }
    let _ = app.emit_to("main", "exit-state-changed", worker.shutdown_status());
    tauri::async_runtime::spawn(async move {
        if worker.shutdown().await.is_ok() {
            app.exit(0);
        } else {
            let _ = app.emit_to("main", "exit-state-changed", worker.shutdown_status());
            crate::tray::show_main(&app);
        }
    });
}
struct Lifecycle {
    scheduler: Option<FollowScheduler>,
    task: Option<tauri::async_runtime::JoinHandle<()>>,
    engine_task: Option<tauri::async_runtime::JoinHandle<()>>,
    stopped: bool,
}
struct Active(Arc<AtomicBool>);
impl Drop for Active {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
struct Closing<'a>(&'a AtomicBool);
impl Drop for Closing<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
pub struct Worker {
    store: Arc<FollowStore>,
    settings: watch::Sender<Settings>,
    network: watch::Sender<NetworkState>,
    engine_policy: watch::Sender<UpdatePolicy>,
    engine_status: watch::Sender<UpdateStatus>,
    stop: watch::Sender<bool>,
    reports: watch::Receiver<Arc<TickReport>>,
    error: watch::Sender<Option<&'static str>>,
    shutdown_error: watch::Sender<Option<&'static str>>,
    running: Arc<AtomicBool>,
    queue: Queue,
    closing: AtomicBool,
    closed: AtomicBool,
    shutdown_lock: tokio::sync::Mutex<()>,
    lifecycle: Mutex<Lifecycle>,
}
impl Worker {
    pub fn new(
        store: Arc<FollowStore>,
        probes: ProbeService,
        queue: Queue,
        settings: Settings,
    ) -> Self {
        let scheduler = FollowScheduler::new(store.clone(), probes, queue.clone());
        let reports = scheduler.subscribe_reports();
        let policy = UpdatePolicy {
            enabled: settings.values()["auto_update"] == true,
            network: NetworkState::Unknown,
            avoid_metered: settings.values()["win_metered"] == true,
        };
        Self {
            store,
            settings: watch::channel(settings).0,
            network: watch::channel(NetworkState::Unknown).0,
            engine_policy: watch::channel(policy).0,
            engine_status: watch::channel(UpdateStatus::Disabled).0,
            stop: watch::channel(false).0,
            reports,
            error: watch::channel(None).0,
            shutdown_error: watch::channel(None).0,
            running: Arc::new(AtomicBool::new(false)),
            queue,
            closing: AtomicBool::new(false),
            closed: AtomicBool::new(false),
            shutdown_lock: tokio::sync::Mutex::new(()),
            lifecycle: Mutex::new(Lifecycle {
                scheduler: Some(scheduler),
                task: None,
                engine_task: None,
                stopped: false,
            }),
        }
    }
    pub fn update_settings(&self, settings: Settings) {
        self.engine_policy.send_if_modified(|policy| {
            let next = UpdatePolicy {
                enabled: settings.values()["auto_update"] == true,
                avoid_metered: settings.values()["win_metered"] == true,
                ..*policy
            };
            let changed = *policy != next;
            *policy = next;
            changed
        });
        self.settings.send_replace(settings);
    }
    pub fn update_network(&self, network: NetworkState) {
        self.engine_policy.send_if_modified(|policy| {
            let changed = policy.network != network;
            policy.network = network;
            changed
        });
        self.network.send_if_modified(|old| {
            if *old == network {
                false
            } else {
                *old = network;
                true
            }
        });
    }
    pub fn start_engine_updates(
        &self,
        manager: Arc<EngineManager>,
    ) -> Result<watch::Receiver<UpdateStatus>, String> {
        let mut lifecycle = self.lifecycle.lock().map_err(|_| "engine_update_failed")?;
        if lifecycle.stopped || lifecycle.engine_task.is_some() {
            return Err("engine_update_failed".into());
        }
        let status = self.engine_status.subscribe();
        lifecycle.engine_task = Some(tauri::async_runtime::spawn(run_download_engine_updates(
            manager,
            crate::integrity::bundled_downloader_version(),
            self.engine_policy.subscribe(),
            self.stop.subscribe(),
            self.engine_status.clone(),
        )));
        Ok(status)
    }
    pub fn engine_update_status(&self) -> UpdateStatus {
        self.engine_status.borrow().clone()
    }
    pub fn start(&self, bundle: Arc<crate::integrity::Bundle>) -> Result<(), String> {
        let mut lifecycle = self.lifecycle.lock().map_err(|_| "follow_service_failed")?;
        if lifecycle.stopped {
            return Err("follow_service_stopped".into());
        }
        let scheduler = lifecycle.scheduler.take().ok_or("follow_service_started")?;
        let stop = self.stop.subscribe();
        let running = self.running.clone();
        let error = self.error.clone();
        let store = self.store.clone();
        let settings = self.settings.subscribe();
        let network = self.network.subscribe();
        running.store(true, Ordering::Release);
        let active = Active(running);
        lifecycle.task = Some(tauri::async_runtime::spawn(async move {
            let _active = active;
            if let Err(key) = run_verified(store, scheduler, bundle, settings, network, stop).await
            {
                error.send_replace(Some(key));
            }
        }));
        Ok(())
    }
    pub async fn shutdown(&self) -> Result<(), String> {
        let _shutdown = self.shutdown_lock.lock().await;
        if self.closed() {
            return Ok(());
        }
        self.closing.store(true, Ordering::Release);
        let _closing = Closing(&self.closing);
        let (task, engine_task) = {
            let mut lifecycle = self
                .lifecycle
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            lifecycle.stopped = true;
            self.stop.send_replace(true);
            lifecycle.scheduler.take();
            (lifecycle.task.take(), lifecycle.engine_task.take())
        };
        let joined = if let Some(task) = task {
            task.await.map_err(|_| "follow_service_failed".to_owned())
        } else {
            Ok(())
        };
        // An activation already writing or probing must reach its atomic boundary.
        if let Some(task) = engine_task {
            let _ = task.await;
        }
        let saved = self.queue.shutdown_checked().await.map_err(|error| {
            let key = if error.to_string() == "history_save_failed" {
                "history_save_failed"
            } else {
                "follow_service_failed"
            };
            self.error.send_replace(Some(key));
            key.to_owned()
        });
        match joined.and(saved) {
            Ok(()) => {
                self.shutdown_error.send_replace(None);
                self.error.send_if_modified(|error| {
                    if matches!(
                        *error,
                        Some("history_save_failed" | "follow_service_failed")
                    ) {
                        *error = None;
                        true
                    } else {
                        false
                    }
                });
                self.closed.store(true, Ordering::Release);
                Ok(())
            }
            Err(error) => {
                let key = if error == "history_save_failed" {
                    "history_save_failed"
                } else {
                    "follow_service_failed"
                };
                self.shutdown_error.send_replace(Some(key));
                self.error.send_replace(Some(key));
                Err(key.into())
            }
        }
    }
    pub fn begin_shutdown(&self) -> bool {
        self.closing
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }
    pub fn closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }
    pub fn has_background_work(&self) -> bool {
        !self.closing.load(Ordering::Acquire)
            && !*self.stop.borrow()
            && (self.queue.desktop_activity().0.is_some() || self.store.has_pages())
    }
    pub fn snapshot(&self) -> serde_json::Value {
        let report = self.reports.borrow();
        serde_json::json!({"running":self.running.load(Ordering::Acquire),"error":*self.error.borrow(),"shutdown":self.shutdown_status(),"checked":report.checked,"accepted":report.accepted,"blocked":report.blocked,"failures":report.failures.iter().map(|failure|serde_json::json!({"pageId":failure.page_id,"key":failure.key})).collect::<Vec<_>>()})
    }
    pub fn network_wait(&self, settings: &Settings) -> Option<&'static str> {
        self.network
            .borrow()
            .waiting_key(settings.values()["win_metered"] == true)
    }
    pub async fn while_open<T>(
        &self,
        work: impl std::future::Future<Output = Result<T, String>>,
    ) -> Result<T, String> {
        if self.closing.load(Ordering::Acquire)
            || self
                .lifecycle
                .lock()
                .map_err(|_| "follow_service_failed")?
                .stopped
        {
            return Err("follow_service_stopped".into());
        }
        let mut stop = self.stop.subscribe();
        tokio::select! {biased;
            _=wait_for_stop(&mut stop)=>Err("follow_service_stopped".into()),
            result=work=>result,
        }
    }
    pub fn shutdown_status(&self) -> serde_json::Value {
        let error = *self.shutdown_error.borrow();
        let phase = if self.closed() {
            "ready"
        } else if self.closing.load(Ordering::Acquire) {
            "saving"
        } else if error.is_some() {
            "failed"
        } else {
            "open"
        };
        serde_json::json!({"phase":phase,"error":error})
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.send_replace(true);
    }
}
async fn wait_for_stop(stop: &mut watch::Receiver<bool>) {
    loop {
        if *stop.borrow_and_update() || stop.changed().await.is_err() {
            return;
        }
    }
}
async fn run_verified(
    store: Arc<FollowStore>,
    scheduler: FollowScheduler,
    bundle: Arc<crate::integrity::Bundle>,
    settings: watch::Receiver<Settings>,
    network: watch::Receiver<NetworkState>,
    mut stop: watch::Receiver<bool>,
) -> Result<(), &'static str> {
    let mut changes = store.subscribe_changes();
    loop {
        if *stop.borrow() {
            return Ok(());
        }
        if !store
            .snapshot()
            .map_err(|_| "follow_service_failed")?
            .is_empty()
        {
            break;
        }
        tokio::select! {biased;
            _=wait_for_stop(&mut stop)=>return Ok(()),
            changed=changes.changed()=>changed.map_err(|_|"follow_service_failed")?,
        }
    }
    tokio::select! {biased;
        _=wait_for_stop(&mut stop)=>return Ok(()),
        result=bundle.ensure()=>result.map_err(|key| match key.as_str(){"engine_missing"=>"engine_missing","engine_checksum_mismatch"=>"engine_checksum_mismatch",_=>"engine_verification_failed"})?,
    }
    scheduler
        .run(settings, network, stop)
        .await
        .map_err(|_| "follow_service_failed")
}

#[cfg(test)]
mod tests {
    use super::*;
    use qdlp_core::{connectivity::NetworkState, settings::Settings};
    use std::{
        fs,
        path::PathBuf,
        sync::Arc,
        time::{Duration, SystemTime, UNIX_EPOCH},
    };
    fn fixture() -> (
        PathBuf,
        Arc<qdlp_engine::following::FollowStore>,
        qdlp_engine::probe::ProbeService,
        qdlp_engine::queue::Queue,
    ) {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/test-fixtures");
        fs::create_dir_all(&base).unwrap();
        let root = base.join(format!(
            "follow-native-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let store = Arc::new(qdlp_engine::following::FollowStore::open(&root).unwrap());
        let probes = qdlp_engine::probe::ProbeService::open(
            root.join("unverified-engine.exe"),
            root.join("probe-work"),
        )
        .unwrap();
        let queue = qdlp_engine::queue::Queue::open(
            root.join("queue"),
            root.join("outputs"),
            root.join("unverified-engine.exe"),
            1,
        )
        .unwrap();
        queue.configure_network(true, NetworkState::Offline);
        (root, store, probes, queue)
    }
    #[tokio::test]
    async fn engine_updates_observe_native_settings_and_network_events_without_scheduling_remote_io()
     {
        let (root, store, probes, queue) = fixture();
        let worker = Worker::new(store, probes, queue, Settings::default());
        let manager = Arc::new(EngineManager::new(root.join("managed")).unwrap());
        let mut status = worker.start_engine_updates(manager.clone()).unwrap();
        async fn wait(status: &mut watch::Receiver<UpdateStatus>, expected: UpdateStatus) {
            tokio::time::timeout(
                Duration::from_secs(5),
                status.wait_for(|state| *state == expected),
            )
            .await
            .unwrap()
            .unwrap();
        }
        wait(
            &mut status,
            UpdateStatus::WaitingForNetwork("network_status_unknown"),
        )
        .await;
        worker.update_network(NetworkState::Metered);
        wait(
            &mut status,
            UpdateStatus::WaitingForNetwork("waiting_unmetered"),
        )
        .await;
        let disabled = Settings::default()
            .updated(&serde_json::json!({"auto_update":false}))
            .unwrap();
        worker.update_settings(disabled);
        wait(&mut status, UpdateStatus::Disabled).await;
        worker.shutdown().await.unwrap();
        assert!(manager.pointer().unwrap().is_none());
        assert!(worker.start_engine_updates(manager).is_err());
    }

    #[tokio::test]
    async fn stopping_cancels_inflight_follow_actions_and_rejects_later_actions() {
        let (_, store, probes, queue) = fixture();
        let worker = Worker::new(store, probes, queue, Settings::default());
        assert_eq!(worker.while_open(async { Ok(7) }).await.unwrap(), 7);
        let (send, receive) = tokio::sync::oneshot::channel();
        let work = worker.while_open(async {
            let _ = send.send(());
            std::future::pending::<Result<(), String>>().await
        });
        let stop = async {
            receive.await.unwrap();
            worker.shutdown().await.unwrap();
        };
        let (result, ()) =
            tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(work, stop) })
                .await
                .unwrap();
        assert_eq!(result.unwrap_err(), "follow_service_stopped");
        assert_eq!(
            worker.while_open(async { Ok(1) }).await.unwrap_err(),
            "follow_service_stopped"
        );
        worker.update_network(NetworkState::Offline);
        assert_eq!(
            worker.network_wait(&Settings::default()),
            Some("waiting_connection")
        );
    }
    #[tokio::test]
    async fn an_empty_native_worker_can_start_once_and_stop_without_launching_engines() {
        let (root, store, probes, queue) = fixture();
        let worker = Worker::new(store, probes.clone(), queue.clone(), Settings::default());
        worker
            .start(Arc::new(crate::integrity::Bundle::new(
                root.join("missing-engines"),
            )))
            .unwrap();
        assert_eq!(
            worker
                .start(Arc::new(crate::integrity::Bundle::new(
                    root.join("missing-engines")
                )))
                .unwrap_err(),
            "follow_service_started"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(worker.snapshot()["error"].is_null());
        assert!(!probes.busy());
        assert!(!worker.closed());
        assert!(worker.begin_shutdown());
        assert!(!worker.begin_shutdown());
        assert!(!worker.closed());
        tokio::time::timeout(Duration::from_secs(5), worker.shutdown())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(worker.snapshot()["running"], false);
        assert!(worker.closed());
        assert!(worker.snapshot()["error"].is_null());
        assert_eq!(
            worker
                .start(Arc::new(crate::integrity::Bundle::new(root)))
                .unwrap_err(),
            "follow_service_stopped"
        );
        assert!(queue.items().is_empty());
        queue.shutdown().await;
    }
    #[tokio::test]
    async fn adding_a_page_requires_the_verified_bundle_before_any_check_or_admission() {
        for altered in [false, true] {
            let (root, store, probes, queue) = fixture();
            let engines = root.join("engines");
            if altered {
                fs::create_dir(&engines).unwrap();
                fs::write(
                    engines.join("ffmpeg.exe"),
                    b"not an executable or a trusted engine",
                )
                .unwrap();
            }
            let worker = Worker::new(
                store.clone(),
                probes.clone(),
                queue.clone(),
                Settings::default(),
            );
            worker.update_network(NetworkState::Unmetered);
            worker
                .start(Arc::new(crate::integrity::Bundle::new(engines)))
                .unwrap();
            tokio::time::sleep(Duration::from_millis(50)).await;
            assert!(worker.snapshot()["error"].is_null());
            store
                .add(
                    qdlp_core::follow::FollowedPage {
                        id: "synthetic".into(),
                        url: "https://fixture.invalid/channel".into(),
                        title: "Synthetic".into(),
                        thumbnail: None,
                        engine: qdlp_core::follow::FollowEngine::YtDlp,
                        quality: qdlp_core::media::Quality::default(),
                        auto: true,
                        days: 1.0,
                        last_check: 0,
                        last_error: None,
                        counter: 0,
                        pending: vec![],
                    },
                    &[],
                )
                .unwrap();
            let before = store.snapshot().unwrap();
            let bytes = fs::read(root.join("follows.json")).unwrap();
            tokio::time::timeout(Duration::from_secs(3), async {
                while worker.snapshot()["error"].is_null() || worker.snapshot()["running"] == true {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            })
            .await
            .unwrap();
            assert_eq!(
                worker.snapshot()["error"],
                if altered {
                    "engine_checksum_mismatch"
                } else {
                    "engine_missing"
                }
            );
            assert!(!probes.busy());
            assert!(queue.items().is_empty());
            assert_eq!(store.snapshot().unwrap(), before);
            assert_eq!(fs::read(root.join("follows.json")).unwrap(), bytes);
            worker.shutdown().await.unwrap();
            queue.shutdown().await;
        }
    }
    #[tokio::test]
    async fn shutdown_reports_a_queue_flush_failure_through_the_native_status() {
        let (root, store, probes, queue) = fixture();
        fs::write(
            root.join("unverified-engine.exe"),
            b"synthetic placeholder, never executed",
        )
        .unwrap();
        queue
            .enqueue(
                "https://fixture.invalid/wait",
                qdlp_core::media::Quality::default(),
            )
            .unwrap();
        let before = fs::read(root.join("queue/queue.json")).unwrap();
        fs::create_dir(root.join("queue/queue.bak")).unwrap();
        let worker = Worker::new(store, probes.clone(), queue.clone(), Settings::default());
        worker
            .start(Arc::new(crate::integrity::Bundle::new(
                root.join("missing-engines"),
            )))
            .unwrap();
        assert_eq!(worker.shutdown().await.unwrap_err(), "history_save_failed");
        assert_eq!(worker.snapshot()["error"], "history_save_failed");
        assert_eq!(worker.snapshot()["running"], false);
        assert!(!probes.busy());
        assert_eq!(queue.in_use(), 0);
        assert_eq!(queue.items()[0].state, qdlp_engine::queue::State::Paused);
        assert_eq!(fs::read(root.join("queue/queue.json")).unwrap(), before);
        assert!(!worker.closed());
        assert!(worker.begin_shutdown());
        assert!(!worker.begin_shutdown());
        fs::remove_dir(root.join("queue/queue.bak")).unwrap();
        worker.shutdown().await.unwrap();
        assert!(worker.closed());
        assert!(worker.snapshot()["error"].is_null());
        assert_ne!(fs::read(root.join("queue/queue.json")).unwrap(), before);
        let reopened = qdlp_engine::queue::Queue::open(
            root.join("queue"),
            root.join("outputs"),
            root.join("unverified-engine.exe"),
            1,
        )
        .unwrap();
        assert_eq!(reopened.items()[0].state, qdlp_engine::queue::State::Paused);
    }
}
