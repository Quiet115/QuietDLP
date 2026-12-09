use qdlp_core::{
    connectivity::NetworkState,
    follow::{FollowEngine, FollowedPage},
    media::{Kind, Quality},
    selection::PlaylistEntry,
    settings::Settings,
};
use qdlp_engine::{
    following::FollowStore,
    queue::{GroupEntry, Queue, State},
};
use std::{
    fs,
    path::{Path, PathBuf},
};
mod common;
fn page() -> FollowedPage {
    FollowedPage {
        id: "subscription-1".into(),
        url: "https://fixture.invalid/channel".into(),
        title: "Synthetic channel".into(),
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
fn open_queue(root: &Path) -> Queue {
    let queue = Queue::open(
        root.join("queue"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        2,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Offline);
    queue
}
fn entries(first: usize, count: usize) -> Vec<PlaylistEntry> {
    (first..first + count)
        .map(|n| PlaylistEntry {
            url: format!("https://fixture.invalid/follow-{n}"),
            title: format!("Item {n}"),
            thumbnail: None,
        })
        .collect()
}
fn group_entries(first: usize, count: usize) -> Vec<GroupEntry> {
    entries(first, count)
        .into_iter()
        .map(|e| GroupEntry {
            url: e.url,
            title: e.title,
            quality: Quality::default(),
            processing: Default::default(),
        })
        .collect()
}
#[tokio::test]
async fn local_follow_entries_stay_pending_until_the_exact_selection_is_confirmed() {
    let root = common::directory("follow-local-address-consent");
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    let settings = Settings::default();
    store.add(page(), &[]).unwrap();
    let mut listed = entries(0, 2);
    listed[1].url = "http://localhost/media".into();
    store.discover("subscription-1", &listed, 1000).unwrap();
    let selected = [listed[1].url.clone()];
    let before = store.get("subscription-1").unwrap();
    assert_eq!(
        store
            .deliver_pending("subscription-1", &queue, &settings)
            .unwrap_err()
            .to_string(),
        "follow_local_address_select"
    );
    assert_eq!(
        store
            .deliver_selected("subscription-1", &selected, &queue, &settings)
            .unwrap_err()
            .to_string(),
        "local_address_consent_required"
    );
    assert!(queue.items().is_empty());
    assert_eq!(store.get("subscription-1").unwrap(), before);
    let result = store
        .deliver_selected_with_local_consent("subscription-1", &selected, &queue, &settings, true)
        .unwrap();
    assert_eq!(result.ids.len(), 1);
    assert_eq!(result.pending_remaining, 1);
    assert_eq!(queue.items()[0].url, selected[0]);
    queue.shutdown().await;
}
#[tokio::test]
async fn only_selected_pending_entries_are_admitted_in_source_order_and_unadvertised_links_are_rejected()
 {
    let root = common::directory("follow-selected-delivery");
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    store.add(page(), &[]).unwrap();
    let listed = entries(0, 501);
    store.discover("subscription-1", &listed, 1000).unwrap();
    let first = store.pending_page("subscription-1", 0, 100).unwrap();
    assert_eq!(first.total, 501);
    assert_eq!(first.entries.len(), 100);
    assert_eq!(first.entries[0], listed[0]);
    let last = store.pending_page("subscription-1", 500, 100).unwrap();
    assert_eq!(last.entries, [listed[500].clone()]);
    assert!(store.pending_page("subscription-1", 0, 101).is_err());
    let before = store.get("subscription-1").unwrap();
    for urls in [
        vec![],
        vec!["https://fixture.invalid/unadvertised".into()],
        vec![listed[0].url.clone(), listed[0].url.clone()],
    ] {
        assert!(
            store
                .deliver_selected("subscription-1", &urls, &queue, &Settings::default())
                .is_err()
        );
        assert!(queue.items().is_empty());
        assert_eq!(store.get("subscription-1").unwrap(), before);
    }
    let selected = vec![listed[500].url.clone(), listed[2].url.clone()];
    let delivered = store
        .deliver_selected("subscription-1", &selected, &queue, &Settings::default())
        .unwrap();
    assert_eq!(delivered.ids.len(), 2);
    assert_eq!(delivered.pending_remaining, 499);
    let jobs = queue.items();
    assert_eq!(
        jobs.iter()
            .find(|item| item.group.as_ref().unwrap().index == 0)
            .unwrap()
            .url,
        listed[2].url
    );
    assert!(jobs.iter().all(|item| selected.contains(&item.url)));
    let saved = store.get("subscription-1").unwrap();
    assert_eq!(saved.seen_count, 2);
    assert_eq!(saved.page.counter, 2);
    assert_eq!(saved.page.pending.len(), 499);
    assert!(
        store
            .deliver_selected("subscription-1", &selected, &queue, &Settings::default())
            .is_err()
    );
    assert_eq!(queue.items().len(), 2);
    queue.shutdown_checked().await.unwrap();
    assert_eq!(
        FollowStore::open(&root.join("follow"))
            .unwrap()
            .get("subscription-1")
            .unwrap(),
        saved
    );
}
#[tokio::test]
async fn a_selected_delivery_reconciles_failed_confirmation_without_accepting_the_unselected_entry()
{
    let root = common::directory("follow-selected-reconcile");
    let queue = open_queue(&root);
    let state = root.join("follow");
    let store = FollowStore::open(&state).unwrap();
    store.add(page(), &[]).unwrap();
    let listed = entries(0, 3);
    store.discover("subscription-1", &listed, 1000).unwrap();
    fs::rename(state.join("follows.bak"), state.join("held-backup")).unwrap();
    fs::create_dir(state.join("follows.bak")).unwrap();
    let selected = vec![listed[0].url.clone(), listed[2].url.clone()];
    let first = store
        .deliver_selected("subscription-1", &selected, &queue, &Settings::default())
        .unwrap();
    assert!(first.acknowledgment_pending);
    assert_eq!(first.pending_remaining, 3);
    assert_eq!(queue.items().len(), 2);
    queue.shutdown_checked().await.unwrap();
    fs::remove_dir(state.join("follows.bak")).unwrap();
    fs::rename(state.join("held-backup"), state.join("follows.bak")).unwrap();
    let store = FollowStore::open(&state).unwrap();
    let queue = open_queue(&root);
    let second = store
        .deliver_selected("subscription-1", &selected, &queue, &Settings::default())
        .unwrap();
    assert_eq!(first.ids, second.ids);
    assert!(!second.acknowledgment_pending);
    assert_eq!(second.pending_remaining, 1);
    assert_eq!(
        store.get("subscription-1").unwrap().page.pending,
        [listed[1].clone()]
    );
    assert_eq!(store.get("subscription-1").unwrap().page.counter, 2);
    assert_eq!(queue.items().len(), 2);
    queue.shutdown_checked().await.unwrap();
}
#[tokio::test]
async fn a_quality_edit_affects_only_entries_not_previously_admitted_to_the_queue() {
    let root = common::directory("follow-quality-delivery");
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    store.add(page(), &[]).unwrap();
    store
        .discover("subscription-1", &entries(0, 1), 1000)
        .unwrap();
    let first = store
        .deliver_pending("subscription-1", &queue, &Settings::default())
        .unwrap();
    let original = queue
        .items()
        .into_iter()
        .find(|item| item.id == first.ids[0])
        .unwrap();
    store
        .discover("subscription-1", &entries(0, 2), 2000)
        .unwrap();
    let quality = Quality {
        kind: qdlp_core::media::Kind::Audio,
        height: 0,
        audio_format: "mp3".into(),
        audio_bitrate: 128,
    };
    store
        .set_quality("subscription-1", quality.clone())
        .unwrap();
    let next = store
        .deliver_pending("subscription-1", &queue, &Settings::default())
        .unwrap();
    assert_eq!(queue.items().len(), 2);
    let unchanged = queue
        .items()
        .into_iter()
        .find(|item| item.id == first.ids[0])
        .unwrap();
    let added = queue
        .items()
        .into_iter()
        .find(|item| item.id == next.ids[0])
        .unwrap();
    assert_eq!(unchanged.quality, original.quality);
    assert_eq!(unchanged.processing, original.processing);
    assert_eq!(added.quality, quality);
    assert_eq!(store.get("subscription-1").unwrap().page.counter, 2);
    queue.shutdown_checked().await.unwrap();
    let reopened = open_queue(&root);
    assert_eq!(
        reopened
            .items()
            .into_iter()
            .find(|item| item.id == first.ids[0])
            .unwrap()
            .quality,
        original.quality
    );
    assert_eq!(
        reopened
            .items()
            .into_iter()
            .find(|item| item.id == next.ids[0])
            .unwrap()
            .quality,
        quality
    );
    reopened.shutdown_checked().await.unwrap();
}
#[tokio::test]
async fn failed_follow_confirmation_is_reconciled_without_duplicate_jobs_after_reopen() {
    let root = common::directory("follow-handoff");
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    store.add(page(), &[]).unwrap();
    store
        .discover("subscription-1", &entries(0, 2), 1000)
        .unwrap();
    fs::rename(
        root.join("follow/follows.bak"),
        root.join("follow/held-backup"),
    )
    .unwrap();
    fs::create_dir(root.join("follow/follows.bak")).unwrap();
    let delivered = store
        .deliver_pending("subscription-1", &queue, &Settings::default())
        .unwrap();
    assert!(delivered.acknowledgment_pending);
    assert_eq!(delivered.ids.len(), 2);
    assert_eq!(delivered.pending_remaining, 2);
    assert_eq!(store.snapshot().unwrap()[0].seen_count, 0);
    assert_eq!(queue.items().len(), 2);
    queue.shutdown().await;
    fs::remove_dir(root.join("follow/follows.bak")).unwrap();
    fs::rename(
        root.join("follow/held-backup"),
        root.join("follow/follows.bak"),
    )
    .unwrap();
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    let states: Vec<_> = queue
        .items()
        .iter()
        .map(|r| (r.id.clone(), r.state.clone()))
        .collect();
    let sequence = queue.snapshot().sequence;
    let confirmed = store
        .deliver_pending("subscription-1", &queue, &Settings::default())
        .unwrap();
    assert!(!confirmed.acknowledgment_pending);
    assert_eq!(confirmed.ids, delivered.ids);
    assert_eq!(confirmed.pending_remaining, 0);
    assert_eq!(queue.items().len(), 2);
    assert_eq!(queue.snapshot().sequence, sequence);
    assert_eq!(
        queue
            .items()
            .iter()
            .map(|r| (r.id.clone(), r.state.clone()))
            .collect::<Vec<_>>(),
        states
    );
    assert!(queue.items().iter().all(|r| r.state == State::Paused));
    assert_eq!(store.snapshot().unwrap()[0].seen_count, 2);
    assert_eq!(store.snapshot().unwrap()[0].page.counter, 2);
    assert_eq!(
        FollowStore::open(&root.join("follow"))
            .unwrap()
            .snapshot()
            .unwrap()[0]
            .page
            .counter,
        2
    );
    let done = store
        .deliver_pending("subscription-1", &queue, &Settings::default())
        .unwrap();
    assert!(done.ids.is_empty());
    queue.shutdown().await;
}
#[tokio::test]
async fn a_failed_queue_commit_leaves_every_follow_item_pending_and_no_admission() {
    let root = common::directory("follow-queue-failure");
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    store.add(page(), &[]).unwrap();
    let before = store
        .discover("subscription-1", &entries(0, 2), 1000)
        .unwrap();
    // A non-store primary and non-replaceable backup make the real atomic queue commit fail.
    fs::write(
        root.join("queue/queue.json"),
        serde_json::json!({"version":1,"value":[]}).to_string(),
    )
    .unwrap();
    fs::create_dir(root.join("queue/queue.bak")).unwrap();
    let follow_bytes = fs::read(root.join("follow/follows.json")).unwrap();
    assert!(
        store
            .deliver_pending("subscription-1", &queue, &Settings::default())
            .is_err()
    );
    assert!(queue.items().is_empty());
    assert_eq!(queue.snapshot().sequence, 0);
    assert_eq!(store.snapshot().unwrap()[0], before);
    assert_eq!(
        fs::read(root.join("follow/follows.json")).unwrap(),
        follow_bytes
    );
    queue.shutdown().await;
}
#[tokio::test]
async fn receipts_are_scoped_to_the_subscription_and_do_not_adopt_manual_downloads() {
    let root = common::directory("follow-scope");
    let queue = open_queue(&root);
    let manual = queue
        .enqueue_group(group_entries(0, 1), "Manual".into())
        .unwrap();
    let first = queue
        .enqueue_follow_group("page-a", group_entries(0, 2), "Page A".into())
        .unwrap();
    let retry = queue
        .enqueue_follow_group("page-a", group_entries(0, 2), "Renamed page".into())
        .unwrap();
    assert_eq!(first.ids, retry.ids);
    assert!(!first.ids.contains(&manual.ids[0]));
    let second = queue
        .enqueue_follow_group("page-b", group_entries(0, 1), "Page B".into())
        .unwrap();
    assert!(!first.ids.contains(&second.ids[0]));
    assert_eq!(queue.items().len(), 4);
    let more = queue
        .enqueue_follow_group("page-a", group_entries(1, 2), "Page A".into())
        .unwrap();
    assert_eq!(more.ids[0], first.ids[1]);
    assert_eq!(queue.items().len(), 5);
    let indexes: Vec<_> = queue
        .items()
        .into_iter()
        .filter(|r| r.follow_id.as_deref() == Some("page-a"))
        .map(|r| r.group.unwrap().index)
        .collect();
    let unique: std::collections::HashSet<_> = indexes.iter().collect();
    assert_eq!(indexes.len(), 3);
    assert_eq!(unique.len(), 3);
    assert!(
        queue
            .enqueue_follow_group("../outside", group_entries(0, 1), "Invalid".into())
            .is_err()
    );
    assert_eq!(queue.items().len(), 5);
    queue.shutdown().await;
}
#[tokio::test]
async fn concurrent_retry_of_the_same_follow_admission_commits_only_one_batch() {
    let root = common::directory("follow-admission-race");
    let queue = open_queue(&root);
    // Enter the runtime in each OS thread because the first accepted batch creates workers.
    let runtime = tokio::runtime::Handle::current();
    let threads: Vec<_> = (0..8)
        .map(|_| {
            let queue = queue.clone();
            let runtime = runtime.clone();
            std::thread::spawn(move || {
                let _entered = runtime.enter();
                queue
                    .enqueue_follow_group("page-a", group_entries(0, 2), "Same page".into())
                    .unwrap()
                    .ids
            })
        })
        .collect();
    let all: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    assert!(all.iter().all(|ids| ids == &all[0]));
    assert_eq!(queue.items().len(), 2);
    queue.shutdown().await;
}
#[tokio::test]
async fn gallery_pages_keep_pending_that_is_not_a_photo() {
    let root = common::directory("follow-gallery-blocked");
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    let mut config = page();
    config.engine = FollowEngine::Gallery;
    store.add(config, &[]).unwrap();
    let before = store
        .discover("subscription-1", &entries(0, 2), 1000)
        .unwrap();
    let error = store
        .deliver_pending("subscription-1", &queue, &Settings::default())
        .unwrap_err();
    assert_eq!(error.to_string(), "invalid_gallery_photo");
    assert_eq!(store.snapshot().unwrap()[0], before);
    assert!(queue.items().is_empty());
    queue.shutdown().await;
}

fn photo(name: &str, signature: &str) -> PlaylistEntry {
    let url = format!("https://media.fixture.invalid/p/{name}.jpg?sig={signature}");
    PlaylistEntry {
        title: format!("{name}.jpg"),
        thumbnail: Some(url.clone()),
        url,
    }
}

#[tokio::test]
async fn mixed_pages_queue_videos_and_photos_once_even_when_a_signature_changes() {
    let root = common::directory("follow-mixed-delivery");
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    let mut config = page();
    config.engine = FollowEngine::Mixed;
    store.add(config, &[]).unwrap();
    let mut listed = entries(0, 1);
    listed.push(photo("picture_000001", "one"));
    store.discover("subscription-1", &listed, 1000).unwrap();
    assert!(store.get("subscription-1").unwrap().pending_manual_photos);
    let first = store
        .deliver_pending("subscription-1", &queue, &Settings::default())
        .unwrap();
    assert_eq!(first.ids.len(), 2);
    let items = queue.items();
    assert_eq!(items.len(), 2);
    assert_eq!(
        items
            .iter()
            .filter(|item| item.quality.kind == Kind::Photo)
            .count(),
        1
    );
    listed[1] = photo("picture_000001", "two");
    let again = store.discover("subscription-1", &listed, 2000).unwrap();
    assert!(again.page.pending.is_empty());
    assert!(!again.pending_manual_photos);
    queue.shutdown().await;
    let reopened = open_queue(&root);
    assert_eq!(reopened.items().len(), 2);
    reopened.shutdown().await;
}

#[tokio::test]
async fn two_identified_photos_using_the_same_address_keep_distinct_receipts() {
    let root = common::directory("follow-reused-photo-address");
    let fixture = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    let downloader = root.join("yt-dlp.exe");
    fs::copy(fixture, &downloader).unwrap();
    fs::copy(fixture, root.join("gallery-dl.exe")).unwrap();
    let probes = qdlp_engine::probe::ProbeService::open(downloader, root.join("probe")).unwrap();
    let queue = open_queue(&root);
    let store_path = root.join("follow");
    let store = FollowStore::open(&store_path).unwrap();
    let mut config = page();
    config.engine = FollowEngine::Gallery;
    config.url = "https://fixture.invalid/photo-post-reused-address".into();
    store.add(config, &[]).unwrap();
    let first_settings: Settings =
        serde_json::from_value(serde_json::json!({"win_proxy": "http://127.0.0.1:3001"})).unwrap();
    let first = store
        .check_with_probe(
            "subscription-1",
            1000,
            &probes,
            first_settings.proxy().as_deref(),
        )
        .await
        .unwrap();
    assert_eq!(first.page.pending[0].title, "First photo.gif");
    let first_review = store.pending_page("subscription-1", 0, 100).unwrap();
    let first_key = first_review.photo_identities[0].clone().unwrap();
    let first_receipt = store
        .deliver_reviewed_with_probe(
            "subscription-1",
            std::slice::from_ref(&first_key),
            &queue,
            &first_settings,
            false,
            &probes,
        )
        .await
        .unwrap();
    assert_eq!(first_receipt.accepted_count, 1);
    assert_eq!(first_receipt.pending_remaining, 0);
    drop(store);

    let store = FollowStore::open(&store_path).unwrap();
    let second = store
        .check_with_probe("subscription-1", 2000, &probes, None)
        .await
        .unwrap();
    assert_eq!(
        second.page.pending.len(),
        1,
        "the same address now lists a different photo"
    );
    assert_eq!(second.page.pending[0].url, first.page.pending[0].url);
    assert_eq!(second.page.pending[0].title, "Second photo.gif");
    let settings = Settings::default();
    let stale = store
        .deliver_reviewed_with_probe(
            "subscription-1",
            &[first_key],
            &queue,
            &settings,
            false,
            &probes,
        )
        .await
        .unwrap_err();
    assert_eq!(stale.to_string(), "follow_selection_expired");
    assert_eq!(queue.items().len(), 1);
    assert_eq!(store.get("subscription-1").unwrap(), second);
    let second_review = store.pending_page("subscription-1", 0, 100).unwrap();
    let second_key = second_review.photo_identities[0].clone().unwrap();
    let second_receipt = store
        .deliver_reviewed_with_probe(
            "subscription-1",
            &[second_key],
            &queue,
            &settings,
            false,
            &probes,
        )
        .await
        .unwrap();
    assert_eq!(second_receipt.accepted_count, 1);
    assert_ne!(first_receipt.ids, second_receipt.ids);
    assert_eq!(second_receipt.pending_remaining, 0);
    queue.shutdown_checked().await.unwrap();
    drop(queue);

    let reopened = open_queue(&root);
    assert_eq!(reopened.items().len(), 2);
    assert_eq!(
        reopened.follow_new_entries().unwrap()["subscription-1"].len(),
        2
    );
    let again = store
        .check_with_probe("subscription-1", 3000, &probes, None)
        .await
        .unwrap();
    assert!(again.page.pending.is_empty());
    assert_eq!(again.page.counter, 2);
    assert_eq!(reopened.mark_follow_seen("subscription-1").unwrap(), 2);
    assert!(reopened.follow_new_entries().unwrap().is_empty());
    reopened.shutdown_checked().await.unwrap();
}

#[tokio::test]
async fn a_completed_followed_photo_keeps_its_receipt_after_reopening() {
    use std::time::Duration;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    const PHOTO: &[u8] = b"GIF89aabcdef";
    let root = common::directory("follow-photo-completed-receipt");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let url = format!("{origin}/test.gif");
    let server = tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        let mut socket = BufReader::new(socket);
        let mut request = String::new();
        socket.read_line(&mut request).await.unwrap();
        assert!(request.starts_with("GET /test.gif "));
        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            PHOTO.len()
        );
        socket.write_all(header.as_bytes()).await.unwrap();
        socket.write_all(PHOTO).await.unwrap();
    });
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    let mut config = page();
    config.engine = FollowEngine::Gallery;
    config.url = format!("{origin}/source");
    store.add(config, &[]).unwrap();
    let photo = PlaylistEntry {
        title: "test.gif".into(),
        thumbnail: Some(url.clone()),
        url: url.clone(),
    };
    store.discover("subscription-1", &[photo], 1000).unwrap();
    let mut changes = queue.subscribe();
    let delivery = store
        .deliver_selected_with_local_consent(
            "subscription-1",
            &[url],
            &queue,
            &Settings::default(),
            true,
        )
        .unwrap();
    queue.configure_network(false, NetworkState::Unmetered);
    let row = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let row = queue.items().remove(0);
            if matches!(row.state, State::Done | State::Failed) {
                break row;
            }
            changes.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    assert_eq!(row.state, State::Done, "{:?}", row.message);
    assert_eq!(row.id, delivery.ids[0]);
    let output = row.output.unwrap().path;
    assert_eq!(fs::read(&output).unwrap(), PHOTO);
    server.await.unwrap();
    queue.shutdown().await;
    drop(queue);

    let reopened = open_queue(&root);
    let restored = reopened.items().remove(0);
    assert_eq!(restored.id, row.id);
    assert_eq!(restored.state, State::Done);
    assert_eq!(restored.output.unwrap().path, output);
    assert_eq!(store.get("subscription-1").unwrap().page.counter, 1);
    reopened.shutdown().await;
}

