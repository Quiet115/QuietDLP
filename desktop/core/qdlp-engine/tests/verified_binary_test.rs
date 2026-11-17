use qdlp_engine::{engines::VerifiedBinary, storage::hash_file};
mod common;
#[cfg(windows)]
#[test]
fn a_verified_binary_also_prevents_rebasing_its_parent_directories() {
    let root = common::directory("verified-parent").canonicalize().unwrap();
    let fixture_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-data")
        .canonicalize()
        .unwrap();
    assert!(root != fixture_root && root.starts_with(&fixture_root));
    let bundle = root.join("bundle");
    let engines = bundle.join("engines");
    std::fs::create_dir_all(&engines).unwrap();
    let path = engines.join("synthetic.exe");
    std::fs::write(&path, b"synthetic bytes, never executed").unwrap();
    let expected = hash_file(&path).unwrap().0;
    let held = VerifiedBinary::open(&path, &expected).unwrap();
    // Both rename destinations are fixed children of this newly created fixture root.
    assert!(std::fs::rename(&engines, bundle.join("moved-engines")).is_err());
    assert!(std::fs::rename(&bundle, root.join("moved-bundle")).is_err());
    assert_eq!(hash_file(held.path()).unwrap().0, expected);
    drop(held);
    std::fs::rename(&engines, bundle.join("moved-engines")).unwrap();
    std::fs::rename(&bundle, root.join("moved-bundle")).unwrap();
}
#[test]
fn a_verified_binary_rejects_mismatch_and_retains_a_read_lock() {
    let root = common::directory("verified-binary");
    let path = root.join("synthetic.exe");
    std::fs::write(&path, b"synthetic executable bytes").unwrap();
    let expected = hash_file(&path).unwrap().0;
    assert!(VerifiedBinary::open(&path, &"0".repeat(64)).is_err());
    assert!(VerifiedBinary::open(&path, "invalid").is_err());
    let verified = VerifiedBinary::open(&path, &expected).unwrap();
    assert_eq!(verified.path(), path.canonicalize().unwrap());
    #[cfg(windows)]
    {
        assert!(std::fs::write(&path, b"replacement").is_err());
        assert!(std::fs::remove_file(&path).is_err());
        assert!(std::fs::rename(&path, root.join("moved.exe")).is_err());
    }
    drop(verified);
    std::fs::write(&path, b"replacement after release").unwrap();
    assert!(VerifiedBinary::open(&path, &expected).is_err());
}
