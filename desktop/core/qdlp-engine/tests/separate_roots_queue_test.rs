#![cfg(windows)]
use qdlp_core::{connectivity::NetworkState, media::Quality};
use qdlp_engine::{
    queue::{Queue, State},
    storage::{AtomicStore, publish_recorded},
};
use std::{
    fs,
    path::{Path, PathBuf},
};
mod common;
fn open(root: &Path) -> Queue {
    Queue::open_at(
        root.join("state"),
        root.join("work"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap()
}

#[tokio::test]
async fn restart_finds_partial_work_and_publication_journal_across_separate_roots() {
    let root = common::directory("separate-roots-restart")
        .canonicalize()
        .unwrap();
    let queue = open(&root);
    queue.configure_network(true, NetworkState::Offline);
    let id = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    queue.shutdown_checked().await.unwrap();
    let job_work = root.join("work/downloads").join(&id);
    fs::create_dir_all(&job_work).unwrap();
    fs::write(
        job_work.join("retained.part"),
        b"retained synthetic partial",
    )
    .unwrap();
    let cache = job_work.join(".engine-temp");
    let pool = qdlp_engine::scratch::ScratchPool::open(cache.clone()).unwrap();
    let interrupted = pool.create().unwrap();
    let abandoned = interrupted.path().to_owned();
    let busy = abandoned.join("temporary");
    fs::write(&busy, b"registered synthetic temporary").unwrap();
    use std::os::windows::fs::OpenOptionsExt;
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&busy)
        .unwrap();
    assert!(interrupted.finish().is_err());
    assert!(pool.cleanup_pending());
    assert!(abandoned.exists());
    drop(held);
    drop(pool);
    fs::create_dir(cache.join("probe-foreign")).unwrap();
    fs::write(
        cache.join("probe-foreign/preserve"),
        b"foreign synthetic neighbor",
    )
    .unwrap();
    drop(queue);
    let reopened = open(&root);
    assert_eq!(reopened.items()[0].id, id);
    assert_eq!(reopened.items()[0].state, State::Paused);
    assert!(!abandoned.exists());
    assert!(!fs::read_dir(&cache).unwrap().flatten().any(|entry| {
        entry
            .path()
            .extension()
            .is_some_and(|value| value == "owner")
    }));
    assert_eq!(
        fs::read(cache.join("probe-foreign/preserve")).unwrap(),
        b"foreign synthetic neighbor"
    );
    assert_eq!(
        fs::read(job_work.join("retained.part")).unwrap(),
        b"retained synthetic partial"
    );
    assert!(!root.join("state/work").exists());
    assert!(!root.join("work/queue.json").exists());
    let source = job_work.join("complete.mp4");
    fs::write(&source, b"complete synthetic output").unwrap();
    let mut rows = reopened.items();
    let store = AtomicStore::new(&root.join("state"), "queue").unwrap();
    let published = publish_recorded(&source, &root.join("outputs"), "result.mp4", |journal| {
        rows[0].pending_publication = Some(journal.clone());
        rows[0].state = State::Processing;
        store.save(&rows)
    })
    .unwrap();
    drop(reopened);
    let recovered = open(&root);
    assert_eq!(recovered.items()[0].state, State::Done);
    assert!(recovered.items()[0].pending_publication.is_none());
    assert!(
        recovered.items()[0]
            .output
            .as_ref()
            .unwrap()
            .strong_matches()
            .unwrap()
    );
    assert_eq!(
        recovered.items()[0].output.as_ref().unwrap().path,
        published.path
    );
    assert_eq!(
        fs::read(job_work.join("retained.part")).unwrap(),
        b"retained synthetic partial"
    );
    recovered.shutdown_checked().await.unwrap();
}

#[tokio::test]
async fn failed_state_write_keeps_work_and_queue_unchanged_with_two_roots() {
    let root = common::directory("separate-roots-write-failure")
        .canonicalize()
        .unwrap();
    let queue = open(&root);
    queue.configure_network(true, NetworkState::Offline);
    let first = queue
        .enqueue("https://fixture.invalid/one", Quality::default())
        .unwrap();
    let before = fs::read(root.join("state/queue.json")).unwrap();
    fs::create_dir(root.join("state/queue.bak")).unwrap();
    assert!(
        queue
            .enqueue("https://fixture.invalid/two", Quality::default())
            .is_err()
    );
    assert_eq!(queue.items().len(), 1);
    assert_eq!(queue.items()[0].id, first);
    assert_eq!(fs::read(root.join("state/queue.json")).unwrap(), before);
    assert!(!root.join("work/queue.json").exists());
    fs::remove_dir(root.join("state/queue.bak")).unwrap();
    queue.shutdown_checked().await.unwrap();
    assert_eq!(open(&root).items()[0].state, State::Paused);
}
