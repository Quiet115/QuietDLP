use qdlp_core::{local_media::LocalMediaInfo, media::Kind};
use serde_json::Value;
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/local-media.json")).unwrap()
}
#[test]
fn conversion_warnings_use_probed_encoding_instead_of_a_container_name() {
    use qdlp_core::processing::{conversion_warning_for_encoding, convert_targets};
    let cases: Value = serde_json::from_str(include_str!(
        "../../../spec/vectors/conversion-warnings.json"
    ))
    .unwrap();
    let targets = convert_targets();
    for row in cases.as_array().unwrap() {
        let info = LocalMediaInfo::parse(&serde_json::json!({
            "streams":[{"codec_type":"audio","codec_name":row[0]}],
            "format":{"format_name":"mov,mp4,m4a,3gp,3g2,mj2"}
        }))
        .unwrap();
        let target = targets.iter().find(|t| t.id == row[1]).unwrap();
        let warning = conversion_warning_for_encoding(target, info.lossless_encoding());
        assert_eq!(serde_json::to_value(warning).unwrap(), row[2], "{row}");
    }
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