#[tokio::test]
async fn incomplete_gallery_read_keeps_the_unverified_photo_pending() {
    let root = common::directory("follow-photo-incomplete");
    let fixture = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    let engine = root.join("yt-dlp.exe");
    fs::copy(fixture, &engine).unwrap();
    fs::copy(fixture, root.join("gallery-dl.exe")).unwrap();
    let probes = qdlp_engine::probe::ProbeService::open(engine, root.join("probe-work")).unwrap();
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    let mut config = page();
    config.engine = FollowEngine::Gallery;
    config.url = "https://fixture.invalid/photo-post-incomplete".into();
    store.add(config, &[]).unwrap();
    let snapshot = store
        .check_with_probe(
            "subscription-1",
            1000,
            &probes,
            Some("http://127.0.0.1:3001"),
        )
        .await
        .unwrap();
    assert_eq!(snapshot.page.pending.len(), 2);
    let selected = [snapshot.page.pending[1].url.clone()];
    assert!(selected[0].ends_with("/second.gif"));
    for (proxy, expected) in [
        ("", "gallery_no_photos"),
        ("http://127.0.0.1:3002", "follow_photo_identity_unavailable"),
    ] {
        let settings = Settings::default()
            .updated(&serde_json::json!({"win_proxy": proxy}))
            .unwrap();
        let error = store
            .deliver_with_probe(
                "subscription-1",
                Some(&selected),
                &queue,
                &settings,
                false,
                &probes,
            )
            .await
            .unwrap_err();
        assert_eq!(error.to_string(), expected);
        assert_eq!(
            store.get("subscription-1").unwrap().page.pending,
            snapshot.page.pending
        );
        assert_eq!(queue.snapshot().sequence, 0);
    }
}

