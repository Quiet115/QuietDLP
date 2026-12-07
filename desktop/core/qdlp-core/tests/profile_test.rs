//! Android SettingsBackupTest cases, through the portable profile boundary.
use qdlp_core::profile::{Group, MAX_BYTES, Profile, ProfileError, group_of};
use serde_json::{Value, json};

fn row(id: &str, state: &str) -> Value {
    json!({"id":id,"url":format!("https://example.test/{id}"),"title":format!("Title {id}"),
        "kind":"VIDEO","state":state,"savedUris":["file:///synthetic/private-marker"]})
}

#[test]
fn settings_round_trip_and_import_types_match_android() {
    let v = contract_vectors();
    let v = &v["profile"];
    let encoded = Profile::encode(v["input"].as_object().unwrap(), vec![], vec![]).unwrap();
    let profile = Profile::check(&encoded).unwrap();
    assert_eq!(&profile.settings, v["expected"].as_object().unwrap());
    assert!(!encoded.contains("synthetic"));
    let profile = Profile::check(r#"{"app":"QuietDLP","format":1,"settings":{"advanced":"yes","max_parallel":"3","mode":"audio","wifi_only":true,"brand_new":"x"}}"#).unwrap();
    assert_eq!(
        profile.settings,
        json!({"mode":"audio","wifi_only":true})
            .as_object()
            .unwrap()
            .clone()
    );
    assert!(
        Profile::check(r#"{"app":"QuietDLP","format":1,"settings":{}}"#)
            .unwrap()
            .settings
            .is_empty()
    );
}

#[test]
fn desktop_materializes_only_the_domain_from_imported_site_rules() {
    use qdlp_core::settings::Settings;

    let input = json!({"language":"es","site_rules":json!([
        {"host":"https://www.media.example/private-path?proof=synthetic-marker","kind":"VIDEO","height":720},
        {"host":"music.example","kind":"AUDIO","fmt":"mp3","br":192}
    ]).to_string()});
    let profile =
        Profile::check(&json!({"app":"QuietDLP","format":1,"settings":input}).to_string()).unwrap();
    let (imported, _) = profile.prepare_settings(&Settings::default()).unwrap();
    let reopened: Settings = serde_json::from_value(input.clone()).unwrap();
    let updated = Settings::default().updated(&input).unwrap();
    for settings in [imported, reopened, updated] {
        assert_eq!(settings.values()["language"], "es");
        assert_eq!(settings.site_rules()[0].host, "media.example");
        assert_eq!(settings.site_rules()[1].quality.audio_bitrate, 192);
        let exported = Profile::encode(settings.values(), vec![], vec![]).unwrap();
        assert!(!exported.contains("private-path"));
        assert!(!exported.contains("synthetic-marker"));
        assert_eq!(
            Profile::check(&exported).unwrap().settings["site_rules"],
            settings.values()["site_rules"]
        );
    }
}
#[test]
fn complete_android_typed_snapshot_keeps_every_applicable_field_and_declared_type() {
    let snapshot: Value =
        serde_json::from_str(include_str!("../../../spec/vectors/portable-settings.json")).unwrap();
    let values = snapshot["values"].as_object().unwrap();
    let declared: Value =
        serde_json::from_str(include_str!("../../../spec/vectors/profile-keys.json")).unwrap();
    assert_eq!(
        values.keys().collect::<Vec<_>>(),
        declared.as_object().unwrap().keys().collect::<Vec<_>>()
    );
    assert_eq!(values.len(), 49);
    let encoded = Profile::encode(values, vec![], vec![]).unwrap();
    let restored = Profile::check(&encoded).unwrap();
    assert_eq!(&restored.settings, values);
    for (key, kind) in declared.as_object().unwrap() {
        let value = &restored.settings[key];
        assert!(
            match kind.as_str().unwrap() {
                "b" => value.is_boolean(),
                "i" => value.as_i64().is_some(),
                "s" => value.is_string(),
                _ => false,
            },
            "{key}"
        );
    }
}

#[test]
fn invalid_envelopes_and_damaged_sections_never_yield_a_restore() {
    for text in [
        "",
        "not json",
        r#"{"app":"Other","format":1,"settings":{}}"#,
        r#"{"app":"QuietDLP","format":1}"#,
        r#"{"app":"QuietDLP","format":0,"settings":{}}"#,
    ] {
        assert!(Profile::check(text).is_err(), "{text}");
    }
    for format in [json!(1.5), json!("1"), json!(true), json!(null)] {
        assert!(matches!(
            Profile::check(
                &json!({"app":"QuietDLP","format":format,
            "settings":{}})
                .to_string()
            ),
            Err(ProfileError::Invalid)
        ));
    }
    for (key, value) in [("history", json!({})), ("follows", json!(true))] {
        let mut root = json!({"app":"QuietDLP","format":1,"settings":{}});
        root[key] = value;
        assert!(matches!(
            Profile::check(&root.to_string()),
            Err(ProfileError::Invalid)
        ));
    }
    assert!(matches!(
        Profile::check(r#"{"app":"QuietDLP","format":99,"settings":{}}"#),
        Err(ProfileError::Newer)
    ));
}

#[test]
fn history_filters_active_exports_and_counts_every_omission() {
    let rows = vec![
        row("good", "DONE"),
        row("running", "DOWNLOADING"),
        row("failed", "FAILED"),
        row("waiting", "QUEUED"),
        row("good", "DONE"),
    ];
    let encoded = Profile::encode(&Default::default(), rows, vec![]).unwrap();
    assert!(!encoded.contains("private-marker"));
    let profile = Profile::check(&encoded).unwrap();
    assert_eq!(
        profile
            .history
            .iter()
            .map(|r| r["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["good", "failed"]
    );
    assert_eq!(profile.omitted_history, 1);
    assert!(profile.history.iter().all(|r| r["savedUris"] == json!([])));
    let mut bad = row("bad", "DONE");
    bad["url"] = json!("file:///synthetic/source");
    let root = json!({"app":"QuietDLP","format":1,"settings":{"wifi_only":true},
        "history":[row("good","DONE"),row("good","DONE"),bad,{}],"historyOmitted":2});
    let profile = Profile::check(&root.to_string()).unwrap();
    assert_eq!(profile.settings["wifi_only"], true);
    assert_eq!(profile.history.len(), 1);
    assert_eq!(profile.omitted_history, 5);
    let root = json!({"app":"QuietDLP","format":1,"settings":{"language":"es"},"history":[{}]});
    let profile = Profile::check(&root.to_string()).unwrap();
    assert!(profile.history.is_empty());
    assert_eq!(profile.omitted_history, 1);
    assert_eq!(
        profile.restored_settings(&Default::default())["language"],
        "es"
    );
}

#[test]
fn conversion_paths_and_local_thumbnails_cannot_travel() {
    let mut converted = row("conversion", "DONE");
    converted["url"] = json!("quietdlp-convert:file:///synthetic/source");
    converted["thumb"] = json!("file:///synthetic/thumbnail");
    let encoded = Profile::encode(&Default::default(), vec![converted.clone()], vec![]).unwrap();
    assert!(!encoded.contains("synthetic"));
    let root = json!({"app":"QuietDLP","format":1,"settings":{},"history":[converted]});
    let profile = Profile::check(&root.to_string()).unwrap();
    assert_eq!(profile.history[0]["url"], "quietdlp-convert:");
    assert!(profile.history[0].get("thumb").is_none());
    assert!(matches!(
        Profile::check(
            &json!({"app":"QuietDLP","format":1,"settings":{},
        "follows":[{"id":"page","url":"content://synthetic/source"}]})
            .to_string()
        ),
        Err(ProfileError::Invalid)
    ));
}

#[test]
fn byte_and_history_limits_never_produce_an_unimportable_copy() {
    let mut root = json!({"app":"QuietDLP","format":1,"settings":{}});
    root["padding"] = json!("é".repeat(MAX_BYTES / 2));
    assert!(matches!(
        Profile::check(&root.to_string()),
        Err(ProfileError::TooLarge)
    ));
    let rows: Vec<_> = (0..3000).map(|n| row(&format!("i{n}"), "DONE")).collect();
    let text = Profile::encode(&Default::default(), rows.clone(), vec![]).unwrap();
    assert!(text.len() < MAX_BYTES);
    assert_eq!(Profile::check(&text).unwrap().history.len(), 3000);
    let mut too_many = rows;
    too_many.push(row("overflow", "DONE"));
    assert!(matches!(
        Profile::encode(&Default::default(), too_many, vec![]),
        Err(ProfileError::TooLarge)
    ));
    let rows = (0..50)
        .map(|n| {
            let mut item = row(&format!("large{n}"), "DONE");
            item["title"] = json!("é".repeat(100_000));
            item
        })
        .collect();
    assert!(matches!(
        Profile::encode(&Default::default(), rows, vec![]),
        Err(ProfileError::TooLarge)
    ));
}

#[test]
fn followed_pages_export_without_machine_state_or_pending_work() {
    let page = json!({"id":"page","url":"https://example.test/page","title":"Page",
        "engine":"YTDLP","kind":"VIDEO","thumb":"file:///synthetic/page-thumb",
        "error":"synthetic-error","counter":10,"last":123,"pending":[{"u":"https://example.test/item"}]});
    let text = Profile::encode(
        json!({"language":"es"}).as_object().unwrap(),
        vec![],
        vec![page],
    )
    .unwrap();
    assert!(!text.contains("synthetic"));
    let profile = Profile::check(&text).unwrap();
    assert_eq!(profile.follows.len(), 1);
    assert_eq!(profile.follows[0]["url"], "https://example.test/page");
    assert_eq!(profile.follows[0]["pending"], json!([]));
    assert_eq!(profile.follows[0]["counter"], 0);
    assert_eq!(profile.follows[0]["last"], 0);
    assert!(profile.follows[0]["error"].is_null());
}

#[test]
fn invalid_export_values_fail_and_absent_history_is_empty() {
    for value in [
        json!({"wifi_only":"true"}),
        json!({"max_parallel":2147483648_i64}),
        json!({"mode":false}),
    ] {
        assert!(matches!(
            Profile::encode(value.as_object().unwrap(), vec![], vec![]),
            Err(ProfileError::Invalid)
        ));
    }
    assert!(matches!(
        Profile::encode(
            json!({"site_rules":"x".repeat(250_000)})
                .as_object()
                .unwrap(),
            vec![],
            vec![]
        ),
        Err(ProfileError::TooLarge)
    ));
    let text = Profile::encode(&Default::default(), vec![], vec![]).unwrap();
    assert!(Profile::check(&text).unwrap().history.is_empty());
    assert!(
        Profile::check(r#"{"app":"QuietDLP","format":1,"settings":{"language":"xx"}}"#)
            .unwrap()
            .settings
            .is_empty()
    );
}

#[test]
fn every_portable_key_has_a_section_and_machine_keys_have_none() {
    let keys: Value =
        serde_json::from_str(include_str!("../../../spec/vectors/profile-keys.json")).unwrap();
    for key in keys.as_object().unwrap().keys() {
        assert!(group_of(key).is_some(), "{key}");
    }
    for key in [
        "folder_uri",
        "last_app_check_ms",
        "dismissed_app_version",
        "update_notice_seen",
        "last_update_ms",
        "last_clip_key",
        "last_clip_ms",
        "site_key",
        "site_user",
        "site_address",
        "perm_welcome_seen",
        "orientation",
        "battery_hint_off",
    ] {
        assert_eq!(group_of(key), None, "{key}");
    }
    assert_eq!(group_of("language"), Some(Group::Language));
    assert_eq!(group_of("palette_dark"), Some(Group::Appearance));
    assert_eq!(group_of("win_proxy"), Some(Group::Sites));
    assert_eq!(group_of("win_speed_kib"), Some(Group::Queue));
    assert_eq!(group_of("win_tray"), Some(Group::Appearance));
    assert_eq!(group_of("win_close_action"), Some(Group::Appearance));
    assert_eq!(group_of("win_taskbar_progress"), Some(Group::Appearance));
    assert_eq!(group_of("win_keep_awake"), Some(Group::Queue));
}

fn contract_vectors() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../spec/vectors/module-contracts.json")).unwrap()
}
#[test]
fn imported_personal_palettes_keep_compatible_selections_and_reopen() {
    use qdlp_core::settings::Settings;
    let custom = r#"[
        {"id":"fixture-night","name":"My night","bg":1052688,"surface":2105376,"accent":2171169,"accent2":6579300},
        {"id":"fixture-light","name":"My day","bg":16316664,"surface":16777215,"accent":65793,"accent2":256},
        {"id":"fixture-mixed","name":"Mixed","bg":0,"surface":16777215,"accent":65793,"accent2":256}
    ]"#;
    let profile = qdlp_core::profile::Profile::check(
        &serde_json::json!({"app":"QuietDLP","format":1,"settings":{
            "custom_palettes":custom,"palette":"fixture-mixed",
            "palette_dark":"fixture-night","palette_light":"fixture-light","follow_system_mode":true
        }})
        .to_string(),
    )
    .unwrap();
    let (applied, fallback_count) = profile.prepare_settings(&Settings::default()).unwrap();
    assert_eq!(fallback_count, 1);
    assert_eq!(applied.values()["palette"], "obsidian");
    assert_eq!(applied.values()["palette_dark"], "fixture-night");
    assert_eq!(applied.values()["palette_light"], "fixture-light");
    assert_eq!(applied.values()["custom_palettes"], custom);
    let manual = applied
        .updated(&serde_json::json!({"palette":"fixture-night"}))
        .unwrap();
    assert!(
        manual
            .updated(&serde_json::json!({"palette_light":"fixture-night"}))
            .is_err()
    );
    let reloaded: Settings = serde_json::from_value(serde_json::to_value(manual).unwrap()).unwrap();
    assert_eq!(reloaded.values()["palette"], "fixture-night");
}
