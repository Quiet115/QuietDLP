use qdlp_core::media::Quality;
use qdlp_engine::{
    queue::Queue,
    storage::{AtomicStore, hash_file},
};
use std::{path::PathBuf, sync::Mutex};
use tauri::{Emitter, Manager};

pub struct Application {
    pub queue: Queue,
    probes: qdlp_engine::probe::ProbeService,
    settings: Mutex<serde_json::Value>,
    settings_store: AtomicStore,
    recovered_settings: bool,
}
fn failure(error: impl std::fmt::Display) -> String {
    error.to_string()
}
#[tauri::command]
pub fn snapshot(state: tauri::State<'_, Application>) -> Result<serde_json::Value, String> {
    let queue = state.queue.snapshot();
    Ok(
        serde_json::json!({"items":queue.items,"queueSequence":queue.sequence,"settings":state.settings.lock().map_err(failure)?.clone(),"version":"0.1.0","cleanupPending":state.probes.cleanup_pending()||state.queue.cleanup_pending(),"recoveredBackup":state.recovered_settings||state.queue.recovered_from_backup()}),
    )
}
#[tauri::command]
pub async fn probe_link(
    url: String,
    playlist: bool,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::probe::ProbeInfo, String> {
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
    url: String,
    quality: Quality,
    state: tauri::State<'_, Application>,
) -> Result<String, String> {
    state.queue.enqueue(&url, quality).map_err(failure)
}
#[tauri::command]
pub async fn pause(id: String, state: tauri::State<'_, Application>) -> Result<(), String> {
    state.queue.pause(&id).await.map_err(failure)
}
#[tauri::command]
pub async fn cancel(id: String, state: tauri::State<'_, Application>) -> Result<(), String> {
    state.queue.cancel(&id).await.map_err(failure)
}
#[tauri::command]
pub fn resume(id: String, state: tauri::State<'_, Application>) -> Result<(), String> {
    state.queue.resume(&id).map_err(failure)
}
#[tauri::command]
pub fn save_settings(
    values: serde_json::Value,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    let values = values.as_object().ok_or("invalid_settings")?;
    let mut current = state.settings.lock().map_err(failure)?;
    let mut next = current.clone();
    for (key, value) in values {
        let valid = match key.as_str() {
            "language" => value.as_str().is_some_and(|v| ["en", "es"].contains(&v)),
            "palette" | "palette_dark" | "palette_light" => value.as_str().is_some_and(|v| {
                ["obsidian", "midnight", "sunset", "neon", "paper", "sky"].contains(&v)
            }),
            "follow_system_mode" | "app_update_check" | "advanced" | "win_metered" => {
                value.is_boolean()
            }
            "max_parallel" => value.as_u64().is_some_and(|v| (1..=8).contains(&v)),
            _ => false,
        };
        if !valid {
            return Err("invalid_settings".into());
        }
        next[key] = value.clone();
    }
    state.settings_store.save(&next).map_err(failure)?;
    state
        .queue
        .set_parallel(next["max_parallel"].as_u64().unwrap_or(3) as usize);
    *current = next;
    Ok(())
}
fn data_directory(app: &tauri::App) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let mut arguments = std::env::args();
    while let Some(argument) = arguments.next() {
        if argument == "--data-dir" {
            return arguments
                .next()
                .map(PathBuf::from)
                .ok_or("missing isolated data directory".into());
        }
    }
    Ok(app.path().app_data_dir()?)
}
pub fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let data = data_directory(app)?;
    let settings_store = AtomicStore::new(&data, "settings")?;
    let loaded_settings = settings_store.load::<serde_json::Value>()?;
    let recovered_settings = loaded_settings.as_ref().is_some_and(|v| v.recovered);
    let settings=loaded_settings.map(|v|v.value).unwrap_or_else(||serde_json::json!({"language":"en","palette":"obsidian","follow_system_mode":false,"palette_dark":"obsidian","palette_light":"paper","max_parallel":3,"app_update_check":true,"advanced":false,"win_metered":true}));
    let engine = app.path().resource_dir()?.join("engines/yt-dlp.exe");
    if engine.is_file()
        && hash_file(&engine)?.0
            != "f5389d3698ecde4ef06f4e6b1ce0294fe9ac1396228c8990b8d3416d6d177a7d"
    {
        return Err("bundled engine checksum mismatch".into());
    }
    let destination = if std::env::args().any(|v| v == "--data-dir") {
        data.join("outputs")
    } else {
        app.path().video_dir()?.join("QuietDLP")
    };
    let probes = qdlp_engine::probe::ProbeService::open(engine.clone(), data.join("probe-work"))?;
    let queue = Queue::open(
        data.join("data"),
        destination,
        engine,
        settings["max_parallel"].as_u64().unwrap_or(3) as usize,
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
