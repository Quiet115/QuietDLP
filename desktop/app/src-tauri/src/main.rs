#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod access;
#[cfg(test)]
mod assets;
mod commands;
mod integrity;
mod local;
mod startup;
use tauri::{Emitter, Manager};
fn main() {
    let mut context = tauri::generate_context!();
    let startup =
        startup::Startup::parse(std::env::args_os().skip(1), &context.config().identifier)
            .expect("Invalid QuietDLP startup arguments");
    startup.configure(&mut context);
    let incoming = startup::LaunchState::new(startup.links.clone());
    tauri::Builder::default()
        .manage(startup)
        .manage(incoming)
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if app.state::<startup::LaunchState>().offer(&args) {
                let _ = app.emit_to("main", "launch-links-available", ());
            }
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(commands::setup)
        .invoke_handler(tauri::generate_handler![
            commands::snapshot,
            commands::save_site_rule,
            commands::remove_site_rule,
            commands::prepare_filename,
            commands::prepare_feedback,
            commands::incoming,
            commands::ack_incoming,
            commands::probe_link,
            commands::enqueue,
            commands::enqueue_group,
            commands::pick_local_input,
            commands::clear_local_input,
            commands::enqueue_local,
            commands::reselect_local,
            commands::set_history_hidden,
            commands::pause,
            commands::cancel,
            commands::resume,
            commands::save_settings
        ])
        .build(context)
        .expect("QuietDLP failed to start")
        .run(|handle, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                let state = handle.state::<commands::Application>();
                let Some(queue) = state.queue().cloned() else {
                    return;
                };
                if queue.items().iter().any(|item| {
                    matches!(
                        item.state,
                        qdlp_engine::queue::State::Downloading
                            | qdlp_engine::queue::State::Queued
                            | qdlp_engine::queue::State::Processing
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
