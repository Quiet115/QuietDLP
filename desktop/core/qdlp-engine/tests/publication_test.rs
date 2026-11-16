use qdlp_engine::storage::{AtomicStore, Publication, publish_recorded, recover_publication};
use std::{fs, path::PathBuf};
fn directory() -> PathBuf {
    let root = std::env::current_dir()
        .unwrap()
        .join("../../test-data")
        .join(format!(
            "publication-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
    fs::create_dir_all(&root).unwrap();
    root
}
#[test]
fn failed_ownership_record_never_publishes_an_unrecorded_output() {
    let root = directory();
    let dest = root.join("outputs");
    let source = root.join("source.mp4");
    fs::write(&source, b"synthetic media").unwrap();
    fs::create_dir_all(&dest).unwrap();
    fs::write(dest.join("video.mp4"), b"existing user fixture").unwrap();
    assert!(
        publish_recorded(&source, &dest, "video.mp4", |_| Err(std::io::Error::other(
            "injected history write failure"
        )))
        .is_err()
    );
    assert_eq!(
        fs::read(dest.join("video.mp4")).unwrap(),
        b"existing user fixture"
    );
    assert_eq!(fs::read_dir(&dest).unwrap().count(), 1);
}
#[test]
fn publication_is_recovered_after_final_history_commit_is_lost() {
    let root = directory();
    let dest = root.join("outputs");
    let source = root.join("source.mp4");
    fs::write(&source, b"synthetic media").unwrap();
    let store = AtomicStore::new(&root, "journal").unwrap();
    let output = publish_recorded(&source, &dest, "video.mp4", |p| store.save(p)).unwrap();
    let journal: Publication = store.load().unwrap().unwrap().value;
    let recovered = recover_publication(&journal, &dest).unwrap().unwrap();
    assert_eq!(recovered.path, output.path);
    assert!(recovered.strong_matches().unwrap());
    // A changed file remains the user's file and is never silently adopted or removed.
    fs::write(&output.path, b"changed by user fixture").unwrap();
    assert!(recover_publication(&journal, &dest).unwrap().is_none());
    assert_eq!(fs::read(&output.path).unwrap(), b"changed by user fixture");
}
#[test]
fn identical_existing_content_does_not_prove_application_ownership() {
    let root = directory();
    let dest = root.join("outputs");
    let source = root.join("source.mp4");
    fs::create_dir_all(&dest).unwrap();
    fs::write(&source, b"same content").unwrap();
    fs::write(dest.join("video.mp4"), b"same content").unwrap();
    let store = AtomicStore::new(&root, "journal").unwrap();
    assert!(
        publish_recorded(&source, &dest, "video.mp4", |p| {
            store.save(p)?;
            Err(std::io::Error::other("injected stop before rename"))
        })
        .is_err()
    );
    let journal: Publication = store.load().unwrap().unwrap().value;
    assert!(recover_publication(&journal, &dest).unwrap().is_none());
    assert_eq!(fs::read_dir(&dest).unwrap().count(), 1);
}