#[tokio::test]
async fn a_mixed_delivery_queues_the_video_when_the_gallery_cannot_be_read() {
    let root = common::directory("follow-photo-partial-delivery");
    let fixture = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    let engine = root.join("yt-dlp.exe");
    fs::copy(fixture, &engine).unwrap();
    fs::copy(fixture, root.join("gallery-dl.exe")).unwrap();
    let probes = qdlp_engine::probe::ProbeService::open(engine, root.join("probe-work")).unwrap();
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    let mut config = page();
    config.engine = FollowEngine::Mixed;
    config.url = "https://fixture.invalid/photo-post-incomplete".into();
    store.add(config, &[]).unwrap();
    let snapshot = store
        .check_with_probe(
            "subscription-1",
            1000,
            &probes,
            Some("http://127.0.0.1:3001"),
        )
        .await
        .unwrap();
    let photo_url = snapshot
        .page
        .pending
        .iter()
        .find(|entry| entry.url.ends_with("/second.gif"))
        .unwrap()
        .url
        .clone();
    let video = entries(99, 1);
    store.discover("subscription-1", &video, 2000).unwrap();
    let selected = [photo_url.clone(), video[0].url.clone()];
    let report = store
        .deliver_with_probe(
            "subscription-1",
            Some(&selected),
            &queue,
            &Settings::default(),
            false,
            &probes,
        )
        .await
        .unwrap();
    assert_eq!(report.ids.len(), 1);
    assert_eq!(report.deferred_photo_warning, Some("gallery_no_photos"));
    assert_eq!(queue.items()[0].url, video[0].url);
    assert_ne!(queue.items()[0].quality.kind, Kind::Photo);
    let pending = store.get("subscription-1").unwrap().page.pending;
    assert!(pending.iter().any(|entry| entry.url == photo_url));
    assert!(!pending.iter().any(|entry| entry.url == video[0].url));
    queue.shutdown().await;
}

