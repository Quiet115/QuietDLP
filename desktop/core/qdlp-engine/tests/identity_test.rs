use qdlp_engine::storage::{FileIdentity, OwnedOutput, publish};
mod common;
#[test]
fn wide_identity_compares_all_128_bits_and_legacy_indices_only_on_ntfs() {
    let parse = |value: serde_json::Value| serde_json::from_value::<FileIdentity>(value).unwrap();
    let a = parse(
        serde_json::json!({"volume":1,"index":2,"wide":{"volume":123,"id":[1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1]},"filesystem":"refs"}),
    );
    let mut value = serde_json::to_value(a).unwrap();
    value["wide"]["id"][15] = 2.into();
    let b = parse(value);
    assert!(a.can_track_rename());
    assert!(!a.same_file(&b));
    let legacy = parse(serde_json::json!({"volume":1,"index":2}));
    assert!(!legacy.same_file(&a));
    let ntfs = parse(serde_json::json!({"volume":1,"index":2,"filesystem":"ntfs"}));
    assert!(legacy.same_file(&ntfs));
}
#[test]
fn changing_weak_identity_retains_content_recognition_and_an_explicit_user_warning() {
    let root = common::directory("identity-fallback");
    let source = root.join("synthetic");
    std::fs::write(&source, b"synthetic").unwrap();
    let original = publish(&source, &root.join("out"), "sample.bin").unwrap();
    let mut record = serde_json::to_value(original).unwrap();
    // Simulate a filesystem whose identifier changed when the output was renamed.
    record["identity"]["filesystem"] = "other".into();
    record["identity"]["index"] = 999999.into();
    record["identity"]["wide"] = serde_json::Value::Null;
    let output: OwnedOutput = serde_json::from_value(record.clone()).unwrap();
    assert!(output.matches().unwrap());
    assert!(!output.strong_matches().unwrap());
    assert_eq!(output.warning_key(), Some("file_identity_limited"));
    record["created_by_app"] = false.into();
    let unproven: OwnedOutput = serde_json::from_value(record).unwrap();
    assert!(!unproven.matches().unwrap());
    std::fs::write(&output.path, b"changed").unwrap();
    assert!(!output.matches().unwrap());
}
#[cfg(windows)]
#[test]
fn native_publication_records_the_extended_identifier_and_volume_capability() {
    let root = common::directory("identity-native");
    let source = root.join("synthetic");
    std::fs::write(&source, b"synthetic").unwrap();
    let output = publish(&source, &root.join("out"), "sample.bin").unwrap();
    let identity = output.identity.unwrap();
    assert!(identity.can_track_rename());
    assert!(identity.wide.is_some());
    assert!(output.strong_matches().unwrap());
    let mut legacy = serde_json::to_value(&output).unwrap();
    legacy["identity"].as_object_mut().unwrap().remove("wide");
    legacy["identity"]
        .as_object_mut()
        .unwrap()
        .remove("filesystem");
    let old: OwnedOutput = serde_json::from_value(legacy).unwrap();
    assert!(old.strong_matches().unwrap());
}
