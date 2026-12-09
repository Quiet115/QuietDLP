use qdlp_engine::{
    secrets::Cookie,
    sessions::{SessionInfo, SessionStore, session_site},
};
use std::{path::PathBuf, sync::Arc};
use tauri::{
    Emitter, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
    webview::NewWindowResponse,
};

const LABEL: &str = "site-login";
const CLOSED_EVENT: &str = "session-login-closed";

fn same_site(site: &Url, candidate: &Url) -> bool {
    candidate.scheme() == "https"
        && candidate.username().is_empty()
        && candidate.password().is_none()
        && candidate.origin() == site.origin()
}

fn local_cookie(host: &str, source: tauri::webview::Cookie<'_>) -> Option<Cookie> {
    let domain = source.domain()?.trim_start_matches('.');
    if !domain.eq_ignore_ascii_case(host) || source.secure() != Some(true) {
        return None;
    }
    Some(Cookie {
        domain: host.to_owned(),
        subdomains: false,
        path: source.path()?.to_owned(),
        secure: true,
        expires: source
            .expires_datetime()
            .map_or(0, |date| date.unix_timestamp()),
        name: source.name().to_owned(),
        value: source.value().to_owned(),
    })
}

fn notify_on_close(main: &WebviewWindow, login: &WebviewWindow, attempt: u32) {
    let main = main.clone();
    login.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            let _ = main.emit_to("main", CLOSED_EVENT, attempt);
        }
    });
}

pub fn open(
    window: &WebviewWindow,
    address: &str,
    profile: PathBuf,
    attempt: u32,
) -> Result<String, String> {
    let site = session_site(address).ok_or("session_site_invalid")?;
    let host = site.host_str().ok_or("session_site_invalid")?.to_owned();
    if let Some(existing) = window.get_webview_window(LABEL) {
        let url = existing.url().map_err(|_| "session_login_unavailable")?;
        if !same_site(&site, &url) {
            return Err("session_login_already_open".into());
        }
        notify_on_close(window, &existing, attempt);
        existing
            .set_focus()
            .map_err(|_| "session_login_unavailable")?;
        return Ok(host);
    }
    let origin = site.clone();
    let login = WebviewWindowBuilder::new(window, LABEL, WebviewUrl::External(site))
        .title(format!("QuietDLP · {host}"))
        .inner_size(760.0, 640.0)
        .visible(false)
        .incognito(true)
        .data_directory(profile)
        .devtools(false)
        .browser_extensions_enabled(false)
        .general_autofill_enabled(false)
        .on_navigation(move |url| same_site(&origin, url))
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_download(|_, _| false)
        .build()
        .map_err(|_| "session_login_unavailable")?;
    notify_on_close(window, &login, attempt);
    if login.show().is_err() {
        let _ = login.close();
        return Err("session_login_unavailable".into());
    }
    Ok(host)
}