#[tokio::test]
async fn removed_follow_photos_keep_their_history_receipt_without_counting_as_new() {
    let root = common::directory("follow-missing-photo-counter");
    let fixture = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    let engine = root.join("yt-dlp.exe");
    fs::copy(fixture, &engine).unwrap();
    fs::copy(fixture, root.join("gallery-dl.exe")).unwrap();
    let probes = qdlp_engine::probe::ProbeService::open(engine, root.join("probe-work")).unwrap();
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    let mut config = page();
    config.engine = FollowEngine::Gallery;
    config.url = "https://fixture.invalid/photo-post-refresh".into();
    store.add(config, &[]).unwrap();
    let found = store
        .check_with_probe(
            "subscription-1",
            1000,
            &probes,
            Some("http://127.0.0.1:3001"),
        )
        .await
        .unwrap();
    assert_eq!(found.page.pending.len(), 2);
    let backup = root.join("follow/follows.bak");
    fs::remove_file(&backup).unwrap();
    fs::create_dir(&backup).unwrap();
    let delivery = store
        .deliver_with_probe(
            "subscription-1",
            None,
            &queue,
            &Settings::default(),
            false,
            &probes,
        )
        .await
        .unwrap();
    assert_eq!(delivery.ids.len(), 2);
    assert!(delivery.acknowledgment_pending);
    assert_eq!(delivery.pending_remaining, 2);
    let persisted = fs::read_to_string(root.join("queue/queue.json")).unwrap();
    assert!(
        !persisted.contains("https://fixture.invalid/old.gif"),
        "the queue must retain the renewed asset, not the old follow address"
    );
    assert!(!persisted.contains("https://fixture.invalid/removed.gif"));
    assert!(persisted.contains("https://fixture.invalid/fresh.gif"));
    let removed = queue
        .items()
        .into_iter()
        .find(|item| item.message.as_deref() == Some("follow_photo_missing"))
        .unwrap();
    assert_eq!(removed.state, State::Failed);
    assert_eq!(store.get("subscription-1").unwrap().page.counter, 0);
    assert_eq!(
        queue.follow_new_entries().unwrap()["subscription-1"].len(),
        1
    );
    queue.shutdown().await;
    drop(queue);
    drop(store);
    let queue_file = root.join("queue/queue.json");
    let mut envelope: serde_json::Value =
        serde_json::from_slice(&fs::read(&queue_file).unwrap()).unwrap();
    let available = envelope["value"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["id"].as_str() != Some(&removed.id))
        .unwrap();
    available["url"] = "https://fixture.invalid/old.gif".into();
    available["follow_photo"]
        .as_object_mut()
        .unwrap()
        .remove("address_mark")
        .expect("new photo receipt must have an address mark");
    fs::write(queue_file, serde_json::to_vec(&envelope).unwrap()).unwrap();
    fs::remove_dir(backup).unwrap();
    let reopened = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    let replay = store
        .deliver_with_probe(
            "subscription-1",
            None,
            &reopened,
            &Settings::default(),
            false,
            &probes,
        )
        .await
        .unwrap();
    assert_eq!(replay.ids, delivery.ids);
    assert!(!replay.acknowledgment_pending);
    assert_eq!(replay.pending_remaining, 0);
    assert_eq!(store.get("subscription-1").unwrap().page.counter, 1);
    assert_eq!(
        reopened.follow_new_entries().unwrap()["subscription-1"].len(),
        1
    );
    assert_eq!(reopened.mark_follow_seen("subscription-1").unwrap(), 1);
    assert!(reopened.follow_new_entries().unwrap().is_empty());
    reopened.shutdown().await;
}

