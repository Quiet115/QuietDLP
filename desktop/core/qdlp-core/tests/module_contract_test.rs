use qdlp_core::{gate::*, media::Kind, options::*, processing::*};
use serde_json::Value;

fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/module-contracts.json")).unwrap()
}

#[test]
fn android_space_threshold_parameter_is_preserved_without_changing_windows_unknown_space_policy() {
    for row in vectors()["spaceBounds"].as_array().unwrap() {
        assert_eq!(
            is_low_space(row[0].as_i64().unwrap(), row[1].as_i64()),
            row[2].as_bool().unwrap()
        );
    }
    assert_eq!(space_status(None), Space::Unknown);
    assert_eq!(space_status(Some(MIN_FREE_BYTES - 1)), Space::Low);
}
#[test]
fn cover_availability_and_subtitle_mode_defaults_match_the_reference_models() {
    let v = vectors();
    for row in v["cover"].as_array().unwrap() {
        let format = row[0].as_str().unwrap();
        let supported = row[1].as_bool().unwrap();
        assert_eq!(audio_cover_supported(format), supported);
        assert_eq!(cover_available(Kind::Audio, format), supported);
        assert!(cover_available(Kind::Video, format));
        assert!(!cover_available(Kind::Photo, format));
        assert_eq!(!cover_arguments(Kind::Audio, format).is_empty(), supported);
    }
    for row in v["subtitleModes"].as_array().unwrap() {
        assert_eq!(subtitle_mode(row[0].as_str()), row[1].as_str().unwrap());
    }
}
#[test]
fn mime_classification_preserves_prefix_rules_and_does_not_grant_a_file_read() {
    for row in vectors()["mime"].as_array().unwrap() {
        let mime = row[0].as_str();
        let audio = row[1].as_bool().unwrap();
        let video = row[2].as_bool().unwrap();
        assert_eq!(is_audio_mime(mime), audio);
        assert_eq!(is_video_mime(mime), video);
        assert_eq!(can_convert(mime), audio || video);
    }
}
