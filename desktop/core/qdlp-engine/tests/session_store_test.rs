#![cfg(windows)]
use qdlp_engine::sessions::SessionStore;
use std::fs;
mod common;

const FIRST: &str = "# Netscape HTTP Cookie File\n.example.test\tTRUE\t/private\tTRUE\t0\tmarker\tsynthetic-private-value\nother.test\tFALSE\t/\tFALSE\t200\tmarker\tsynthetic-other-value\n";

#[test]
fn site_keys_are_encrypted_and_only_selected_for_the_exact_https_site() {
    let root = common::directory("session-site-keys");
    let store = SessionStore::open(&root).unwrap();
    store.import_cookies(FIRST).unwrap();
    let address = "https://images.example.test/";
    let key = "fixtureSiteKey20261208";
    let info = store.save_site_key(address, "12345", key).unwrap();
    assert_eq!(info.cookie_count, 2);
    assert_eq!(info.site_key_hosts, ["images.example.test"]);
    assert!(!serde_json::to_string(&info).unwrap().contains(key));
    let store = SessionStore::open(&root).unwrap();
    assert!(
        store
            .site_key_for("https://images.example.test/post")
            .unwrap()
            .is_some_and(|value| value.key == key && value.user == "12345")
    );
    for unrelated in [
        "http://images.example.test/",
        "https://images.example.test:8443/",
        "https://images.other.test/",
        "https://sub.images.example.test/",
    ] {
        assert!(store.site_key_for(unrelated).unwrap().is_none());
    }
    let before = fs::read(root.join("sessions.json")).unwrap();
    assert!(!before.windows(key.len()).any(|part| part == key.as_bytes()));
    assert!(
        store
            .save_site_key("https://localhost", "12345", key)
            .is_err()
    );
    assert!(store.save_site_key(address, "12345", "short").is_err());
    assert_eq!(fs::read(root.join("sessions.json")).unwrap(), before);
    store
        .import_cookies("next.test\tFALSE\t/\tTRUE\t0\tmarker\tsynthetic-next-value")
        .unwrap();
    assert_eq!(
        store.metadata().unwrap().site_key_hosts,
        ["images.example.test"]
    );
    assert!(
        store
            .remove_site_key(address)
            .unwrap()
            .site_key_hosts
            .is_empty()
    );
    let store = SessionStore::open(&root).unwrap();
    assert!(store.site_key_for(address).unwrap().is_none());
    assert_eq!(store.metadata().unwrap().domains, ["next.test"]);
}