#[tokio::test]
async fn followed_photos_resolve_again_for_delivery_and_log_removed_photos_once() {
    use qdlp_engine::probe::ProbeService;
    use std::time::Duration;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    const PHOTO: &[u8] = b"GIF89aabcdef";
    let root = common::directory("follow-photo-refreshed");
    let engine = root.join("yt-dlp.exe");
    let fixture = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    fs::copy(fixture, &engine).unwrap();
    fs::copy(fixture, root.join("gallery-dl.exe")).unwrap();
    let probes = ProbeService::open(engine, root.join("probe-work")).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        let mut socket = BufReader::new(socket);
        let mut request = String::new();
        socket.read_line(&mut request).await.unwrap();
        let delivered_latest = request.starts_with("GET /fresh.gif ");
        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            PHOTO.len()
        );
        socket.write_all(header.as_bytes()).await.unwrap();
        socket.write_all(PHOTO).await.unwrap();
        delivered_latest
    });

    let queue = open_queue(&root);
    let existing = root.join("outputs/test.gif");
    fs::write(&existing, b"existing fixture").unwrap();
    let store = FollowStore::open(&root.join("follow")).unwrap();
    let mut config = page();
    config.engine = FollowEngine::Gallery;
    config.url = format!("{origin}/photo-post-refresh");
    store.add(config, &[]).unwrap();
    let discovered = store
        .check_with_probe(
            "subscription-1",
            1000,
            &probes,
            Some("http://127.0.0.1:3001"),
        )
        .await
        .unwrap();
    let urls: Vec<_> = discovered
        .page
        .pending
        .iter()
        .map(|entry| entry.url.clone())
        .collect();
    assert_eq!(urls.len(), 2);
    assert!(urls[0].ends_with("/old.gif"));
    let backup = root.join("follow/follows.bak");
    fs::remove_file(&backup).unwrap();
    fs::create_dir(&backup).unwrap();
    let mut changes = queue.subscribe();
    let delivery = store
        .deliver_with_probe(
            "subscription-1",
            Some(&urls),
            &queue,
            &Settings::default(),
            true,
            &probes,
        )
        .await
        .unwrap();
    assert_eq!(delivery.ids.len(), 2);
    assert!(delivery.acknowledgment_pending);
    assert_eq!(delivery.pending_remaining, 2);
    fs::remove_dir(backup).unwrap();
    queue.configure_network(false, NetworkState::Unmetered);
    let latest_address = tokio::time::timeout(Duration::from_secs(10), server)
        .await
        .unwrap()
        .unwrap();
    assert!(
        latest_address,
        "the expired photo URL was used after choosing Download"
    );
    let rows = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let rows = queue.items();
            if rows
                .iter()
                .all(|row| matches!(row.state, State::Done | State::Failed))
            {
                break rows;
            }
            changes.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    let saved = rows.iter().find(|row| row.id == delivery.ids[0]).unwrap();
    assert_eq!(saved.state, State::Done);
    assert_eq!(saved.title, "test (2).gif");
    assert_eq!(
        fs::read(&saved.output.as_ref().unwrap().path).unwrap(),
        PHOTO
    );
    assert_eq!(fs::read(existing).unwrap(), b"existing fixture");
    let removed = rows.iter().find(|row| row.id == delivery.ids[1]).unwrap();
    assert_eq!(removed.state, State::Failed);
    assert_eq!(removed.message.as_deref(), Some("follow_photo_missing"));
    assert!(queue.resume(&removed.id).is_err());
    assert!(queue.cancel(&removed.id).await.is_err());
    assert!(
        !serde_json::to_string(&queue.snapshot_ui())
            .unwrap()
            .contains("/old.gif")
    );
    queue.shutdown().await;
    drop(queue);
    drop(store);
    let reopened = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    let replay = store
        .deliver_with_probe(
            "subscription-1",
            Some(&urls),
            &reopened,
            &Settings::default(),
            true,
            &probes,
        )
        .await
        .unwrap();
    assert_eq!(replay.ids, delivery.ids);
    assert!(!replay.acknowledgment_pending);
    assert_eq!(replay.pending_remaining, 0);
    assert_eq!(replay.accepted_count, 1);
    assert_eq!(reopened.items().len(), 2);
    assert_eq!(
        reopened.follow_new_entries().unwrap()["subscription-1"].len(),
        1
    );
    assert!(
        store
            .get("subscription-1")
            .unwrap()
            .page
            .last_error
            .is_none()
    );
    reopened.shutdown().await;
}

