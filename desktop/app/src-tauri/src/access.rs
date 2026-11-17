//! Custom commands are available only to the packaged main page.
pub fn trusted_page(label: &str, url: &tauri::Url) -> bool {
    label == "main"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && matches!(
            (url.scheme(), url.host_str()),
            ("tauri", Some("localhost")) | ("http" | "https", Some("tauri.localhost"))
        )
}
pub fn require_main(window: &tauri::WebviewWindow) -> Result<(), String> {
    let url = window.url().map_err(|_| "forbidden_window".to_owned())?;
    if trusted_page(window.label(), &url) {
        Ok(())
    } else {
        Err("forbidden_window".into())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn main_packaged_origins_are_allowed_without_relying_on_a_display_name() {
        for url in [
            "tauri://localhost/index.html",
            "http://tauri.localhost/",
            "https://tauri.localhost/index.html",
        ] {
            assert!(trusted_page("main", &url.parse().unwrap()));
            assert!(!trusted_page("login", &url.parse().unwrap()));
        }
    }
    #[test]
    fn remote_pages_local_files_credentials_and_development_servers_have_no_commands() {
        for url in [
            "https://example.test/",
            "http://tauri.localhost.example.test/",
            "https://tauri.localhost@other.test/",
            "https://user:secret@tauri.localhost/",
            "http://tauri.localhost:1420/",
            "http://localhost:1420/",
            "about:blank",
            "file:///C:/synthetic/page.html",
            "data:text/html,synthetic",
        ] {
            assert!(!trusted_page("main", &url.parse().unwrap()), "{url}");
        }
    }
}
