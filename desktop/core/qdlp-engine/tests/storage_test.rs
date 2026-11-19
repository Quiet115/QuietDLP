use qdlp_engine::storage::{AtomicStore, publish, write_new_profile};
use serde_json::json;
use std::{fs, path::PathBuf};
mod common;
#[test]
fn a_valid_json_with_wrong_settings_structure_recovers_the_typed_backup() {
    let root = common::directory("typed-settings");
    let store = AtomicStore::new(&root, "settings").unwrap();
    store
        .save(&qdlp_core::settings::Settings::default())
        .unwrap();
    store
        .save(&serde_json::json!("broken-but-valid-json"))
        .unwrap();
    let loaded = store
        .load::<qdlp_core::settings::Settings>()
        .unwrap()
        .unwrap();
    assert!(loaded.recovered);
    assert_eq!(loaded.value.max_parallel(), 3);
}

fn directory() -> PathBuf {
    common::directory("store")
}

#[cfg(windows)]
#[test]
fn publishing_reserved_windows_names_creates_regular_files_and_preserves_collisions() {
    let root = directory();
    let source = root.join("source");
    let destination = root.join("outputs");
    fs::create_dir_all(&destination).unwrap();
    fs::write(&source, b"synthetic media").unwrap();
    fs::write(destination.join("_NUL.mp4"), b"existing media").unwrap();

    for (input, name) in [
        ("CON.mp4", "_CON.mp4"),
        ("NUL.mp4", "_NUL (2).mp4"),
        ("PRN.mp4", "_PRN.mp4"),
        ("aux.mp4", "_aux.mp4"),
        ("COM¹.mp4", "_COM¹.mp4"),
        ("LPT9.mp4", "_LPT9.mp4"),
    ] {
        let output = publish(&source, &destination, input).unwrap();
        assert_eq!(output.path.file_name().unwrap().to_str(), Some(name));
        assert!(fs::metadata(&output.path).unwrap().is_file());
        assert_eq!(fs::read(&output.path).unwrap(), b"synthetic media");
        assert!(output.strong_matches().unwrap());
    }
    assert_eq!(
        fs::read(destination.join("_NUL.mp4")).unwrap(),
        b"existing media"
    );
    assert_eq!(fs::read(&source).unwrap(), b"synthetic media");
    assert_eq!(fs::read_dir(&destination).unwrap().count(), 7);
}

#[test]
fn exporting_a_settings_profile_preserves_the_selected_existing_file() {
    use qdlp_core::{profile::Profile, settings::Settings};
    let root = directory();
    let settings: Settings = serde_json::from_value(json!({
        "language":"es", "max_parallel":4, "auto_update":false,
        "folder_uri":"file:///not-portable", "site_key":"synthetic-marker"
    }))
    .unwrap();
    let chosen = root.join("Perfil QuietDLP.json");
    let unrelated = root.join("Other.txt");
    fs::write(&unrelated, "keep").unwrap();
    write_new_profile(&chosen, &settings).unwrap();
    let stored = fs::read_to_string(&chosen).unwrap();
    let profile = Profile::check(&stored).unwrap();
    assert_eq!(profile.settings["language"], "es");
    assert_eq!(profile.settings["max_parallel"], 4);
    assert_eq!(profile.settings["auto_update"], false);
    assert!(!stored.contains("synthetic-marker"));
    assert!(!stored.contains("not-portable"));
    assert!(profile.history.is_empty() && profile.follows.is_empty());
    assert_eq!(
        write_new_profile(&chosen, &Settings::default())
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::AlreadyExists
    );
    assert!(write_new_profile(&unrelated, &settings).is_err());
    assert_eq!(fs::read_to_string(&chosen).unwrap(), stored);
    assert_eq!(fs::read_to_string(&unrelated).unwrap(), "keep");
    assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
}

#[test]
#[ignore = "explicit local I/O budget; depends on the machine"]
fn five_thousand_history_sized_records_load_within_the_local_budget() {
    let root = common::directory("store-large-read");
    let store = AtomicStore::new(&root, "history").unwrap();
    let records=(0..5000).map(|index|json!({"id":index,"url":format!("https://fixture.invalid/item-{index}"),"title":"Synthetic media title ".repeat(8),"state":"paused","progress":0})).collect::<Vec<_>>();
    store.save(&records).unwrap();
    let start = std::time::Instant::now();
    let loaded = store.load::<Vec<serde_json::Value>>().unwrap().unwrap();
    let elapsed = start.elapsed();
    assert!(!loaded.recovered);
    assert_eq!(loaded.value, records);
    eprintln!("Reopened 5000 records in {elapsed:?}");
    // Reserve at most 0.5 s of the orientative 1.5 s startup budget for this store.
    assert!(
        elapsed < std::time::Duration::from_millis(500),
        "large store read exceeded the explicit local 0.5 s budget: {elapsed:?}"
    );
}

