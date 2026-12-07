use qdlp_core::{
    connectivity::NetworkState,
    follow::{FollowEngine, FollowedPage},
    media::Quality,
    settings::Settings,
};
use qdlp_engine::{
    follow_scheduler::FollowScheduler, following::FollowStore, probe::ProbeService, queue::Queue,
};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
mod common;
fn page(id: &str, url: &str, last: i64, auto: bool) -> FollowedPage {
    FollowedPage {
        id: id.into(),
        url: url.into(),
        title: "Synthetic".into(),
        thumbnail: None,
        engine: FollowEngine::YtDlp,
        quality: Quality::default(),
        auto,
        days: 1.0,
        last_check: last,
        last_error: None,
        counter: 0,
        pending: vec![],
    }
}
fn fixture(root: &Path) -> (Arc<FollowStore>, ProbeService, Queue, FollowScheduler) {
    let store = Arc::new(FollowStore::open(&root.join("state")).unwrap());
    let probes = ProbeService::open(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")).into(),
        root.join("probe-work"),
    )
    .unwrap();
    let queue = Queue::open(
        root.join("queue"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        2,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Offline);
    let scheduler = FollowScheduler::new(store.clone(), probes.clone(), queue.clone());
    (store, probes, queue, scheduler)
}
#[tokio::test]
async fn only_due_pages_are_checked_and_manual_pages_keep_new_entries_pending() {
    let root = common::directory("follow-scheduler-due");
    let (store, probes, queue, scheduler) = fixture(&root);
    store
        .add(
            page("due", "https://fixture.invalid/one-entry", 0, false),
            &[],
        )
        .unwrap();
    store
        .add(
            page("later", "https://fixture.invalid/wait", 86_400_001, false),
            &[],
        )
        .unwrap();
    let report = scheduler
        .tick(86_400_000, &Settings::default(), NetworkState::Unmetered)
        .await
        .unwrap();
    assert_eq!(report.checked, 1);
    assert_eq!(report.accepted, 0);
    assert!(report.failures.is_empty());
    assert!(report.blocked.is_none());
    let records = store.snapshot().unwrap();
    assert_eq!(records[0].page.pending.len(), 1);
    assert_eq!(records[0].page.last_check, 86_400_000);
    assert_eq!(records[0].seen_count, 0);
    assert_eq!(records[1].page.last_check, 86_400_001);
    assert!(records[1].page.pending.is_empty());
    assert!(queue.items().is_empty());
    assert!(!probes.busy());
    let again = scheduler
        .tick(86_400_000, &Settings::default(), NetworkState::Unmetered)
        .await
        .unwrap();
    assert_eq!(again.checked, 0);
    assert_eq!(again.accepted, 0);
    queue.shutdown().await;
}

#[tokio::test]
async fn one_failed_page_does_not_prevent_another_auto_page_from_reaching_the_queue() {
    let root = common::directory("follow-scheduler-continue");
    let (store, _, queue, scheduler) = fixture(&root);
    store
        .add(page("broken", "https://fixture.invalid/fail", 0, true), &[])
        .unwrap();
    store
        .add(
            page("healthy", "https://fixture.invalid/one-entry", 0, true),
            &[],
        )
        .unwrap();
    let report = scheduler
        .tick(86_400_000, &Settings::default(), NetworkState::Unmetered)
        .await
        .unwrap();
    assert_eq!(report.checked, 2);
    assert_eq!(report.accepted, 1);
    assert_eq!(report.failures.len(), 1);
    assert_eq!(report.failures[0].page_id, "broken");
    assert_eq!(report.failures[0].key, "errNetwork");
    assert_eq!(queue.items().len(), 1);
    assert_eq!(queue.items()[0].follow_id.as_deref(), Some("healthy"));
    let records = store.snapshot().unwrap();
    assert_eq!(records[0].page.last_error.as_deref(), Some("errNetwork"));
    assert_eq!(records[1].seen_count, 1);
    assert_eq!(records[1].page.counter, 1);
    assert!(records[1].page.pending.is_empty());
    queue.shutdown().await;
}

#[tokio::test]
async fn a_failed_automatic_photo_delivery_waits_for_the_next_page_check() {
    let root = common::directory("follow-scheduler-photo-retry");
    let (store, _, queue, _) = fixture(&root);
    let fake = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    let engine = root.join("yt-dlp.exe");
    std::fs::copy(fake, &engine).unwrap();
    std::fs::copy(fake, root.join("gallery-dl.exe")).unwrap();
    let probes = ProbeService::open(engine, root.join("gallery-probe-work")).unwrap();
    let scheduler = FollowScheduler::new(store.clone(), probes.clone(), queue.clone());
    let mut gallery = page(
        "gallery",
        "https://fixture.invalid/photo-post-incomplete",
        0,
        true,
    );
    gallery.engine = FollowEngine::Gallery;
    store.add(gallery, &[]).unwrap();
    let proxy = "http://127.0.0.1:3001";
    store
        .check_with_probe("gallery", 1000, &probes, Some(proxy))
        .await
        .unwrap();

    let settings = Settings::default();
    let mut attempts = 0;
    for now in [1001, 6001, 11_001] {
        let report = scheduler
            .tick(now, &settings, NetworkState::Unmetered)
            .await
            .unwrap();
        assert_eq!(report.checked, 0);
        assert_eq!(report.accepted, 0);
        attempts += report
            .failures
            .iter()
            .filter(|failure| failure.key == "gallery_no_photos")
            .count();
    }
    assert_eq!(attempts, 1);
    assert_eq!(store.get("gallery").unwrap().page.pending.len(), 2);
    assert!(queue.items().is_empty());

    let settings = settings
        .updated(&serde_json::json!({"win_proxy":proxy}))
        .unwrap();
    let report = scheduler
        .tick(86_401_000, &settings, NetworkState::Unmetered)
        .await
        .unwrap();
    assert_eq!(report.checked, 1);
    assert_eq!(report.accepted, 2);
    assert!(report.failures.is_empty());
    assert!(store.get("gallery").unwrap().page.pending.is_empty());
    queue.shutdown().await;
}

#[tokio::test]
async fn automatic_mixed_delivery_admits_videos_and_identified_photos_once() {
    let root = common::directory("follow-scheduler-mixed");
    let (store, _, queue, _) = fixture(&root);
    let fake = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    let engine = root.join("yt-dlp.exe");
    std::fs::copy(fake, &engine).unwrap();
    std::fs::copy(fake, root.join("gallery-dl.exe")).unwrap();
    let probes = ProbeService::open(engine, root.join("gallery-probe-work")).unwrap();
    let mut mixed = page(
        "mixed",
        "https://fixture.invalid/photo-post-mixed-automatic",
        0,
        true,
    );
    mixed.engine = FollowEngine::Mixed;
    store.add(mixed, &[]).unwrap();
    let settings = Settings::default()
        .updated(&serde_json::json!({"win_proxy":"http://127.0.0.1:3001"}))
        .unwrap();
    let scheduler = FollowScheduler::new(store.clone(), probes, queue.clone());
    let first = scheduler
        .tick(86_400_000, &settings, NetworkState::Unmetered)
        .await
        .unwrap();
    assert_eq!(first.checked, 1);
    assert_eq!(first.accepted, 3);
    assert!(first.failures.is_empty());
    let rows = queue.items();
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows.iter()
            .filter(|row| row.quality.kind == qdlp_core::media::Kind::Photo)
            .count(),
        2
    );
    assert!(
        rows.iter()
            .all(|row| row.follow_id.as_deref() == Some("mixed"))
    );
    assert!(store.get("mixed").unwrap().page.pending.is_empty());

    let again = scheduler
        .tick(172_800_000, &settings, NetworkState::Unmetered)
        .await
        .unwrap();
    assert_eq!(again.checked, 1);
    assert_eq!(again.accepted, 0);
    assert!(again.failures.is_empty());
    assert_eq!(queue.items().len(), 3);
    assert_eq!(store.get("mixed").unwrap().page.counter, 3);
    queue.shutdown().await;
}