#[tokio::test]
async fn a_reappearing_photo_reuses_its_missing_receipt_after_reopening() {
    use qdlp_engine::probe::ProbeService;

    let root = common::directory("follow-photo-reappeared");
    let executable = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    let engine = root.join("yt-dlp.exe");
    fs::copy(executable, &engine).unwrap();
    fs::copy(executable, root.join("gallery-dl.exe")).unwrap();
    let probes = ProbeService::open(engine, root.join("probe-work")).unwrap();
    let queue = open_queue(&root);
    let follow_root = root.join("follow");
    let store = FollowStore::open(&follow_root).unwrap();
    let mut config = page();
    config.engine = FollowEngine::Gallery;
    config.url = "https://fixture.invalid/photo-post-reappear-rotating".into();
    store.add(config, &[]).unwrap();
    let id = "subscription-1";
    let discovered = store
        .check_with_probe(id, 1000, &probes, Some("http://127.0.0.1:3002"))
        .await
        .unwrap();
    let detail = discovered
        .page
        .pending
        .iter()
        .find(|entry| entry.url.contains("/detail.png"))
        .unwrap();
    let missing_settings = Settings::default()
        .updated(&serde_json::json!({"win_proxy": "http://127.0.0.1:3001"}))
        .unwrap();
    let missing = store
        .deliver_with_probe(
            id,
            Some(std::slice::from_ref(&detail.url)),
            &queue,
            &missing_settings,
            false,
            &probes,
        )
        .await
        .unwrap();
    assert_eq!(missing.accepted_count, 0);
    assert_eq!(
        queue.items()[0].message.as_deref(),
        Some("follow_photo_missing")
    );
    let seen_count = store.get(id).unwrap().seen_count;
    queue.shutdown().await;
    drop(queue);
    drop(store);

    let legacy = qdlp_engine::storage::AtomicStore::new(&follow_root, "follows").unwrap();
    let mut book = legacy.load::<serde_json::Value>().unwrap().unwrap().value;
    let records = book["records"].as_array_mut().unwrap();
    let record = records
        .iter_mut()
        .find(|record| record["page"]["id"] == id)
        .unwrap();
    let seen = record["seen"].as_array_mut().unwrap();
    let removed = serde_json::json!("gallery:fixture:2222222222222222222222222222222222222222");
    assert!(!seen.contains(&removed));
    seen.push(removed);
    legacy.save(&book).unwrap();

    let queue = open_queue(&root);
    let store = FollowStore::open(&follow_root).unwrap();
    assert_eq!(store.get(id).unwrap().seen_count, seen_count + 1);
    store.reconcile_missing_photos(&queue).unwrap();
    assert_eq!(store.get(id).unwrap().seen_count, seen_count);
    let live_proxy = "http://127.0.0.1:3003";
    let rediscovered = store
        .check_with_probe(id, 2000, &probes, Some(live_proxy))
        .await
        .unwrap();
    let new_detail = rediscovered
        .page
        .pending
        .iter()
        .find(|entry| entry.url.contains("/detail.png"))
        .expect("the reappearing identity must return to pending");
    assert_ne!(new_detail.url, detail.url);
    let live_settings = Settings::default()
        .updated(&serde_json::json!({"win_proxy": live_proxy}))
        .unwrap();
    let renewed = store
        .deliver_with_probe(
            id,
            Some(std::slice::from_ref(&new_detail.url)),
            &queue,
            &live_settings,
            false,
            &probes,
        )
        .await
        .unwrap();
    assert_eq!(renewed.ids, missing.ids);
    assert_eq!(renewed.accepted_count, 1);
    assert!(!renewed.acknowledgment_pending);
    let rows = queue.items();
    assert_eq!(rows.len(), 1);
    assert_ne!(rows[0].message.as_deref(), Some("follow_photo_missing"));
    assert_eq!(store.get(id).unwrap().page.counter, 1);
    queue.shutdown().await;
    drop(queue);
    let queue = open_queue(&root);
    assert_eq!(queue.items().len(), 1);
    assert_eq!(queue.items()[0].id, renewed.ids[0]);
    queue.shutdown().await;
}

