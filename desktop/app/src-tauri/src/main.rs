#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod access;
mod commands;
use tauri::Manager;
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(commands::setup)
        .invoke_handler(tauri::generate_handler![
            commands::snapshot,
            commands::probe_link,
            commands::enqueue,
            commands::pause,
            commands::cancel,
            commands::resume,
            commands::save_settings
        ])
        .build(tauri::generate_context!())
        .expect("QuietDLP failed to start")
        .run(|handle, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                let state = handle.state::<commands::Application>();
                let queue = state.queue.clone();
                if queue.items().iter().any(|item| {
                    matches!(
                        item.state,
                        qdlp_engine::queue::State::Downloading | qdlp_engine::queue::State::Queued
                    )
                }) {
                    api.prevent_exit();
                    let app = handle.clone();
                    tauri::async_runtime::spawn(async move {
                        queue.shutdown().await;
                        app.exit(0);
                    });
                }
            }
        });
}