#[tokio::test]
async fn automatic_photo_delivery_does_not_report_a_removed_photo_as_accepted() {
    let root = common::directory("follow-scheduler-removed-photo");
    let (store, _, queue, _) = fixture(&root);
    let fake = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    let engine = root.join("yt-dlp.exe");
    std::fs::copy(fake, &engine).unwrap();
    std::fs::copy(fake, root.join("gallery-dl.exe")).unwrap();
    let probes = ProbeService::open(engine, root.join("gallery-probe-work")).unwrap();
    let mut gallery = page(
        "gallery",
        "https://fixture.invalid/photo-post-refresh",
        0,
        true,
    );
    gallery.engine = FollowEngine::Gallery;
    store.add(gallery, &[]).unwrap();
    store
        .check_with_probe("gallery", 1000, &probes, Some("http://127.0.0.1:3001"))
        .await
        .unwrap();
    let scheduler = FollowScheduler::new(store.clone(), probes, queue.clone());
    let report = scheduler
        .tick(1001, &Settings::default(), NetworkState::Unmetered)
        .await
        .unwrap();
    assert_eq!(report.checked, 0);
    assert!(report.failures.is_empty());
    assert_eq!(queue.items().len(), 2);
    assert_eq!(report.accepted, 1);
    assert!(store.get("gallery").unwrap().page.pending.is_empty());
    queue.shutdown().await;
}

