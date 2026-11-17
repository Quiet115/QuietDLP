use qdlp_engine::scratch::ScratchPool;
use std::fs;
mod common;
#[tokio::test]
async fn unreadable_ownership_records_preserve_files_without_blocking_new_processes() {
    let root = common::directory("scratch-corrupt");
    let scratch = root.join(".engine-temp");
    fs::create_dir(&scratch).unwrap();
    for (id, bytes) in [
        ("probe-empty", Vec::new()),
        ("probe-invalid", b"invalid json".to_vec()),
        (
            "probe-unknown",
            b"{\"app\":\"other\",\"format\":99}".to_vec(),
        ),
    ] {
        fs::create_dir(scratch.join(id)).unwrap();
        fs::write(scratch.join(id).join("preserve"), b"preserve").unwrap();
        fs::write(scratch.join(format!("{id}.owner")), bytes).unwrap();
    }
    let pool = ScratchPool::open(scratch.clone()).unwrap();
    assert!(
        !pool.cleanup_pending(),
        "untrusted records must not block all processing"
    );
    assert!(pool.quarantined());
    pool.create().unwrap().finish().unwrap();
    let (sender, mut lines) = tokio::sync::mpsc::channel(16);
    let mut child = qdlp_engine::process::ManagedProcess::spawn(
        std::path::Path::new(env!("CARGO_BIN_EXE_fake-engine")),
        &["args".into(), "safe".into()],
        &root,
        sender,
    )
    .unwrap();
    assert!(child.wait().await.unwrap().success());
    assert_eq!(lines.recv().await.unwrap(), "[\"safe\"]");
    for id in ["probe-empty", "probe-invalid", "probe-unknown"] {
        assert_eq!(
            fs::read(scratch.join(id).join("preserve")).unwrap(),
            b"preserve"
        );
        assert!(!scratch.join(format!("{id}.owner")).exists());
    }
    let reopened = ScratchPool::open(scratch).unwrap();
    assert!(!reopened.cleanup_pending());
    assert!(reopened.quarantined());
}
#[cfg(windows)]
#[test]
fn a_replacement_at_a_registered_path_is_preserved_even_with_the_old_record() {
    let root = common::directory("scratch");
    let pool = ScratchPool::open(root.clone()).unwrap();
    let work = pool.create().unwrap();
    let path = work.path().to_owned();
    fs::rename(&path, root.join("moved-original")).unwrap();
    fs::create_dir(&path).unwrap();
    fs::write(path.join("replacement.txt"), b"preserve").unwrap();
    assert!(work.finish().is_err());
    assert!(path.join("replacement.txt").exists());
    let reopened = ScratchPool::open(root).unwrap();
    assert!(!reopened.cleanup_pending());
    assert!(reopened.quarantined());
    assert!(path.join("replacement.txt").exists());
}
#[test]
fn only_registered_private_work_is_removed_and_foreign_neighbors_survive() {
    let root = common::directory("scratch");
    let pool = ScratchPool::open(root.clone()).unwrap();
    fs::create_dir(root.join("probe-foreign")).unwrap();
    fs::write(root.join("probe-foreign/user.txt"), b"preserve").unwrap();
    let work = pool.create().unwrap();
    let path = work.path().to_owned();
    fs::create_dir(path.join("nested")).unwrap();
    fs::write(path.join("nested/synthetic.txt"), b"synthetic").unwrap();
    work.finish().unwrap();
    assert!(!path.exists());
    assert!(root.join("probe-foreign/user.txt").exists());
    assert!(!pool.cleanup_pending());
}
#[cfg(windows)]
#[test]
fn an_active_workspace_is_not_cleaned_by_another_instance() {
    let root = common::directory("scratch");
    let pool = ScratchPool::open(root.clone()).unwrap();
    let work = pool.create().unwrap();
    let path = work.path().to_owned();
    let next = ScratchPool::open(root).unwrap();
    assert!(path.exists());
    assert!(!next.cleanup_pending());
    work.finish().unwrap();
    assert!(!path.exists());
}
#[cfg(windows)]
#[test]
fn interrupted_cleanup_keeps_the_ownership_record_for_the_next_open() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = common::directory("scratch");
    let pool = ScratchPool::open(root.clone()).unwrap();
    let work = pool.create().unwrap();
    let path = work.path().to_owned();
    let busy = path.join("synthetic.txt");
    fs::write(&busy, b"synthetic").unwrap();
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&busy)
        .unwrap();
    assert!(work.finish().is_err());
    assert!(pool.cleanup_pending());
    assert!(path.exists());
    assert!(
        fs::read_dir(&root)
            .unwrap()
            .flatten()
            .any(|e| e.path().extension().is_some_and(|s| s == "owner"))
    );
    let blocked = ScratchPool::open(root.clone()).unwrap();
    assert!(blocked.cleanup_pending());
    assert!(path.exists());
    drop(held);
    let next = ScratchPool::open(root).unwrap();
    assert!(!next.cleanup_pending());
    assert!(!path.exists());
}
