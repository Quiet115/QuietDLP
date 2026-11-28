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
    for (text, expected) in [("1", 1.0), ("7", 7.0), ("90", 90.0)] {
        assert_eq!(interval(text), Some(expected));
    }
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
    let mut initial = p.clone();
    initial.last_check = 0;
    assert!(initial.is_due(90_000_000));
    assert_eq!(job_period_ms(&[]), 86_400_000);
    p.days = 7.;
    assert_eq!(job_period_ms(&[p.clone()]), 86_400_000);
    p.days = 0.25;
    assert_eq!(job_period_ms(&[p.clone()]), 21_600_000);
    p.days = 0.02;
    assert_eq!(job_period_ms(&[p]), 1_728_000);
    let mut slow = decode_pages(&vectors()["rich"].to_string())
        .unwrap()
        .pages
        .remove(0);
    slow.days = 7.;
    let mut fast = slow.clone();
    fast.days = 0.25;
    assert_eq!(job_period_ms(&[slow, fast]), 21_600_000);
}
#[test]
fn kotlin_follow_json_preserves_fields_and_defaults_but_reports_corruption() {
    assert!(!safe_id(&"x".repeat(65)));
    for id in [
        "ab12",
        "3f9c2d1e",
        "123e4567-e89b-12d3-a456-426614174000",
        "a_b",
    ] {
        assert!(safe_id(id));
    }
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
fn kotlin_follow_diff_single_channel_and_backup_flags() {
    use qdlp_core::{profile::Profile, selection::playlist};
    let listed: Vec<_> = (1..=5)
        .rev()
        .map(|n| format!("https://x.test/v/{n}"))
        .collect();
    let seen = (1..=3).map(|n| format!("https://x.test/v/{n}")).collect();
    assert_eq!(fresh(&listed, &seen), listed[..2]);
    assert!(fresh(&listed, &listed.iter().cloned().collect()).is_empty());
    assert_eq!(
        fresh(&[listed[4].clone(), listed[4].clone()], &Default::default()),
        vec![listed[4].clone()]
    );
    let one=json!({"_type":"playlist","title":"My channel","entries":[{"url":"https://www.youtube.com/watch?v=abc","title":"Only one"}]}).to_string();
    assert!(playlist(&one, Some("https://www.youtube.com/@my/videos")).is_none());
    let follow = playlist(&one, None).unwrap();
    assert_eq!(follow.title, "My channel");
    assert_eq!(follow.entries.len(), 1);
    assert!(playlist(r#"{"_type":"video","title":"x"}"#, None).is_none());
    assert!(playlist("junk", None).is_none());
    let settings = json!({"follow_wifi":true});
    let copy = Profile::encode(settings.as_object().unwrap(), vec![], vec![]).unwrap();
    let profile = Profile::check(&copy).unwrap();
    assert_eq!(profile.settings["follow_wifi"], true);
    assert!(profile.follows.is_empty());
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

#[test]
fn a_page_with_videos_and_photos_is_saved_the_way_android_writes_it() {
    use qdlp_core::follow::{FollowEngine, decode_pages, encode_pages};
    let text =
        r#"[{"id":"abc","url":"https://example.invalid/p","engine":"YTDLP","media":"BOTH"}]"#;
    let page = decode_pages(text).unwrap().pages.remove(0);
    assert_eq!(page.engine, FollowEngine::Mixed);
    let saved = encode_pages(std::slice::from_ref(&page)).unwrap();
    assert!(saved.contains(r#""engine":"YTDLP""#) && saved.contains(r#""media":"BOTH""#));
    let old = r#"[{"id":"abc","url":"https://example.invalid/p","engine":"YTDLP"}]"#;
    assert_eq!(
        decode_pages(old).unwrap().pages[0].engine,
        FollowEngine::YtDlp
    );
}

#[test]
fn only_unique_file_names_identify_a_file_beyond_its_address() {
    use qdlp_core::follow::file_key;
    assert_eq!(
        file_key("https://a.example.invalid/m/photo_00000001.jpg?sig=1"),
        file_key("https://b.example.invalid/m/photo_00000001.jpg?sig=2")
    );
    for address in [
        "https://example.invalid/image.jpg?id=1",
        "https://example.invalid/view?id=00000001",
        "https://example.invalid/original.jpg",
    ] {
        assert_eq!(file_key(address), None);
    }
}
