use qdlp_core::settings::Settings;
use serde_json::{Value, json};

#[test]
fn photo_fallback_is_enabled_unless_older_settings_explicitly_disable_it() {
    assert!(Settings::default().photos_enabled());
    for (value, expected) in [
        (json!(true), true),
        (json!(false), false),
        (json!(null), true),
    ] {
        let settings: Settings = serde_json::from_value(json!({"photos_enabled":value})).unwrap();
        assert_eq!(settings.photos_enabled(), expected);
    }
}

#[test]
fn remembering_subtitles_is_opt_in_and_records_only_format_and_language_codes() {
    use qdlp_core::options::SubtitleChoice;

    let choice = SubtitleChoice {
        mode: "mkv".into(),
        codes: vec!["es-419".into(), "en".into()],
        include_auto: true,
    };
    let old = Settings::default();
    assert!(old.remember_subtitles(&choice).unwrap().is_none());
    let enabled = old.updated(&json!({"remember_subtitles":true})).unwrap();
    let saved = enabled.remember_subtitles(&choice).unwrap().unwrap();
    let reopened: Settings = serde_json::from_value(serde_json::to_value(saved).unwrap()).unwrap();
    assert_eq!(
        reopened.values()["last_subtitles"],
        json!({"mode":"mkv","codes":["es-419","en"],"include_auto":false})
    );
    assert!(reopened.remember_subtitles(&choice).unwrap().is_none());
    let invalid = SubtitleChoice {
        codes: vec!["all".into()],
        ..choice
    };
    assert!(reopened.remember_subtitles(&invalid).is_err());
}

