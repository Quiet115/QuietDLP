use qdlp_core::media::media_probe;

#[test]
fn kotlin_media_probe_basics_nulls_audio_noise_and_invalid_data() {
    for row in contract_vectors()["mediaProbe"].as_array().unwrap() {
        let raw = row["raw"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| row["input"].to_string());
        let result = media_probe(&raw);
        if row["expected"].is_null() {
            assert!(result.is_none());
            continue;
        }
        let parsed = result.unwrap();
        for (key, expected) in row["expected"].as_object().unwrap() {
            assert_eq!(&parsed[key], expected, "{key}");
        }
        if let Some(codes) = row["codes"].as_array() {
            assert_eq!(
                parsed["subtitles"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|t| t["code"].clone())
                    .collect::<Vec<_>>(),
                *codes
            );
        }
    }
}

fn contract_vectors() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../spec/vectors/module-contracts.json")).unwrap()
}