#[test]
fn a_newer_store_version_is_not_mistaken_for_corruption_or_downgraded_to_backup() {
    let root = directory();
    let store = AtomicStore::new(&root, "history").unwrap();
    store.save(&json!(["old"])).unwrap();
    store.save(&json!(["current"])).unwrap();
    let future = json!({"version":2,"value":["future data"]}).to_string();
    fs::write(root.join("history.json"), &future).unwrap();
    let result = store.load::<serde_json::Value>();
    assert!(matches!(result,Err(ref e) if e.kind()==std::io::ErrorKind::Unsupported));
    assert_eq!(
        store
            .save(&json!(["overwrite attempt"]))
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::Unsupported
    );
    assert_eq!(
        fs::read_to_string(root.join("history.json")).unwrap(),
        future
    );
}

#[test]
fn failed_second_write_preserves_the_previous_committed_value() {
    let root = directory();
    let store = AtomicStore::new(&root, "history").unwrap();
    store.save(&json!({"value":1})).unwrap();
    let injected = std::cell::Cell::new(false);
    assert!(
        store
            .save_with(&json!({"value":2}), || {
                injected.set(true);
                Err(std::io::Error::other("injected second-write failure"))
            })
            .is_err()
    );
    assert!(injected.get());
    assert_eq!(
        store.load::<serde_json::Value>().unwrap().unwrap().value,
        json!({"value":1})
    );
}

#[test]
fn corrupt_primary_recovers_the_last_valid_backup_with_an_explicit_flag() {
    let root = directory();
    let store = AtomicStore::new(&root, "history").unwrap();
    store.save(&json!({"value":1})).unwrap();
    store.save(&json!({"value":2})).unwrap();
    fs::write(root.join("history.json"), "damaged").unwrap();
    let result = store.load::<serde_json::Value>().unwrap().unwrap();
    assert!(result.recovered);
    assert_eq!(result.value, json!({"value":1}));
}

#[test]
fn publishing_never_overwrites_an_existing_output_and_records_identity() {
    let root = directory();
    fs::create_dir(root.join("outputs")).unwrap();
    fs::write(root.join("source"), b"new bytes").unwrap();
    fs::write(root.join("outputs/song.mp4"), b"original").unwrap();
    let output = publish(&root.join("source"), &root.join("outputs"), "song.mp4").unwrap();
    assert_eq!(
        fs::read(root.join("outputs/song.mp4")).unwrap(),
        b"original"
    );
    assert_eq!(output.path.file_name().unwrap(), "song (2).mp4");
    assert!(output.matches().unwrap());
    fs::write(&output.path, b"other bytes").unwrap();
    assert!(!output.matches().unwrap());
}

#[test]
fn a_store_name_cannot_escape_its_application_directory() {
    assert!(AtomicStore::new(&directory(), "../elsewhere").is_err());
}

#[test]
fn failed_save_after_typed_recovery_keeps_the_only_valid_backup() {
    use qdlp_core::settings::Settings;
    let root = common::directory("typed-backup-failure");
    let store = AtomicStore::new(&root, "settings").unwrap();
    store.save(&Settings::default()).unwrap();
    store
        .save(&serde_json::json!("syntactically-valid-but-not-settings"))
        .unwrap();
    let backup = fs::read(root.join("settings.bak")).unwrap();
    assert!(store.load::<Settings>().unwrap().unwrap().recovered);
    let injected = std::cell::Cell::new(false);
    assert!(
        store
            .save_with(&Settings::default(), || {
                injected.set(true);
                Err(std::io::Error::other("interrupted before primary commit"))
            })
            .is_err()
    );
    assert!(injected.get());
    assert_eq!(fs::read(root.join("settings.bak")).unwrap(), backup);
    let loaded = store.load::<Settings>().unwrap().unwrap();
    assert!(loaded.recovered);
    assert_eq!(loaded.value.max_parallel(), 3);
}

#[test]
fn successful_save_after_typed_recovery_does_not_promote_an_invalid_primary() {
    use qdlp_core::settings::Settings;
    let root = common::directory("typed-backup-success");
    let store = AtomicStore::new(&root, "settings").unwrap();
    store.save(&Settings::default()).unwrap();
    store.save(&serde_json::json!(["wrong-structure"])).unwrap();
    let backup = fs::read(root.join("settings.bak")).unwrap();
    assert!(store.load::<Settings>().unwrap().unwrap().recovered);
    store.save(&Settings::default()).unwrap();
    assert!(!store.load::<Settings>().unwrap().unwrap().recovered);
    assert_eq!(fs::read(root.join("settings.bak")).unwrap(), backup);
    fs::write(root.join("settings.json"), b"damaged-after-success").unwrap();
    assert!(store.load::<Settings>().unwrap().unwrap().recovered);
}
