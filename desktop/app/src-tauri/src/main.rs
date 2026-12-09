#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod access;
#[cfg(test)]
mod assets;
mod commands;
mod desktop_work;
mod follow_controls;
mod following;
mod integrity;
mod local;
mod login;
mod phone_control;
mod profiles;
mod sessions;
mod startup;
mod tray;
use tauri::{Emitter, Manager};
fn main() {
    let mut context = tauri::generate_context!();
    let startup =
        startup::Startup::parse(std::env::args_os().skip(1), &context.config().identifier)
            .expect("Invalid QuietDLP startup arguments");
    let roots = if let Some(data) = &startup.data {
        qdlp_engine::roots::DataRoots::isolated(data)
    } else {
        qdlp_engine::roots::DataRoots::production()
    }
    .and_then(qdlp_engine::roots::DataRoots::prepare)
    .expect("Unable to prepare QuietDLP data directories");
    startup
        .configure(&mut context, &roots)
        .expect("Invalid QuietDLP WebView location");
    let incoming = startup::LaunchState::new(startup.links.clone());
    tauri::Builder::default()
        .manage(roots)
        .manage(startup)
        .manage(incoming)
        .manage(tray::ClosePrompt::default())
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if app.state::<startup::LaunchState>().offer(&args) {
                let _ = app.emit_to("main", "launch-links-available", ());
            }
            tray::show_main(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(commands::setup)
        .on_menu_event(tray::on_menu)
        .on_tray_icon_event(tray::on_icon)
        .invoke_handler(tauri::generate_handler![
            commands::snapshot,
            commands::followed_pages,
            commands::remove_followed_page,
            commands::mark_follow_seen,
            commands::mark_all_follow_seen,
            commands::follow_page,
            commands::check_followed_page,
            commands::set_follow_automatic,
            commands::set_follow_interval,
            commands::set_follow_quality,
            commands::release_follow_pending,
            commands::follow_pending_page,
            commands::release_follow_selection,
            commands::retry_shutdown,
            commands::pick_session_import,
            commands::confirm_session_import,
            commands::clear_session_import,
            commands::save_site_key,
            commands::remove_site_key,
            commands::open_session_login,
            commands::save_session_login,
            commands::close_session_login,
            commands::remove_browser_session,
            phone_control::phone_receiver,
            commands::save_site_rule,
            commands::remove_site_rule,
            commands::prepare_filename,
            commands::prepare_feedback,
            commands::check_app_update,
            commands::open_feedback,
            commands::open_donation_page,
            commands::incoming,
            commands::ack_incoming,
            commands::probe_link,
            commands::trim_frames,
            commands::probe_gallery,
            commands::enqueue_gallery,
            commands::enqueue,
            commands::enqueue_group,
            commands::pick_local_input,
            commands::clear_local_input,
            commands::enqueue_local,
            commands::reselect_local,
            commands::pick_slideshow,
            commands::queue_slideshow,
            commands::clear_slideshow,
            commands::verified_output_path,
            commands::open_output_file,
            commands::reveal_output_file,
            commands::recycle_output_file,
            commands::verify_restored_output,
            commands::open_chapter_folder,
            commands::set_history_hidden,
            commands::pause,
            commands::cancel,
            commands::resume,
            commands::control_download_group,
            commands::export_settings_profile,
            commands::pick_settings_profile,
            commands::confirm_settings_profile,
            commands::clear_settings_profile,
            commands::edit_palette,
            commands::save_settings
        ])
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<commands::Application>();
                if let Some(worker) = state.follow_worker().cloned()
                    && !worker.closed()
                {
                    api.prevent_close();
                    if let Some(webview) = window.app_handle().get_webview_window("main") {
                        tray::on_close(webview, worker);
                    } else {
                        following::request_exit(window.app_handle().clone(), worker);
                    }
                }
            }
        })
        .build(context)
        .expect("QuietDLP failed to start")
        .run(|handle, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                let state = handle.state::<commands::Application>();
                let Some(following) = state.follow_worker().cloned() else {
                    return;
                };
                if !following.closed() {
                    api.prevent_exit();
                    following::request_exit(handle.clone(), following);
                }
            }
        });
}
