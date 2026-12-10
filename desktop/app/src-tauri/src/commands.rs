use qdlp_core::media::Quality;
use qdlp_core::settings::Settings;
use qdlp_engine::{queue::Queue, storage::AtomicStore};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use tauri::{Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

pub struct Application {
    services: Result<Services, &'static str>,
}
struct Services {
    queue: Queue,
    follows: std::sync::Arc<qdlp_engine::following::FollowStore>,
    sessions: std::sync::Arc<qdlp_engine::sessions::SessionStore>,
    cookie_imports: std::sync::Arc<crate::sessions::PendingImports>,
    login_profile: PathBuf,
    login_gate: tokio::sync::Mutex<()>,
    follow_worker: std::sync::Arc<crate::following::Worker>,
    probes: qdlp_engine::probe::ProbeService,
    settings: Arc<Mutex<Settings>>,
    settings_store: AtomicStore,
    profile_imports: crate::profiles::PendingImports,
    profile_restore_store: AtomicStore,
    desktop_work: tokio::sync::watch::Sender<crate::desktop_work::Preferences>,
    recovered_settings: bool,
    app_update_gate: tokio::sync::Mutex<()>,
    app_update_startup_checked: AtomicBool,
    local: crate::local::Selections,
    slideshows: crate::local::Selections<crate::local::SlideshowSelection>,
    galleries: crate::local::Selections<qdlp_engine::probe::GallerySelection>,
    trim_storyboards: crate::local::Selections<Option<qdlp_engine::storyboard::TrimStoryboard>>,
    integrity: std::sync::Arc<crate::integrity::Bundle>,
    phone: crate::phone_control::PhoneControl,
    managed_engine: std::sync::Arc<qdlp_engine::engines::EngineManager>,
    network: Mutex<Option<qdlp_engine::network::NetworkMonitor>>,
}
impl Application {
    fn open(
        state_root: PathBuf,
        work_root: PathBuf,
        engines: PathBuf,
        destination: PathBuf,
    ) -> Self {
        let services =
            open_services(state_root, work_root, engines, destination).map_err(|error| {
                if error.kind() == std::io::ErrorKind::Unsupported {
                    "startup_data_newer"
                } else {
                    "startup_data_unavailable"
                }
            });
        Self { services }
    }
    fn ready(&self) -> Result<&Services, String> {
        self.services.as_ref().map_err(|key| (*key).to_owned())
    }
    pub(crate) fn phone_control(&self) -> Result<&crate::phone_control::PhoneControl, String> {
        Ok(&self.ready()?.phone)
    }
    pub fn queue(&self) -> Option<&Queue> {
        self.services.as_ref().ok().map(|state| &state.queue)
    }
    pub fn follow_worker(&self) -> Option<&std::sync::Arc<crate::following::Worker>> {
        self.services
            .as_ref()
            .ok()
            .map(|state| &state.follow_worker)
    }
    pub fn tray_settings(&self) -> Option<Settings> {
        self.ready()
            .ok()?
            .settings
            .lock()
            .ok()
            .map(|settings| settings.clone())
    }

    pub fn confirm_tray_background(&self) -> Result<(), String> {
        let state = self.ready()?;
        let mut current = state.settings.lock().map_err(|_| "settings_save_failed")?;
        if current.values()["win_tray"] != true {
            return Err("trayUnavailable".into());
        }
        let next = current
            .updated(&serde_json::json!({"win_tray_confirmed": true}))
            .map_err(failure)?;
        state
            .settings_store
            .save(&next)
            .map_err(|_| "settings_save_failed")?;
        *current = next;
        Ok(())
    }
}
fn failure(error: impl std::fmt::Display) -> String {
    error.to_string()
}
fn require_local_address_consent<'a>(
    addresses: impl IntoIterator<Item = &'a str>,
    permitted: Option<bool>,
) -> Result<(), String> {
    if permitted != Some(true)
        && addresses
            .into_iter()
            .any(qdlp_core::input::is_local_web_url)
    {
        return Err("local_address_consent_required".into());
    }
    Ok(())
}
#[tauri::command]
pub fn followed_pages(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Application>,
) -> Result<serde_json::Value, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let overview = crate::follow_controls::pages(&state.follows, &state.queue)?;
    let settings = state.settings.lock().map_err(|_| "follow_action_failed")?;
    Ok(
        serde_json::json!({"pages":overview.pages,"new_downloads":overview.new_downloads,"pages_with_new":overview.pages_with_new,"service":state.follow_worker.snapshot(),"network_wait":state.follow_worker.network_wait(&settings)}),
    )
}
#[tauri::command]
pub async fn mark_all_follow_seen(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Application>,
) -> Result<usize, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    state
        .follow_worker
        .while_open(async {
            state
                .queue
                .mark_all_follow_seen()
                .map_err(crate::follow_controls::safe_error)
        })
        .await
}
#[tauri::command]
pub async fn remove_followed_page(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    state
        .follow_worker
        .while_open(async {
            state
                .follows
                .remove(&id)
                .map_err(crate::follow_controls::safe_error)
        })
        .await
}
#[tauri::command]
pub async fn mark_follow_seen(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<usize, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    state
        .follow_worker
        .while_open(async {
            state
                .follows
                .get(&id)
                .map_err(crate::follow_controls::safe_error)?;
            state
                .queue
                .mark_follow_seen(&id)
                .map_err(crate::follow_controls::safe_error)
        })
        .await
}
#[tauri::command]
pub async fn follow_page(
    window: tauri::WebviewWindow,
    url: String,
    mode: String,
    days: f64,
    media: Option<String>,
    allow_local_address: Option<bool>,
    state: tauri::State<'_, Application>,
) -> Result<crate::follow_controls::PageView, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let mut page = crate::follow_controls::draft(&url, &mode, days)?;
    page.engine = crate::follow_controls::engine(media.as_deref())?;
    require_local_address_consent([url.as_str()], allow_local_address)?;
    let settings = state
        .settings
        .lock()
        .map_err(|_| "follow_action_failed")?
        .clone();
    if let Some(key) = state.follow_worker.network_wait(&settings) {
        return Err(key.into());
    }
    state
        .follow_worker
        .while_open(async {
            state.integrity.ensure().await?;
            state
                .follows
                .subscribe_with_probe(
                    page,
                    crate::follow_controls::now()?,
                    &state.probes,
                    settings.proxy().as_deref(),
                )
                .await
                .map(crate::follow_controls::PageView::from)
                .map_err(crate::follow_controls::safe_error)
        })
        .await
}
#[tauri::command]
pub async fn check_followed_page(
    window: tauri::WebviewWindow,
    id: String,
    allow_local_address: Option<bool>,
    state: tauri::State<'_, Application>,
) -> Result<crate::follow_controls::PageView, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let page = state
        .follows
        .get(&id)
        .map_err(crate::follow_controls::safe_error)?;
    if page.needs_baseline {
        require_local_address_consent([page.page.url.as_str()], allow_local_address)?;
    }
    let settings = state
        .settings
        .lock()
        .map_err(|_| "follow_action_failed")?
        .clone();
    if let Some(key) = state.follow_worker.network_wait(&settings) {
        return Err(key.into());
    }
    state
        .follow_worker
        .while_open(async {
            state.integrity.ensure().await?;
            state
                .follows
                .check_with_probe(
                    &id,
                    crate::follow_controls::now()?,
                    &state.probes,
                    settings.proxy().as_deref(),
                )
                .await
                .map(crate::follow_controls::PageView::from)
                .map_err(crate::follow_controls::safe_error)
        })
        .await
}
#[tauri::command]
pub async fn set_follow_automatic(
    window: tauri::WebviewWindow,
    id: String,
    enabled: bool,
    state: tauri::State<'_, Application>,
) -> Result<crate::follow_controls::PageView, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    state
        .follow_worker
        .while_open(async {
            state
                .follows
                .set_automatic(&id, enabled)
                .map(crate::follow_controls::PageView::from)
                .map_err(crate::follow_controls::safe_error)
        })
        .await
}
#[tauri::command]
pub async fn set_follow_quality(
    window: tauri::WebviewWindow,
    id: String,
    mode: String,
    state: tauri::State<'_, Application>,
) -> Result<crate::follow_controls::PageView, String> {
    crate::access::require_main(&window)?;
    let quality = qdlp_core::selection::mode_quality(&mode)
        .flatten()
        .ok_or("invalid_follow_request")?;
    let state = state.ready()?;
    state
        .follow_worker
        .while_open(async {
            state
                .follows
                .set_quality(&id, quality)
                .map(crate::follow_controls::PageView::from)
                .map_err(crate::follow_controls::safe_error)
        })
        .await
}
#[tauri::command]
pub async fn set_follow_interval(
    window: tauri::WebviewWindow,
    id: String,
    days: f64,
    state: tauri::State<'_, Application>,
) -> Result<crate::follow_controls::PageView, String> {
    crate::access::require_main(&window)?;
    if !days.is_finite() || !(0.02..=3650.0).contains(&days) {
        return Err("invalid_follow_request".into());
    }
    let state = state.ready()?;
    state
        .follow_worker
        .while_open(async {
            state
                .follows
                .set_interval(&id, days)
                .map(crate::follow_controls::PageView::from)
                .map_err(crate::follow_controls::safe_error)
        })
        .await
}
#[tauri::command]
pub fn follow_pending_page(
    window: tauri::WebviewWindow,
    id: String,
    offset: usize,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::following::PendingPage, String> {
    crate::access::require_main(&window)?;
    state
        .ready()?
        .follows
        .pending_page(&id, offset, 100)
        .map_err(crate::follow_controls::safe_error)
}
#[tauri::command]
pub async fn release_follow_selection(
    window: tauri::WebviewWindow,
    id: String,
    selection_keys: Vec<String>,
    allow_local_address: Option<bool>,
    state: tauri::State<'_, Application>,
) -> Result<serde_json::Value, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let settings = state
        .settings
        .lock()
        .map_err(|_| "follow_action_failed")?
        .clone();
    state.follow_worker.while_open(async{
        state.integrity.ensure().await?;
        let result=state.follows.deliver_reviewed_with_probe(&id,&selection_keys,&state.queue,&settings,allow_local_address==Some(true),&state.probes).await.map_err(crate::follow_controls::safe_error)?;
        Ok(serde_json::json!({"accepted":result.accepted_count,"remaining":result.pending_remaining,"warning":if result.acknowledgment_pending{Some("follow_ack_pending")}else{result.deferred_photo_warning.or(result.queue_warning)}}))
    }).await
}
#[tauri::command]
pub async fn release_follow_pending(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<serde_json::Value, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let settings = state
        .settings
        .lock()
        .map_err(|_| "follow_action_failed")?
        .clone();
    state.follow_worker.while_open(async{
        state.integrity.ensure().await?;
        let result=state.follows.deliver_with_probe(&id,None,&state.queue,&settings,false,&state.probes).await.map_err(crate::follow_controls::safe_error)?;
        Ok(serde_json::json!({"accepted":result.accepted_count,"remaining":result.pending_remaining,"warning":if result.acknowledgment_pending{Some("follow_ack_pending")}else{result.deferred_photo_warning.or(result.queue_warning)}}))
    }).await
}
#[tauri::command]
pub async fn pick_session_import(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Application>,
) -> Result<Option<crate::sessions::ImportPreview>, String> {
    crate::access::require_main(&window)?;
    let pending = state.ready()?.cookie_imports.clone();
    let (send, receive) = tokio::sync::oneshot::channel();
    let picking = pending.begin_pick()?;
    window
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("cookies.txt", &["txt"])
        .pick_file(move |file| {
            let _ = send.send(file);
        });
    let Some(file) = receive.await.map_err(|_| "session_file_unavailable")? else {
        return Ok(None);
    };
    let path = file.into_path().map_err(|_| "session_file_unavailable")?;
    let prepared =
        tauri::async_runtime::spawn_blocking(move || crate::sessions::read_selected(&path))
            .await
            .map_err(|_| "session_file_unavailable".to_owned())??;
    picking.review(prepared).map(Some)
}
#[tauri::command]
pub async fn confirm_session_import(
    window: tauri::WebviewWindow,
    token: String,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::sessions::SessionInfo, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let pending = state.cookie_imports.clone();
    let sessions = state.sessions.clone();
    tauri::async_runtime::spawn_blocking(move || pending.commit(&token, &sessions))
        .await
        .map_err(|_| "session_unavailable".to_owned())?
}
#[tauri::command]
pub fn clear_session_import(
    window: tauri::WebviewWindow,
    token: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    state.ready()?.cookie_imports.clear(&token)
}
#[tauri::command]
pub async fn save_site_key(
    window: tauri::WebviewWindow,
    site: String,
    user: String,
    key: String,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::sessions::SessionInfo, String> {
    crate::access::require_main(&window)?;
    if qdlp_engine::sessions::session_site(&site).is_none()
        || !qdlp_core::sites::valid_site_keys(&user, &key)
    {
        return Err("session_site_key_invalid".into());
    }
    let sessions = state.ready()?.sessions.clone();
    tauri::async_runtime::spawn_blocking(move || sessions.save_site_key(&site, &user, &key))
        .await
        .map_err(|_| "session_unavailable")?
        .map_err(|error| error.to_string())
}
#[tauri::command]
pub async fn remove_site_key(
    window: tauri::WebviewWindow,
    site: String,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::sessions::SessionInfo, String> {
    crate::access::require_main(&window)?;
    let sessions = state.ready()?.sessions.clone();
    tauri::async_runtime::spawn_blocking(move || sessions.remove_site_key(&site))
        .await
        .map_err(|_| "session_unavailable")?
        .map_err(|error| error.to_string())
}
#[tauri::command]
pub async fn open_session_login(
    window: tauri::WebviewWindow,
    site: String,
    attempt: u32,
    state: tauri::State<'_, Application>,
) -> Result<String, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let _gate = state.login_gate.lock().await;
    let spanish = state.settings.lock().map_err(failure)?.values()["language"] == "es";
    crate::login::open(
        &window,
        &site,
        state.login_profile.clone(),
        attempt,
        spanish,
    )
}
#[tauri::command]
pub async fn save_session_login(
    window: tauri::WebviewWindow,
    site: String,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::sessions::SessionInfo, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let _gate = state.login_gate.lock().await;
    crate::login::save(&window, &site, state.sessions.clone()).await
}
#[tauri::command]
pub async fn close_session_login(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let _gate = state.ready()?.login_gate.lock().await;
    crate::login::close(&window)
}
#[tauri::command]
pub async fn remove_browser_session(
    window: tauri::WebviewWindow,
    site: String,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::sessions::SessionInfo, String> {
    crate::access::require_main(&window)?;
    let sessions = state.ready()?.sessions.clone();
    tauri::async_runtime::spawn_blocking(move || sessions.remove_browser_session(&site))
        .await
        .map_err(|_| "session_unavailable")?
        .map_err(|error| error.to_string())
}
#[tauri::command]
pub fn retry_shutdown(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let worker = state.ready()?.follow_worker.clone();
    crate::following::request_exit(app, worker);
    Ok(())
}
fn change_site_rules(
    state: &Services,
    change: impl FnOnce(&Settings) -> Result<Settings, qdlp_core::rules::RuleError>,
) -> Result<Vec<qdlp_core::selection::SiteRule>, String> {
    let mut current = state.settings.lock().map_err(failure)?;
    let next = change(&current).map_err(|error| error.key().to_owned())?;
    state
        .settings_store
        .save(&next)
        .map_err(|_| "settings_save_failed".to_owned())?;
    let rules = next.site_rules();
    state.follow_worker.update_settings(next.clone());
    *current = next;
    Ok(rules)
}
#[tauri::command]
pub fn save_site_rule(
    window: tauri::WebviewWindow,
    host: String,
    mode: String,
    state: tauri::State<'_, Application>,
) -> Result<Vec<qdlp_core::selection::SiteRule>, String> {
    crate::access::require_main(&window)?;
    change_site_rules(state.ready()?, |settings| {
        settings.with_site_rule(&host, &mode)
    })
}
#[tauri::command]
pub fn remove_site_rule(
    window: tauri::WebviewWindow,
    host: String,
    state: tauri::State<'_, Application>,
) -> Result<Vec<qdlp_core::selection::SiteRule>, String> {
    crate::access::require_main(&window)?;
    change_site_rules(state.ready()?, |settings| settings.without_site_rule(&host))
}
#[tauri::command]
pub fn prepare_filename(window: tauri::WebviewWindow, value: String) -> Result<String, String> {
    crate::access::require_main(&window)?;
    let options = qdlp_core::options::DownloadOptions {
        filename: Some(value),
        ..Default::default()
    }
    .cleaned()?;
    Ok(qdlp_core::names::prepared_template(
        options.filename.as_deref().unwrap_or_default(),
    ))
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
    startup: tauri::State<'_, crate::startup::Startup>,
    state: tauri::State<'_, Application>,
) -> Result<serde_json::Value, String> {
    crate::access::require_main(&window)?;
    let state = match state.ready() {
        Ok(services) => services,
        Err(key) => return Ok(serde_json::json!({"startupError":key})),
    };
    let mut payload = snapshot_payload(state)?;
    payload["isolated"] = serde_json::Value::Bool(startup.data.is_some());
    Ok(payload)
}

fn snapshot_payload(state: &Services) -> Result<serde_json::Value, String> {
    let queue = state.queue.snapshot_ui();
    let preferences = {
        let settings = state.settings.lock().map_err(failure)?;
        AppliedSettings::from_settings(&settings)
    };
    let following = state.follow_worker.snapshot();
    let sessions = state.sessions.metadata().map_err(failure)?;
    let engine_update = state.follow_worker.engine_update_status();
    Ok(serde_json::json!({
        "items": queue.items,
        "queueSequence": queue.sequence,
        "audioChoices": qdlp_core::selection::audio_by_tier(),
        "filenamePresets": qdlp_core::names::TEMPLATE_PRESETS,
        "downloadModes": qdlp_core::selection::download_modes(),
        "siteRules": preferences.site_rules,
        "settings": preferences.settings,
        "customPalettes": preferences.custom_palettes,
        "editablePalettes": preferences.editable_palettes,
        "following": following,
        "sessions": sessions,
        "engineUpdate": engine_update,
        "version": env!("CARGO_PKG_VERSION"),
        "cleanupPending": state.probes.cleanup_pending() || state.queue.cleanup_pending(),
        "quarantinedScratch": state.probes.quarantined_scratch() || state.queue.quarantined_scratch(),
        "recoveredBackup": state.recovered_settings || state.queue.recovered_from_backup()
            || state.follows.recovered_from_backup() || state.sessions.recovered_from_backup(),
    }))
}

fn window_preferences(settings: &Settings) -> serde_json::Map<String, serde_json::Value> {
    // The on-disk settings preserve legacy and device-only fields. The window needs
    // only its controls and defaults, with rules and palettes sent as typed values.
    const WINDOW_KEYS: &[&str] = &[
        "advanced",
        "app_update_check",
        "auto_update",
        "cover_audio",
        "cover_video",
        "follow_system_mode",
        "language",
        "last_audio_bitrate",
        "last_audio_format",
        "last_height",
        "last_kind",
        "last_subtitles",
        "max_parallel",
        "mode",
        "music_names",
        "name_template",
        "palette",
        "palette_dark",
        "palette_light",
        "remember_last",
        "remember_subtitles",
        "sponsor_cats",
        "sponsor_mode",
        "win_close_action",
        "win_keep_awake",
        "win_metered",
        "win_proxy",
        "win_speed_kib",
        "win_taskbar_progress",
        "win_tray",
    ];
    WINDOW_KEYS
        .iter()
        .filter_map(|&key| {
            settings
                .values()
                .get(key)
                .map(|value| (key.into(), value.clone()))
        })
        .collect()
}

#[tauri::command]
pub async fn probe_link(
    window: tauri::WebviewWindow,
    url: String,
    playlist: bool,
    try_gallery: Option<bool>,
    allow_local_address: Option<bool>,
    state: tauri::State<'_, Application>,
) -> Result<LinkInspection, String> {
    crate::access::require_main(&window)?;
    use qdlp_engine::probe::{MediaInspection, ProbeMode};
    let state = state.ready()?;
    require_local_address_consent([url.as_str()], allow_local_address)?;
    state.integrity.ensure().await?;
    let (proxy, photos_enabled) = {
        let settings = state.settings.lock().map_err(failure)?;
        (settings.proxy(), settings.photos_enabled())
    };
    if try_gallery == Some(true) && !playlist && photos_enabled {
        let _picking = state.galleries.begin_pick()?;
        return match state
            .probes
            .inspect_media_or_gallery_with_sessions(&url, proxy.as_deref(), Some(&state.sessions))
            .await
            .map_err(failure)?
        {
            MediaInspection::Media(info) => {
                LinkInspection::media(&state.trim_storyboards, info, &url, proxy.as_deref(), false)
            }
            MediaInspection::Gallery(selection) => {
                state.trim_storyboards.store(None)?;
                Ok(LinkInspection::Photos {
                    gallery: GalleryChoice::store(&state.galleries, selection)?,
                })
            }
        };
    }
    let info = state
        .probes
        .inspect_with_sessions(
            &url,
            if playlist {
                ProbeMode::Playlist
            } else {
                ProbeMode::Single
            },
            proxy.as_deref(),
            Some(&state.sessions),
        )
        .await
        .map_err(failure)?;
    LinkInspection::media(
        &state.trim_storyboards,
        info,
        &url,
        proxy.as_deref(),
        playlist,
    )
}

#[derive(serde::Serialize)]
#[serde(untagged)]
pub enum LinkInspection {
    Media {
        #[serde(flatten)]
        info: qdlp_engine::probe::ProbeInfo,
        #[serde(skip_serializing_if = "Option::is_none")]
        trim_storyboard_token: Option<String>,
    },
    Photos {
        gallery: GalleryChoice,
    },
}

impl LinkInspection {
    fn media(
        trim_storyboards: &crate::local::Selections<
            Option<qdlp_engine::storyboard::TrimStoryboard>,
        >,
        mut info: qdlp_engine::probe::ProbeInfo,
        address: &str,
        proxy: Option<&str>,
        playlist: bool,
    ) -> Result<Self, String> {
        let storyboard = info
            .media
            .as_mut()
            .and_then(serde_json::Value::as_object_mut)
            .and_then(|media| {
                let value = media.remove("storyboard")?;
                if playlist {
                    return None;
                }
                let duration = i32::try_from(media.get("duration")?.as_i64()?).ok()?;
                qdlp_engine::storyboard::TrimStoryboard::new(address, proxy, duration, value)
            });
        let available = storyboard.is_some();
        let token = trim_storyboards.store(storyboard)?;
        Ok(Self::Media {
            info,
            trim_storyboard_token: available.then_some(token),
        })
    }
}

#[tauri::command]
pub async fn trim_frames(
    window: tauri::WebviewWindow,
    token: String,
    start: String,
    end: String,
    state: tauri::State<'_, Application>,
) -> Result<Vec<qdlp_engine::storyboard::TrimFrame>, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let selected = state.trim_storyboards.get(&token)?;
    let storyboard = selected.as_ref().as_ref().ok_or("trim_frame_unavailable")?;
    state.integrity.ensure().await?;
    state
        .probes
        .trim_frames(storyboard, &start, &end)
        .await
        .map_err(failure)
}

#[derive(serde::Serialize)]
pub struct GalleryChoice {
    token: String,
    #[serde(flatten)]
    preview: qdlp_engine::probe::GalleryPreview,
}
impl GalleryChoice {
    fn store(
        galleries: &crate::local::Selections<qdlp_engine::probe::GallerySelection>,
        selection: qdlp_engine::probe::GallerySelection,
    ) -> Result<Self, String> {
        let preview = selection.preview();
        let token = galleries.store(selection)?;
        Ok(Self { token, preview })
    }
}

#[tauri::command]
pub async fn probe_gallery(
    window: tauri::WebviewWindow,
    url: String,
    target: Option<qdlp_engine::probe::GalleryTarget>,
    allow_local_address: Option<bool>,
    state: tauri::State<'_, Application>,
) -> Result<GalleryChoice, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    require_local_address_consent([url.as_str()], allow_local_address)?;
    let _picking = state.galleries.begin_pick()?;
    state.integrity.ensure().await?;
    let proxy = state.settings.lock().map_err(failure)?.proxy();
    let selection = state
        .probes
        .inspect_gallery_with_sessions(
            &url,
            proxy.as_deref(),
            target.unwrap_or_default(),
            &state.sessions,
        )
        .await
        .map_err(failure)?;
    GalleryChoice::store(&state.galleries, selection)
}

