use qdlp_core::settings::Settings;
use serde_json::{Value, json};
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
