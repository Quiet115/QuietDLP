//! The tray is opt-in. Exiting through it uses the normal queue shutdown.
use crate::{commands::Application, following::Worker};
use qdlp_core::settings::Settings;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tauri::{
    AppHandle, Emitter, Manager, WebviewWindow,
    menu::{Menu, MenuEvent, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogResult};

const ID: &str = "quietdlp-tray";
const TOOLTIP: &str = "QuietDLP";
const SHOW: &str = "quietdlp-tray-show";
const EXIT: &str = "quietdlp-tray-exit";

#[derive(Debug, PartialEq, Eq)]
pub enum CloseAction {
    Exit,
    Minimize,
    Confirm,
    Hide,
}

pub fn close_action(settings: &Settings, active_work: bool, tray_available: bool) -> CloseAction {
    match settings.values()["win_close_action"].as_str() {
        Some("exit") => return CloseAction::Exit,
        Some("minimize") => return CloseAction::Minimize,
        _ => {}
    }
    if settings.values()["win_tray"] != true || !active_work || !tray_available {
        return CloseAction::Exit;
    }
    if settings.values()["win_tray_confirmed"] == true {
        CloseAction::Hide
    } else {
        CloseAction::Confirm
    }
}

#[derive(Default)]
pub struct ClosePrompt(AtomicBool);

pub fn synchronize(app: &AppHandle, enabled: bool, spanish: bool) -> tauri::Result<()> {
    if !enabled {
        app.remove_tray_by_id(ID);
        return Ok(());
    }
    let show = MenuItem::with_id(
        app,
        SHOW,
        if spanish {
            "Abrir QuietDLP"
        } else {
            "Open QuietDLP"
        },
        true,
        None::<&str>,
    )?;
    let exit = MenuItem::with_id(
        app,
        EXIT,
        if spanish { "Salir" } else { "Exit" },
        true,
        None::<&str>,
    )?;
    let menu = Menu::with_items(app, &[&show, &exit])?;
    if let Some(icon) = app.tray_by_id(ID) {
        icon.set_menu(Some(menu))
    } else {
        let image = app
            .default_window_icon()
            .ok_or_else(|| tauri::Error::AssetNotFound("QuietDLP tray icon".into()))?;
        TrayIconBuilder::with_id(ID)
            .icon(image.clone())
            .tooltip(TOOLTIP)
            .menu(&menu)
            .show_menu_on_left_click(false)
            .build(app)
            .and_then(|icon| icon.set_tooltip(Some(TOOLTIP)))
    }
}

fn tray_registered(app: &AppHandle) -> bool {
    // The tray builder may succeed before Explorer accepts the icon. A successful
    // tooltip update confirms that Windows can find the tray entry.
    app.tray_by_id(ID)
        .is_some_and(|icon| icon.set_tooltip(Some(TOOLTIP)).is_ok())
}

pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn on_icon(app: &AppHandle, event: TrayIconEvent) {
    if matches!(event, TrayIconEvent::Click { id, button: MouseButton::Left, button_state: MouseButtonState::Up, .. } if id.as_ref() == ID)
    {
        show_main(app);
    }
}

pub fn on_menu(app: &AppHandle, event: MenuEvent) {
    match event.id.as_ref() {
        SHOW => show_main(app),
        EXIT => {
            if let Some(worker) = app.state::<Application>().follow_worker().cloned() {
                crate::following::request_exit(app.clone(), worker);
            }
        }
        _ => {}
    }
}

pub fn on_close(window: WebviewWindow, worker: Arc<Worker>) {
    let app = window.app_handle().clone();
    let state = app.state::<Application>();
    let Some(settings) = state.tray_settings() else {
        crate::following::request_exit(app, worker);
        return;
    };
    let choice = close_action(
        &settings,
        worker.has_background_work(),
        settings.values()["win_tray"] == true && tray_registered(&app),
    );
    match choice {
        CloseAction::Exit => crate::following::request_exit(app, worker),
        CloseAction::Minimize => {
            let _ = window.minimize();
        }
        CloseAction::Hide => {
            if window.hide().is_err() {
                crate::following::request_exit(app, worker);
            }
        }
        CloseAction::Confirm => prompt(window, worker, settings.values()["language"] == "es"),
    }
}

fn prompt(window: WebviewWindow, worker: Arc<Worker>, spanish: bool) {
    let app = window.app_handle().clone();
    if app.state::<ClosePrompt>().0.swap(true, Ordering::AcqRel) {
        return;
    }
    let (title, message, keep, exit, cancel) = if spanish {
        (
            "¿Seguir en segundo plano?",
            "QuietDLP puede continuar el trabajo en la bandeja de Windows. Allí puedes volver a abrir la ventana o salir.",
            "Seguir en la bandeja",
            "Salir",
            "Cancelar",
        )
    } else {
        (
            "Keep working in the background?",
            "QuietDLP can keep working in the Windows tray. You can reopen it or exit from the tray.",
            "Keep in tray",
            "Exit",
            "Cancel",
        )
    };
    window
        .dialog()
        .message(message)
        .title(title)
        .buttons(MessageDialogButtons::YesNoCancelCustom(
            keep.into(),
            exit.into(),
            cancel.into(),
        ))
        .parent(&window)
        .show_with_result(move |result| {
            let handler_app = app.clone();
            let _ = app.run_on_main_thread(move || {
                handler_app
                    .state::<ClosePrompt>()
                    .0
                    .store(false, Ordering::Release);
                match result {
                    MessageDialogResult::Custom(label) if label == keep => {
                        if !worker.has_background_work() {
                            return;
                        }
                        let state = handler_app.state::<Application>();
                        let result = (|| {
                            if !tray_registered(&handler_app) {
                                return Err("trayUnavailable".to_owned());
                            }
                            state.confirm_tray_background()?;
                            window.hide().map_err(|_| "trayUnavailable".to_owned())
                        })();
                        if let Err(error) = result {
                            let _ = window.emit_to("main", "desktop-work-warning", error);
                        }
                    }
                    MessageDialogResult::Custom(label) if label == exit => {
                        crate::following::request_exit(handler_app, worker);
                    }
                    _ => {}
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::{CloseAction, close_action};
    use qdlp_core::{profile::Profile, settings::Settings};
    use serde_json::json;

    #[test]
    fn closing_to_tray_requires_opt_in_work_and_a_way_back() {
        let defaults = Settings::default();
        let opted_in = defaults.updated(&json!({"win_tray": true})).unwrap();
        let accepted = opted_in
            .updated(&json!({"win_tray_confirmed": true}))
            .unwrap();
        assert_eq!(close_action(&defaults, true, true), CloseAction::Exit);
        assert_eq!(close_action(&opted_in, false, true), CloseAction::Exit);
        assert_eq!(close_action(&accepted, true, false), CloseAction::Exit);
        assert_eq!(close_action(&opted_in, true, true), CloseAction::Confirm);
        assert_eq!(close_action(&accepted, true, true), CloseAction::Hide);
    }

    #[test]
    fn explicit_exit_overrides_a_confirmed_tray() {
        let settings = Settings::default()
            .updated(&json!({
                "win_tray": true, "win_tray_confirmed": true, "win_close_action": "exit"
            }))
            .unwrap();
        assert_eq!(close_action(&settings, true, true), CloseAction::Exit);
    }

    #[test]
    fn minimize_keeps_the_window_available_even_without_work_or_tray() {
        let settings = Settings::default()
            .updated(&json!({"win_close_action": "minimize"}))
            .unwrap();
        assert_eq!(close_action(&settings, false, false), CloseAction::Minimize);
        assert_eq!(close_action(&settings, true, true), CloseAction::Minimize);
    }

    #[test]
    fn imported_profiles_cannot_confirm_background_close_for_a_new_installation() {
        let profile = Profile::check(r#"{"app":"QuietDLP","format":1,"settings":{"win_tray":true,"win_tray_confirmed":true}}"#)
            .unwrap();
        let (settings, _) = profile.prepare_settings(&Settings::default()).unwrap();
        assert_eq!(close_action(&settings, true, true), CloseAction::Confirm);
    }
}