pub async fn save(
    window: &WebviewWindow,
    address: &str,
    store: Arc<SessionStore>,
) -> Result<SessionInfo, String> {
    let site = session_site(address).ok_or("session_site_invalid")?;
    let login = window
        .get_webview_window(LABEL)
        .ok_or("session_login_unavailable")?;
    let url = login.url().map_err(|_| "session_login_unavailable")?;
    if !same_site(&site, &url) {
        return Err("session_site_invalid".into());
    }
    let read_window = login.clone();
    let info = tauri::async_runtime::spawn_blocking(move || {
        let host = site.host_str().ok_or("session_site_invalid")?;
        let cookies = read_window
            .cookies()
            .map_err(|_| "session_login_unavailable")?;
        let cookies = cookies
            .into_iter()
            .filter_map(|cookie| local_cookie(host, cookie))
            .collect();
        store
            .save_browser_session(site.as_str(), cookies)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|_| "session_login_unavailable")??;
    let _ = login.close();
    Ok(info)
}

pub fn close(window: &WebviewWindow) -> Result<(), String> {
    if let Some(login) = window.get_webview_window(LABEL) {
        login.close().map_err(|_| "session_login_unavailable")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    #[ignore = "requires WebView2 and QDLP_TEST_LOGIN_URL serving the synthetic HTTPS test cookie"]
    fn webview_saves_a_secure_http_only_cookie_and_keeps_its_scope() {
        use std::{
            fs,
            time::{Duration, SystemTime, UNIX_EPOCH},
        };
        use tauri::Listener;

        let address = std::env::var("QDLP_TEST_LOGIN_URL").unwrap();
        let site = session_site(&address).unwrap();
        let host = site.host_str().unwrap().to_owned();
        let media = site.join("/media/sample").unwrap();
        let now = || {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64
        };
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../test-data")
            .canonicalize()
            .unwrap()
            .join(format!("webview-session-{}-{}", std::process::id(), now()));
        fs::create_dir(&fixture).unwrap();
        let state = fixture.join("state");
        fs::create_dir(&state).unwrap();
        let store = Arc::new(SessionStore::open(&state).unwrap());
        let mut context = tauri::generate_context!();
        context.config_mut().identifier = "app.quietdlp.login-test".into();
        let main = &mut context.config_mut().app.windows[0];
        main.visible = false;
        main.data_directory = Some(fixture.join("main-profile"));
        let (report, result) = std::sync::mpsc::sync_channel(1);
        let app = tauri::Builder::default()
            .any_thread()
            .setup(move |app| {
                let window = app.get_webview_window("main").unwrap();
                let handle = app.handle().clone();
                let (closed, mut closures) = tokio::sync::mpsc::unbounded_channel();
                window.listen(CLOSED_EVENT, move |event| {
                    let _ = closed.send(event.payload().to_owned());
                });
                tauri::async_runtime::spawn(async move {
                    let check = async {
                        let profile = fixture.join("login-profile");
                        let session_file = state.join("sessions.json");
                        open(&window, &address, profile.clone(), 1)?;
                        close(&window)?;
                        if closures.recv().await.as_deref() != Some("1") || session_file.exists() {
                            return Err(
                                "closing the window did not report its attempt without saving"
                                    .to_owned(),
                            );
                        }
                        open(&window, &address, profile, 2)?;
                        let login = window
                            .get_webview_window(LABEL)
                            .ok_or("no private window")?;
                        login.hide().map_err(|_| "failed to hide test window")?;
                        loop {
                            let view = login.clone();
                            let url = media.clone();
                            let visible = tauri::async_runtime::spawn_blocking(move || {
                                view.cookies_for_url(url)
                            })
                            .await
                            .map_err(|_| "browser cookie task failed")?
                            .map_err(|_| "browser cookie read failed")?;
                            if visible.iter().any(|cookie| {
                                cookie.name() == "quietdlp_fixture"
                                    && cookie.value() == "synthetic-only"
                                    && cookie.secure() == Some(true)
                                    && cookie.http_only() == Some(true)
                            }) {
                                break;
                            }
                            tokio::time::sleep(Duration::from_millis(150)).await;
                        }
                        crate::access::require_main(&window)?;
                        if crate::access::require_main(&login).err().as_deref()
                            != Some("forbidden_window")
                        {
                            return Err(
                                "the private window was authorized for main commands".to_owned()
                            );
                        }
                        let wrong_site =
                            save(&window, "https://other.example.test", store.clone()).await;
                        if wrong_site.err().as_deref() != Some("session_site_invalid")
                            || session_file.exists()
                        {
                            return Err("saving another origin did not leave the store untouched"
                                .to_owned());
                        }
                        let saved = save(&window, &address, store).await?;
                        if closures.recv().await.as_deref() != Some("2") {
                            return Err("saving did not report the closed attempt".to_owned());
                        }
                        if saved.browser_session_hosts.as_slice() != std::slice::from_ref(&host) {
                            return Err("wrong saved origin".to_owned());
                        }
                        let restored =
                            SessionStore::open(&state).map_err(|_| "store reopen failed")?;
                        let read = |domain, https, path| {
                            restored
                                .cookies_for(domain, https, path, now())
                                .map_err(|_| "saved cookie read failed")
                        };
                        let scoped = read(&host, true, "/media/sample")?;
                        if !scoped.iter().any(|cookie| {
                            cookie.name == "quietdlp_fixture"
                                && cookie.value == "synthetic-only"
                                && cookie.path == "/media"
                                && cookie.expires > now()
                        }) || !read(&host, true, "/elsewhere")?.is_empty()
                            || !read(&host, false, "/media/sample")?.is_empty()
                            || !read("other.example.test", true, "/media/sample")?.is_empty()
                        {
                            return Err("cookie did not keep its HTTPS origin, path or expiration"
                                .to_owned());
                        }
                        let encrypted = fs::read(session_file).map_err(|_| "no session file")?;
                        if encrypted
                            .windows(b"synthetic-only".len())
                            .any(|bytes| bytes == b"synthetic-only")
                        {
                            return Err("cookie stored in plaintext".to_owned());
                        }
                        Ok(())
                    };
                    let outcome = tokio::time::timeout(Duration::from_secs(25), check)
                        .await
                        .unwrap_or_else(|_| {
                            Err("HTTPS cookie was not received before the deadline".to_owned())
                        });
                    let _ = report.send(outcome);
                    handle.exit(0);
                });
                Ok(())
            })
            .build(context)
            .unwrap();
        assert_eq!(app.run_return(|_, _| {}), 0);
        result.try_recv().unwrap().unwrap();
    }

    #[test]
    fn the_login_window_stays_on_the_selected_https_origin() {
        let site = session_site("https://media.example.test/login").unwrap();
        let allowed = Url::parse("https://media.example.test/authorize").unwrap();
        assert!(same_site(&site, &allowed));
        for address in [
            "https://example.test/",
            "https://sub.media.example.test/",
            "https://media.example.test:8443/",
            "http://media.example.test/",
            "https://user@media.example.test/",
            "http://tauri.localhost/",
            "blob:https://media.example.test/document",
        ] {
            assert!(!same_site(&site, &Url::parse(address).unwrap()));
        }
    }

    #[test]
    fn browser_cookies_keep_the_path_but_are_scoped_to_the_exact_https_host() {
        let cookie = |domain, secure| {
            tauri::webview::Cookie::build(("session", "synthetic"))
                .domain(domain)
                .path("/media")
                .secure(secure)
                .http_only(true)
                .build()
        };
        let cookie =
            local_cookie("media.example.test", cookie(".media.example.test", true)).unwrap();
        assert_eq!(cookie.domain, "media.example.test");
        assert_eq!(cookie.path, "/media");
        assert!(cookie.secure);
        assert!(!cookie.subdomains);
        for (domain, secure) in [
            ("example.test", true),
            ("other.test", true),
            ("media.example.test", false),
        ] {
            assert!(
                local_cookie(
                    "media.example.test",
                    tauri::webview::Cookie::build(("session", "synthetic"))
                        .domain(domain)
                        .path("/")
                        .secure(secure)
                        .build()
                )
                .is_none()
            );
        }
    }
}
