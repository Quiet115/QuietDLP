use qdlp_core::{
    media::{Quality, resolution_name},
    names::*,
};
use serde_json::Value;
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/names.json")).unwrap()
}
#[test]
fn kotlin_templates_and_previews_share_the_same_cleaning() {
    for row in vectors()["templates"].as_array().unwrap() {
        let input = row[0].as_str().unwrap();
        assert_eq!(filename_template(input), row[1].as_str().unwrap());
        assert_eq!(filename_preview(input), row[2].as_str().unwrap());
    }
    for (_, template) in TEMPLATE_PRESETS {
        assert!(!filename_template(template).contains(['{', '}']));
        assert!(filename_template(template).contains("%(title)"));
    }
    assert_eq!(filename_template("   "), "%(title).100B");
    assert_eq!(sanitize_template(&"x".repeat(500)).len(), 80);
    assert!(folder_name(&"🎵".repeat(50)).encode_utf16().count() <= 40);
    assert!(sanitize_template(&"🎵".repeat(100)).encode_utf16().count() <= 80);
    assert_eq!(TOKEN_PATTERN, r"\{([a-z]+)\}");
    assert_eq!(filename_preview(""), "My video");
    assert_eq!(filename_template("{id}"), "%(id)s");
}
#[test]
fn kotlin_folder_names_preserve_normal_names_and_bound_junk_or_long_input() {
    for (input, expected) in [
        ("QuietDLP", "QuietDLP"),
        ("  Mis descargas 2026 ", "Mis descargas 2026"),
        ("a/b", "ab"),
        ("a:b*c?", "abc"),
        ("..x..", "x"),
        ("", "QuietDLP"),
        ("   ", "QuietDLP"),
        ("///", "QuietDLP"),
    ] {
        assert_eq!(folder_name(input), expected);
    }
    assert_eq!(folder_name(&"x".repeat(100)).len(), 40);
}
#[test]
fn all_windows_reserved_device_names_are_guarded() {
    for name in vectors()["reserved"].as_array().unwrap() {
        assert!(windows_name(name.as_str().unwrap()).starts_with('_'));
    }
}
#[test]
fn windows_names_preserve_media_extensions_and_fit_the_complete_component() {
    for name in [
        format!("{}.mp4", "🎵".repeat(100)),
        format!("CON.{}.txt", "x".repeat(300)),
    ] {
        let safe = windows_name(&name);
        assert!(safe.encode_utf16().count() <= 160);
        assert!(safe.ends_with(if name.ends_with(".mp4") {
            ".mp4"
        } else {
            ".txt"
        }));
    }
    assert_eq!(windows_name("雪 🎵.mp4"), "雪 🎵.mp4");
    assert_eq!(windows_name("name. "), "name");
    assert_eq!(windows_name("..."), "untitled");
}
#[test]
fn kotlin_quality_labels_and_resolution_names_are_compatible_data() {
    for row in vectors()["labels"].as_array().unwrap() {
        let quality:Quality=serde_json::from_value(serde_json::json!({"kind":row[0],"audio_format":row[1],"audio_bitrate":row[2],"height":row[3]})).unwrap();
        assert_eq!(quality.label(), row[4].as_str().unwrap());
    }
    for (height, label) in [
        (4320, "4320p · 8K"),
        (2160, "2160p · 4K"),
        (1440, "1440p · 2K"),
        (1080, "1080p · Full HD"),
        (720, "720p · HD"),
        (480, "480p"),
    ] {
        assert_eq!(resolution_name(height), label);
    }
}
