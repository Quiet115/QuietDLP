use qdlp_engine::scratch::ScratchPool;
use std::fs;
mod common;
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
    assert!(reopened.cleanup_pending());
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