#[tokio::test]
async fn a_background_controller_wakes_when_a_subscription_is_added_and_stops_on_request() {
    use std::time::Duration;
    use tokio::sync::watch;
    let root = common::directory("follow-scheduler-wake");
    let (store, probes, queue, scheduler) = fixture(&root);
    let (_settings_sender, settings) = watch::channel(Settings::default());
    let (_network_sender, network) = watch::channel(NetworkState::Unmetered);
    let (stop_sender, stop) = watch::channel(false);
    let task = tokio::spawn(async move { scheduler.run(settings, network, stop).await });
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(!probes.busy());
    assert!(store.snapshot().unwrap().is_empty());
    store
        .add(
            page("new", "https://fixture.invalid/one-entry", 0, false),
            &[],
        )
        .unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if store.snapshot().unwrap()[0].page.last_check > 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(store.snapshot().unwrap()[0].page.pending.len(), 1);
    assert_eq!(store.snapshot().unwrap()[0].seen_count, 0);
    assert!(queue.items().is_empty());
    stop_sender.send(true).unwrap();
    tokio::time::timeout(Duration::from_secs(5), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(!probes.busy());
    queue.shutdown().await;
}

#[tokio::test]
async fn overlapping_checks_are_rejected_without_advancing_or_acknowledging_pages() {
    use std::time::Duration;
    let root = common::directory("follow-scheduler-overlap");
    let (store, probes, queue, scheduler) = fixture(&root);
    let scheduler = Arc::new(scheduler);
    store
        .add(page("slow", "https://fixture.invalid/wait", 0, true), &[])
        .unwrap();
    let before = store.snapshot().unwrap();
    let running = scheduler.clone();
    let task = tokio::spawn(async move {
        running
            .tick(86_400_000, &Settings::default(), NetworkState::Unmetered)
            .await
    });
    tokio::time::timeout(Duration::from_secs(5), async {
        while !probes.busy() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    let overlap = scheduler
        .tick(86_400_000, &Settings::default(), NetworkState::Unmetered)
        .await
        .unwrap_err();
    assert_eq!(overlap.to_string(), "follow_scheduler_busy");
    assert_eq!(store.snapshot().unwrap(), before);
    assert!(queue.items().is_empty());
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert!(!probes.busy());
    let after = scheduler
        .tick(86_400_000, &Settings::default(), NetworkState::Offline)
        .await
        .unwrap();
    assert_eq!(after.blocked, Some("waiting_connection"));
    queue.shutdown().await;
}

#[tokio::test]
async fn enabling_automatic_delivery_wakes_the_controller_before_the_next_check_is_due() {
    use std::time::Duration;
    use tokio::sync::watch;
    let root = common::directory("follow-option-auto-wake");
    let (store, probes, queue, scheduler) = fixture(&root);
    store
        .add(
            page("manual", "https://fixture.invalid/wait", i64::MAX, false),
            &[],
        )
        .unwrap();
    store
        .discover(
            "manual",
            &[qdlp_core::selection::PlaylistEntry {
                url: "https://fixture.invalid/pending".into(),
                title: "Pending".into(),
                thumbnail: None,
            }],
            1000,
        )
        .unwrap();
    let mut reports = scheduler.subscribe_reports();
    let mut changes = store.subscribe_changes();
    let (_settings_sender, settings) = watch::channel(Settings::default());
    let (_network_sender, network) = watch::channel(NetworkState::Unmetered);
    let (stop_sender, stop) = watch::channel(false);
    let task = tokio::spawn(scheduler.run(settings, network, stop));
    tokio::time::timeout(Duration::from_secs(5), reports.changed())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(reports.borrow().checked, 0);
    assert!(queue.items().is_empty());
    store.set_automatic("manual", true).unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while store.get("manual").unwrap().page.counter != 1 {
            changes.changed().await.unwrap();
        }
    })
    .await
    .unwrap();
    let saved = store.get("manual").unwrap();
    assert!(saved.page.pending.is_empty());
    assert_eq!(saved.seen_count, 1);
    assert_eq!(saved.page.last_check, i64::MAX);
    assert_eq!(queue.items().len(), 1);
    assert_eq!(queue.items()[0].follow_id.as_deref(), Some("manual"));
    assert!(!probes.busy());
    stop_sender.send(true).unwrap();
    task.await.unwrap().unwrap();
    queue.shutdown_checked().await.unwrap();
    assert_eq!(
        FollowStore::open(&root.join("state"))
            .unwrap()
            .get("manual")
            .unwrap(),
        saved
    );
}

#[tokio::test]
async fn blocked_networks_preserve_pending_work_and_explicit_metered_permission_allows_it() {
    let root = common::directory("follow-scheduler-network");
    let (store, probes, queue, scheduler) = fixture(&root);
    store
        .add(
            page("new", "https://fixture.invalid/one-entry", 0, true),
            &[],
        )
        .unwrap();
    let before = store.snapshot().unwrap();
    let bytes = std::fs::read(root.join("state/follows.json")).unwrap();
    for (network, key) in [
        (NetworkState::Unknown, "network_status_unknown"),
        (NetworkState::Offline, "waiting_connection"),
        (NetworkState::Metered, "waiting_unmetered"),
        (NetworkState::CostUnknown, "network_cost_unknown"),
    ] {
        let report = scheduler
            .tick(86_400_000, &Settings::default(), network)
            .await
            .unwrap();
        assert_eq!(report.blocked, Some(key));
        assert_eq!(report.checked, 0);
        assert_eq!(report.accepted, 0);
        assert!(report.failures.is_empty());
        assert_eq!(store.snapshot().unwrap(), before);
        assert_eq!(
            std::fs::read(root.join("state/follows.json")).unwrap(),
            bytes
        );
        assert!(!probes.busy());
        assert!(queue.items().is_empty());
    }
    let settings: Settings =
        serde_json::from_value(serde_json::json!({"win_metered":false})).unwrap();
    let report = scheduler
        .tick(86_400_000, &settings, NetworkState::Metered)
        .await
        .unwrap();
    assert!(report.blocked.is_none());
    assert_eq!(report.checked, 1);
    assert_eq!(report.accepted, 1);
    assert!(report.failures.is_empty());
    assert_eq!(queue.items().len(), 1);
    assert_eq!(store.get("new").unwrap().page.counter, 1);
    queue.shutdown().await;
}

#[tokio::test]
async fn shortening_the_interval_rechecks_a_now_due_page_without_restarting_the_controller() {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use tokio::sync::watch;
    let root = common::directory("follow-option-interval-wake");
    let (store, probes, queue, scheduler) = fixture(&root);
    let last = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap()
        - 2 * 86_400_000;
    let mut subscription = page("later", "https://fixture.invalid/one-entry", last, false);
    subscription.days = 3650.0;
    store.add(subscription, &[]).unwrap();
    let mut reports = scheduler.subscribe_reports();
    let mut changes = store.subscribe_changes();
    let (_settings_sender, settings) = watch::channel(Settings::default());
    let (_network_sender, network) = watch::channel(NetworkState::Unmetered);
    let (stop_sender, stop) = watch::channel(false);
    let task = tokio::spawn(scheduler.run(settings, network, stop));
    tokio::time::timeout(Duration::from_secs(5), reports.changed())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(reports.borrow().checked, 0);
    assert_eq!(store.get("later").unwrap().page.last_check, last);
    store.set_interval("later", 1.0).unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while store.get("later").unwrap().page.last_check == last {
            changes.changed().await.unwrap();
        }
    })
    .await
    .unwrap();
    let saved = store.get("later").unwrap();
    assert_eq!(saved.page.days, 1.0);
    assert_eq!(saved.page.pending.len(), 1);
    assert_eq!(saved.seen_count, 0);
    assert_eq!(saved.page.counter, 0);
    assert!(queue.items().is_empty());
    assert!(!probes.busy());
    stop_sender.send(true).unwrap();
    task.await.unwrap().unwrap();
    queue.shutdown_checked().await.unwrap();
    assert_eq!(
        FollowStore::open(&root.join("state"))
            .unwrap()
            .get("later")
            .unwrap(),
        saved
    );
}

