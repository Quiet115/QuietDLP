#![cfg(windows)]
use qdlp_engine::{
    engines::{EngineManager, EnginePointer},
    storage::AtomicStore,
};
use sha2::{Digest, Sha256};
use std::fs;
mod common;

fn checksum(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[test]
fn selected_engine_survives_restart_and_a_live_user_prevents_switching() {
    let root = common::directory("engine-selection");
    let old = b"first synthetic engine";
    let new = b"second synthetic engine";
    let manager = EngineManager::new(root.clone()).unwrap();
    assert!(manager.lease_current().unwrap().is_none());
    manager
        .install("2026.10.26", old, &checksum(old), |_| Ok(()))
        .unwrap();
    drop(manager);
    let manager = EngineManager::new(root).unwrap();
    let selected = manager.lease_current().unwrap().unwrap();
    assert_eq!(selected.version(), "2026.10.26");
    assert_eq!(fs::read(selected.path()).unwrap(), old);
    assert!(fs::write(selected.path(), b"unverified replacement").is_err());
    assert!(
        manager
            .install("2026.11.01", new, &checksum(new), |_| {
                panic!("a new binary was probed while the current engine was leased")
            })
            .is_err()
    );
    assert_eq!(manager.pointer().unwrap().unwrap().current, "2026.10.26");
    drop(selected);
    manager
        .install("2026.11.01", new, &checksum(new), |_| Ok(()))
        .unwrap();
    let selected = manager.lease_current().unwrap().unwrap();
    assert_eq!(selected.version(), "2026.11.01");
    assert_eq!(fs::read(selected.path()).unwrap(), new);
}

#[test]
fn changed_engine_bytes_are_rejected_on_reopen_without_resetting_the_pointer() {
    let root = common::directory("engine-selection-tampered");
    let old = b"first synthetic engine";
    let manager = EngineManager::new(root.clone()).unwrap();
    manager
        .install("2026.10.26", old, &checksum(old), |_| Ok(()))
        .unwrap();
    drop(manager);
    let candidate = root.join("2026.10.26/engine.exe");
    fs::write(&candidate, b"unverified replacement").unwrap();
    let before = fs::read(root.join("engine.json")).unwrap();
    let manager = EngineManager::new(root.clone()).unwrap();
    assert!(manager.lease_current().is_err());
    assert_eq!(manager.pointer().unwrap().unwrap().current, "2026.10.26");
    assert_eq!(fs::read(root.join("engine.json")).unwrap(), before);
    assert_eq!(fs::read(candidate).unwrap(), b"unverified replacement");
}

#[test]
fn an_older_pointer_without_a_digest_remains_readable_but_does_not_authorize_execution() {
    let root = common::directory("engine-selection-legacy");
    let version = "2026.10.26";
    fs::create_dir(root.join(version)).unwrap();
    fs::write(
        root.join(version).join("engine.exe"),
        b"unverified older file",
    )
    .unwrap();
    let legacy = EnginePointer {
        current: version.into(),
        previous: None,
    };
    AtomicStore::new(&root, "engine")
        .unwrap()
        .save(&legacy)
        .unwrap();
    let before = fs::read(root.join("engine.json")).unwrap();
    let manager = EngineManager::new(root.clone()).unwrap();
    assert_eq!(manager.pointer().unwrap().unwrap(), legacy);
    assert!(manager.lease_current().is_err());
    assert_eq!(fs::read(root.join("engine.json")).unwrap(), before);
}

#[test]
fn installing_a_newer_application_does_not_keep_using_a_cached_older_engine() {
    let root = common::directory("engine-selection-bundled-newer");
    let old = b"older synthetic engine";
    let manager = EngineManager::new(root.clone()).unwrap();
    manager
        .install("2026.10.26", old, &checksum(old), |_| Ok(()))
        .unwrap();
    drop(manager);
    let manager = EngineManager::new(root.clone())
        .unwrap()
        .with_bundled_version("2026.11.01")
        .unwrap();
    let pointer = fs::read(root.join("engine.json")).unwrap();
    assert!(manager.lease_current().unwrap().is_none());
    assert_eq!(fs::read(root.join("engine.json")).unwrap(), pointer);
    assert_eq!(fs::read(root.join("2026.10.26/engine.exe")).unwrap(), old);
    let next = b"new synthetic engine";
    manager
        .install("2026.11.18", next, &checksum(next), |_| Ok(()))
        .unwrap();
    assert_eq!(
        manager.lease_current().unwrap().unwrap().version(),
        "2026.11.18"
    );
}
