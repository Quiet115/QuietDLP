use qdlp_core::{follow::*, media::Kind};
use serde_json::{Value, json};
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/follow.json")).unwrap()
}
#[test]
fn kotlin_follow_urls_and_short_titles() {
    let v = vectors();
    for pair in v["normalize"].as_array().unwrap() {
        assert_eq!(
            normalize_url(pair[0].as_str().unwrap()),
            pair[1].as_str().unwrap()
        );
    }
    for pair in v["gallery"].as_array().unwrap() {
        assert_eq!(
            gallery_title(pair[0].as_str().unwrap()),
            pair[1].as_str().unwrap()
        );
    }
    assert_eq!(
        clean_title("Al Jazeera English - Videos"),
        "Al Jazeera English"
    );
    assert_eq!(clean_title("Videos"), "Videos");
    assert_eq!(clean_title("My - Videos list"), "My - Videos list");
}
#[test]
fn kotlin_interval_display_due_and_scheduler_limits() {
    for (days, label, text) in [
        (1., "1 day", "1"),
        (3., "3 days", "3"),
        (0.25, "6 h", "0.25"),
        (0.5, "12 h", "0.5"),
        (0.02, "29 min", "0.02"),
    ] {
        assert_eq!(interval_label(days), label);
        assert_eq!(interval_text(days), text);
    }
    let mut p = decode_pages(&vectors()["rich"].to_string())
        .unwrap()
        .pages
        .remove(0);
    p.days = 1.;
    p.last_check = 1_000_000;
    assert!(!p.is_due(1_000_000 + 23 * 3_600_000));
    assert!(p.is_due(1_000_000 + 24 * 3_600_000));
    assert!(!p.is_due(i64::MIN));
    assert_eq!(job_period_ms(&[]), 86_400_000);
    p.days = 7.;
    assert_eq!(job_period_ms(&[p.clone()]), 86_400_000);
    p.days = 0.25;
    assert_eq!(job_period_ms(&[p.clone()]), 21_600_000);
    p.days = 0.02;
    assert_eq!(job_period_ms(&[p]), 1_728_000);
}
#[test]
fn kotlin_follow_json_preserves_fields_and_defaults_but_reports_corruption() {
    let original = decode_pages(&vectors()["rich"].to_string()).unwrap().pages;
    let p = &original[0];
    assert_eq!(p.group_id(), "follow-ab12");
    assert_eq!(p.engine, FollowEngine::Gallery);
    assert_eq!(p.quality.kind, Kind::Audio);
    assert_eq!(p.quality.audio_bitrate, 192);
    assert!(!p.auto);
    assert_eq!(p.last_check, 123);
    assert_eq!(p.counter, 4);
    assert_eq!(p.pending[0].title, "Nine");
    assert_eq!(
        decode_pages(&encode_pages(&original).unwrap())
            .unwrap()
            .pages,
        original
    );
    let old = decode_pages(r#"[{"id":"z","url":"https://x.test/c"},{"nonsense":1}]"#).unwrap();
    assert_eq!(old.omitted, 1);
    let p = &old.pages[0];
    assert_eq!(p.title, p.url);
    assert!(p.auto);
    assert_eq!(p.days, 1.);
    assert_eq!(p.engine, FollowEngine::YtDlp);
    assert!(p.thumbnail.is_none());
    assert!(p.last_error.is_none());
    assert!(decode_pages("not json").is_err());
    assert!(decode_pages("{}").is_err());
    for id in ["../x", "a/b", "a\\b", "..", "", "a.b", "a b", "é"] {
        let d = decode_pages(&json!([{"id":id,"url":"https://x.test/c"}]).to_string()).unwrap();
        assert!(d.pages.is_empty());
        assert_eq!(d.omitted, 1);
    }
}
#[test]
fn untrusted_follow_data_does_not_silently_drop_pending_or_choose_local_resources() {
    let mut row = vectors()["rich"][0].clone();
    row["pending"] = json!(
        (0..501)
            .map(|n| json!({"u":format!("https://example.test/{n}"),"t":"N"}))
            .collect::<Vec<_>>()
    );
    let rows = decode_pages(&json!([row.clone()]).to_string()).unwrap();
    assert_eq!(rows.pages[0].pending.len(), 501);
    assert!(rows.pages[0].pending_overflow());
    row["thumb"] = json!("file:///C:/private/a");
    row["pending"] =
        json!([{"u":"httpx://invalid"},{"u":"https://example.test/ok","i":"file:///C:/private/b"}]);
    let rows = decode_pages(&json!([row.clone(), row]).to_string()).unwrap();
    assert_eq!(rows.omitted, 1);
    assert_eq!(rows.pages.len(), 1);
    assert!(rows.pages[0].thumbnail.is_none());
    assert_eq!(rows.pages[0].pending.len(), 1);
    assert!(rows.pages[0].pending[0].thumbnail.is_none());
    assert_eq!(
        normalize_url("https://youtube.com.evil.test/@x"),
        "https://youtube.com.evil.test/@x"
    );
}
