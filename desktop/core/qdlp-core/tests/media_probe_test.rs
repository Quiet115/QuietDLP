use qdlp_core::media::media_probe;
use serde_json::json;

#[test]
fn kotlin_media_probe_basics_nulls_audio_noise_and_invalid_data() {
    let original = json!({"title":"My video","fulltitle":"My video (full)","thumbnail":"https://x/t.jpg","uploader":"Me","duration":123.4,
        "formats":[{"vcodec":"none","acodec":"mp4a","height":null,"width":null},{"vcodec":"avc1","width":1920,"height":1080},{"vcodec":"avc1","width":1080,"height":1920},{"vcodec":"vp9","width":1280,"height":720},{"vcodec":"vp9","width":160,"height":90},{"vcodec":"avc1","height":480}],
        "subtitles":{"en":[{"ext":"vtt","name":"English"}]},"automatic_captions":{"en-orig":[{"ext":"vtt"}]}});
    let parsed = media_probe(&original.to_string()).unwrap();
    assert_eq!(parsed["title"], "My video");
    assert_eq!(parsed["thumbnail"], "https://x/t.jpg");
    assert_eq!(parsed["uploader"], "Me");
    assert_eq!(parsed["duration"], 123);
    assert_eq!(parsed["heights"], json!([1080, 720, 480]));
    assert_eq!(
        parsed["subtitles"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["code"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["en", "en-orig"]
    );
    let missing =
        media_probe(r#"{"title":null,"fulltitle":"Full","thumbnail":null,"duration":null}"#)
            .unwrap();
    assert_eq!(missing["title"], "Full");
    assert!(missing["thumbnail"].is_null());
    assert!(missing["uploader"].is_null());
    assert_eq!(missing["duration"], 0);
    assert_eq!(missing["heights"], json!([]));
    assert_eq!(missing["subtitles"], json!([]));
    let audio =
        media_probe(r#"{"title":"Song","formats":[{"vcodec":"none","acodec":"opus"}]}"#).unwrap();
    assert_eq!(audio["heights"], json!([]));
    assert_eq!(
        media_probe("WARNING: something\n{\"title\":\"First\"}\n{\"title\":\"Second\"}\n").unwrap()
            ["title"],
        "First"
    );
    for text in ["", "not json", "{broken"] {
        assert!(media_probe(text).is_none());
    }
}
