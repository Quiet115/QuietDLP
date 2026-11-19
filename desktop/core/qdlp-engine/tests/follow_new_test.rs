use qdlp_core::{connectivity::NetworkState, media::Quality};
use qdlp_engine::queue::{GroupEntry, Queue};
use std::{fs, path::Path};
mod common;
fn queue(root: &Path) -> Queue {
    let queue = Queue::open(
        root.join("state"),
        root.join("outputs"),
        env!("CARGO_BIN_EXE_fake-engine").into(),
        1,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Offline);
    queue
}
fn entries(first: usize, count: usize) -> Vec<GroupEntry> {
    (first..first + count)
        .map(|n| GroupEntry {
            url: format!("https://fixture.invalid/new-{n}"),
            title: format!("Synthetic {n}"),
            quality: Quality::default(),
            processing: Default::default(),
        })
        .collect()
}
#[tokio::test]
async fn marking_all_followed_downloads_seen_includes_retired_scopes_and_preserves_manual_jobs() {
    let root = common::directory("follow-new-all");
    let queue = queue(&root);
    queue
        .enqueue_follow_group("active", entries(0, 1), "Active".into())
        .unwrap();
    queue
        .enqueue_follow_group("retired", entries(1, 2), "Former page".into())
        .unwrap();
    queue.enqueue_group(entries(3, 1), "Manual".into()).unwrap();
    queue.shutdown_checked().await.unwrap();
    let bytes = fs::read(root.join("state/queue.json")).unwrap();
    let sequence = queue.snapshot().sequence;
    fs::rename(root.join("state/queue.bak"), root.join("state/held-backup")).unwrap();
    fs::create_dir(root.join("state/queue.bak")).unwrap();
    assert_eq!(
        queue.mark_all_follow_seen().unwrap_err().to_string(),
        "history_save_failed"
    );
    assert_eq!(queue.snapshot().sequence, sequence);
    assert_eq!(fs::read(root.join("state/queue.json")).unwrap(), bytes);
    assert_eq!(queue.items().iter().filter(|item| item.fresh).count(), 3);
    fs::remove_dir(root.join("state/queue.bak")).unwrap();
    fs::rename(root.join("state/held-backup"), root.join("state/queue.bak")).unwrap();
    assert_eq!(queue.mark_all_follow_seen().unwrap(), 3);
    assert_eq!(queue.items().len(), 4);
    assert!(queue.items().iter().all(|item| !item.fresh));
    assert_eq!(queue.mark_all_follow_seen().unwrap(), 0);
    drop(queue);
    let reopened = crate::queue(&root);
    assert_eq!(reopened.items().len(), 4);
    assert!(reopened.items().iter().all(|item| !item.fresh));
    reopened.shutdown_checked().await.unwrap();
}
#[tokio::test]
async fn followed_admissions_stay_new_until_explicitly_seen_and_replay_never_marks_them_new_again()
{
    let root = common::directory("follow-new");
    let queue = queue(&root);
    let accepted = queue
        .enqueue_follow_group("page-one", entries(0, 2), "Synthetic".into())
        .unwrap();
    queue
        .enqueue_follow_group("page-two", entries(2, 1), "Other".into())
        .unwrap();
    queue.enqueue_group(entries(3, 1), "Manual".into()).unwrap();
    assert!(
        queue
            .items()
            .iter()
            .filter(|item| item.follow_id.as_deref() == Some("page-one"))
            .all(|item| item.fresh)
    );
    assert_eq!(queue.follow_new_entries().unwrap()["page-one"].len(), 2);
    assert!(
        !queue
            .items()
            .iter()
            .find(|item| item.follow_id.is_none())
            .unwrap()
            .fresh
    );
    fs::write(root.join("outputs/keep.txt"), b"synthetic preserved file").unwrap();
    assert_eq!(queue.mark_follow_seen("page-one").unwrap(), 2);
    assert!(
        queue
            .items()
            .iter()
            .filter(|item| item.follow_id.as_deref() == Some("page-one"))
            .all(|item| !item.fresh)
    );
    assert!(
        queue
            .items()
            .iter()
            .find(|item| item.follow_id.as_deref() == Some("page-two"))
            .unwrap()
            .fresh
    );
    let replay = queue
        .enqueue_follow_group("page-one", entries(0, 2), "Synthetic".into())
        .unwrap();
    assert_eq!(replay.ids, accepted.ids);
    assert_eq!(queue.items().len(), 4);
    assert!(
        queue
            .items()
            .iter()
            .filter(|item| item.follow_id.as_deref() == Some("page-one"))
            .all(|item| !item.fresh)
    );
    let mut legacy = serde_json::to_value(&queue.items()[0]).unwrap();
    legacy.as_object_mut().unwrap().remove("fresh");
    let legacy: qdlp_engine::queue::Download = serde_json::from_value(legacy).unwrap();
    assert!(!legacy.fresh);
    queue.shutdown_checked().await.unwrap();
    drop(queue);
    let reopened = crate::queue(&root);
    assert!(
        reopened
            .items()
            .iter()
            .filter(|item| item.follow_id.as_deref() == Some("page-one"))
            .all(|item| !item.fresh)
    );
    assert!(
        reopened
            .items()
            .iter()
            .find(|item| item.follow_id.as_deref() == Some("page-two"))
            .unwrap()
            .fresh
    );
    assert_eq!(
        fs::read(root.join("outputs/keep.txt")).unwrap(),
        b"synthetic preserved file"
    );
    reopened.shutdown_checked().await.unwrap();
}
#[tokio::test]
async fn a_failed_batch_of_seen_markers_keeps_memory_disk_and_notifications_unchanged_and_retries()
{
    let root = common::directory("follow-new-failure");
    let queue = queue(&root);
    queue
        .enqueue_follow_group("page", entries(0, 2), "Synthetic".into())
        .unwrap();
    queue.shutdown_checked().await.unwrap();
    let before = fs::read(root.join("state/queue.json")).unwrap();
    let sequence = queue.snapshot().sequence;
    let mut events = queue.subscribe();
    fs::rename(root.join("state/queue.bak"), root.join("state/held-backup")).unwrap();
    fs::create_dir(root.join("state/queue.bak")).unwrap();
    assert_eq!(
        queue.mark_follow_seen("page").unwrap_err().to_string(),
        "history_save_failed"
    );
    assert!(queue.items().iter().all(|item| item.fresh));
    assert_eq!(queue.snapshot().sequence, sequence);
    assert!(events.try_recv().is_err());
    assert_eq!(fs::read(root.join("state/queue.json")).unwrap(), before);
    fs::remove_dir(root.join("state/queue.bak")).unwrap();
    fs::rename(root.join("state/held-backup"), root.join("state/queue.bak")).unwrap();
    assert_eq!(queue.mark_follow_seen("page").unwrap(), 2);
    assert_eq!(queue.snapshot().sequence, sequence + 2);
    assert!(events.try_recv().is_ok());
    assert!(events.try_recv().is_ok());
    assert!(events.try_recv().is_err());
    let saved = fs::read(root.join("state/queue.json")).unwrap();
    let sequence = queue.snapshot().sequence;
    assert_eq!(queue.mark_follow_seen("page").unwrap(), 0);
    assert_eq!(queue.mark_follow_seen("unknown").unwrap(), 0);
    assert!(queue.mark_follow_seen("../../other").is_err());
    assert_eq!(queue.snapshot().sequence, sequence);
    assert_eq!(fs::read(root.join("state/queue.json")).unwrap(), saved);
    assert!(events.try_recv().is_err());
    assert!(queue.follow_new_entries().unwrap().is_empty());
}
