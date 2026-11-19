use qdlp_core::errors::*;

#[test]
fn engine_header_dictionaries_and_folded_credentials_never_reach_diagnostics() {
    for sensitive in [
        "{'Cookie': 'synthetic-session-value', 'Accept': '*/*'}",
        "{\"Authorization\" : \"Bearer synthetic-session-value\"}",
        "{b'Proxy-Authorization': b'synthetic-session-value'}",
        "'Set-Cookie' : session=synthetic-session-value",
        "Cookie : session=synthetic-session-value",
        "Authorization: Bearer\n synthetic-session-value\n\tmore-synthetic-credential",
    ] {
        let raw = format!("ERROR: protected resource\n{sensitive}\nRetry is available");
        let clean = sanitize_log(&raw);
        assert!(
            !clean.contains("synthetic-session-value"),
            "credential leaked"
        );
        assert!(
            !clean.contains("more-synthetic-credential"),
            "folded credential leaked"
        );
        assert!(clean.contains("ERROR: protected resource"));
        assert!(clean.contains("Retry is available"));
        assert!(
            !log_entry("test", Some("example.test"), "download", &raw)
                .contains("synthetic-session-value")
        );
    }
    assert_eq!(
        sanitize_log("Cookie import failed. Retry is available."),
        "Cookie import failed. Retry is available."
    );
}
#[test]
fn engine_update_hint_uses_stable_keys_and_accepts_legacy_english_history() {
    for raw in [
        "ERROR: unable to download video data: HTTP Error 403: Forbidden",
        "ERROR: [site] id: Unable to extract video data; please report this issue",
    ] {
        assert!(needs_engine_update(Some(friendly_key(raw))));
    }
    assert!(needs_engine_update(Some(
        "The site blocked the download. Update the engine, then retry."
    )));
    assert!(!needs_engine_update(Some("The page wasn't found.")));
    assert!(!needs_engine_update(None));
    assert!(!needs_engine_update(Some(friendly_key(
        "ERROR: Sign in to confirm you're not a bot"
    ))));
}
#[test]
fn local_conversion_failures_keep_their_actionable_error_keys() {
    for key in [
        "invalid_local_input",
        "local_input_changed",
        "input_identity_unavailable",
        "local_input_reselect",
        "unsupported_local_media",
        "incompatible_conversion_target",
        "invalid_conversion_target",
        "conversion_failed",
        "conversion_unavailable",
        "conversion_busy",
        "engine_checksum_mismatch",
        "engine_verification_failed",
    ] {
        assert_eq!(friendly_key(key), key);
    }
}
use serde_json::Value;
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/errors.json")).unwrap()
}
#[test]
fn engine_output_limits_and_encoding_have_specific_localizable_errors() {
    assert_eq!(
        friendly_key("engine_output_too_large"),
        "engine_output_too_large"
    );
    assert_eq!(
        friendly_key("engine_output_invalid_utf8"),
        "engine_output_invalid_utf8"
    );
}
#[test]
fn kotlin_rate_network_and_cover_classification() {
    let v = vectors();
    for (name, predicate) in [
        ("rate", rate_limited as fn(&str) -> bool),
        ("network", network_error as fn(&str) -> bool),
        ("cover", cover_problem as fn(&str) -> bool),
    ] {
        for expected in [true, false] {
            let key = format!("{name}{}", if expected { "True" } else { "False" });
            for line in v[key].as_array().unwrap() {
                assert_eq!(
                    predicate(line.as_str().unwrap()),
                    expected,
                    "{name}: {line}"
                );
            }
        }
    }
}
#[test]
fn kotlin_friendly_precedence_and_session_detection() {
    for (raw, key) in [
        ("ERROR: HTTP Error 403: Forbidden", "errBlocked"),
        (
            "ERROR: [site] id: Unable to extract video data",
            "errExtractor",
        ),
        ("ERROR: HTTP Error 404: Not Found", "errPageMissing"),
        ("ERROR: [Errno 28] No space left on device", "errSpace"),
        ("ERROR: Sign in to confirm you're not a bot", "errLogin"),
        (
            "ERROR: [site] id: Failed to parse JSON (caused by JSONDecodeError(Expecting value))",
            "errLogin",
        ),
    ] {
        assert_eq!(friendly_key(raw), key);
    }
    assert!(bad_session("ERROR: Failed to parse JSON: Expecting value"));
    assert!(login_required(
        "ERROR: Failed to parse JSON: Expecting value"
    ));
    assert!(!bad_session(
        "ERROR: Failed to parse JSON: Unterminated string"
    ));
    assert!(!bad_session("ERROR: HTTP Error 404"));
}
#[test]
fn kotlin_log_sanitization_and_windows_private_path_regression() {
    let raw = "ERROR: boom\nrunning engine --cookies /synthetic/cookies.txt\nCookie: a=b\nAuthorization: Bearer x\nlast";
    assert_eq!(sanitize_log(raw), "ERROR: boom\nlast");
    assert_eq!(
        sanitize_log(
            "ERROR: Unsupported URL: https://cdn.example.com/v/a.mp4?sig=abc&key9=x#t=5 and http://b.org/p?q=1\nok https://c.net/path"
        ),
        "ERROR: Unsupported URL: https://cdn.example.com/v/a.mp4 and http://b.org/p\nok https://c.net/path"
    );
    assert!(
        !sanitize_log(r"ERROR: failed at C:\Users\synthetic\private\file.mp4")
            .contains("synthetic")
    );
    assert!(!sanitize_log("ERROR: https://name:secret@example.test/path").contains("secret"));
}
#[test]
fn kotlin_log_retention_and_utf8_byte_cap() {
    let mut log = String::new();
    for n in 1..=25 {
        log = append_log(&log, &format!("e{n}"));
    }
    assert_eq!(log_count(&log), 20);
    assert!(log.ends_with("e25"));
    assert!(!log.contains("e1\n"));
    assert_eq!(log_count(""), 0);
    assert_eq!(log_count("a\n---\nb"), 2);
    for n in 0..19 {
        log = append_log(&log, &format!("{}{n}", "x".repeat(1900)));
    }
    assert!(log.len() <= 32768);
    assert!(log.ends_with(&format!("{}18", "x".repeat(1900))));
    let huge = "雪".repeat(40000);
    let log = append_log("", &huge);
    assert!(log.len() <= 32768);
    assert!(!log.contains('\u{fffd}'));
}
#[test]
fn kotlin_url_extraction_keeps_order_and_removes_share_punctuation() {
    for row in contract_vectors()["allLinks"].as_array().unwrap() {
        assert_eq!(
            serde_json::to_value(qdlp_core::input::extract_all(row[0].as_str().unwrap())).unwrap(),
            row[1]
        );
    }
}
#[test]
fn kotlin_error_entry_header_fallback_and_windows_private_header_safety() {
    use qdlp_core::errors::log_entry;
    for row in contract_vectors()["errorEntries"].as_array().unwrap() {
        assert_eq!(
            log_entry(
                row[0].as_str().unwrap(),
                row[1].as_str(),
                row[2].as_str().unwrap(),
                row[3].as_str().unwrap()
            ),
            row[4].as_str().unwrap()
        );
    }
    let entry = log_entry(
        "t\n---\ninjected",
        Some("name:secret@example.test"),
        r"C:\private\title",
        "Cookie: secret",
    );
    assert!(!entry.contains("secret"));
    assert!(!entry.contains("private"));
    assert_eq!(log_count(&entry), 1);
}
#[test]
fn log_entry_limits_count_utf16_units_without_splitting_emoji() {
    let clean = sanitize_log(&"🦀".repeat(2000));
    assert_eq!(clean.encode_utf16().count(), 2000);
    assert!(!clean.contains('\u{fffd}'));
}

fn contract_vectors() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../spec/vectors/module-contracts.json")).unwrap()
}
