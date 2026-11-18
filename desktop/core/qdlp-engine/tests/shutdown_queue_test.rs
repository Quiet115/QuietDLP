use qdlp_core::{connectivity::NetworkState, media::Quality};
use qdlp_engine::queue::{GroupEntry, Queue, State};
use std::{
    fs,
    path::{Path, PathBuf},
};
mod common;
fn open(root: &Path) -> Queue {
    let queue = Queue::open(
        root.join("state"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        2,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Offline);
    queue
}
fn entries(count: usize) -> Vec<GroupEntry> {
    (0..count)
        .map(|n| GroupEntry {
            url: format!("https://fixture.invalid/stop-{n}"),
            title: format!("Synthetic {n}"),
            quality: Quality::default(),
            processing: Default::default(),
        })
        .collect()
}
#[tokio::test]
async fn a_failed_shutdown_flush_is_reported_without_losing_jobs_and_can_be_retried() {
    let root = common::directory("shutdown-flush");
    let queue = open(&root);
    let accepted = queue
        .enqueue_group(entries(3), "Synthetic group".into())
        .unwrap();
    let before = fs::read(root.join("state/queue.json")).unwrap();
    fs::create_dir(root.join("state/queue.bak")).unwrap();
    let error = queue.shutdown_checked().await.unwrap_err();
    assert_eq!(error.to_string(), "history_save_failed");
    assert_eq!(queue.in_use(), 0);
    assert!(queue.items().iter().all(|r| r.state == State::Paused));
    assert_eq!(fs::read(root.join("state/queue.json")).unwrap(), before);
    fs::remove_dir(root.join("state/queue.bak")).unwrap();
    queue.shutdown_checked().await.unwrap();
    let saved = fs::read(root.join("state/queue.json")).unwrap();
    assert_ne!(saved, before);
    let reopened = open(&root);
    let rows = reopened.items();
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|r| r.state == State::Paused));
    assert_eq!(
        rows.iter().map(|r| &r.id).collect::<Vec<_>>(),
        accepted.ids.iter().collect::<Vec<_>>()
    );
    assert_eq!(queue.in_use(), 0);
    queue.shutdown_checked().await.unwrap();
    assert_eq!(fs::read(root.join("state/queue.json")).unwrap(), saved);
}

#[tokio::test]
async fn restart_after_a_failed_shutdown_commit_recovers_the_original_jobs_as_paused() {
    let root = common::directory("shutdown-restart");
    let queue = open(&root);
    let accepted = queue.enqueue_group(entries(4), "Synthetic".into()).unwrap();
    let before = fs::read(root.join("state/queue.json")).unwrap();
    fs::create_dir(root.join("state/queue.bak")).unwrap();
    assert_eq!(
        queue.shutdown_checked().await.unwrap_err().to_string(),
        "history_save_failed"
    );
    assert_eq!(fs::read(root.join("state/queue.json")).unwrap(), before);
    drop(queue);
    fs::remove_dir(root.join("state/queue.bak")).unwrap();
    let queue = open(&root);
    assert_eq!(queue.items().len(), 4);
    assert!(
        queue
            .items()
            .iter()
            .all(|r| r.state == State::Paused && r.output.is_none())
    );
    assert_eq!(
        queue
            .items()
            .iter()
            .map(|r| r.id.clone())
            .collect::<Vec<_>>(),
        accepted.ids
    );
    assert_eq!(queue.in_use(), 0);
    assert_eq!(fs::read_dir(root.join("outputs")).unwrap().count(), 0);
    queue.shutdown_checked().await.unwrap();
}