#[tauri::command]
pub async fn enqueue_gallery(
    window: tauri::WebviewWindow,
    token: String,
    count: usize,
    include_original_audio: Option<bool>,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::queue::GroupAccepted, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let _picking = state.galleries.begin_pick()?;
    let selection = state.galleries.get(&token)?;
    state.integrity.ensure().await?;
    let accepted = if include_original_audio == Some(true) {
        state
            .queue
            .enqueue_gallery_with_original_audio(&selection, count)
    } else {
        state.queue.enqueue_gallery(&selection, count)
    }
    .map_err(failure)?;
    state.galleries.clear(&token)?;
    Ok(accepted)
}

#[tauri::command]
#[expect(
    clippy::too_many_arguments,
    reason = "Keep the existing named IPC arguments compatible"
)]
pub async fn enqueue(
    window: tauri::WebviewWindow,
    url: String,
    quality: Quality,
    trim: Option<TrimInput>,
    processing: Option<qdlp_core::options::DownloadOptions>,
    allow_duplicate: Option<bool>,
    allow_local_address: Option<bool>,
    state: tauri::State<'_, Application>,
) -> Result<Enqueued, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let trim = trim
        .map(|value| {
            qdlp_core::media::TrimRange::from_times(&value.start, &value.end, value.duration)
        })
        .transpose()?
        .flatten();
    quality.arguments()?;
    let processing = state
        .settings
        .lock()
        .map_err(failure)?
        .processing_for_link(&quality, processing, &url)
        .cleaned()?;
    processing.arguments(&quality)?;
    processing.validate_source(&url)?;
    processing.validate_timing(trim)?;
    processing.filename_template(trim)?;
    if allow_duplicate != Some(true) {
        let queue = state.queue.clone();
        let address = url.clone();
        let kind = quality.kind;
        let existing = tokio::task::spawn_blocking(move || queue.find_duplicate(&address, kind))
            .await
            .map_err(|_| "duplicate_check_failed".to_owned())?
            .map_err(failure)?;
        if let Some(existing) = existing {
            return Ok(Enqueued::Duplicate { existing });
        }
    }
    require_local_address_consent([url.as_str()], allow_local_address)?;
    state.integrity.ensure().await?;
    let subtitles = processing.subtitles.clone();
    let id = state
        .queue
        .enqueue_from_pc(&url, quality.clone(), trim, processing)
        .map_err(failure)?;
    let (remembered, remembered_subtitles, warning) =
        match remember_download_choices(state, &quality, subtitles.as_ref()) {
            Ok((remembered, remembered_subtitles)) => (remembered, remembered_subtitles, None),
            Err(_) if subtitles.is_some() => (None, None, Some("download_choices_not_remembered")),
            Err(_) => (None, None, Some("quality_not_remembered")),
        };
    Ok(Enqueued::Accepted {
        id,
        warning,
        remembered,
        remembered_subtitles,
    })
}
#[derive(serde::Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Enqueued {
    Accepted {
        id: String,
        warning: Option<&'static str>,
        remembered: Option<Quality>,
        #[serde(skip_serializing_if = "Option::is_none")]
        remembered_subtitles: Option<serde_json::Value>,
    },
    Duplicate {
        existing: qdlp_engine::queue::Duplicate,
    },
}
fn prepare_group_entries(
    urls: Vec<String>,
    mode: Option<String>,
    settings: &Settings,
) -> Result<Vec<qdlp_engine::queue::GroupEntry>, String> {
    if urls.is_empty() || urls.len() > 1000 {
        return Err("invalid_group".into());
    }
    let quality = mode
        .map(|mode| {
            qdlp_core::selection::mode_quality(&mode)
                .flatten()
                .ok_or_else(|| "invalid_group".to_owned())
        })
        .transpose()?;
    urls.into_iter()
        .map(|url| {
            if url.len() > 8192 || qdlp_core::input::web_url(&url).is_none() {
                return Err("invalid_group".to_owned());
            }
            let quality = quality
                .clone()
                .unwrap_or_else(|| settings.quality_for_link(&url));
            let processing = settings.processing_for_link(&quality, None, &url);
            Ok(qdlp_engine::queue::GroupEntry {
                url,
                title: String::new(),
                quality,
                processing,
            })
        })
        .collect()
}
#[derive(serde::Serialize)]
pub struct FeedbackReport {
    diagnostic: String,
    body: String,
    url: String,
    windows_version_available: bool,
}

