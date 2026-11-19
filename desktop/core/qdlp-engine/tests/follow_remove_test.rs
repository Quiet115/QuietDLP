use qdlp_core::{
    connectivity::NetworkState,
    follow::{FollowEngine, FollowedPage},
    media::Quality,
    selection::PlaylistEntry,
    settings::Settings,
};
use qdlp_engine::{
    follow_scheduler::FollowScheduler, following::FollowStore, probe::ProbeService, queue::Queue,
};
use std::{
    fs,
    path::Path,
    sync::{Arc, Barrier},
    time::Duration,
};
mod common;
fn page(id: &str, url: &str) -> FollowedPage {
    FollowedPage {
        id: id.into(),
        url: url.into(),
        title: "Synthetic".into(),
        thumbnail: None,
        engine: FollowEngine::YtDlp,
        quality: Quality::default(),
        auto: true,
        days: 1.0,
        last_check: 0,
        last_error: None,
        counter: 0,
        pending: vec![],
    }
}
fn queue(root: &Path) -> Queue {
    let queue = Queue::open(
        root.join("queue"),
        root.join("outputs"),
        env!("CARGO_BIN_EXE_fake-engine").into(),
        1,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Offline);
    queue
}
fn entry(n: usize) -> PlaylistEntry {
    PlaylistEntry {
        url: format!("https://fixture.invalid/item-{n}"),
        title: format!("Synthetic {n}"),
        thumbnail: None,
    }
}
#[test]
fn earlier_books_open_without_retired_ids_and_a_retired_active_identity_is_rejected_without_rewriting()
 {
    let root = common::directory("follow-remove-compatibility");
    let disk = qdlp_engine::storage::AtomicStore::new(&root, "follows").unwrap();
    disk.save(&serde_json::json!({"records":[]})).unwrap();
    let store = FollowStore::open(&root).unwrap();
    store
        .add(page("page", "https://fixture.invalid/channel"), &[])
        .unwrap();
    drop(store);
    let mut book = disk.load::<serde_json::Value>().unwrap().unwrap().value;
    book["retired"] = serde_json::json!(["page"]);
    disk.save(&book).unwrap();
    // Do not let recovery from a valid backup mask the invalid principal.
    fs::rename(root.join("follows.bak"), root.join("held-backup")).unwrap();
    let bytes = fs::read(root.join("follows.json")).unwrap();
    assert!(FollowStore::open(&root).is_err());
    assert_eq!(fs::read(root.join("follows.json")).unwrap(), bytes);
}
#[tokio::test]
async fn removal_is_durable_keeps_accepted_work_and_never_reuses_a_retired_receipt_scope() {
    let root = common::directory("follow-remove");
    let store = FollowStore::open(&root.join("state")).unwrap();
    let queue = queue(&root);
    let original = page("original", "https://fixture.invalid/one-entry");
    store.add(original.clone(), &[]).unwrap();
    store
        .discover("original", &[entry(1), entry(2)], 100)
        .unwrap();
    let accepted = store
        .deliver_selected("original", &[entry(1).url], &queue, &Settings::default())
        .unwrap();
    let queue_bytes = fs::read(root.join("queue/queue.json")).unwrap();
    fs::write(root.join("outputs/keep.txt"), b"synthetic preserved output").unwrap();
    let mut changes = store.subscribe_changes();
    store.remove("original").unwrap();
    assert!(changes.has_changed().unwrap());
    changes.borrow_and_update();
    assert!(store.snapshot().unwrap().is_empty());
    assert_eq!(
        fs::read(root.join("queue/queue.json")).unwrap(),
        queue_bytes
    );
    assert!(store.remove("original").is_err());
    assert!(!changes.has_changed().unwrap());
    drop(store);
    let store = FollowStore::open(&root.join("state")).unwrap();
    assert_eq!(
        store.add(original.clone(), &[]).unwrap_err().to_string(),
        "follow_id_retired"
    );
    let probes = ProbeService::open(
        env!("CARGO_BIN_EXE_fake-engine").into(),
        root.join("probe-work"),
    )
    .unwrap();
    assert_eq!(
        store
            .subscribe_with_probe(original, 200, &probes, None)
            .await
            .unwrap_err()
            .to_string(),
        "follow_id_retired"
    );
    assert!(!probes.busy());
    store
        .add(
            page("replacement", "https://fixture.invalid/one-entry"),
            &[],
        )
        .unwrap();
    store.discover("replacement", &[entry(1)], 200).unwrap();
    let replacement = store
        .deliver_pending("replacement", &queue, &Settings::default())
        .unwrap();
    assert_ne!(accepted.ids, replacement.ids);
    assert_eq!(queue.items().len(), 2);
    assert_eq!(
        fs::read(root.join("outputs/keep.txt")).unwrap(),
        b"synthetic preserved output"
    );
    assert_eq!(
        store
            .deliver_pending("original", &queue, &Settings::default())
            .unwrap_err()
            .to_string(),
        "follow_not_found"
    );
    queue.shutdown_checked().await.unwrap();
}
#[test]
fn a_failed_removal_preserves_pending_bytes_notifications_and_allows_a_safe_retry() {
    let root = common::directory("follow-remove-failure");
    let store = FollowStore::open(&root).unwrap();
    store
        .add(page("page", "https://fixture.invalid/one-entry"), &[])
        .unwrap();
    store.discover("page", &[entry(1)], 100).unwrap();
    let before = store.get("page").unwrap();
    let bytes = fs::read(root.join("follows.json")).unwrap();
    let changes = store.subscribe_changes();
    fs::rename(root.join("follows.bak"), root.join("held-backup")).unwrap();
    fs::create_dir(root.join("follows.bak")).unwrap();
    assert!(store.remove("page").is_err());
    assert_eq!(store.get("page").unwrap(), before);
    assert_eq!(fs::read(root.join("follows.json")).unwrap(), bytes);
    assert!(!changes.has_changed().unwrap());
    fs::remove_dir(root.join("follows.bak")).unwrap();
    fs::rename(root.join("held-backup"), root.join("follows.bak")).unwrap();
    store.remove("page").unwrap();
    assert!(
        FollowStore::open(&root)
            .unwrap()
            .snapshot()
            .unwrap()
            .is_empty()
    );
}
#[tokio::test]
async fn removing_an_inflight_check_cancels_its_process_and_does_not_stop_other_pages() {
    let root = common::directory("follow-remove-check");
    let store = Arc::new(FollowStore::open(&root.join("state")).unwrap());
    let queue = queue(&root);
    store
        .add(page("remove", "https://fixture.invalid/wait"), &[])
        .unwrap();
    store
        .add(page("keep", "https://fixture.invalid/one-entry"), &[])
        .unwrap();
    let probes = ProbeService::open(
        env!("CARGO_BIN_EXE_fake-engine").into(),
        root.join("probe-work"),
    )
    .unwrap();
    let scheduler = FollowScheduler::new(store.clone(), probes.clone(), queue.clone());
    let task = tokio::spawn(async move {
        scheduler
            .tick(86_400_000, &Settings::default(), NetworkState::Unmetered)
            .await
    });
    tokio::time::timeout(Duration::from_secs(5), async {
        while !probes.busy() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
    store.remove("remove").unwrap();
    let report = tokio::time::timeout(Duration::from_secs(5), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(report.accepted, 1);
    assert!(report.failures.is_empty());
    assert!(!probes.busy());
    assert_eq!(queue.items().len(), 1);
    assert_eq!(queue.items()[0].follow_id.as_deref(), Some("keep"));
    assert_eq!(store.snapshot().unwrap().len(), 1);
    assert_eq!(store.get("keep").unwrap().page.counter, 1);
    queue.shutdown_checked().await.unwrap();
}
#[tokio::test]
async fn concurrent_removal_and_delivery_cannot_admit_more_work_after_removal_returns() {
    let root = common::directory("follow-remove-race");
    let store = Arc::new(FollowStore::open(&root.join("state")).unwrap());
    let queue = queue(&root);
    for n in 0..24 {
        let id = format!("page-{n}");
        store
            .add(page(&id, "https://fixture.invalid/channel"), &[])
            .unwrap();
        store.discover(&id, &[entry(n)], 100).unwrap();
        let barrier = Arc::new(Barrier::new(2));
        let store_task = store.clone();
        let queue_task = queue.clone();
        let id_task = id.clone();
        let task_barrier = barrier.clone();
        let runtime = tokio::runtime::Handle::current();
        let task = std::thread::spawn(move || {
            let _runtime = runtime.enter();
            task_barrier.wait();
            store_task.deliver_pending(&id_task, &queue_task, &Settings::default())
        });
        barrier.wait();
        if n == 0 {
            // Exercise the admission-winning branch deterministically as well.
            assert_eq!(task.join().unwrap().unwrap().ids.len(), 1);
            store.remove(&id).unwrap();
            assert!(store.get(&id).is_err());
            continue;
        }
        store.remove(&id).unwrap();
        let count = queue.items().len();
        if let Err(error) = task.join().unwrap() {
            assert_eq!(error.to_string(), "follow_not_found");
        }
        assert_eq!(queue.items().len(), count);
        assert!(store.get(&id).is_err());
    }
    queue.shutdown_checked().await.unwrap();
}
