use qdlp_core::media::Quality;
use qdlp_core::settings::Settings;
use qdlp_engine::{
    queue::Queue,
    storage::{AtomicStore, hash_file},
};
use std::{path::PathBuf, sync::Mutex};
use tauri::{Emitter, Manager};

pub struct Application {
    pub queue: Queue,
    probes: qdlp_engine::probe::ProbeService,
    settings: Mutex<Settings>,
    settings_store: AtomicStore,
    recovered_settings: bool,
}
fn failure(error: impl std::fmt::Display) -> String {
    error.to_string()
}
#[tauri::command]
pub fn incoming(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, crate::startup::LaunchState>,
) -> Result<qdlp_core::launch::IncomingBatch, String> {
    crate::access::require_main(&window)?;
    state.snapshot()
}
#[tauri::command]
pub fn ack_incoming(
    window: tauri::WebviewWindow,
    url: Option<String>,
    state: tauri::State<'_, crate::startup::LaunchState>,
) -> Result<qdlp_core::launch::IncomingBatch, String> {
    crate::access::require_main(&window)?;
    state.acknowledge(url.as_deref())
}
#[tauri::command]
pub fn snapshot(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Application>,
) -> Result<serde_json::Value, String> {
    crate::access::require_main(&window)?;
    let queue = state.queue.snapshot();
    Ok(
        serde_json::json!({"items":queue.items,"queueSequence":queue.sequence,"settings":state.settings.lock().map_err(failure)?.clone(),"version":"0.1.0","cleanupPending":state.probes.cleanup_pending()||state.queue.cleanup_pending(),"quarantinedScratch":state.probes.quarantined_scratch()||state.queue.quarantined_scratch(),"recoveredBackup":state.recovered_settings||state.queue.recovered_from_backup()}),
    )
}
#[tauri::command]
pub async fn probe_link(
    window: tauri::WebviewWindow,
    url: String,
    playlist: bool,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::probe::ProbeInfo, String> {
    crate::access::require_main(&window)?;
    state
        .probes
        .inspect(
            &url,
            if playlist {
                qdlp_engine::probe::ProbeMode::Playlist
            } else {
                qdlp_engine::probe::ProbeMode::Single
            },
        )
        .await
        .map_err(failure)
}
#[tauri::command]
pub async fn enqueue(
    window: tauri::WebviewWindow,
    url: String,
    quality: Quality,
    state: tauri::State<'_, Application>,
) -> Result<String, String> {
    crate::access::require_main(&window)?;
    state.queue.enqueue(&url, quality).map_err(failure)
}
#[tauri::command]
pub async fn pause(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    state.queue.pause(&id).await.map_err(failure)
}
#[tauri::command]
pub async fn cancel(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    state.queue.cancel(&id).await.map_err(failure)
}
#[tauri::command]
pub fn resume(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    state.queue.resume(&id).map_err(failure)
}
#[tauri::command]
pub fn save_settings(
    window: tauri::WebviewWindow,
    values: serde_json::Value,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let mut current = state.settings.lock().map_err(failure)?;
    let next = current.updated(&values).map_err(failure)?;
    state
        .settings_store
        .save(&next)
        .map_err(|_| "settings_save_failed".to_owned())?;
    state.queue.set_parallel(next.max_parallel());
    *current = next;
    Ok(())
}
fn data_directory(app: &tauri::App) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if let Some(data) = &app.state::<crate::startup::Startup>().data {
        return Ok(data.clone());
    }
    Ok(app.path().app_data_dir()?)
}
pub fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let data = data_directory(app)?;
    let settings_store = AtomicStore::new(&data, "settings")?;
    let loaded_settings = settings_store.load::<Settings>()?;
    let recovered_settings = loaded_settings.as_ref().is_some_and(|v| v.recovered);
    let settings = loaded_settings.map(|v| v.value).unwrap_or_default();
    let engine = app.path().resource_dir()?.join("engines/yt-dlp.exe");
    if engine.is_file()
        && hash_file(&engine)?.0
            != "f5389d3698ecde4ef06f4e6b1ce0294fe9ac1396228c8990b8d3416d6d177a7d"
    {
        return Err("bundled engine checksum mismatch".into());
    }
    let destination = if app.state::<crate::startup::Startup>().data.is_some() {
        data.join("outputs")
    } else {
        app.path().video_dir()?.join("QuietDLP")
    };
    let probes = qdlp_engine::probe::ProbeService::open(engine.clone(), data.join("probe-work"))?;
    let queue = Queue::open(
        data.join("data"),
        destination,
        engine,
        settings.max_parallel(),
    )?;
    let mut updates = queue.subscribe();
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        loop {
            match updates.recv().await {
                Ok(item) => {
                    let _ = handle.emit_to("main", "queue-item-changed", item);
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                    updates = updates.resubscribe();
                    if let Some(state) = handle.try_state::<Application>() {
                        let _ = handle.emit_to("main", "queue-reset", state.queue.snapshot());
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    });
    app.manage(Application {
        queue,
        probes,
        settings: Mutex::new(settings),
        settings_store,
        recovered_settings,
    });
    Ok(())
}