#[test]
fn a_saved_browser_session_without_expiry_stops_being_usable_after_thirty_days() {
    let root = common::directory("session-browser-expiry");
    let store = SessionStore::open(&root).unwrap();
    let host = "media.example.test";
    let now = || std::time::UNIX_EPOCH.elapsed().unwrap().as_secs() as i64;
    let before = now();
    store
        .save_browser_session(
            &format!("https://{host}"),
            vec![qdlp_engine::secrets::Cookie {
                domain: host.into(),
                subdomains: false,
                path: "/".into(),
                secure: true,
                expires: 0,
                name: "session".into(),
                value: "synthetic".into(),
            }],
        )
        .unwrap();
    let after = now();
    let thirty_days = 30 * 24 * 60 * 60;
    let store = SessionStore::open(&root).unwrap();
    let selected = store.cookies_for(host, true, "/", after).unwrap();
    assert_eq!(selected.len(), 1);
    assert!((before + thirty_days..=after + thirty_days).contains(&selected[0].expires));
    assert!(
        store
            .cookies_for(host, true, "/", after + thirty_days)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_legacy_browser_session_without_a_capture_time_requires_sign_in_again() {
    use qdlp_engine::{secrets, storage::AtomicStore};
    let root = common::directory("session-legacy-no-expiry");
    let plain = serde_json::json!({
        "imported": [],
        "browser_sessions": {"media.example.test": [
            {"domain":"media.example.test", "subdomains":false, "path":"/", "secure":true,
             "expires":0, "name":"session", "value":"synthetic"}
        ]}
    });
    let dpapi = secrets::protect(&serde_json::to_vec(&plain).unwrap()).unwrap();
    AtomicStore::new(&root, "sessions")
        .unwrap()
        .save(&serde_json::json!({"dpapi":dpapi}))
        .unwrap();
    let path = root.join("sessions.json");
    let before = fs::read(&path).unwrap();
    let store = SessionStore::open(&root).unwrap();
    assert!(
        store
            .cookies_for("media.example.test", true, "/", 1)
            .unwrap()
            .is_empty()
    );
    assert_eq!(fs::read(path).unwrap(), before);
}

#[test]
fn browser_sessions_leave_imports_in_place_and_accept_only_exact_secure_cookies() {
    let root = common::directory("session-browser-site");
    let store = SessionStore::open(&root).unwrap();
    store.import_cookies(FIRST).unwrap();
    let site = "https://media.example.test/login";
    let cookie = qdlp_engine::secrets::Cookie {
        domain: "media.example.test".into(),
        subdomains: false,
        path: "/private".into(),
        secure: true,
        expires: 100,
        name: "login".into(),
        value: "browser-secret-fixture".into(),
    };
    let saved = store
        .save_browser_session(site, vec![cookie.clone()])
        .unwrap();
    assert_eq!(saved.cookie_count, 3);
    assert_eq!(saved.browser_session_hosts, ["media.example.test"]);
    for alternative in [
        qdlp_engine::secrets::Cookie {
            domain: "example.test".into(),
            ..cookie.clone()
        },
        qdlp_engine::secrets::Cookie {
            subdomains: true,
            ..cookie.clone()
        },
        qdlp_engine::secrets::Cookie {
            secure: false,
            ..cookie.clone()
        },
    ] {
        assert!(store.save_browser_session(site, vec![alternative]).is_err());
    }
    let store = SessionStore::open(&root).unwrap();
    assert_eq!(store.metadata().unwrap(), saved);
    let selected = store
        .cookies_for("media.example.test", true, "/private/video", 1)
        .unwrap();
    assert!(selected.contains(&cookie));
    for (host, secure, path, now) in [
        ("other.example.test", true, "/private", 1),
        ("media.example.test", false, "/private", 1),
        ("media.example.test", true, "/public", 1),
        ("media.example.test", true, "/private/video", 101),
    ] {
        assert!(
            !store
                .cookies_for(host, secure, path, now)
                .unwrap()
                .contains(&cookie)
        );
    }
    assert!(
        store
            .remove_browser_session(site)
            .unwrap()
            .browser_session_hosts
            .is_empty()
    );
    assert_eq!(
        SessionStore::open(&root)
            .unwrap()
            .metadata()
            .unwrap()
            .cookie_count,
        2
    );
}

#[test]
fn preparing_an_import_is_read_only_and_commits_the_exact_reviewed_contents() {
    let root = common::directory("session-prepare");
    let store = SessionStore::open(&root).unwrap();
    let mut text = FIRST.to_owned();
    let prepared = qdlp_engine::sessions::CookieImport::parse(&text).unwrap();
    text.clear();
    let info = prepared.metadata();
    assert_eq!(info.cookie_count, 2);
    assert_eq!(store.metadata().unwrap().cookie_count, 0);
    assert!(!root.join("sessions.json").exists());
    assert_eq!(store.commit_import(&prepared).unwrap(), info);
    assert_eq!(SessionStore::open(&root).unwrap().metadata().unwrap(), info);
}

#[test]
fn imported_sessions_reopen_with_their_original_scope_and_only_ciphertext_on_disk() {
    let root = common::directory("session-roundtrip");
    let store = SessionStore::open(&root).unwrap();
    assert_eq!(store.metadata().unwrap().cookie_count, 0);
    assert!(!root.join("sessions.json").exists());
    let info = store.import_cookies(FIRST).unwrap();
    assert_eq!(info.cookie_count, 2);
    assert_eq!(info.domains, ["example.test", "other.test"]);
    let metadata = serde_json::to_string(&info).unwrap();
    assert!(!metadata.contains("synthetic-private-value"));
    assert!(!metadata.contains("marker"));
    let reopened = SessionStore::open(&root).unwrap();
    assert_eq!(reopened.metadata().unwrap(), info);
    let selected = reopened
        .cookies_for("sub.example.test", true, "/private/clip", 100)
        .unwrap();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].value, "synthetic-private-value");
    for (host, https, path, now) in [
        ("evilexample.test", true, "/private/clip", 100),
        ("example.test", false, "/private/clip", 100),
        ("example.test", true, "/privately", 100),
        ("sub.other.test", true, "/", 100),
        ("other.test", true, "/", 201),
    ] {
        assert!(
            reopened
                .cookies_for(host, https, path, now)
                .unwrap()
                .is_empty()
        );
    }
    assert_eq!(
        reopened
            .cookies_for("other.test", false, "/", 100)
            .unwrap()
            .len(),
        1
    );
    for entry in fs::read_dir(&root).unwrap() {
        let bytes = fs::read(entry.unwrap().path()).unwrap();
        for plaintext in [
            "synthetic-private-value",
            "synthetic-other-value",
            "example.test",
            "marker",
        ] {
            assert!(
                !bytes
                    .windows(plaintext.len())
                    .any(|part| part == plaintext.as_bytes())
            );
        }
    }
}

