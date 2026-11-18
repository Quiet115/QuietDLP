use qdlp_core::feedback::*;
use serde_json::Value;
fn info() -> DiagnosticInfo {
    let v: Value =
        serde_json::from_str(include_str!("../../../spec/vectors/feedback.json")).unwrap();
    DiagnosticInfo {
        app_version: v["version"].as_str().unwrap().into(),
        windows: v["system"].as_str().unwrap().into(),
        architecture: v["architecture"].as_str().unwrap().into(),
        language: v["language"].as_str().unwrap().into(),
    }
}
#[test]
fn windows_family_version_is_decoded_without_collecting_device_identifiers() {
    assert_eq!(
        windows_family_version("2814751250254931").as_deref(),
        Some("10.0.22631.3155")
    );
    for value in ["", "unknown", "-1", "18446744073709551616", "0", "1.2.3.4"] {
        assert!(windows_family_version(value).is_none());
    }
}
#[test]
fn kotlin_report_labels_encoding_and_windows_diagnostic_allowlist() {
    let info = info();
    let address = issue_url(FeedbackKind::Bug, &info, 2000).unwrap();
    assert!(address.starts_with(
        "https://github.com/Quiet115/QuietDLP/issues/new?title=Bug%3A%20&labels=bug&body="
    ));
    assert!(address.contains("App%20version%3A%201.3.3"));
    assert!(address.contains("Language%3A%20Spanish"));
    assert!(
        issue_url(FeedbackKind::Suggestion, &info, 2000)
            .unwrap()
            .contains("labels=enhancement")
    );
    assert_eq!(
        info.text(),
        "App version: 1.3.3\nWindows: Windows 11\nArchitecture: x86_64\nLanguage: Spanish"
    );
    let tricky = DiagnosticInfo {
        windows: "A&B #1 100%".into(),
        ..info
    };
    let address = issue_url(FeedbackKind::Bug, &tricky, 2000).unwrap();
    assert!(address.contains("A%26B%20%231%20100%25"));
    assert!(!address.split("&body=").nth(1).unwrap().contains(['&', ' ']));
}
#[test]
fn kotlin_url_budget_preserves_diagnostics_before_template_and_unicode() {
    let info = info();
    let short = issue_url(FeedbackKind::Bug, &info, 230).unwrap();
    assert!(short.contains("App%20version"));
    assert!(!short.contains("Steps"));
    assert!(short.len() <= 230);
    let huge = DiagnosticInfo {
        windows: "🎵".repeat(5000),
        ..info
    };
    let address = issue_url(FeedbackKind::Bug, &huge, 2000).unwrap();
    assert!(address.len() <= 2000);
    let parsed = url::Url::parse(&address).unwrap();
    let body = parsed
        .query_pairs()
        .find(|(k, _)| k == "body")
        .unwrap()
        .1
        .into_owned();
    assert!(!body.contains('\u{fffd}'));
    assert!(issue_url(FeedbackKind::Bug, &huge, 1).is_err());
}