#[derive(serde::Serialize)]
pub struct AppUpdateInfo {
    version: String,
    notes: Vec<qdlp_core::notes::NoteBlock>,
}

#[tauri::command]
pub async fn check_app_update(
    window: tauri::WebviewWindow,
    startup: tauri::State<'_, crate::startup::Startup>,
    state: tauri::State<'_, Application>,
    automatic: Option<bool>,
) -> Result<Option<AppUpdateInfo>, String> {
    crate::access::require_main(&window)?;
    if startup.data.is_some() {
        return Err("app_update_isolated".into());
    }
    let state = state.ready()?;
    let avoid_metered = {
        let settings = state.settings.lock().map_err(failure)?;
        if automatic == Some(true)
            && (settings.values()["app_update_check"] != true
                || state
                    .app_update_startup_checked
                    .swap(true, Ordering::Relaxed))
        {
            return Ok(None);
        }
        settings.values()["win_metered"] == true
    };
    let _check = state
        .app_update_gate
        .try_lock()
        .map_err(|_| "app_update_busy")?;
    let network = tokio::task::spawn_blocking(qdlp_engine::network::current_state)
        .await
        .map_err(|_| "app_update_failed")?;
    if let Some(reason) = network.waiting_key(avoid_metered) {
        return Err(reason.into());
    }
    let candidate = qdlp_engine::app_update::check_desktop_update(env!("CARGO_PKG_VERSION"))
        .await
        .map_err(|_| "app_update_failed")?;
    let Some(candidate) = candidate else {
        return Ok(None);
    };
    let info = tokio::task::spawn_blocking(move || {
        let notes =
            qdlp_core::notes::parse_notes(&candidate.notes).map_err(|_| "app_update_failed")?;
        Ok::<_, &'static str>(AppUpdateInfo {
            version: candidate.version,
            notes,
        })
    })
    .await
    .map_err(|_| "app_update_failed")??;
    Ok(Some(info))
}
fn feedback_report(
    kind: &str,
    language: &str,
    windows: Option<String>,
) -> Result<FeedbackReport, String> {
    use qdlp_core::feedback::{self, DiagnosticInfo, FeedbackKind};
    let kind = match kind {
        "bug" => FeedbackKind::Bug,
        "suggestion" => FeedbackKind::Suggestion,
        _ => return Err("invalid_feedback".into()),
    };
    if !["en", "es"].contains(&language) {
        return Err("invalid_feedback".into());
    }
    let available = windows.is_some();
    let info = DiagnosticInfo {
        app_version: env!("CARGO_PKG_VERSION").into(),
        windows: windows.unwrap_or_else(|| "Unavailable".into()),
        architecture: std::env::consts::ARCH.into(),
        language: language.into(),
    };
    Ok(FeedbackReport {
        diagnostic: info.text(),
        body: feedback::body(kind, &info),
        url: feedback::issue_url(kind, &info, 2000).map_err(|_| "invalid_feedback".to_owned())?,
        windows_version_available: available,
    })
}
#[tauri::command]
pub async fn prepare_feedback(
    window: tauri::WebviewWindow,
    kind: String,
    state: tauri::State<'_, Application>,
) -> Result<FeedbackReport, String> {
    crate::access::require_main(&window)?;
    prepared_feedback(kind, &state).await
}

async fn prepared_feedback(kind: String, state: &Application) -> Result<FeedbackReport, String> {
    if !["bug", "suggestion"].contains(&kind.as_str()) {
        return Err("invalid_feedback".into());
    }
    let state = state.ready()?;
    let language = state.settings.lock().map_err(failure)?.values()["language"]
        .as_str()
        .expect("validated language")
        .to_owned();
    tokio::task::spawn_blocking(move || {
        feedback_report(
            &kind,
            &language,
            qdlp_engine::diagnostics::windows_version(),
        )
    })
    .await
    .map_err(|_| "feedback_unavailable".to_owned())?
}

fn dispatch_reviewed_feedback(
    report: &FeedbackReport,
    reviewed_url: &str,
    open: impl FnOnce(&str) -> std::io::Result<()>,
) -> Result<(), String> {
    if report.url != reviewed_url {
        return Err("feedback_report_changed".into());
    }
    open(&report.url).map_err(|_| "feedback_open_failed".into())
}

