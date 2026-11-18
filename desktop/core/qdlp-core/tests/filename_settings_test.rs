use qdlp_core::{
    media::{Kind, Quality},
    options::DownloadOptions,
    settings::Settings,
};
use serde_json::json;

#[test]
fn advanced_global_names_are_captured_but_explicit_names_and_music_take_precedence() {
    let video = Quality::default();
    let audio = Quality {
        kind: Kind::Audio,
        ..Default::default()
    };
    let original = Settings::default();
    assert_eq!(original.values()["name_template"], "{title}");
    let named = original
        .updated(&json!({"name_template":"{date} - {title}"}))
        .unwrap();
    assert!(
        named.processing_defaults(&video).filename.is_none(),
        "Simple does not apply the advanced preference"
    );
    let advanced = named.updated(&json!({"advanced":true})).unwrap();
    let captured = advanced.processing_for_download(&video, Some(DownloadOptions::default()));
    assert_eq!(captured.filename.as_deref(), Some("{date} - {title}"));
    assert_eq!(
        captured.filename_template(None).unwrap(),
        "%(upload_date>%Y-%m-%d)s - %(title).100B.%(ext)s"
    );
    assert_eq!(
        advanced.processing_defaults(&video).filename,
        captured.filename
    );
    assert!(
        advanced.processing_defaults(&audio).filename.is_none(),
        "music naming wins over a global pattern"
    );
    let manual = advanced.processing_for_download(
        &audio,
        Some(DownloadOptions {
            music_tags: true,
            filename: Some("Explicit {id}".into()),
            ..Default::default()
        }),
    );
    assert_eq!(manual.filename.as_deref(), Some("Explicit {id}"));
    let plain = advanced.updated(&json!({"music_names":false})).unwrap();
    assert_eq!(
        plain.processing_defaults(&audio).filename,
        captured.filename
    );
    let edited = advanced
        .updated(&json!({"name_template":"Changed {id}"}))
        .unwrap();
    assert_eq!(captured.filename.as_deref(), Some("{date} - {title}"));
    assert_eq!(
        edited.processing_defaults(&video).filename.as_deref(),
        Some("Changed {id}")
    );
    let reopened: Settings = serde_json::from_value(serde_json::to_value(edited).unwrap()).unwrap();
    assert_eq!(reopened.values()["name_template"], "Changed {id}");
}

#[test]
fn global_name_updates_are_bounded_literal_and_atomic() {
    let original = Settings::default();
    for value in [
        json!(null),
        json!(12),
        json!("x".repeat(81)),
        json!("🎵".repeat(41)),
        json!("../{title}"),
        json!("a\\{title}"),
        json!("%(id)s"),
        json!("{title}\n"),
    ] {
        assert!(
            original
                .updated(&json!({"language":"es","name_template":value}))
                .is_err(),
            "{value}"
        );
        assert_eq!(original.values()["language"], "en");
    }
    for value in ["", "{title}", "{channel} - {id}", &"🎵".repeat(40)] {
        assert!(original.updated(&json!({"name_template":value})).is_ok());
    }
    let old: Settings = serde_json::from_value(json!({"language":"es","future":17})).unwrap();
    assert_eq!(old.values()["name_template"], "{title}");
    assert_eq!(old.values()["future"], 17);
}
