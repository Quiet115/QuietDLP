use qdlp_core::{local_media::LocalMediaInfo, media::Kind};
use serde_json::Value;
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/local-media.json")).unwrap()
}
#[test]
fn local_media_metadata_preserves_duration_dimensions_and_audio_presence() {
    let info = LocalMediaInfo::parse(&vectors()["video"]).unwrap();
    assert_eq!(info.kind, Kind::Video);
    assert_eq!(info.duration_ms, Some(4125));
    assert_eq!(info.width, Some(640));
    assert_eq!(info.height, Some(360));
    assert!(info.has_audio);
    assert_eq!(info.title.as_deref(), Some("Synthetic media"));
    assert_eq!(info.audio_codec.as_deref(), Some("aac"));
}
#[test]
fn attached_pictures_do_not_turn_audio_into_video_and_unknown_duration_is_explicit() {
    let info = LocalMediaInfo::parse(&vectors()["audioWithCover"]).unwrap();
    assert_eq!(info.kind, Kind::Audio);
    assert_eq!(info.duration_ms, None);
    assert_eq!(info.width, None);
    assert!(info.has_audio);
    assert!(info.lossless_encoding());
}
#[test]
fn unsupported_playlists_empty_data_and_nonfinite_duration_are_not_assumed_valid() {
    assert!(LocalMediaInfo::parse(&vectors()["unsupported"]).is_none());
    assert!(LocalMediaInfo::parse(&serde_json::json!({})).is_none());
    let mut value = vectors()["video"].clone();
    for bad in ["NaN", "inf", "-1", "1e300"] {
        value["format"]["duration"] = Value::String(bad.into());
        assert_eq!(LocalMediaInfo::parse(&value).unwrap().duration_ms, None);
    }
    value["streams"] = serde_json::json!([]);
    assert!(LocalMediaInfo::parse(&value).is_none());
}