#[tauri::command]
pub async fn open_feedback(
    window: tauri::WebviewWindow,
    kind: String,
    reviewed_url: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    if reviewed_url.len() > 2000 {
        return Err("feedback_report_changed".into());
    }
    let report = prepared_feedback(kind, &state).await?;
    tokio::task::spawn_blocking(move || {
        dispatch_reviewed_feedback(
            &report,
            &reviewed_url,
            qdlp_engine::diagnostics::open_feedback_issue,
        )
    })
    .await
    .map_err(|_| "feedback_open_failed".to_owned())?
}

#[tauri::command]
pub async fn open_donation_page(window: tauri::WebviewWindow) -> Result<(), String> {
    crate::access::require_main(&window)?;
    tokio::task::spawn_blocking(qdlp_engine::diagnostics::open_donation_page)
        .await
        .map_err(|_| "donation_open_failed".to_owned())?
        .map_err(|_| "donation_open_failed".to_owned())
}

#[tauri::command]
pub async fn enqueue_group(
    window: tauri::WebviewWindow,
    urls: Vec<String>,
    title: String,
    mode: Option<String>,
    allow_duplicates: Option<bool>,
    allow_local_address: Option<bool>,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::queue::GroupAccepted, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let settings = state.settings.lock().map_err(failure)?.clone();
    let entries = prepare_group_entries(urls, mode, &settings)?;
    if allow_duplicates != Some(true) {
        let checks = entries
            .iter()
            .map(|entry| (entry.url.clone(), entry.quality.kind))
            .collect::<Vec<_>>();
        let queue = state.queue.clone();
        let duplicate = tokio::task::spawn_blocking(move || {
            queue
                .find_first_duplicate(&checks)
                .map(|duplicate| duplicate.is_some())
        })
        .await
        .map_err(|_| "duplicate_check_failed".to_owned())?
        .map_err(failure)?;
        if duplicate {
            return Err("group_duplicates".into());
        }
    }
    require_local_address_consent(
        entries.iter().map(|entry| entry.url.as_str()),
        allow_local_address,
    )?;
    state.integrity.ensure().await?;
    let queue = state.queue.clone();
    tokio::task::spawn_blocking(move || queue.enqueue_group(entries, title))
        .await
        .map_err(|_| "group_queue_failed".to_owned())?
        .map_err(failure)
}
fn remember_download_choices(
    state: &Services,
    quality: &Quality,
    subtitles: Option<&qdlp_core::options::SubtitleChoice>,
) -> Result<(Option<Quality>, Option<serde_json::Value>), String> {
    let mut current = state.settings.lock().map_err(failure)?;
    let quality_settings = current.remember_quality(quality).map_err(failure)?;
    let base = quality_settings.as_ref().unwrap_or(&current);
    let subtitle_settings = subtitles
        .map(|choice| base.remember_subtitles(choice))
        .transpose()
        .map_err(failure)?
        .flatten();
    let remembered_quality = quality_settings.is_some().then(|| quality.clone());
    let remembered_subtitles = subtitle_settings
        .as_ref()
        .map(|settings| settings.values()["last_subtitles"].clone());
    let Some(next) = subtitle_settings.or(quality_settings) else {
        return Ok((None, None));
    };
    state
        .settings_store
        .save(&next)
        .map_err(|_| "settings_save_failed".to_owned())?;
    state.follow_worker.update_settings(next.clone());
    *current = next;
    Ok((remembered_quality, remembered_subtitles))
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrimInput {
    start: String,
    end: String,
    duration: i32,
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
    let state = state.ready()?;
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
    let state = state.ready()?;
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
    let state = state.ready()?;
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
    let state = state.ready()?;
    state.integrity.ensure().await?;
    state
        .queue
        .reselect_conversion(&id, state.local.get(&token)?)
        .map_err(failure)?;
    state.queue.resume(&id).map_err(failure)?;
    state.local.clear(&token)
}

#[derive(serde::Serialize)]
pub struct SlideshowChoice {
    token: String,
    photos: Vec<String>,
    audio: String,
    uses_original_audio: bool,
}

#[tauri::command]
pub async fn pick_slideshow(
    window: tauri::WebviewWindow,
    gallery_photo_id: Option<String>,
    pick_local_audio: Option<bool>,
    state: tauri::State<'_, Application>,
) -> Result<Option<SlideshowChoice>, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let _picking = state.local.begin_pick()?;
    let (photos, original_audio) = if let Some(id) = gallery_photo_id {
        let queue = state.queue.clone();
        let gallery = tokio::task::spawn_blocking(move || queue.gallery_slideshow_inputs(&id))
            .await
            .map_err(|_| "local_selection_unavailable")?
            .map_err(failure)?;
        let audio = gallery
            .original_audio
            .filter(|_| pick_local_audio != Some(true));
        (gallery.photos, audio)
    } else {
        let (send, receive) = tokio::sync::oneshot::channel();
        window
            .dialog()
            .file()
            .set_parent(&window)
            .add_filter(
                "PNG / JPEG / WebP / BMP",
                &["png", "jpg", "jpeg", "webp", "bmp"],
            )
            .pick_files(move |files| {
                let _ = send.send(files);
            });
        let Some(files) = receive.await.map_err(|_| "local_selection_unavailable")? else {
            return Ok(None);
        };
        if !(1..=qdlp_core::processing::SLIDESHOW_MAX_IMAGES).contains(&files.len()) {
            return Err("invalid_slideshow".into());
        }
        let photos = tokio::task::spawn_blocking(move || {
            files
                .into_iter()
                .map(selected_file)
                .collect::<Result<Vec<_>, _>>()
        })
        .await
        .map_err(|_| "local_selection_unavailable")??;
        (photos, None)
    };
    let uses_original_audio = original_audio.is_some();
    let audio = if let Some(audio) = original_audio {
        audio
    } else {
        let (send, receive) = tokio::sync::oneshot::channel();
        window
            .dialog()
            .file()
            .set_parent(&window)
            .add_filter(
                "WAV / MP3 / FLAC / M4A / AAC / OGG / Opus",
                &["wav", "mp3", "flac", "m4a", "aac", "ogg", "opus"],
            )
            .pick_file(move |file| {
                let _ = send.send(file);
            });
        let Some(file) = receive.await.map_err(|_| "local_selection_unavailable")? else {
            return Ok(None);
        };
        tokio::task::spawn_blocking(move || selected_file(file))
            .await
            .map_err(|_| "local_selection_unavailable")??
    };
    let photo_names = photos
        .iter()
        .map(qdlp_engine::conversion::SelectedInput::title)
        .collect();
    let audio_name = audio.title();
    let token = state.slideshows.store(crate::local::SlideshowSelection {
        photos,
        audio: std::sync::Arc::new(audio),
    })?;
    Ok(Some(SlideshowChoice {
        token,
        photos: photo_names,
        audio: audio_name,
        uses_original_audio,
    }))
}

fn selected_file(
    file: tauri_plugin_dialog::FilePath,
) -> Result<qdlp_engine::conversion::SelectedInput, String> {
    let path = file.into_path().map_err(|_| "invalid_local_input")?;
    qdlp_engine::conversion::SelectedInput::from_native_selection(&path)
        .map_err(|_| "invalid_local_input".into())
}

#[tauri::command]
pub async fn queue_slideshow(
    window: tauri::WebviewWindow,
    token: String,
    order: Vec<usize>,
    max_audio_seconds: u32,
    id: Option<String>,
    state: tauri::State<'_, Application>,
) -> Result<String, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    state.integrity.ensure().await?;
    let _picking = state.local.begin_pick()?;
    let selected = state.slideshows.get(&token)?;
    let photos = selected.ordered_photos(&order)?;
    let audio = selected.audio.clone();
    let id = if let Some(id) = id {
        state
            .queue
            .reselect_slideshow(&id, photos, audio)
            .map_err(failure)?;
        state.queue.resume(&id).map_err(failure)?;
        id
    } else {
        state
            .queue
            .enqueue_slideshow(photos, audio, max_audio_seconds)
            .map_err(failure)?
    };
    state.slideshows.clear(&token)?;
    Ok(id)
}