#[tokio::test]
async fn simultaneous_shutdowns_preserve_cancel_intent_and_later_manual_resume_is_allowed() {
    let root = common::directory("shutdown-cancel");
    let queue = open(&root);
    let ids = queue
        .enqueue_group(entries(4), "Synthetic".into())
        .unwrap()
        .ids;
    queue.cancel(&ids[0]).await.unwrap();
    let (first, second) = tokio::join!(queue.shutdown_checked(), queue.shutdown_checked());
    first.unwrap();
    second.unwrap();
    let rows = queue.items();
    assert_eq!(
        rows.iter().find(|r| r.id == ids[0]).unwrap().state,
        State::Canceled
    );
    assert!(
        rows.iter()
            .filter(|r| r.id != ids[0])
            .all(|r| r.state == State::Paused)
    );
    assert_eq!(
        open(&root)
            .items()
            .iter()
            .map(|r| r.state.clone())
            .collect::<Vec<_>>(),
        rows.iter().map(|r| r.state.clone()).collect::<Vec<_>>()
    );
    queue.resume(&ids[1]).unwrap();
    queue.cancel(&ids[1]).await.unwrap();
    queue.shutdown_checked().await.unwrap();
    assert_eq!(
        queue.items().iter().find(|r| r.id == ids[1]).unwrap().state,
        State::Canceled
    );
    assert_eq!(queue.in_use(), 0);
}

#[tokio::test]
async fn stopping_an_empty_queue_does_not_create_or_rewrite_a_store() {
    let root = common::directory("shutdown-empty");
    let queue = open(&root);
    queue.shutdown_checked().await.unwrap();
    queue.shutdown_checked().await.unwrap();
    assert!(!root.join("state/queue.json").exists());
    assert!(!root.join("state/queue.bak").exists());
}

#[tokio::test]
async fn a_shutdown_batch_keeps_completed_outputs_and_their_ownership_intact() {
    let root = common::directory("shutdown-owned-output");
    let queue = open(&root);
    queue.update_network(NetworkState::Unmetered);
    let done = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    let mut changes = queue.subscribe();
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            if queue
                .items()
                .iter()
                .any(|r| r.id == done && r.state == State::Done)
            {
                break;
            }
            changes.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    let owned = queue
        .items()
        .into_iter()
        .find(|r| r.id == done)
        .unwrap()
        .output
        .unwrap();
    assert!(owned.matches().unwrap());
    queue.update_network(NetworkState::Offline);
    queue.enqueue_group(entries(3), "Synthetic".into()).unwrap();
    queue.shutdown_checked().await.unwrap();
    let before = fs::read(root.join("state/queue.json")).unwrap();
    let reopened = open(&root);
    assert_eq!(fs::read(root.join("state/queue.json")).unwrap(), before);
    let rows = reopened.items();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows.iter().filter(|r| r.state == State::Paused).count(), 3);
    let completed = rows.iter().find(|r| r.id == done).unwrap();
    assert_eq!(completed.state, State::Done);
    let retained = completed.output.as_ref().unwrap();
    assert_eq!(retained.sha256, owned.sha256);
    assert_eq!(retained.identity, owned.identity);
    assert_eq!(retained.path, owned.path);
    assert_eq!(retained.bytes, owned.bytes);
    assert_eq!(retained.created_by_app, owned.created_by_app);
    assert!(retained.matches().unwrap());
    assert_eq!(fs::read_dir(root.join("outputs")).unwrap().count(), 1);
}
#[tokio::test]
async fn dropping_a_pending_shutdown_keeps_its_uncommitted_pauses_available_for_retry() {
    use std::{future::Future, task::Poll};
    let root = common::directory("shutdown-dropped");
    let queue = open(&root);
    let ids = queue
        .enqueue_group(entries(3), "Synthetic".into())
        .unwrap()
        .ids;
    let before = fs::read(root.join("state/queue.json")).unwrap();
    let mut changes = queue.subscribe();
    let mut closing = Box::pin(queue.shutdown_checked());
    // Poll once: Pause requests are sent, then the controller waits for workers.
    std::future::poll_fn(|context| {
        assert!(closing.as_mut().poll(context).is_pending());
        Poll::Ready(())
    })
    .await;
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            if queue.items().iter().all(|r| r.state == State::Paused) {
                break;
            }
            changes.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    assert_eq!(fs::read(root.join("state/queue.json")).unwrap(), before);
    drop(closing);
    queue.shutdown_checked().await.unwrap();
    assert_ne!(fs::read(root.join("state/queue.json")).unwrap(), before);
    assert!(open(&root).items().iter().all(|r| r.state == State::Paused));
    queue.resume(&ids[0]).unwrap();
    queue.cancel(&ids[0]).await.unwrap();
    queue.shutdown_checked().await.unwrap();
    assert_eq!(
        queue.items().iter().find(|r| r.id == ids[0]).unwrap().state,
        State::Canceled
    );
}