#[tokio::test]
async fn live_network_and_settings_changes_cancel_and_resume_without_acknowledging_an_interrupted_check()
 {
    use std::time::Duration;
    use tokio::sync::watch;
    let root = common::directory("follow-scheduler-live-policy");
    let (store, probes, queue, scheduler) = fixture(&root);
    store
        .add(page("slow", "https://fixture.invalid/wait", 0, true), &[])
        .unwrap();
    let before = store.snapshot().unwrap();
    let bytes = std::fs::read(root.join("state/follows.json")).unwrap();
    let (settings_sender, settings) = watch::channel(Settings::default());
    let (network_sender, network) = watch::channel(NetworkState::Unmetered);
    let (stop_sender, stop) = watch::channel(false);
    let task = tokio::spawn(async move { scheduler.run(settings, network, stop).await });
    tokio::time::timeout(Duration::from_secs(5), async {
        while !probes.busy() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    network_sender.send(NetworkState::Metered).unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while probes.busy() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    tokio::time::sleep(Duration::from_millis(80)).await;
    assert!(!probes.busy());
    assert_eq!(store.snapshot().unwrap(), before);
    assert_eq!(
        std::fs::read(root.join("state/follows.json")).unwrap(),
        bytes
    );
    assert!(queue.items().is_empty());
    settings_sender
        .send(serde_json::from_value(serde_json::json!({"win_metered":false})).unwrap())
        .unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while !probes.busy() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    stop_sender.send(true).unwrap();
    tokio::time::timeout(Duration::from_secs(5), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(!probes.busy());
    assert_eq!(store.snapshot().unwrap(), before);
    assert_eq!(
        std::fs::read(root.join("state/follows.json")).unwrap(),
        bytes
    );
    assert!(queue.items().is_empty());
    tokio::time::sleep(Duration::from_millis(100)).await;
    let reopened = ProbeService::open(
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        root.join("probe-work"),
    )
    .unwrap();
    assert!(!reopened.cleanup_pending());
    assert!(
        reopened
            .inspect(
                "https://fixture.invalid/one-entry",
                qdlp_engine::probe::ProbeMode::Follow
            )
            .await
            .is_ok()
    );
    queue.shutdown().await;
}

#[tokio::test]
async fn a_failed_confirmation_is_retried_before_the_next_check_without_duplicate_downloads() {
    let root = common::directory("follow-scheduler-reconcile");
    let (store, probes, queue, scheduler) = fixture(&root);
    store
        .add(
            page("auto", "https://fixture.invalid/wait", 1000, true),
            &[],
        )
        .unwrap();
    store
        .discover(
            "auto",
            &[qdlp_core::selection::PlaylistEntry {
                url: "https://fixture.invalid/pending".into(),
                title: "Pending".into(),
                thumbnail: None,
            }],
            1000,
        )
        .unwrap();
    std::fs::rename(
        root.join("state/follows.bak"),
        root.join("state/held-backup"),
    )
    .unwrap();
    std::fs::create_dir(root.join("state/follows.bak")).unwrap();
    let failed = scheduler
        .tick(1000, &Settings::default(), NetworkState::Unmetered)
        .await
        .unwrap();
    assert_eq!(failed.checked, 0);
    assert_eq!(failed.accepted, 1);
    assert_eq!(failed.failures.len(), 1);
    assert_eq!(failed.failures[0].key, "follow_ack_pending");
    assert_eq!(store.get("auto").unwrap().page.pending.len(), 1);
    assert_eq!(store.get("auto").unwrap().page.counter, 0);
    let items = queue.items();
    let sequence = queue.snapshot().sequence;
    std::fs::remove_dir(root.join("state/follows.bak")).unwrap();
    std::fs::rename(
        root.join("state/held-backup"),
        root.join("state/follows.bak"),
    )
    .unwrap();
    let retried = scheduler
        .tick(1001, &Settings::default(), NetworkState::Unmetered)
        .await
        .unwrap();
    assert_eq!(retried.checked, 0);
    assert_eq!(retried.accepted, 1);
    assert!(retried.failures.is_empty());
    assert_eq!(queue.items()[0].id, items[0].id);
    assert_eq!(queue.items().len(), 1);
    assert_eq!(queue.snapshot().sequence, sequence);
    assert_eq!(store.get("auto").unwrap().page.counter, 1);
    assert!(store.get("auto").unwrap().page.pending.is_empty());
    assert!(!probes.busy());
    queue.shutdown().await;
}

#[tokio::test]
async fn more_than_five_hundred_pending_entries_are_retained_and_admitted_in_bounded_batches() {
    let root = common::directory("follow-scheduler-large");
    let (store, probes, queue, scheduler) = fixture(&root);
    store
        .add(
            page("large", "https://fixture.invalid/wait", 1000, true),
            &[],
        )
        .unwrap();
    let entries = (0..1001)
        .map(|n| qdlp_core::selection::PlaylistEntry {
            url: format!("https://fixture.invalid/pending-{n}"),
            title: format!("Item {n}"),
            thumbnail: None,
        })
        .collect::<Vec<_>>();
    let initial = store.discover("large", &entries, 1000).unwrap();
    assert_eq!(initial.page.pending.len(), 1001);
    assert!(initial.overflow);
    let first = scheduler
        .tick(1000, &Settings::default(), NetworkState::Unmetered)
        .await
        .unwrap();
    assert_eq!(first.checked, 0);
    assert_eq!(first.accepted, 1000);
    assert!(first.failures.is_empty());
    let remaining = store.get("large").unwrap();
    assert_eq!(remaining.page.pending, entries[1000..]);
    assert_eq!(remaining.page.counter, 1000);
    assert_eq!(queue.items().len(), 1000);
    assert_eq!(
        FollowStore::open(&root.join("state"))
            .unwrap()
            .get("large")
            .unwrap(),
        remaining
    );
    let second = scheduler
        .tick(1001, &Settings::default(), NetworkState::Unmetered)
        .await
        .unwrap();
    assert_eq!(second.accepted, 1);
    assert!(second.failures.is_empty());
    let done = store.get("large").unwrap();
    assert_eq!(done.page.counter, 1001);
    assert_eq!(done.seen_count, 1001);
    assert!(done.page.pending.is_empty());
    assert_eq!(queue.items().len(), 1001);
    assert_eq!(
        queue
            .items()
            .iter()
            .map(|r| &r.url)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        1001
    );
    assert!(!probes.busy());
    let again = scheduler
        .tick(1002, &Settings::default(), NetworkState::Unmetered)
        .await
        .unwrap();
    assert_eq!(again.accepted, 0);
    assert_eq!(queue.items().len(), 1001);
    queue.shutdown_checked().await.unwrap();
    let saved = std::fs::read(root.join("queue/queue.json")).unwrap();
    let reopened = Queue::open(
        root.join("queue"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        2,
    )
    .unwrap();
    assert_eq!(std::fs::read(root.join("queue/queue.json")).unwrap(), saved);
    assert_eq!(reopened.items().len(), 1001);
    assert!(
        reopened
            .items()
            .iter()
            .all(|row| row.state == qdlp_engine::queue::State::Paused
                && row.follow_id.as_deref() == Some("large"))
    );
}

#[tokio::test]
async fn the_background_controller_exposes_blocking_and_failed_handoffs_to_its_caller() {
    use std::time::Duration;
    use tokio::sync::watch;
    let root = common::directory("follow-scheduler-report");
    let (store, _, queue, scheduler) = fixture(&root);
    store
        .add(
            page("auto", "https://fixture.invalid/wait", i64::MAX, true),
            &[],
        )
        .unwrap();
    store
        .discover(
            "auto",
            &[qdlp_core::selection::PlaylistEntry {
                url: "https://fixture.invalid/pending".into(),
                title: "Pending".into(),
                thumbnail: None,
            }],
            1000,
        )
        .unwrap();
    std::fs::rename(
        root.join("state/follows.bak"),
        root.join("state/held-backup"),
    )
    .unwrap();
    std::fs::create_dir(root.join("state/follows.bak")).unwrap();
    let mut reports = scheduler.subscribe_reports();
    let (_settings_sender, settings) = watch::channel(Settings::default());
    let (network_sender, network) = watch::channel(NetworkState::Offline);
    let (stop_sender, stop) = watch::channel(false);
    let task = tokio::spawn(async move { scheduler.run(settings, network, stop).await });
    tokio::time::timeout(Duration::from_secs(5), reports.changed())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        reports.borrow_and_update().blocked,
        Some("waiting_connection")
    );
    assert!(queue.items().is_empty());
    network_sender.send(NetworkState::Unmetered).unwrap();
    tokio::time::timeout(Duration::from_secs(5), reports.changed())
        .await
        .unwrap()
        .unwrap();
    {
        let report = reports.borrow_and_update();
        assert!(report.blocked.is_none());
        assert_eq!(report.checked, 0);
        assert_eq!(report.accepted, 1);
        assert_eq!(report.failures[0].page_id, "auto");
        assert_eq!(report.failures[0].key, "follow_ack_pending");
    }
    stop_sender.send(true).unwrap();
    tokio::time::timeout(Duration::from_secs(5), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(store.get("auto").unwrap().page.counter, 0);
    assert_eq!(store.get("auto").unwrap().page.pending.len(), 1);
    assert_eq!(queue.items().len(), 1);
    queue.shutdown().await;
}