#[tauri::command]
pub fn clear_slideshow(
    window: tauri::WebviewWindow,
    token: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let _picking = state.local.begin_pick()?;
    state.slideshows.clear(&token)
}
#[tauri::command]
pub async fn verified_output_path(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<PathBuf, String> {
    crate::access::require_main(&window)?;
    let queue = state.ready()?.queue.clone();
    tokio::task::spawn_blocking(move || queue.verified_output_path(&id))
        .await
        .ok()
        .and_then(Result::ok)
        .ok_or_else(|| "history_output_unavailable".into())
}
#[tauri::command]
pub async fn reveal_output_file(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let queue = state.ready()?.queue.clone();
    tokio::task::spawn_blocking(move || queue.reveal_output_file(&id))
        .await
        .map_err(|_| "history_output_reveal_failed".to_owned())?
        .map_err(|error| {
            if error.to_string() == "history_output_unavailable" {
                "history_output_unavailable".into()
            } else {
                "history_output_reveal_failed".into()
            }
        })
}
#[tauri::command]
pub async fn open_chapter_folder(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let queue = state.ready()?.queue.clone();
    tokio::task::spawn_blocking(move || queue.open_chapter_folder(&id))
        .await
        .map_err(|_| "chapter_folder_open_failed".to_owned())?
        .map_err(failure)
}

#[tauri::command]
pub async fn open_output_file(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let queue = state.ready()?.queue.clone();
    tokio::task::spawn_blocking(move || queue.open_output_file(&id))
        .await
        .map_err(|_| "history_output_open_failed".to_owned())?
        .map_err(|error| match error.to_string().as_str() {
            "history_output_unavailable" => "history_output_unavailable".into(),
            "history_output_unsupported" => "history_output_unsupported".into(),
            _ => "history_output_open_failed".into(),
        })
}
#[tauri::command]
pub async fn recycle_output_file(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let queue = state.ready()?.queue.clone();
    tokio::task::spawn_blocking(move || queue.recycle_output_file(&id))
        .await
        .map_err(|_| "history_output_recycle_review".to_owned())?
        .map_err(|error| match error.to_string().as_str() {
            "history_output_unavailable" => "history_output_unavailable".into(),
            "history_output_recycle_review" => "history_output_recycle_review".into(),
            _ => "history_output_recycle_failed".into(),
        })
}

#[tauri::command]
pub async fn verify_restored_output(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::queue::QueueSnapshotUi, String> {
    crate::access::require_main(&window)?;
    let queue = state.ready()?.queue.clone();
    tokio::task::spawn_blocking(move || {
        queue.verify_restored_output(&id)?;
        Ok::<_, std::io::Error>(queue.snapshot_ui())
    })
    .await
    .map_err(|_| "history_output_restore_unconfirmed".to_owned())?
    .map_err(failure)
}

#[tauri::command]
pub async fn set_history_hidden(
    window: tauri::WebviewWindow,
    id: String,
    hidden: bool,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::queue::QueueSnapshotUi, String> {
    crate::access::require_main(&window)?;
    let queue = state.ready()?.queue.clone();
    tokio::task::spawn_blocking(move || {
        queue.set_history_hidden(&id, hidden)?;
        Ok::<_, std::io::Error>(queue.snapshot_ui())
    })
    .await
    .map_err(failure)?
    .map_err(failure)
}
#[tauri::command]
pub async fn pause(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    state.queue.pause(&id).await.map_err(failure)
}
#[tauri::command]
pub async fn cancel(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    state.queue.cancel(&id).await.map_err(failure)
}
#[tauri::command]
pub async fn resume(
    window: tauri::WebviewWindow,
    id: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    state.integrity.ensure().await?;
    state.queue.resume(&id).map_err(failure)
}
#[tauri::command]
pub async fn control_download_group(
    window: tauri::WebviewWindow,
    group_id: String,
    operation: qdlp_engine::queue::GroupControl,
    state: tauri::State<'_, Application>,
) -> Result<qdlp_engine::queue::GroupControlOutcome, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    if matches!(operation, qdlp_engine::queue::GroupControl::Resume) {
        state.integrity.ensure().await?;
    }
    state
        .queue
        .control_group(&group_id, operation)
        .await
        .map_err(failure)
}
#[tauri::command]
pub async fn export_settings_profile(
    window: tauri::WebviewWindow,
    include_history: Option<bool>,
    include_follows: Option<bool>,
    state: tauri::State<'_, Application>,
) -> Result<Option<crate::profiles::ExportSummary>, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let _picking = state.local.begin_pick()?;
    let settings = state
        .settings
        .lock()
        .map_err(|_| "profile_export_failed")?
        .clone();
    let title = if settings.values()["language"] == "es" {
        "Guardar perfil de ajustes"
    } else {
        "Save settings profile"
    };
    let (send, receive) = tokio::sync::oneshot::channel();
    window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title(title)
        .set_file_name("QuietDLP-settings.json")
        .add_filter("JSON", &["json"])
        .save_file(move |chosen| {
            let _ = send.send(chosen);
        });
    let Some(chosen) = receive.await.map_err(|_| "profile_export_failed")? else {
        return Ok(None);
    };
    let path = chosen.into_path().map_err(|_| "profile_export_name")?;
    let queue = state.queue.clone();
    let follows = state.follows.clone();
    let summary = tokio::task::spawn_blocking(move || {
        crate::profiles::export_selected(
            &path,
            &settings,
            (include_history == Some(true)).then_some(&queue),
            (include_follows == Some(true)).then_some(follows.as_ref()),
        )
    })
    .await
    .map_err(|_| "profile_export_failed")?
    .map_err(|error| {
        let key = match error.kind() {
            std::io::ErrorKind::AlreadyExists => "profile_export_exists",
            std::io::ErrorKind::InvalidInput => "profile_export_name",
            _ if error.to_string() == "profile_export_too_large" => "profile_export_too_large",
            _ => "profile_export_failed",
        };
        key.to_owned()
    })?;
    Ok(Some(summary))
}
#[tauri::command]
pub async fn pick_settings_profile(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Application>,
) -> Result<Option<crate::profiles::Preview>, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let _picking = state.local.begin_pick()?;
    state.profile_imports.clear(None)?;
    let title = if state
        .settings
        .lock()
        .map_err(|_| "profile_import_unavailable")?
        .values()["language"]
        == "es"
    {
        "Abrir perfil de ajustes"
    } else {
        "Open settings profile"
    };
    let (send, receive) = tokio::sync::oneshot::channel();
    window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title(title)
        .add_filter("JSON", &["json"])
        .pick_file(move |file| {
            let _ = send.send(file);
        });
    let Some(file) = receive.await.map_err(|_| "profile_import_unavailable")? else {
        return Ok(None);
    };
    let path = file.into_path().map_err(|_| "profile_import_unavailable")?;
    let profile =
        tauri::async_runtime::spawn_blocking(move || crate::profiles::read_selected(&path))
            .await
            .map_err(|_| "profile_import_unavailable")??;
    let current = state
        .settings
        .lock()
        .map_err(|_| "profile_import_unavailable")?;
    Ok(Some(state.profile_imports.review(profile, &current)?))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppliedSettings {
    settings: serde_json::Map<String, serde_json::Value>,
    site_rules: Vec<qdlp_core::selection::SiteRule>,
    custom_palettes: Vec<qdlp_core::palettes::DesktopPalette>,
    editable_palettes: Vec<qdlp_core::palettes::Palette>,
    restore_scheduled: bool,
}

impl AppliedSettings {
    fn from_settings(settings: &Settings) -> Self {
        Self {
            settings: window_preferences(settings),
            site_rules: settings.site_rules(),
            custom_palettes: settings.custom_desktop_palettes(),
            editable_palettes: settings.editable_palettes(),
            restore_scheduled: false,
        }
    }
}

#[tauri::command]
pub fn edit_palette(
    window: tauri::WebviewWindow,
    change: qdlp_core::palettes::DesktopPaletteChange,
    state: tauri::State<'_, Application>,
) -> Result<AppliedSettings, String> {
    crate::access::require_main(&window)?;
    persist_palette(state.ready()?, &change)
}

fn persist_palette(
    state: &Services,
    change: &qdlp_core::palettes::DesktopPaletteChange,
) -> Result<AppliedSettings, String> {
    use qdlp_core::palettes::DesktopPaletteEditError;
    let mut current = state.settings.lock().map_err(failure)?;
    let next = current
        .edit_desktop_palette(change)
        .map_err(|error| match error {
            DesktopPaletteEditError::Contrast => "palette_contrast",
            DesktopPaletteEditError::Full => "palette_limit",
            DesktopPaletteEditError::Invalid => "palette_invalid",
            DesktopPaletteEditError::Missing => "palette_missing",
        })?;
    if next.values() != current.values() {
        state
            .settings_store
            .save(&next)
            .map_err(|_| "settings_save_failed")?;
        update_runtime_settings(state, &next);
        *current = next;
    }
    Ok(AppliedSettings::from_settings(&current))
}

#[tauri::command]
pub fn confirm_settings_profile(
    window: tauri::WebviewWindow,
    token: String,
    with_records: Option<bool>,
    state: tauri::State<'_, Application>,
) -> Result<AppliedSettings, String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let _picking = state.local.begin_pick()?;
    let mut current = state
        .settings
        .lock()
        .map_err(|_| "profile_import_unavailable")?;
    if with_records == Some(true) {
        state
            .profile_imports
            .schedule_restore(&token, &current, &state.profile_restore_store)?;
        return Ok(AppliedSettings {
            restore_scheduled: true,
            ..AppliedSettings::from_settings(&current)
        });
    }
    let next = state.profile_imports.apply(&token, &current, |next| {
        state
            .settings_store
            .save(next)
            .map_err(|_| "settings_save_failed")
    })?;
    if next.values() != current.values() {
        update_runtime_settings(state, &next);
        *current = next;
    }
    Ok(AppliedSettings::from_settings(&current))
}

#[tauri::command]
pub fn clear_settings_profile(
    window: tauri::WebviewWindow,
    token: String,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    Ok(state.ready()?.profile_imports.clear(Some(&token))?)
}

