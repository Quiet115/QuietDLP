use qdlp_core::media::Quality;
use qdlp_core::settings::Settings;
use qdlp_engine::{queue::Queue, storage::AtomicStore};
use std::{path::PathBuf, sync::Mutex};
use tauri::{Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

pub struct Application {
    pub queue: Queue,
    probes: qdlp_engine::probe::ProbeService,
    settings: Mutex<Settings>,
    settings_store: AtomicStore,
    recovered_settings: bool,
    local: crate::local::Selections,
    integrity: crate::integrity::Bundle,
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
    state.integrity.ensure().await?;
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
    state.integrity.ensure().await?;
    state.queue.enqueue(&url, quality).map_err(failure)
}
#[derive(serde::Serialize)]
pub struct LocalChoice {
    token: String,
    title: String,
    warning: Option<&'static str>,
    info: qdlp_core::local_media::LocalMediaInfo,
    targets: Vec<LocalTarget>,
}
#[derive(serde::Serialize)]
pub struct LocalTarget {
    id: String,
    quality: Quality,
    ext: String,
    warning: Option<qdlp_core::processing::ConversionWarning>,
}
#[tauri::command]
pub async fn pick_local_input(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Application>,
) -> Result<Option<LocalChoice>, String> {
    crate::access::require_main(&window)?;
    let _picking = state.local.begin_pick()?;
    let (send, receive) = tokio::sync::oneshot::channel();
    window
        .dialog()
        .file()
        .set_parent(&window)
        .pick_file(move |file| {
            let _ = send.send(file);
        });
    let Some(file) = receive.await.map_err(|_| "local_selection_unavailable")? else {
        return Ok(None);
    };
    let path = file.into_path().map_err(|_| "invalid_local_input")?;
    state.integrity.ensure().await?;
    let selected = tokio::task::spawn_blocking(move || {
        qdlp_engine::conversion::SelectedInput::from_native_selection(&path)
    })
    .await
    .map_err(|_| "local_selection_unavailable")?
    .map_err(|_| "invalid_local_input")?;
    let info = state
        .queue
        .inspect_conversion(&selected)
        .await
        .map_err(failure)?;
    let targets = qdlp_core::processing::convert_targets()
        .into_iter()
        .filter(|target| {
            if target.quality.kind == qdlp_core::media::Kind::Audio {
                info.has_audio
            } else {
                info.kind == qdlp_core::media::Kind::Video
            }
        })
        .map(|target| {
            let warning = qdlp_core::processing::conversion_warning_for_encoding(
                &target,
                info.lossless_encoding(),
            );
            LocalTarget {
                id: target.id,
                quality: target.quality,
                ext: target.ext,
                warning,
            }
        })
        .collect();
    let title = selected.title();
    let warning = selected.warning_key();
    let token = state.local.store(selected)?;
    Ok(Some(LocalChoice {
        token,
        title,
        warning,
        info,
        targets,
    }))
}
#[tauri::command]
pub fn clear_local_input(
    window: tauri::WebviewWindow,
    token: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    state.local.clear(&token)
}
#[tauri::command]
pub async fn enqueue_local(
    window: tauri::WebviewWindow,
    token: String,
    target: String,
    state: tauri::State<'_, Application>,
) -> Result<String, String> {
    crate::access::require_main(&window)?;
    state.integrity.ensure().await?;
    let selected = state.local.get(&token)?;
    let id = state
        .queue
        .enqueue_conversion(selected, &target)
        .map_err(failure)?;
    state.local.clear(&token)?;
    Ok(id)
}
#[tauri::command]
pub async fn reselect_local(
    window: tauri::WebviewWindow,
    token: String,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    state.integrity.ensure().await?;
    state
        .queue
        .reselect_conversion(&id, state.local.get(&token)?)
        .map_err(failure)?;
    state.queue.resume(&id).map_err(failure)?;
    state.local.clear(&token)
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
pub async fn resume(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    state.integrity.ensure().await?;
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
    let engines = app.path().resource_dir()?.join("engines");
    let engine = engines.join("yt-dlp.exe");
    let destination = if app.state::<crate::startup::Startup>().data.is_some() {
        data.join("outputs")
    } else {
        app.path().video_dir()?.join("QuietDLP")
    };
    let probes = qdlp_engine::probe::ProbeService::open(engine.clone(), data.join("probe-work"))?;
    let queue = Queue::open_with_conversion(
        data.join("data"),
        destination,
        engine,
        engines.join("ffmpeg.exe"),
        engines.join("ffprobe.exe"),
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
        local: crate::local::Selections::default(),
        integrity: crate::integrity::Bundle::new(engines),
    });
    Ok(())
}
