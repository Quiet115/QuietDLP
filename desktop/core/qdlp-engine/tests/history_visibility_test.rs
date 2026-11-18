use qdlp_core::{connectivity::NetworkState, media::Quality};
use qdlp_engine::queue::{Queue, State};
use std::{fs, path::PathBuf, time::Duration};
mod common;
fn open(root: &std::path::Path) -> Queue {
    Queue::open(
        root.join("state"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap()
}
async fn finished(queue: &Queue) -> String {
    let mut events = queue.subscribe();
    let id = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    tokio::time::timeout(Duration::from_secs(10), async {
        while !queue
            .items()
            .iter()
            .any(|row| row.id == id && matches!(row.state, State::Done | State::Failed))
        {
            events.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    queue.shutdown().await;
    assert_eq!(queue.items()[0].state, State::Done);
    id
}
#[tokio::test]
async fn hiding_and_restoring_history_persist_without_removing_outputs_or_ownership_records() {
    let root = common::directory("history-hide");
    let queue = open(&root);
    let id = finished(&queue).await;
    let output = queue.items()[0].output.clone().unwrap();
    let mut legacy = serde_json::to_value(&queue.items()[0]).unwrap();
    legacy.as_object_mut().unwrap().remove("history_hidden");
    let legacy: qdlp_engine::queue::Download = serde_json::from_value(legacy).unwrap();
    assert!(!legacy.history_hidden);
    let bytes = fs::read(&output.path).unwrap();
    let mut events = queue.subscribe();
    queue.set_history_hidden(&id, true).unwrap();
    let event = events.try_recv().unwrap();
    assert_eq!(event.item.id, id);
    assert!(event.item.history_hidden);
    assert!(queue.items()[0].history_hidden);
    assert_eq!(
        queue
            .find_duplicate(
                "https://fixture.invalid/trim",
                qdlp_core::media::Kind::Video
            )
            .unwrap()
            .unwrap()
            .id,
        id
    );
    assert_eq!(
        queue.items()[0].output.as_ref().unwrap().sha256,
        output.sha256
    );
    assert_eq!(fs::read(&output.path).unwrap(), bytes);
    assert!(output.strong_matches().unwrap());
    let reopened = open(&root);
    assert!(reopened.items()[0].history_hidden);
    reopened.set_history_hidden(&id, false).unwrap();
    assert!(!open(&root).items()[0].history_hidden);
    assert_eq!(fs::read(output.path).unwrap(), bytes);
}
#[tokio::test]
async fn a_visibility_save_failure_preserves_disk_memory_and_events_and_retries_atomically() {
    let root = common::directory("history-hide-failure");
    let queue = open(&root);
    let id = finished(&queue).await;
    let path = root.join("state/queue.json");
    let before = fs::read(&path).unwrap();
    let sequence = queue.snapshot().sequence;
    fs::rename(
        root.join("state/queue.bak"),
        root.join("state/queue.saved-backup"),
    )
    .unwrap();
    fs::create_dir(root.join("state/queue.bak")).unwrap();
    let mut events = queue.subscribe();
    assert!(queue.set_history_hidden(&id, true).is_err());
    assert!(!queue.items()[0].history_hidden);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(queue.snapshot().sequence, sequence);
    assert!(events.try_recv().is_err());
    fs::remove_dir(root.join("state/queue.bak")).unwrap();
    queue.set_history_hidden(&id, true).unwrap();
    assert!(open(&root).items()[0].history_hidden);
    let saved = fs::read(&path).unwrap();
    let sequence = queue.snapshot().sequence;
    queue.set_history_hidden(&id, true).unwrap();
    assert_eq!(queue.snapshot().sequence, sequence);
    assert_eq!(fs::read(path).unwrap(), saved);
}
#[tokio::test]
async fn active_or_paused_jobs_cannot_be_hidden_and_unknown_ids_do_not_write_state() {
    let root = common::directory("history-hide-active");
    let queue = open(&root);
    queue.configure_network(true, NetworkState::Offline);
    let id = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    assert!(queue.set_history_hidden(&id, true).is_err());
    assert!(queue.set_history_hidden("unknown", true).is_err());
    queue.shutdown().await;
    assert_eq!(queue.items()[0].state, State::Paused);
    let before = fs::read(root.join("state/queue.json")).unwrap();
    assert!(queue.set_history_hidden(&id, true).is_err());
    assert_eq!(fs::read(root.join("state/queue.json")).unwrap(), before);
}

#[tokio::test]
async fn explicitly_retrying_a_hidden_cancelled_job_restores_its_history_visibility() {
    let root = common::directory("history-hidden-retry");
    let queue = open(&root);
    queue.configure_network(true, NetworkState::Offline);
    let id = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    queue.shutdown().await;
    queue.cancel(&id).await.unwrap();
    assert_eq!(queue.items()[0].state, State::Canceled);
    queue.set_history_hidden(&id, true).unwrap();
    assert!(queue.items()[0].history_hidden);
    let mut events = queue.subscribe();
    queue.update_network(NetworkState::Unmetered);
    queue.resume(&id).unwrap();
    assert!(!queue.items()[0].history_hidden);
    tokio::time::timeout(Duration::from_secs(10), async {
        while !queue
            .items()
            .iter()
            .any(|row| row.id == id && matches!(row.state, State::Done | State::Failed))
        {
            events.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    queue.shutdown().await;
    assert_eq!(queue.items()[0].state, State::Done);
    assert!(!open(&root).items()[0].history_hidden);
}