#[test]
fn malformed_or_empty_imports_cannot_replace_an_existing_session() {
    let root = common::directory("session-invalid-import");
    let store = SessionStore::open(&root).unwrap();
    let info = store.import_cookies(FIRST).unwrap();
    let before = fs::read(root.join("sessions.json")).unwrap();
    for text in [
        "# no credentials\n",
        "example.test\tMAYBE\t/\tTRUE\t0\tmarker\tvalue",
        "example.test\tTRUE\t/\tMAYBE\t0\tmarker\tvalue",
        "example.test/other\tTRUE\t/\tTRUE\t0\tmarker\tvalue",
        "example.test\tTRUE\t/\tTRUE\t0\tmarker\tvalue\0hidden",
        "example.test\tTRUE\t/\tTRUE\t0\tmark\u{7f}er\tvalue",
        "com\tTRUE\t/\tTRUE\t0\tmarker\tvalue",
        "localhost\tFALSE\t/\tTRUE\t0\tmarker\tvalue",
        ".CO.UK\tTRUE\t/\tTRUE\t0\tmarker\tvalue",
        "com.au\tTRUE\t/\tTRUE\t0\tmarker\tvalue",
        "co.jp\tTRUE\t/\tTRUE\t0\tmarker\tvalue",
        "com.br\tTRUE\t/\tTRUE\t0\tmarker\tvalue",
        "co.uk.\tTRUE\t/\tTRUE\t0\tmarker\tvalue",
    ] {
        assert!(
            store.import_cookies(text).is_err(),
            "malformed input accepted"
        );
        assert_eq!(store.metadata().unwrap(), info);
        assert_eq!(fs::read(root.join("sessions.json")).unwrap(), before);
    }
}

#[test]
fn a_legacy_wide_cookie_is_unusable_without_rewriting_or_blocking_saved_sessions() {
    use qdlp_engine::{secrets, storage::AtomicStore};
    let root = common::directory("session-legacy-wide");
    let plain = serde_json::json!({"imported": [
        {"domain":"co.uk", "subdomains":true, "path":"/", "secure":true, "expires":0, "name":"marker", "value":"synthetic-wide"},
        {"domain":"example.co.uk", "subdomains":false, "path":"/", "secure":true, "expires":0, "name":"marker", "value":"synthetic-narrow"}
    ]});
    let dpapi = secrets::protect(&serde_json::to_vec(&plain).unwrap()).unwrap();
    AtomicStore::new(&root, "sessions")
        .unwrap()
        .save(&serde_json::json!({"dpapi":dpapi}))
        .unwrap();
    let path = root.join("sessions.json");
    let before = fs::read(&path).unwrap();
    let store = SessionStore::open(&root).unwrap();
    let selected = store.cookies_for("example.co.uk", true, "/", 1).unwrap();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].value, "synthetic-narrow");
    assert!(
        store
            .cookies_for("other.co.uk", true, "/", 1)
            .unwrap()
            .is_empty()
    );
    assert_eq!(fs::read(path).unwrap(), before);
    assert!(!root.join("sessions.bak").exists());
}

#[test]
fn a_failed_import_or_identical_reimport_keeps_memory_and_the_saved_session_unchanged() {
    let root = common::directory("session-atomic-import");
    let store = SessionStore::open(&root).unwrap();
    let info = store.import_cookies(FIRST).unwrap();
    let before = fs::read(root.join("sessions.json")).unwrap();
    fs::create_dir(root.join("sessions.bak")).unwrap();
    assert_eq!(store.import_cookies(FIRST).unwrap(), info);
    assert_eq!(fs::read(root.join("sessions.json")).unwrap(), before);
    let next = "next.test\tFALSE\t/\tTRUE\t0\tmarker\tsynthetic-next-value";
    assert_eq!(
        store.import_cookies(next).unwrap_err().to_string(),
        "session_save_failed"
    );
    assert_eq!(store.metadata().unwrap(), info);
    assert_eq!(fs::read(root.join("sessions.json")).unwrap(), before);
    assert_eq!(SessionStore::open(&root).unwrap().metadata().unwrap(), info);
    fs::remove_dir(root.join("sessions.bak")).unwrap();
    let replaced = store.import_cookies(next).unwrap();
    assert_eq!(replaced.cookie_count, 1);
    assert_eq!(replaced.domains, ["next.test"]);
    assert!(
        store
            .cookies_for("example.test", true, "/private", 100)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        SessionStore::open(&root).unwrap().metadata().unwrap(),
        replaced
    );
    for entry in fs::read_dir(&root).unwrap() {
        let bytes = fs::read(entry.unwrap().path()).unwrap();
        for plaintext in [
            "synthetic-private-value",
            "synthetic-next-value",
            "example.test",
            "next.test",
        ] {
            assert!(
                !bytes
                    .windows(plaintext.len())
                    .any(|part| part == plaintext.as_bytes())
            );
        }
    }
}