#[tauri::command]
pub fn save_settings(
    window: tauri::WebviewWindow,
    values: serde_json::Value,
    state: tauri::State<'_, Application>,
) -> Result<(), String> {
    crate::access::require_main(&window)?;
    let state = state.ready()?;
    let mut current = state.settings.lock().map_err(failure)?;
    if values.get("win_tray_confirmed").is_some() {
        return Err("invalid_settings".into());
    }
    let next = current.updated(&values).map_err(failure)?;
    state
        .settings_store
        .save(&next)
        .map_err(|_| "settings_save_failed".to_owned())?;
    update_runtime_settings(state, &next);
    *current = next;
    Ok(())
}
fn update_runtime_settings(state: &Services, next: &Settings) {
    state.queue.set_parallel(next.max_parallel());
    state
        .queue
        .set_avoid_metered(next.values()["win_metered"] == true);
    state.follow_worker.update_settings(next.clone());
    let preferences = crate::desktop_work::Preferences::from_settings(next);
    state.desktop_work.send_if_modified(|current| {
        let changed = *current != preferences;
        *current = preferences;
        changed
    });
}
fn open_services(
    state_root: PathBuf,
    work_root: PathBuf,
    engines: PathBuf,
    destination: PathBuf,
) -> std::io::Result<Services> {
    let roots = qdlp_engine::roots::DataRoots {
        state_root,
        work_root,
    }
    .prepare()?;
    let settings_store = AtomicStore::new(&roots.state_root, "settings")?;
    let loaded_settings = settings_store.load::<Settings>()?;
    let recovered_settings = loaded_settings.as_ref().is_some_and(|v| v.recovered);
    let settings = loaded_settings.map(|v| v.value).unwrap_or_default();
    let profile_restore_store = AtomicStore::new(&roots.state_root, "profile_restore")?;
    let follows = std::sync::Arc::new(qdlp_engine::following::FollowStore::open(
        &roots.state_root,
    )?);
    let sessions = std::sync::Arc::new(qdlp_engine::sessions::SessionStore::open(
        &roots.state_root,
    )?);
    let managed_engine = std::sync::Arc::new(
        qdlp_engine::engines::EngineManager::new(roots.work_dir("engine/yt-dlp")?)?
            .with_bundled_version(&crate::integrity::bundled_downloader_version())?,
    );
    let managed_gallery = std::sync::Arc::new(
        qdlp_engine::engines::EngineManager::new(roots.work_dir("engine/gallery-dl")?)?
            .with_bundled_version(&crate::integrity::bundled_gallery_version())?,
    );
    let engine = engines.join("yt-dlp.exe");
    let probes = qdlp_engine::probe::ProbeService::open(engine.clone(), roots.work_dir("probes")?)?
        .with_managed_engine(managed_engine.clone())?
        .with_managed_gallery(managed_gallery)?;
    let phone_root = roots.state_root.clone();
    let login_profile = roots.work_dir("session-webview")?;
    let queue = Queue::open_with_conversion_at(
        roots.state_root,
        roots.work_root,
        destination,
        engine,
        engines.join("ffmpeg.exe"),
        engines.join("ffprobe.exe"),
        settings.max_parallel(),
    )?
    .with_managed_engine(managed_engine.clone())?
    .with_site_sessions(sessions.clone())?;
    follows.reconcile_missing_photos(&queue)?;
    let settings = crate::profiles::recover_restore(
        &profile_restore_store,
        &settings_store,
        settings,
        &queue,
        &follows,
    )?;
    queue.set_parallel(settings.max_parallel());
    let desktop_work =
        tokio::sync::watch::channel(crate::desktop_work::Preferences::from_settings(&settings)).0;
    let follow_worker = std::sync::Arc::new(crate::following::Worker::new(
        follows.clone(),
        probes.clone(),
        queue.clone(),
        settings.clone(),
    ));
    let settings = Arc::new(Mutex::new(settings));
    let integrity = Arc::new(crate::integrity::Bundle::new(engines));
    let phone = crate::phone_control::PhoneControl::new(
        phone_root,
        queue.clone(),
        settings.clone(),
        integrity.clone(),
    );
    Ok(Services {
        queue,
        follows,
        sessions,
        cookie_imports: std::sync::Arc::new(crate::sessions::PendingImports::default()),
        login_profile,
        login_gate: tokio::sync::Mutex::new(()),
        follow_worker,
        probes,
        settings,
        settings_store,
        profile_imports: crate::profiles::PendingImports::default(),
        profile_restore_store,
        desktop_work,
        recovered_settings,
        app_update_gate: tokio::sync::Mutex::new(()),
        app_update_startup_checked: AtomicBool::new(false),
        local: crate::local::Selections::default(),
        slideshows: crate::local::Selections::default(),
        galleries: crate::local::Selections::default(),
        trim_storyboards: crate::local::Selections::default(),
        integrity,
        phone,
        managed_engine,
        network: Mutex::new(None),
    })
}
pub fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let locations = (|| -> Result<_, Box<dyn std::error::Error>> {
        let roots = app.state::<qdlp_engine::roots::DataRoots>().inner().clone();
        let engines = app.path().resource_dir()?.join("engines");
        let destination = if let Some(data) = &app.state::<crate::startup::Startup>().data {
            data.join("outputs")
        } else {
            app.path().video_dir()?.join("QuietDLP")
        };
        Ok((roots, engines, destination))
    })();
    let state = match locations {
        Ok((roots, engines, destination)) => {
            Application::open(roots.state_root, roots.work_root, engines, destination)
        }
        Err(_) => Application {
            services: Err("startup_data_unavailable"),
        },
    };
    if let Ok(services) = state.ready() {
        if let Some(window) = app.get_webview_window("main") {
            tauri::async_runtime::spawn(crate::desktop_work::run(
                window,
                services.queue.clone(),
                services.desktop_work.subscribe(),
            ));
        }
        services.queue.configure_network(
            services.settings.lock().map_err(failure)?.values()["win_metered"] == true,
            qdlp_core::connectivity::NetworkState::Unknown,
        );
        let phone = services.phone.clone();
        let mut phone_notices = phone.subscribe();
        let phone_window = app.handle().clone();
        tauri::async_runtime::spawn(async move {
            use qdlp_engine::phone_receiver::PhoneNotice;
            use tokio::sync::broadcast::error::RecvError;
            loop {
                let notice = match phone_notices.recv().await {
                    Ok(notice) => notice,
                    Err(RecvError::Lagged(_)) => PhoneNotice::ReviewChanged,
                    Err(RecvError::Closed) => break,
                };
                let _ = phone_window.emit_to("main", "phone-notice", notice);
            }
        });
        tauri::async_runtime::spawn(async move { phone.resume().await });
        let queue = services.queue.clone();
        services.follow_worker.start(services.integrity.clone())?;
        // Isolated fixtures must never contact update endpoints on startup.
        if app.state::<crate::startup::Startup>().data.is_none() {
            let mut status = services
                .follow_worker
                .start_engine_updates(services.managed_engine.clone())?;
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                while status.changed().await.is_ok() {
                    let current = status.borrow_and_update().clone();
                    let _ = handle.emit_to("main", "engine-update-status", current);
                }
            });
        }
        let follow_worker = services.follow_worker.clone();
        if let Ok(monitor) = qdlp_engine::network::NetworkMonitor::start(move |network| {
            queue.update_network(network);
            follow_worker.update_network(network);
        }) {
            *services.network.lock().map_err(failure)? = Some(monitor);
        }
    }
    let updates = state.queue().map(Queue::subscribe);
    let follow_changes = state
        .ready()
        .ok()
        .map(|services| services.follows.subscribe_changes());
    app.manage(state);
    if let Some(mut changes) = follow_changes {
        let handle = app.handle().clone();
        tauri::async_runtime::spawn(async move {
            while changes.changed().await.is_ok() {
                let _ = handle.emit_to("main", "follow-store-changed", ());
            }
        });
    }
    let Some(mut updates) = updates else {
        return Ok(());
    };
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        loop {
            match updates.recv().await {
                Ok(item) => {
                    let _ = handle.emit_to("main", "queue-item-changed", item.for_ui());
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                    updates = updates.resubscribe();
                    if let Some(state) = handle.try_state::<Application>()
                        && let Some(queue) = state.queue()
                    {
                        let _ = handle.emit_to("main", "queue-reset", queue.snapshot_ui());
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn trim_preview_grants_expire_and_the_window_never_gets_sheet_addresses() {
        use qdlp_engine::probe::ProbeInfo;
        use serde_json::json;

        let selections = crate::local::Selections::default();
        let address = "https://example.test/video";
        let info = |media| ProbeInfo {
            media,
            playlist: None,
            warnings: String::new(),
        };
        let preview = super::LinkInspection::media(
            &selections,
            info(Some(json!({
                "duration": 12,
                "storyboard": {
                    "width": 160, "height": 90, "columns": 2, "rows": 2,
                    "fragments": [{"url":"https://example.test/frames.jpg?value=synthetic", "duration":12.0}]
                }
            }))),
            address,
            None,
            false,
        ).unwrap();
        let wire = serde_json::to_value(preview).unwrap();
        let token = wire["trim_storyboard_token"].as_str().unwrap();
        assert!(wire["media"].get("storyboard").is_none());
        assert!(!wire.to_string().contains("frames.jpg"));
        assert!(selections.get(token).unwrap().is_some());
        let next =
            super::LinkInspection::media(&selections, info(None), address, None, false).unwrap();
        assert!(
            serde_json::to_value(next)
                .unwrap()
                .get("trim_storyboard_token")
                .is_none()
        );
        assert!(selections.get(token).is_err());
    }

    #[test]
    fn slideshow_order_selects_each_native_grant_exactly_once() {
        use qdlp_engine::conversion::SelectedInput;
        let root = fixture();
        let input = |name: &str| {
            let path = root.join(name);
            fs::write(&path, b"synthetic").unwrap();
            SelectedInput::from_native_selection(&path).unwrap()
        };
        let selected = crate::local::SlideshowSelection {
            photos: vec![input("red.png"), input("blue.jpg")],
            audio: std::sync::Arc::new(input("song.wav")),
        };
        assert_eq!(
            selected
                .ordered_photos(&[1, 0])
                .unwrap()
                .iter()
                .map(SelectedInput::title)
                .collect::<Vec<_>>(),
            ["blue", "red"]
        );
        for invalid in [&[0][..], &[0, 0], &[0, 2], &[0, 1, 2]] {
            assert_eq!(
                selected.ordered_photos(invalid).unwrap_err(),
                "invalid_slideshow"
            );
        }
    }

    #[test]
    fn changing_a_palette_updates_memory_only_after_an_atomic_save() {
        use qdlp_core::palettes::{DesktopPaletteChange, DesktopPaletteDraft};
        let root = fixture().canonicalize().unwrap();
        let services = open_services(
            root.clone(),
            root.with_file_name("work"),
            root.with_file_name("engines"),
            root.with_file_name("outputs"),
        )
        .unwrap();
        let initial = Settings::default()
            .updated(&serde_json::json!({"language":"es"}))
            .unwrap();
        services.settings_store.save(&initial).unwrap();
        *services.settings.lock().unwrap() = initial;
        let baseline = fs::read(root.join("settings.json")).unwrap();
        fs::create_dir(root.join("settings.bak")).unwrap();
        let change = DesktopPaletteChange::Save {
            id: None,
            draft: DesktopPaletteDraft {
                name: "Mar de noche".into(),
                background: "#101820".into(),
                surface: "#17212b".into(),
                accent: "#75dfd5".into(),
                accent2: "#8f9bff".into(),
            },
        };
        assert_eq!(
            persist_palette(&services, &change).err().as_deref(),
            Some("settings_save_failed")
        );
        assert_eq!(fs::read(root.join("settings.json")).unwrap(), baseline);
        assert!(
            services
                .settings
                .lock()
                .unwrap()
                .editable_palettes()
                .is_empty()
        );

        fs::remove_dir(root.join("settings.bak")).unwrap();
        let result = persist_palette(&services, &change).unwrap();
        assert_eq!(result.custom_palettes[0].name, "Mar de noche");
        assert_eq!(result.editable_palettes[0].id, result.settings["palette"]);
        let reopened = services
            .settings_store
            .load::<Settings>()
            .unwrap()
            .unwrap()
            .value;
        assert_eq!(
            reopened.values(),
            services.settings.lock().unwrap().values()
        );
        assert_eq!(reopened.values()["language"], "es");
    }

    #[tokio::test]
    async fn services_use_only_injected_state_and_work_and_leave_legacy_data_untouched() {
        let root = fixture().canonicalize().unwrap();
        let work = root.with_file_name("work");
        let engines = root.with_file_name("engines");
        fs::create_dir_all(&engines).unwrap();
        fs::write(engines.join("yt-dlp.exe"), b"not executed: offline test").unwrap();
        let legacy = root.with_file_name("app.quietdlp.desktop");
        fs::create_dir(&legacy).unwrap();
        fs::write(
            legacy.join("settings.json"),
            b"preserve old synthetic development data",
        )
        .unwrap();
        let services = open_services(
            root.clone(),
            work.clone(),
            engines,
            root.with_file_name("outputs"),
        )
        .unwrap();
        services.settings_store.save(&Settings::default()).unwrap();
        services
            .sessions
            .import_cookies("example.test\tFALSE\t/\tTRUE\t0\tauth\tsynthetic")
            .unwrap();
        services
            .queue
            .configure_network(true, qdlp_core::connectivity::NetworkState::Offline);
        services
            .queue
            .enqueue("https://fixture.invalid/trim", Quality::default())
            .unwrap();
        services.queue.shutdown_checked().await.unwrap();
        for name in ["settings.json", "sessions.json", "queue.json"] {
            assert!(root.join(name).exists(), "missing state: {name}");
            assert!(
                !work.join(name).exists(),
                "state written under work: {name}"
            );
        }
        for name in ["downloads", "conversions", "probes", "engine/yt-dlp"] {
            assert!(work.join(name).is_dir());
            assert!(!root.join(name).exists());
        }
        assert_eq!(
            fs::read(legacy.join("settings.json")).unwrap(),
            b"preserve old synthetic development data"
        );
    }
    #[test]
    fn prepared_reports_contain_only_four_allowlisted_facts_and_a_bounded_official_url() {
        for language in ["en", "es"] {
            for kind in ["bug", "suggestion"] {
                let report =
                    feedback_report(kind, language, Some("10.0.22631.3155".into())).unwrap();
                assert_eq!(report.diagnostic.lines().count(), 4);
                assert_eq!(
                    report.diagnostic,
                    format!(
                        "App version: {}\nWindows: 10.0.22631.3155\nArchitecture: {}\nLanguage: {language}",
                        env!("CARGO_PKG_VERSION"),
                        std::env::consts::ARCH
                    )
                );
                assert!(report.body.contains(&report.diagnostic));
                assert!(report.url.starts_with(qdlp_core::feedback::NEW_ISSUE_URL));
                assert!(report.url.len() <= 2000 && report.windows_version_available);
                assert!(!report.diagnostic.contains(['\\', '/']));
            }
        }
        let unavailable = feedback_report("bug", "es", None).unwrap();
        assert!(!unavailable.windows_version_available);
        assert!(unavailable.diagnostic.contains("Windows: Unavailable"));
        assert!(feedback_report("unknown", "en", None).is_err());
        assert!(feedback_report("bug", "unknown", None).is_err());
    }
    #[test]
    fn browser_receives_only_the_report_recreated_from_local_facts() {
        let current = feedback_report("bug", "es", Some("10.0.22631.3155".into())).unwrap();
        let old_language = feedback_report("bug", "en", Some("10.0.22631.3155".into())).unwrap();
        let suggestion =
            feedback_report("suggestion", "es", Some("10.0.22631.3155".into())).unwrap();
        for other in [old_language.url, suggestion.url] {
            let result = dispatch_reviewed_feedback(&current, &other, |_| {
                panic!("a changed report must not be opened")
            });
            assert_eq!(result, Err("feedback_report_changed".into()));
        }
        dispatch_reviewed_feedback(&current, &current.url, |address| {
            assert_eq!(address, current.url);
            Ok(())
        })
        .unwrap();
        assert_eq!(
            dispatch_reviewed_feedback(&current, &current.url, |_| {
                Err(std::io::Error::other("browser unavailable"))
            }),
            Err("feedback_open_failed".into())
        );
    }
    #[test]
    fn group_requests_apply_site_and_music_defaults_or_an_explicit_common_quality() {
        let settings = Settings::default()
            .updated(&serde_json::json!({"mode":"video_1080"}))
            .unwrap()
            .with_site_rule("audio.example", "music_mp3")
            .unwrap();
        let urls = vec![
            "https://audio.example/one".into(),
            "https://video.example/two".into(),
        ];
        let entries = prepare_group_entries(urls.clone(), None, &settings).unwrap();
        assert_eq!(entries[0].quality.kind, qdlp_core::media::Kind::Audio);
        assert_eq!(entries[0].quality.audio_bitrate, 128);
        assert!(entries[0].processing.music_tags && entries[0].processing.cover);
        assert_eq!(entries[1].quality.height, 1080);
        let entries =
            prepare_group_entries(urls.clone(), Some("video_720".into()), &settings).unwrap();
        assert!(
            entries
                .iter()
                .all(|entry| entry.quality.height == 720 && !entry.processing.music_tags)
        );
        assert!(prepare_group_entries(urls, Some("ask".into()), &settings).is_err());
        assert!(prepare_group_entries(vec!["file:///synthetic".into()], None, &settings).is_err());
    }
    #[test]
    fn a_mixed_group_requires_explicit_consent_before_admission() {
        let public = "https://example.test/media";
        let local = "http://localhost:8080/media";
        assert!(require_local_address_consent([public], None).is_ok());
        for answer in [None, Some(false)] {
            assert_eq!(
                require_local_address_consent([public, local], answer).unwrap_err(),
                "local_address_consent_required"
            );
        }
        assert!(require_local_address_consent([public, local], Some(true)).is_ok());
    }
    #[test]
    fn site_rule_changes_commit_atomically_and_keep_other_preferences_on_failure() {
        for fail in [false, true] {
            let root = fixture();
            let settings = Settings::default()
                .updated(&serde_json::json!({"language":"es","mode":"video_1080"}))
                .unwrap();
            let store = AtomicStore::new(&root, "settings").unwrap();
            store.save(&settings).unwrap();
            let before = fs::read(root.join("settings.json")).unwrap();
            let services = open_services(
                root.clone(),
                root.with_file_name("work"),
                root.with_file_name("engines"),
                root.with_file_name("outputs"),
            )
            .unwrap();
            if fail {
                fs::create_dir(root.join("settings.bak")).unwrap();
            }
            let result = change_site_rules(&services, |settings| {
                settings.with_site_rule("media.example", "video_720")
            });
            if fail {
                assert_eq!(result.unwrap_err(), "settings_save_failed");
                assert!(services.settings.lock().unwrap().site_rules().is_empty());
                assert_eq!(fs::read(root.join("settings.json")).unwrap(), before);
            } else {
                assert_eq!(result.unwrap().len(), 1);
                let saved = store.load::<Settings>().unwrap().unwrap().value;
                assert_eq!(saved.site_rules()[0].host, "media.example");
                assert_eq!(saved.values()["language"], "es");
                assert_eq!(saved.values()["mode"], "video_1080");
                assert!(
                    change_site_rules(&services, |settings| settings
                        .without_site_rule("media.example"))
                    .unwrap()
                    .is_empty()
                );
            }
        }
    }
    #[test]
    fn remembering_download_choices_preserves_both_preferences_on_save_failure() {
        for fail in [false, true] {
            let root = fixture();
            let store = super::AtomicStore::new(&root, "settings").unwrap();
            let settings = super::Settings::default()
                .updated(&serde_json::json!({"remember_last":true,"remember_subtitles":true,"language":"es"}))
                .unwrap();
            store.save(&settings).unwrap();
            let before = std::fs::read(root.join("settings.json")).unwrap();
            let services = super::open_services(
                root.clone(),
                root.with_file_name("work"),
                root.with_file_name("engines"),
                root.with_file_name("outputs"),
            )
            .unwrap();
            if fail {
                std::fs::create_dir(root.join("settings.bak")).unwrap();
            }
            let quality = qdlp_core::media::Quality {
                height: 720,
                ..Default::default()
            };
            let subtitles = qdlp_core::options::SubtitleChoice {
                mode: "mkv".into(),
                codes: vec!["es-419".into()],
                include_auto: true,
            };
            let result = super::remember_download_choices(&services, &quality, Some(&subtitles));
            if fail {
                assert_eq!(result.unwrap_err(), "settings_save_failed");
                assert_eq!(std::fs::read(root.join("settings.json")).unwrap(), before);
                assert_eq!(
                    services.settings.lock().unwrap().last_quality().unwrap(),
                    qdlp_core::media::Quality::default()
                );
                assert!(services.settings.lock().unwrap().values()["last_subtitles"].is_null());
            } else {
                let expected =
                    serde_json::json!({"mode":"mkv","codes":["es-419"],"include_auto":false});
                assert_eq!(
                    result.unwrap(),
                    (Some(quality.clone()), Some(expected.clone()))
                );
                assert_eq!(
                    services.settings.lock().unwrap().last_quality().unwrap(),
                    quality
                );
                let saved = store.load::<super::Settings>().unwrap().unwrap().value;
                assert_eq!(saved.last_quality().unwrap(), quality);
                assert_eq!(saved.values()["last_subtitles"], expected);
                assert_eq!(saved.values()["language"], "es");
            }
        }
    }
    #[test]
    fn disabled_quality_memory_returns_no_confirmation_and_creates_no_settings_file() {
        let root = fixture();
        let services = open_services(
            root.clone(),
            root.with_file_name("work"),
            root.with_file_name("engines"),
            root.with_file_name("outputs"),
        )
        .unwrap();
        assert_eq!(
            remember_download_choices(&services, &Quality::default(), None).unwrap(),
            (None, None)
        );
        assert!(!root.join("settings.json").exists());
    }
    use super::*;
    use std::{
        fs,
        sync::atomic::{AtomicU64, Ordering},
        time::{SystemTime, UNIX_EPOCH},
    };
    static NEXT: AtomicU64 = AtomicU64::new(1);
    fn fixture() -> PathBuf {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/test-fixtures");
        fs::create_dir_all(&root).unwrap();
        let directory = root.join(format!(
            "boot-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory).unwrap();
        let state = directory.join("state");
        fs::create_dir(&state).unwrap();
        state.canonicalize().unwrap()
    }
    #[test]
    fn group_preparation_captures_sponsor_preferences_only_for_eligible_links() {
        let settings = Settings::default()
            .updated(&serde_json::json!({"advanced":true,"sponsor_mode":"mark"}))
            .unwrap();
        let rows = prepare_group_entries(
            vec![
                "https://www.youtube.com/watch?v=synthetic".into(),
                "https://example.test/video".into(),
            ],
            None,
            &settings,
        )
        .unwrap();
        assert_eq!(rows[0].processing.sponsor.as_ref().unwrap().mode, "mark");
        assert_eq!(
            rows[0].processing.sponsor.as_ref().unwrap().categories,
            ["sponsor", "selfpromo", "interaction"]
        );
        assert!(rows[1].processing.sponsor.is_none());
        assert_eq!(
            rows[0]
                .processing
                .arguments(&rows[0].quality)
                .unwrap()
                .iter()
                .filter(|arg| arg.as_str() == "--embed-chapters")
                .count(),
            1
        );
    }
    #[test]
    fn failed_setup_keeps_damaged_settings_and_backup_and_exposes_no_services() {
        let root = fixture();
        fs::write(
            root.join("settings.json"),
            "damaged synthetic private content",
        )
        .unwrap();
        fs::write(root.join("settings.bak"), "also damaged").unwrap();
        let app = Application::open(
            root.clone(),
            root.with_file_name("work"),
            root.with_file_name("engines"),
            root.with_file_name("outputs"),
        );
        assert_eq!(
            app.ready().err().as_deref(),
            Some("startup_data_unavailable")
        );
        assert!(app.queue().is_none());
        assert_eq!(
            fs::read_to_string(root.join("settings.json")).unwrap(),
            "damaged synthetic private content"
        );
        assert_eq!(
            fs::read_to_string(root.join("settings.bak")).unwrap(),
            "also damaged"
        );
        assert!(!root.join("queue.json").exists());
    }
    #[test]
    fn failed_setup_preserves_future_settings_or_queue_without_defaulting_or_downgrading() {
        for queue in [false, true] {
            let root = fixture();
            let location = root.clone();
            fs::create_dir_all(&location).unwrap();
            let name = if queue { "queue" } else { "settings" };
            let path = location.join(format!("{name}.json"));
            let backup = location.join(format!("{name}.bak"));
            let bytes = b"{\"version\":999,\"value\":\"future synthetic data\"}";
            fs::write(&path, bytes).unwrap();
            fs::write(&backup, b"{\"version\":1,\"value\":[]}").unwrap();
            let app = Application::open(
                root.clone(),
                root.with_file_name("work"),
                root.with_file_name("engines"),
                root.with_file_name("outputs"),
            );
            assert_eq!(app.ready().err().as_deref(), Some("startup_data_newer"));
            assert!(app.queue().is_none());
            assert_eq!(fs::read(path).unwrap(), bytes);
            assert_eq!(fs::read(backup).unwrap(), b"{\"version\":1,\"value\":[]}");
        }
    }
    #[test]
    fn failed_setup_recovers_a_valid_backup_and_fresh_data_can_start() {
        for recovered in [false, true] {
            let root = fixture();
            if recovered {
                let store = AtomicStore::new(&root, "settings").unwrap();
                store.save(&Settings::default()).unwrap();
                store.save(&Settings::default()).unwrap();
                fs::write(root.join("settings.json"), b"damaged").unwrap();
            }
            let app = Application::open(
                root.clone(),
                root.with_file_name("work"),
                root.with_file_name("engines"),
                root.with_file_name("outputs"),
            );
            let services = app.ready().unwrap();
            assert_eq!(services.recovered_settings, recovered);
            assert!(app.queue().is_some());
            assert!(services.queue.items().is_empty());
        }
    }
    #[test]
    fn window_responses_keep_legacy_fields_out_of_preference_payloads() {
        let root = fixture();
        let settings: Settings = serde_json::from_value(serde_json::json!({
            "language": "es",
            "win_speed_kib": 64,
            "site_key": "synthetic-legacy-value",
            "future_setting": {"local": "synthetic-local-data"},
            "photos_enabled": false,
            "site_rules": "[{\"host\":\"example.test\",\"kind\":\"VIDEO\",\"height\":720}]"
        }))
        .unwrap();
        let store = AtomicStore::new(&root, "settings").unwrap();
        store.save(&settings).unwrap();
        let before = fs::read(root.join("settings.json")).unwrap();
        let services = open_services(
            root.clone(),
            root.with_file_name("work"),
            root.with_file_name("engines"),
            root.with_file_name("outputs"),
        )
        .unwrap();
        let startup = snapshot_payload(&services).unwrap();
        let applied = serde_json::to_value(AppliedSettings::from_settings(&settings)).unwrap();
        for payload in [startup, applied] {
            let visible = payload["settings"].as_object().unwrap();
            assert_eq!(visible["language"], "es");
            assert_eq!(visible["win_speed_kib"], 64);
            assert_eq!(payload["siteRules"][0]["host"], "example.test");
            for key in ["site_key", "future_setting", "photos_enabled", "site_rules"] {
                assert!(!visible.contains_key(key), "unexpected preference: {key}");
            }
        }
        assert_eq!(fs::read(root.join("settings.json")).unwrap(), before);
        let reopened = store.load::<Settings>().unwrap().unwrap().value;
        assert_eq!(reopened.values()["site_key"], "synthetic-legacy-value");
        assert!(!reopened.photos_enabled());
    }

    #[test]
    fn importing_a_profile_keeps_window_palettes_and_rules_without_local_fields() {
        use qdlp_core::palettes::{DesktopPaletteChange, DesktopPaletteDraft};

        let root = fixture();
        let current: Settings =
            serde_json::from_value(serde_json::json!({"site_key":"synthetic-existing-value"}))
                .unwrap();
        let foreign: Settings = serde_json::from_value(serde_json::json!({
            "site_rules":"[{\"host\":\"example.test\",\"kind\":\"VIDEO\",\"height\":720}]"
        }))
        .unwrap();
        let foreign = foreign
            .edit_desktop_palette(&DesktopPaletteChange::Save {
                id: None,
                draft: DesktopPaletteDraft {
                    name: "Mar de prueba".into(),
                    background: "#101820".into(),
                    surface: "#17212b".into(),
                    accent: "#75dfd5".into(),
                    accent2: "#8f9bff".into(),
                },
            })
            .unwrap();
        let source = root.join("source-profile.json");
        crate::profiles::export_selected(&source, &foreign, None, None).unwrap();
        let store = AtomicStore::new(&root, "settings").unwrap();
        store.save(&current).unwrap();
        let imports = crate::profiles::PendingImports::default();
        let preview = imports
            .review(crate::profiles::read_selected(&source).unwrap(), &current)
            .unwrap();
        let applied = imports
            .apply(&preview.token, &current, |next| {
                store.save(next).map_err(|_| "settings_save_failed")
            })
            .unwrap();
        let visible = serde_json::to_value(AppliedSettings::from_settings(&applied)).unwrap();
        assert_eq!(visible["settings"]["palette"], foreign.values()["palette"]);
        assert_eq!(visible["editablePalettes"][0]["name"], "Mar de prueba");
        assert_eq!(visible["customPalettes"][0]["name"], "Mar de prueba");
        assert_eq!(visible["siteRules"][0]["host"], "example.test");
        assert!(visible["settings"].get("site_key").is_none());
        assert!(visible["settings"].get("custom_palettes").is_none());

        let saved = store.load::<Settings>().unwrap().unwrap().value;
        assert_eq!(saved.values()["site_key"], "synthetic-existing-value");
        let exported = root.join("exported-profile.json");
        crate::profiles::export_selected(&exported, &saved, None, None).unwrap();
        assert_eq!(fs::read(&exported).unwrap(), fs::read(&source).unwrap());
    }

    #[test]
    #[ignore = "explicit large-history measurement; includes local filesystem performance"]
    fn five_thousand_history_rows_reach_the_application_snapshot() {
        let root = fixture();
        let rows = (1..=5000)
            .map(|index| {
                serde_json::json!({
                    "id":format!("qa-{index:04}"),
                    "url":format!("https://fixture.invalid/qa-{index:04}"),
                    "title":format!("Vídeo sintético {index:04}"),
                    "quality":Quality::default(),
                    "state":"done",
                    "progress":100.0,
                    "message":null,
                    "output":null
                })
            })
            .collect::<Vec<_>>();
        AtomicStore::new(&root, "queue")
            .unwrap()
            .save(&rows)
            .unwrap();
        let before = fs::read(root.join("queue.json")).unwrap();
        let start = std::time::Instant::now();
        let app = Application::open(
            root.clone(),
            root.with_file_name("work"),
            root.with_file_name("engines"),
            root.with_file_name("outputs"),
        );
        let services = app.ready().unwrap();
        let services_ready = start.elapsed();
        let snapshot = snapshot_payload(services).unwrap();
        let payload_ready = start.elapsed();
        let payload = serde_json::to_vec(&snapshot).unwrap();
        let json_ready = start.elapsed();
        let result = snapshot["items"].as_array().unwrap();
        assert_eq!(result.len(), rows.len());
        assert!(
            payload.len() < 2_000_000,
            "unexpected size for 5,000 default rows: {}",
            payload.len()
        );
        for (actual, expected) in result.iter().zip(rows.iter()) {
            for field in [
                "id", "url", "title", "quality", "state", "progress", "output",
            ] {
                assert_eq!(actual[field], expected[field], "{field}");
            }
        }
        assert_eq!(snapshot["recoveredBackup"], false);
        assert_eq!(fs::read(root.join("queue.json")).unwrap(), before);
        fs::write(root.join("history-snapshot.json"), &payload).unwrap();
        eprintln!(
            "history snapshot: rows={}, services_ms={:.3}, payload_ms={:.3}, json_ms={:.3}, bytes={}",
            result.len(),
            services_ready.as_secs_f64() * 1000.0,
            payload_ready.as_secs_f64() * 1000.0,
            json_ready.as_secs_f64() * 1000.0,
            payload.len()
        );
        eprintln!(
            "history snapshot path: {}",
            root.join("history-snapshot.json").display()
        );
    }
    #[test]
    fn startup_loads_followed_pages_recovers_their_backup_and_rejects_future_data() {
        for recovered in [false, true] {
            let root = fixture();
            let store = qdlp_engine::following::FollowStore::open(&root).unwrap();
            let page = qdlp_core::follow::FollowedPage {
                id: "synthetic-follow".into(),
                url: "https://fixture.invalid/channel".into(),
                title: "Synthetic".into(),
                thumbnail: None,
                engine: qdlp_core::follow::FollowEngine::YtDlp,
                quality: Quality::default(),
                auto: false,
                days: 1.0,
                last_check: 0,
                last_error: None,
                counter: 0,
                pending: vec![],
            };
            store.add(page, &[]).unwrap();
            if recovered {
                store.discover("synthetic-follow", &[], 1000).unwrap();
                fs::write(root.join("follows.json"), b"damaged").unwrap();
            }
            let app = Application::open(
                root.clone(),
                root.with_file_name("work"),
                root.with_file_name("engines"),
                root.with_file_name("outputs"),
            );
            let services = app.ready().unwrap();
            assert_eq!(services.follows.recovered_from_backup(), recovered);
            let pages = services.follows.snapshot().unwrap();
            assert_eq!(pages.len(), 1);
            assert_eq!(pages[0].page.id, "synthetic-follow");
            assert!(services.queue.items().is_empty());
        }
        let root = fixture();
        let bytes = b"{\"version\":999,\"value\":\"future followed pages\"}";
        fs::write(root.join("follows.json"), bytes).unwrap();
        let app = Application::open(
            root.clone(),
            root.with_file_name("work"),
            root.with_file_name("engines"),
            root.with_file_name("outputs"),
        );
        assert_eq!(app.ready().err().as_deref(), Some("startup_data_newer"));
        assert!(app.queue().is_none());
        assert_eq!(fs::read(root.join("follows.json")).unwrap(), bytes);
        assert!(!root.join("queue.json").exists());
    }
    #[test]
    fn startup_loads_only_decryptable_sessions_and_preserves_future_or_unreadable_credentials() {
        for recovered in [false, true] {
            let root = fixture();
            let store = qdlp_engine::sessions::SessionStore::open(&root).unwrap();
            let original = store
                .import_cookies("example.test\tFALSE\t/\tTRUE\t0\tmarker\tsynthetic-private-value")
                .unwrap();
            if recovered {
                store
                    .import_cookies("next.test\tFALSE\t/\tTRUE\t0\tmarker\tsynthetic-next-value")
                    .unwrap();
                fs::write(root.join("sessions.json"), b"damaged synthetic primary").unwrap();
            }
            let app = Application::open(
                root.clone(),
                root.with_file_name("work"),
                root.with_file_name("engines"),
                root.with_file_name("outputs"),
            );
            let services = app.ready().unwrap();
            assert_eq!(services.sessions.recovered_from_backup(), recovered);
            assert_eq!(services.sessions.metadata().unwrap(), original);
            assert!(services.queue.items().is_empty());
        }
        for future in [false, true] {
            let root = fixture();
            let primary = if future {
                b"{\"version\":999,\"value\":\"future protected sessions\"}".as_slice()
            } else {
                b"damaged synthetic primary".as_slice()
            };
            fs::write(root.join("sessions.json"), primary).unwrap();
            fs::write(root.join("sessions.bak"), b"damaged synthetic backup").unwrap();
            let app = Application::open(
                root.clone(),
                root.with_file_name("work"),
                root.with_file_name("engines"),
                root.with_file_name("outputs"),
            );
            assert_eq!(
                app.ready().err().as_deref(),
                Some(if future {
                    "startup_data_newer"
                } else {
                    "startup_data_unavailable"
                })
            );
            assert!(app.queue().is_none());
            assert_eq!(fs::read(root.join("sessions.json")).unwrap(), primary);
            assert_eq!(
                fs::read(root.join("sessions.bak")).unwrap(),
                b"damaged synthetic backup"
            );
            assert!(!root.join("queue.json").exists());
        }
    }
    #[test]
    fn damaged_followed_page_files_are_kept_and_startup_does_not_replace_them_with_defaults() {
        let root = fixture();
        fs::write(root.join("follows.json"), b"damaged primary").unwrap();
        fs::write(root.join("follows.bak"), b"damaged backup").unwrap();
        let app = Application::open(
            root.clone(),
            root.with_file_name("work"),
            root.with_file_name("engines"),
            root.with_file_name("outputs"),
        );
        assert_eq!(
            app.ready().err().as_deref(),
            Some("startup_data_unavailable")
        );
        assert!(app.follow_worker().is_none());
        assert!(app.queue().is_none());
        assert_eq!(
            fs::read(root.join("follows.json")).unwrap(),
            b"damaged primary"
        );
        assert_eq!(
            fs::read(root.join("follows.bak")).unwrap(),
            b"damaged backup"
        );
        assert!(!root.join("queue.json").exists());
    }
}
