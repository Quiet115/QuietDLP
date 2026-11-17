use qdlp_engine::{engines::VerifiedBinary, storage::hash_file};
mod common;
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