#[test]
fn damaged_ciphertext_recovers_a_valid_backup_without_promoting_it_and_future_data_is_preserved() {
    let root = common::directory("session-cipher-recovery");
    let store = SessionStore::open(&root).unwrap();
    let original = store.import_cookies(FIRST).unwrap();
    let next = "next.test\tFALSE\t/\tTRUE\t0\tmarker\tsynthetic-next-value";
    store.import_cookies(next).unwrap();
    let backup = fs::read(root.join("sessions.bak")).unwrap();
    let mut damaged: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("sessions.json")).unwrap()).unwrap();
    let cipher = damaged["value"]["dpapi"].as_array_mut().unwrap();
    let last = cipher.last_mut().unwrap();
    *last = (last.as_u64().unwrap() ^ 1).into();
    fs::write(
        root.join("sessions.json"),
        serde_json::to_vec(&damaged).unwrap(),
    )
    .unwrap();
    let recovered = SessionStore::open(&root).unwrap();
    assert!(recovered.recovered_from_backup());
    assert_eq!(recovered.metadata().unwrap(), original);
    recovered.import_cookies(next).unwrap();
    assert_eq!(fs::read(root.join("sessions.bak")).unwrap(), backup);
    assert!(!SessionStore::open(&root).unwrap().recovered_from_backup());
    let mut future: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("sessions.json")).unwrap()).unwrap();
    future["version"] = 2.into();
    let future = serde_json::to_vec(&future).unwrap();
    fs::write(root.join("sessions.json"), &future).unwrap();
    let error = SessionStore::open(&root)
        .err()
        .expect("future data must block open");
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(error.to_string(), "session_unavailable");
    assert_eq!(fs::read(root.join("sessions.json")).unwrap(), future);
    let before = recovered.metadata().unwrap();
    let error = recovered.import_cookies(FIRST).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(error.to_string(), "session_save_failed");
    assert_eq!(recovered.metadata().unwrap(), before);
    assert_eq!(fs::read(root.join("sessions.json")).unwrap(), future);
    assert_eq!(fs::read(root.join("sessions.bak")).unwrap(), backup);
}

#[test]
fn unreadable_sessions_never_become_an_empty_store_or_echo_stored_data_in_errors() {
    for with_backup in [false, true] {
        let root = common::directory("session-unreadable");
        let store = SessionStore::open(&root).unwrap();
        store.import_cookies(FIRST).unwrap();
        if with_backup {
            store
                .import_cookies("next.test\tFALSE\t/\tTRUE\t0\tmarker\tsynthetic-next-value")
                .unwrap();
            fs::write(root.join("sessions.bak"), b"damaged synthetic backup").unwrap();
        }
        fs::write(root.join("sessions.json"), b"damaged synthetic primary").unwrap();
        let before = fs::read(root.join("sessions.json")).unwrap();
        let backup = fs::read(root.join("sessions.bak")).ok();
        let error = SessionStore::open(&root)
            .err()
            .expect("unreadable data must block open");
        assert_eq!(error.to_string(), "session_unavailable");
        assert_eq!(fs::read(root.join("sessions.json")).unwrap(), before);
        assert_eq!(fs::read(root.join("sessions.bak")).ok(), backup);
    }
}

#[test]
fn an_oversized_import_and_invalid_request_scope_do_not_change_saved_credentials() {
    let root = common::directory("session-limits");
    let store = SessionStore::open(&root).unwrap();
    let info = store.import_cookies(FIRST).unwrap();
    let before = fs::read(root.join("sessions.json")).unwrap();
    let text = format!(
        "example.test\tTRUE\t/\tTRUE\t0\tmarker\t{}",
        "x".repeat(520_000)
    );
    assert_eq!(
        store.import_cookies(&text).unwrap_err().to_string(),
        "session_too_large"
    );
    for (host, path, now) in [
        ("example.test/other", "/", 0),
        ("example.test:443", "/", 0),
        ("example.test", "relative", 0),
        ("example.test", "/private?query", 0),
        ("example.test", "/private", -1),
    ] {
        assert!(store.cookies_for(host, true, path, now).is_err());
    }
    assert_eq!(store.metadata().unwrap(), info);
    assert_eq!(fs::read(root.join("sessions.json")).unwrap(), before);
}
