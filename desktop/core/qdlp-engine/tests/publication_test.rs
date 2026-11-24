use qdlp_engine::storage::{AtomicStore, Publication, publish_recorded, recover_publication};
use std::{fs, path::PathBuf};
mod common;
fn directory() -> PathBuf {
    common::directory("publication")
}
#[cfg(windows)]
#[test]
#[ignore = "requires permission to create a Windows file symlink in a synthetic fixture"]
fn a_dangling_destination_link_is_preserved_and_publication_uses_the_next_name() {
    use std::os::windows::fs::symlink_file;
    let root = directory();
    let source = root.join("source.bin");
    let dest = root.join("outputs");
    fs::create_dir(&dest).unwrap();
    fs::write(&source, b"synthetic media").unwrap();
    let link = dest.join("video.mp4");
    let missing = dest.join("missing.mp4");
    symlink_file(&missing, &link).expect("fixture file symlink requires host permission");
    assert!(!link.exists());
    let output = publish_recorded(&source, &dest, "video.mp4", |_| Ok(())).unwrap();
    assert_eq!(output.path.file_name().unwrap(), "video (2).mp4");
    assert!(output.strong_matches().unwrap());
    assert_eq!(fs::read(&output.path).unwrap(), b"synthetic media");
    assert!(!missing.exists());
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}
#[test]
fn publication_hashes_all_copy_buffers_before_recording_the_journal_and_preserves_its_source() {
    use sha2::{Digest, Sha256};
    let root = directory();
    let source = root.join("generated.bin");
    let bytes = (0..200_000).map(|n| (n % 251) as u8).collect::<Vec<_>>();
    fs::write(&source, &bytes).unwrap();
    let expected = format!("{:x}", Sha256::digest(&bytes));
    let output = publish_recorded(&source, &root.join("outputs"), "result.bin", |journal| {
        assert_eq!(journal.output.sha256, expected);
        assert_eq!(journal.output.bytes, bytes.len() as u64);
        assert_eq!(fs::read(&journal.staging).unwrap(), bytes);
        assert!(!journal.output.path.exists());
        Ok(())
    })
    .unwrap();
    assert_eq!(output.sha256, expected);
    assert!(output.strong_matches().unwrap());
    assert_eq!(fs::read(source).unwrap(), bytes);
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

#[cfg(windows)]
#[test]
fn interrupted_publication_only_removes_its_recorded_staging_file() {
    let root = directory();
    let dest = root.join("outputs");
    let source = root.join("source.mp4");
    let bytes = b"synthetic media";
    fs::write(&source, bytes).unwrap();
    let store = AtomicStore::new(&root, "journal").unwrap();
    let output = publish_recorded(&source, &dest, "video.mp4", |entry| store.save(entry)).unwrap();
    let journal: Publication = store.load().unwrap().unwrap().value;

    let hold = dest.join("temporary-test-placeholder");
    fs::rename(&output.path, &hold).unwrap();
    fs::write(&journal.staging, bytes).unwrap();
    assert!(recover_publication(&journal, &dest).unwrap().is_none());
    assert_eq!(fs::read(&journal.staging).unwrap(), bytes);
    fs::remove_file(&journal.staging).unwrap();

    fs::rename(&hold, &journal.staging).unwrap();
    fs::write(&output.path, bytes).unwrap();
    assert!(recover_publication(&journal, &dest).unwrap().is_none());
    assert!(!journal.staging.exists());
    assert_eq!(fs::read(&output.path).unwrap(), bytes);
    assert_eq!(fs::read(source).unwrap(), bytes);
}