#[tokio::test]
async fn replay_keeps_captured_settings_and_does_not_restore_hidden_canceled_jobs() {
    let root = common::directory("follow-receipt-lifetime");
    let queue = open_queue(&root);
    let store = FollowStore::open(&root.join("follow")).unwrap();
    store.add(page(), &[]).unwrap();
    store
        .discover("subscription-1", &entries(0, 1), 1000)
        .unwrap();
    let settings: Settings = serde_json::from_value(
        serde_json::json!({"advanced":true,"name_template":"{id}","win_speed_kib":64}),
    )
    .unwrap();
    let delivered = store
        .deliver_pending("subscription-1", &queue, &settings)
        .unwrap();
    let id = &delivered.ids[0];
    let captured = queue.items().remove(0).processing;
    assert_eq!(captured.filename.as_deref(), Some("{id}"));
    assert_eq!(captured.speed_kib, 64);
    queue.shutdown().await;
    queue.cancel(id).await.unwrap();
    queue.set_history_hidden(id, true).unwrap();
    let before = fs::read(root.join("queue/queue.json")).unwrap();
    let retry = queue
        .enqueue_follow_group("subscription-1", group_entries(0, 1), "Same".into())
        .unwrap();
    assert_eq!(retry.ids, delivered.ids);
    let row = queue.items().remove(0);
    assert_eq!(row.processing, captured);
    assert_eq!(row.state, State::Canceled);
    assert!(row.history_hidden);
    assert_eq!(fs::read(root.join("queue/queue.json")).unwrap(), before);
    queue.shutdown().await;
}
#[tokio::test]
async fn broken_or_duplicate_receipts_are_not_adopted_on_reopen() {
    for fault in ["missing-group", "duplicate", "invalid-page-id"] {
        let root = common::directory(fault);
        let queue = open_queue(&root);
        queue
            .enqueue_follow_group("page-a", group_entries(0, 1), "A".into())
            .unwrap();
        queue.shutdown().await;
        let mut envelope: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join("queue/queue.json")).unwrap()).unwrap();
        match fault {
            "missing-group" => envelope["value"][0]["group"] = serde_json::Value::Null,
            "duplicate" => {
                let mut row = envelope["value"][0].clone();
                row["id"] = "different-safe-id".into();
                envelope["value"].as_array_mut().unwrap().push(row);
            }
            _ => envelope["value"][0]["follow_id"] = "../outside".into(),
        }
        let damaged = serde_json::to_vec(&envelope).unwrap();
        fs::write(root.join("queue/queue.json"), &damaged).unwrap();
        assert!(
            Queue::open(
                root.join("queue"),
                root.join("outputs"),
                PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
                2
            )
            .is_err()
        );
        assert_eq!(fs::read(root.join("queue/queue.json")).unwrap(), damaged);
    }
}