#[test]
fn proxy_policy_accepts_only_credential_free_http_origins_and_preserves_job_choices() {
    use qdlp_core::{media::Quality, options::DownloadOptions};
    let original = Settings::default();
    assert_eq!(original.values()["win_proxy"], "");
    assert!(original.proxy().is_none());
    let proxy = original
        .updated(&json!({"win_proxy":"http://PROXY.example:8080"}))
        .unwrap();
    let options = proxy.processing_for_download(
        &Quality::default(),
        Some(DownloadOptions {
            cover: true,
            ..Default::default()
        }),
    );
    assert!(options.cover);
    assert_eq!(options.proxy.as_deref(), Some("http://proxy.example:8080/"));
    assert!(
        options
            .arguments(&Quality::default())
            .unwrap()
            .windows(2)
            .any(|pair| pair == ["--proxy", "http://proxy.example:8080/"])
    );
    for text in [
        "--exec anything",
        "file:///tmp/proxy",
        "socks5://proxy.example:1080",
        "https://user:password@proxy.example",
        "http://proxy.example:0",
        "https://proxy.example/path",
        "https://proxy.example/?key=value",
        "https://proxy.example/#fragment",
        "http://proxy.example/\n--exec",
    ] {
        assert!(
            original.updated(&json!({"win_proxy":text})).is_err(),
            "{text}"
        );
        assert!(
            DownloadOptions {
                proxy: Some(text.into()),
                ..Default::default()
            }
            .arguments(&Quality::default())
            .is_err()
        );
    }
    let disabled = proxy.updated(&json!({"win_proxy":""})).unwrap();
    assert!(
        disabled
            .processing_defaults(&Quality::default())
            .proxy
            .is_none()
    );
    assert!(
        !disabled
            .processing_defaults(&Quality::default())
            .arguments(&Quality::default())
            .unwrap()
            .iter()
            .any(|arg| arg == "--proxy")
    );
    assert!(original.updated(&json!({"win_proxy":true})).is_err());
    assert!(
        original
            .updated(&json!({"win_proxy":"x".repeat(2049)}))
            .is_err()
    );
}
#[test]
fn transfer_limit_is_validated_and_captured_for_new_downloads() {
    use qdlp_core::{media::Quality, options::DownloadOptions};
    let original = Settings::default();
    assert_eq!(original.values()["win_speed_kib"], 0);
    let limited = original.updated(&json!({"win_speed_kib":64})).unwrap();
    let options = limited.processing_for_download(
        &Quality::default(),
        Some(DownloadOptions {
            cover: true,
            speed_kib: 1,
            ..Default::default()
        }),
    );
    assert!(options.cover);
    assert_eq!(options.speed_kib, 64);
    let args = options.arguments(&Quality::default()).unwrap();
    assert!(
        args.windows(2)
            .any(|pair| pair == ["--limit-rate", "65536"])
    );
    assert!(
        args.windows(2)
            .any(|pair| pair == ["--concurrent-fragments", "1"])
    );
    assert_eq!(
        limited.processing_defaults(&Quality::default()).speed_kib,
        64
    );
    let reopened: Settings =
        serde_json::from_str(&serde_json::to_string(&limited).unwrap()).unwrap();
    assert_eq!(reopened.values()["win_speed_kib"], 64);
    for value in [
        json!(-1),
        json!(1.5),
        json!("64"),
        json!(true),
        json!(1_048_577),
    ] {
        assert!(original.updated(&json!({"win_speed_kib":value})).is_err());
    }
    assert_eq!(original.values()["win_speed_kib"], 0);
    let unlimited = original.processing_for_download(&Quality::default(), None);
    assert!(
        !unlimited
            .arguments(&Quality::default())
            .unwrap()
            .iter()
            .any(|arg| arg == "--limit-rate")
    );
    assert!(
        DownloadOptions {
            speed_kib: 1_048_577,
            ..Default::default()
        }
        .arguments(&Quality::default())
        .is_err()
    );
}
#[test]
fn audio_processing_defaults_match_android_preferences_and_skip_unavailable_covers() {
    use qdlp_core::media::{Kind, Quality};
    let settings = Settings::default();
    let audio = Quality {
        kind: Kind::Audio,
        audio_format: "mp3".into(),
        ..Default::default()
    };
    let defaults = settings.processing_defaults(&audio);
    assert!(defaults.cover && defaults.music_tags);
    assert!(
        !settings
            .processing_defaults(&Quality {
                audio_format: "wav".into(),
                ..audio.clone()
            })
            .cover
    );
    assert!(!settings.processing_defaults(&Quality::default()).cover);
    assert!(
        !settings
            .processing_defaults(&Quality {
                kind: Kind::Photo,
                ..Default::default()
            })
            .cover
    );
    let changed = settings
        .updated(&json!({"cover_audio":false,"cover_video":true,"music_names":false}))
        .unwrap();
    assert!(
        !changed.processing_defaults(&audio).cover
            && !changed.processing_defaults(&audio).music_tags
    );
    assert!(changed.processing_defaults(&Quality::default()).cover);
    for key in ["cover_audio", "cover_video", "music_names"] {
        assert!(settings.updated(&json!({key:"invalid"})).is_err());
    }
}
#[test]
fn default_download_mode_uses_only_the_portable_modes_and_keeps_the_previous_value_on_error() {
    let original = Settings::default();
    assert_eq!(original.values()["mode"], "best_video");
    for (mode, _) in qdlp_core::selection::download_modes() {
        assert_eq!(
            original.updated(&json!({"mode":mode})).unwrap().values()["mode"],
            mode
        );
    }
    for value in [
        json!("unsupported-mode"),
        json!(true),
        json!(42),
        Value::Null,
    ] {
        assert!(original.updated(&json!({"mode":value})).is_err());
    }
    assert_eq!(original.values()["mode"], "best_video");
}
#[test]
fn last_manual_quality_is_saved_only_when_enabled_and_keeps_unrelated_settings() {
    use qdlp_core::media::{Kind, Quality};
    let video = Quality {
        height: 720,
        ..Default::default()
    };
    let settings = Settings::default();
    assert!(settings.last_quality().is_none());
    assert!(settings.remember_quality(&video).unwrap().is_none());
    let enabled = settings
        .updated(&json!({"remember_last":true,"language":"es"}))
        .unwrap();
    let remembered = enabled.remember_quality(&video).unwrap().unwrap();
    assert_eq!(remembered.last_quality().unwrap(), video);
    let audio = Quality {
        kind: Kind::Audio,
        height: 0,
        audio_format: "opus".into(),
        audio_bitrate: 128,
    };
    let next = remembered.remember_quality(&audio).unwrap().unwrap();
    assert_eq!(next.last_quality().unwrap(), audio);
    assert_eq!(next.values()["language"], "es");
    assert_eq!(
        next.updated(&json!({"remember_last":false}))
            .unwrap()
            .last_quality(),
        None
    );
    assert!(
        enabled
            .remember_quality(&Quality {
                kind: Kind::Photo,
                ..video
            })
            .is_err()
    );
    for input in [
        json!({"remember_last":"yes"}),
        json!({"last_height":16385}),
        json!({"last_kind":"invalid"}),
        json!({"last_audio_format":"--exec"}),
        json!({"last_audio_bitrate":4294967296_u64}),
    ] {
        assert!(enabled.updated(&input).is_err());
    }
}
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/settings.json")).unwrap()
}
#[test]
fn empty_and_partial_settings_get_the_documented_defaults() {
    let defaults = Settings::default();
    assert_eq!(
        serde_json::to_value(&defaults).unwrap(),
        vectors()["defaults"]
    );
    assert_eq!(defaults.max_parallel(), 3);
    let partial: Settings = serde_json::from_value(json!({"language":"es"})).unwrap();
    let value = serde_json::to_value(partial).unwrap();
    assert_eq!(value["language"], "es");
    assert_eq!(value["palette"], "obsidian");
}
#[test]
fn wrong_root_types_and_invalid_known_values_are_rejected_without_echoing_contents() {
    for row in vectors()["invalid"].as_array().unwrap() {
        let result = serde_json::from_value::<Settings>(row.clone());
        assert!(result.is_err());
        let error = result.err().unwrap().to_string();
        assert!(!error.contains("DO-NOT-LOG"));
        assert!(error.contains("invalid_settings"));
    }
}
#[test]
fn a_failed_update_is_atomic_and_future_fields_survive_known_updates() {
    let source = json!({"language":"en","future_field":{"value":42}});
    let before: Settings = serde_json::from_value(source).unwrap();
    assert!(
        before
            .updated(&json!({"language":"es","max_parallel":0}))
            .is_err()
    );
    assert!(before.updated(&json!({"unknown_input":true})).is_err());
    assert!(before.updated(&json!([])).is_err());
    assert_eq!(serde_json::to_value(&before).unwrap()["language"], "en");
    let after = before
        .updated(&json!({"language":"es","max_parallel":8}))
        .unwrap();
    assert_eq!(after.max_parallel(), 8);
    let value = serde_json::to_value(after).unwrap();
    assert_eq!(value["future_field"]["value"], 42);
    assert_eq!(value["language"], "es");
}
