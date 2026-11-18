use qdlp_core::{
    media::{Kind, Quality},
    selection::*,
};
use serde_json::{Value, json};
#[test]
fn kotlin_site_rule_removal_preserves_other_sites_and_unknown_removal_is_unchanged() {
    let a = SiteRule {
        host: "a.com".into(),
        quality: Default::default(),
    };
    let b = SiteRule {
        host: "b.com".into(),
        quality: Default::default(),
    };
    let mut rules = vec![a, b.clone()];
    remove_rule(&mut rules, "a.com");
    assert_eq!(rules, vec![b]);
    let before = rules.clone();
    remove_rule(&mut rules, "unknown.com");
    assert_eq!(rules, before);
}
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/selection.json")).unwrap()
}
#[test]
fn kotlin_quality_levels_and_audio_options() {
    let v = vectors();
    for row in v["levels"].as_array().unwrap() {
        assert_eq!(
            simple_level(&Quality {
                height: row[0].as_u64().unwrap() as u32,
                ..Quality::default()
            }),
            row[1].as_str().unwrap()
        );
    }
    assert_eq!(audio_options().len(), 11);
    for (option, row) in audio_options().iter().zip(v["audio"].as_array().unwrap()) {
        assert_eq!(option.format, row[0]);
        assert_eq!(option.bitrate as u64, row[1].as_u64().unwrap());
        assert_eq!(option.tier, row[2]);
        assert_eq!(audio_find(Some(option.format), option.bitrate), *option);
    }
    assert_eq!(audio_find(Some("mp3"), 0).bitrate, 320);
    assert_eq!(audio_find(None, 0).format, "m4a");
    assert_eq!(audio_find(Some("nope"), 5).format, "m4a");
    for level in ["high", "medium", "low"] {
        for kind in [Kind::Video, Kind::Audio] {
            assert_eq!(simple_level(&level_quality(level, kind)), level);
        }
    }
    assert_eq!(
        level_quality("medium", Kind::Video),
        Quality {
            height: 720,
            ..Default::default()
        }
    );
    assert_eq!(
        level_quality("low", Kind::Audio),
        Quality {
            kind: Kind::Audio,
            height: 0,
            audio_format: "mp3".into(),
            audio_bitrate: 128
        }
    );
    for (fmt, rate, expected) in [
        ("flac", 0, "high"),
        ("mp3", 320, "high"),
        ("opus", 128, "medium"),
        ("opus", 64, "low"),
    ] {
        assert_eq!(
            simple_level(&Quality {
                kind: Kind::Audio,
                audio_format: fmt.into(),
                audio_bitrate: rate,
                ..Quality::default()
            }),
            expected
        );
    }
}
#[test]
fn kotlin_modes_keep_all_audio_options_and_legacy_keys() {
    let modes = download_modes();
    assert_eq!(modes.len(), 15);
    assert_eq!(
        modes
            .iter()
            .map(|(key, _)| key)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        modes.len()
    );
    for (key, quality) in &modes {
        assert_eq!(mode_quality(key), Some(quality.clone()));
    }
    let audio: Vec<_> = modes
        .iter()
        .filter_map(|(_, q)| q.as_ref().filter(|q| q.kind == Kind::Audio))
        .collect();
    assert_eq!(audio.len(), audio_options().len());
    for (q, o) in audio.iter().zip(audio_options()) {
        assert_eq!(q.audio_format, o.format);
        assert_eq!(q.audio_bitrate, o.bitrate);
    }
    assert!(mode_quality("ask").unwrap().is_none());
    assert!(mode_quality("nope").is_none());
    assert_eq!(legacy_mode(false, Kind::Video, 0, "m4a"), "ask");
    for (kind, height, fmt, key) in [
        (Kind::Video, 0, "m4a", "best_video"),
        (Kind::Video, 1080, "m4a", "video_1080"),
        (Kind::Video, 480, "m4a", "video_720"),
        (Kind::Audio, 0, "mp3", "music_mp3"),
        (Kind::Audio, 0, "m4a", "music_best"),
    ] {
        assert_eq!(legacy_mode(true, kind, height, fmt), key);
    }
}
#[test]
fn kotlin_site_normalization_matching_round_trip_and_cap() {
    for row in vectors()["hosts"].as_array().unwrap() {
        assert_eq!(
            normalize_host(row[0].as_str().unwrap()),
            row[1].as_str().map(str::to_owned)
        );
    }
    let hd = Quality {
        height: 1080,
        ..Quality::default()
    };
    let music = Quality {
        kind: Kind::Audio,
        ..Quality::default()
    };
    let mut rules = vec![
        SiteRule {
            host: "example.com".into(),
            quality: hd.clone(),
        },
        SiteRule {
            host: "music.example.com".into(),
            quality: music.clone(),
        },
    ];
    assert_eq!(
        match_rule(&rules, "https://music.example.com/a")
            .unwrap()
            .quality,
        music
    );
    assert_eq!(
        match_rule(&rules, "https://www.example.com/a")
            .unwrap()
            .quality,
        hd
    );
    assert!(match_rule(&rules, "https://notexample.com/a").is_none());
    upsert_rule(
        &mut rules,
        SiteRule {
            host: "example.com".into(),
            quality: music,
        },
    );
    assert_eq!(rules.len(), 2);
    assert_eq!(decode_rules(&encode_rules(&rules)), rules);
    assert!(decode_rules("garbage").is_empty());
    assert_eq!(
        decode_rules(r#"[{"host":"ok.com","kind":"AUDIO"},{"host":"bad"}]"#).len(),
        1
    );
    for n in 0..60 {
        upsert_rule(
            &mut rules,
            SiteRule {
                host: format!("site{n}.com"),
                quality: hd.clone(),
            },
        );
    }
    assert_eq!(rules.len(), 50);
}
#[test]
fn kotlin_duplicate_keys_and_private_hashes() {
    for pair in vectors()["equivalent"].as_array().unwrap() {
        let a = pair[0].as_str().unwrap();
        let b = pair[1].as_str().unwrap();
        assert_eq!(duplicate_key(a), duplicate_key(b));
        assert_eq!(duplicate_hash(a), duplicate_hash(b));
    }
    assert_ne!(
        duplicate_key("https://youtube.com/watch?v=AAA"),
        duplicate_key("https://youtube.com/watch?v=BBB")
    );
    assert_ne!(
        duplicate_key("https://instagram.com/reel/XYZ/"),
        duplicate_key("https://instagram.com/reel/OTHER/")
    );
    let hash = duplicate_hash("https://example.test/a?token=synthetic");
    assert_eq!(
        duplicate_hash("https://youtu.be/AAA"),
        duplicate_hash("https://youtu.be/AAA?si=zz#x")
    );
    assert_ne!(
        duplicate_hash("https://youtu.be/AAA"),
        duplicate_hash("https://youtu.be/BBB")
    );
    assert_eq!(hash.len(), 64);
    assert!(!hash.contains("synthetic"));
}
#[test]
fn kotlin_playlist_order_thumbnails_missing_links_and_warnings() {
    let root = json!({"_type":"playlist","title":"Road trip","entries":[{"url":"https://example.test/a","title":"One","thumbnails":[{"url":"https://i/1s.jpg"},{"url":"https://i/1.jpg"}]},{"url":"https://example.test/b","title":"Two","thumbnail":"https://i/2.jpg"},{"url":"https://example.test/c","title":null},{"id":"missing"}]});
    let p = playlist(
        &format!("WARNING: sample\n{root}"),
        Some("https://example.test/list"),
    )
    .unwrap();
    assert_eq!(p.title, "Road trip");
    assert_eq!(p.entries.len(), 3);
    assert_eq!(p.entries[0].title, "One");
    assert_eq!(p.entries[0].thumbnail.as_deref(), Some("https://i/1.jpg"));
    assert_eq!(p.entries[1].thumbnail.as_deref(), Some("https://i/2.jpg"));
    assert_eq!(p.entries[2].title, "https://example.test/c");
    assert!(playlist("not json", None).is_none());
    assert!(playlist("", Some("https://example.test/list")).is_none());
    assert!(playlist(r#"{"id":"a","formats":[]}"#, None).is_none());
    let one = json!({"_type":"playlist","entries":[{"url":"https://x.com/v/1"},{"url":"https://x.com/v/1"}]});
    assert!(playlist(&one.to_string(), Some("https://x.com/list")).is_none());
    let two = json!({"_type":"playlist","entries":[{"url":"https://x.com/v/1"},{"url":"https://x.com/v/2"}]});
    assert_eq!(
        playlist(&two.to_string(), Some("https://x.com/list"))
            .unwrap()
            .title,
        "Playlist"
    );
    let carousel = json!({"_type":"playlist","entries":[{"url":"https://example.test/p/1?i=1"},{"url":"https://example.test/p/1?i=2"}]});
    assert!(playlist(&carousel.to_string(), Some("https://example.test/p/1/")).is_none());
    let p = playlist(r#"{"_type":"playlist","entries":[]}"#, None).unwrap();
    assert_eq!(p.entries.len(), 0);
    assert_eq!(p.title, "Playlist");
    // Windows explicitly reports truncation instead of silently discarding a large channel.
    let many = json!({"_type":"playlist","entries":(0..1001).map(|n|json!({"url":format!("https://example.test/{n}")})).collect::<Vec<_>>()});
    assert!(playlist(&many.to_string(), None).unwrap().overflow);
}
