use qdlp_core::{
    follow::{FollowEngine, FollowedPage},
    media::Quality,
};
use qdlp_engine::{following::FollowStore, probe::ProbeService};
use std::path::Path;
mod common;
fn page(url: &str) -> FollowedPage {
    FollowedPage {
        id: "page-1".into(),
        url: url.into(),
        title: "Synthetic".into(),
        thumbnail: None,
        engine: FollowEngine::YtDlp,
        quality: Quality::default(),
        auto: false,
        days: 1.0,
        last_check: 0,
        last_error: None,
        counter: 0,
        pending: vec![],
    }
}
fn probes(root: &Path) -> ProbeService {
    ProbeService::open(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")).into(),
        root.join("probe-work"),
    )
    .unwrap()
}

#[tokio::test]
#[ignore = "requires a public channel of openly licensed media and the pinned downloader"]
async fn a_public_channel_keeps_its_baseline_after_reopening_and_checking_again() {
    let root = common::directory("follow-public-channel");
    let state = root.join("state");
    let source = std::env::var("QDLP_PUBLIC_FOLLOW_URL").expect("public source");
    let engine = std::env::var_os("QDLP_PUBLIC_FOLLOW_ENGINE").expect("pinned engine path");
    let work = root.join("probe-work");
    let probes = ProbeService::open(engine.into(), work.clone()).unwrap();
    let store = FollowStore::open(&state).unwrap();
    let baseline = store
        .subscribe_with_probe(page(&source), 1000, &probes, None)
        .await
        .expect("public channel can be followed");
    assert!(baseline.seen_count > 1);
    assert!(baseline.page.pending.is_empty());
    drop(store);

    let store = FollowStore::open(&state).unwrap();
    assert_eq!(store.get("page-1").unwrap(), baseline);
    let checked = store
        .check_with_probe("page-1", 2000, &probes, None)
        .await
        .unwrap();
    assert_eq!(checked.seen_count, baseline.seen_count);
    assert!(checked.page.last_error.is_none());
    assert!(checked.page.pending.is_empty());
    assert_eq!(checked.page.last_check, 2000);
    assert_eq!(std::fs::read_dir(work).unwrap().count(), 0);
    assert!(!root.join("output").exists());
    println!(
        "Public channel baseline kept {} entries after reopening",
        checked.seen_count
    );
}

#[tokio::test]
async fn starting_a_follow_records_the_initial_baseline_without_queueing_existing_entries() {
    let root = common::directory("follow-registration");
    let store = FollowStore::open(&root.join("state")).unwrap();
    let registered = store
        .subscribe_with_probe(
            page("https://fixture.invalid/one-entry"),
            1000,
            &probes(&root),
            None,
        )
        .await
        .unwrap();
    assert_eq!(registered.seen_count, 1);
    assert!(registered.page.pending.is_empty());
    assert_eq!(registered.page.last_check, 1000);
    assert_eq!(registered.page.counter, 0);
    assert!(!registered.page.auto);
    let checked = store
        .check_with_probe("page-1", 2000, &probes(&root), None)
        .await
        .unwrap();
    assert!(checked.page.pending.is_empty());
    assert_eq!(
        FollowStore::open(&root.join("state"))
            .unwrap()
            .get("page-1")
            .unwrap(),
        checked
    );
    let mut duplicate = page("https://fixture.invalid/one-entry");
    duplicate.id = "another-id".into();
    assert_eq!(
        store
            .subscribe_with_probe(duplicate, 3000, &probes(&root), None)
            .await
            .unwrap_err()
            .to_string(),
        "follow_already_exists"
    );
    assert_eq!(store.snapshot().unwrap().len(), 1);
}
#[tokio::test]
async fn checking_a_page_commits_discovery_without_acknowledging_or_downloading_it() {
    let root = common::directory("follow-check");
    let store = FollowStore::open(&root.join("state")).unwrap();
    store
        .add(page("https://fixture.invalid/one-entry"), &[])
        .unwrap();
    let probes = probes(&root);
    let checked = store
        .check_with_probe("page-1", 1000, &probes, None)
        .await
        .unwrap();
    assert_eq!(checked.page.pending.len(), 1);
    assert_eq!(checked.page.pending[0].url, "https://fixture.invalid/one");
    assert_eq!(checked.page.last_check, 1000);
    assert!(checked.page.last_error.is_none());
    assert_eq!(checked.seen_count, 0);
    assert_eq!(checked.page.counter, 0);
    assert_eq!(
        FollowStore::open(&root.join("state"))
            .unwrap()
            .snapshot()
            .unwrap()[0],
        checked
    );
    assert!(!probes.busy());
    assert!(!probes.cleanup_pending());
    let again = store
        .check_with_probe("page-1", 2000, &probes, None)
        .await
        .unwrap();
    assert_eq!(again.page.pending.len(), 1);
    assert_eq!(again.seen_count, 0);
}
#[tokio::test]
async fn failed_or_truncated_registration_never_creates_a_partial_subscription() {
    for (source, key) in [
        ("fail", "errNetwork"),
        ("playlist", "follow_source_limit"),
        ("not-a-list", "probe_invalid_data"),
    ] {
        let root = common::directory("follow-registration-failure");
        let store = FollowStore::open(&root.join("state")).unwrap();
        let result = store
            .subscribe_with_probe(
                page(&format!("https://fixture.invalid/{source}")),
                1000,
                &probes(&root),
                None,
            )
            .await;
        assert_eq!(result.unwrap_err().to_string(), key, "{source}");
        assert!(store.snapshot().unwrap().is_empty());
        assert!(!root.join("state/follows.json").exists());
    }
    let root = common::directory("follow-registration-disk-failure");
    let state = root.join("state");
    let store = FollowStore::open(&state).unwrap();
    store
        .add(page("https://example.invalid/existing"), &[])
        .unwrap();
    let before = std::fs::read(state.join("follows.json")).unwrap();
    std::fs::create_dir(state.join("follows.bak")).unwrap();
    let mut next = page("https://fixture.invalid/one-entry");
    next.id = "new-page".into();
    assert!(
        store
            .subscribe_with_probe(next, 1000, &probes(&root), None)
            .await
            .is_err()
    );
    assert_eq!(store.snapshot().unwrap().len(), 1);
    assert_eq!(std::fs::read(state.join("follows.json")).unwrap(), before);
}

#[tokio::test]
async fn a_probe_failure_keeps_existing_pending_and_seen_and_records_its_retry_time() {
    let root = common::directory("follow-check-failure");
    let store = FollowStore::open(&root.join("state")).unwrap();
    store
        .add(
            page("https://fixture.invalid/fail"),
            &["https://example.test/baseline".into()],
        )
        .unwrap();
    let pending = qdlp_core::selection::PlaylistEntry {
        url: "https://example.test/pending".into(),
        title: "Pending".into(),
        thumbnail: None,
    };
    store
        .discover("page-1", std::slice::from_ref(&pending), 1000)
        .unwrap();
    let error = store
        .check_with_probe("page-1", 2000, &probes(&root), None)
        .await
        .unwrap_err();
    assert_eq!(error.to_string(), "errNetwork");
    let after = store.snapshot().unwrap().remove(0);
    assert_eq!(after.page.pending, [pending]);
    assert_eq!(after.seen_count, 1);
    assert_eq!(after.page.counter, 0);
    assert_eq!(after.page.last_check, 2000);
    assert_eq!(after.page.last_error.as_deref(), Some("errNetwork"));
    assert_eq!(
        FollowStore::open(&root.join("state"))
            .unwrap()
            .snapshot()
            .unwrap()[0],
        after
    );
}

#[tokio::test]
async fn new_discoveries_precede_older_pending_without_losing_their_metadata() {
    let root = common::directory("follow-newest-first");
    let store = FollowStore::open(&root.join("state")).unwrap();
    store
        .add(page("https://fixture.invalid/one-entry"), &[])
        .unwrap();
    let older = qdlp_core::selection::PlaylistEntry {
        url: "https://example.test/older".into(),
        title: "Older pending title".into(),
        thumbnail: Some("https://example.test/older.jpg".into()),
    };
    store
        .discover("page-1", std::slice::from_ref(&older), 1000)
        .unwrap();
    let after = store
        .check_with_probe("page-1", 2000, &probes(&root), None)
        .await
        .unwrap();
    assert_eq!(after.page.pending[0].url, "https://fixture.invalid/one");
    assert_eq!(after.page.pending[1], older);
    assert_eq!(after.page.pending.len(), 2);
    assert_eq!(after.seen_count, 0);
}

#[tokio::test]
async fn incomplete_large_sources_report_a_limit_without_discarding_or_acknowledging_any_entry() {
    let root = common::directory("follow-source-limit");
    let store = FollowStore::open(&root.join("state")).unwrap();
    store
        .add(
            page("https://fixture.invalid/playlist"),
            &["https://example.test/baseline".into()],
        )
        .unwrap();
    let pending = qdlp_core::selection::PlaylistEntry {
        url: "https://example.test/pending".into(),
        title: "Pending".into(),
        thumbnail: None,
    };
    store
        .discover("page-1", std::slice::from_ref(&pending), 1000)
        .unwrap();
    let error = store
        .check_with_probe("page-1", 2000, &probes(&root), None)
        .await
        .unwrap_err();
    assert_eq!(error.to_string(), "follow_source_limit");
    let after = store.snapshot().unwrap().remove(0);
    assert_eq!(after.page.pending, [pending]);
    assert_eq!(after.seen_count, 1);
    assert_eq!(after.page.last_check, 2000);
    assert_eq!(
        after.page.last_error.as_deref(),
        Some("follow_source_limit")
    );
    assert_eq!(
        FollowStore::open(&root.join("state"))
            .unwrap()
            .snapshot()
            .unwrap()[0],
        after
    );
}

#[tokio::test]
async fn repeated_entries_do_not_hide_a_follow_listing_that_reached_its_limit() {
    let root = common::directory("follow-repeated-source-limit");
    let state = root.join("state");
    let store = FollowStore::open(&state).unwrap();
    let source = page("https://fixture.invalid/playlist-repeated");
    let probes = probes(&root);
    let error = store
        .subscribe_with_probe(source.clone(), 1000, &probes, None)
        .await
        .unwrap_err();
    assert_eq!(error.to_string(), "follow_source_limit");
    assert!(store.snapshot().unwrap().is_empty());

    store.add(source, &[]).unwrap();
    let error = store
        .check_with_probe("page-1", 2000, &probes, None)
        .await
        .unwrap_err();
    assert_eq!(error.to_string(), "follow_source_limit");
    drop(store);
    let reopened = FollowStore::open(&state).unwrap().get("page-1").unwrap();
    assert_eq!(reopened.page.last_check, 2000);
    assert_eq!(
        reopened.page.last_error.as_deref(),
        Some("follow_source_limit")
    );
    assert!(reopened.page.pending.is_empty());
    assert_eq!(reopened.seen_count, 0);
}

#[tokio::test]
async fn canceling_a_check_or_contending_for_the_probe_does_not_advance_the_schedule_or_lose_work()
{
    use std::{fs, sync::Arc, time::Duration};
    let root = common::directory("follow-check-cancel");
    let store = Arc::new(FollowStore::open(&root.join("state")).unwrap());
    store
        .add(page("https://fixture.invalid/wait"), &[])
        .unwrap();
    let probes = probes(&root);
    let before = store.snapshot().unwrap();
    let bytes = fs::read(root.join("state/follows.json")).unwrap();
    let task_store = store.clone();
    let task_probes = probes.clone();
    let task = tokio::spawn(async move {
        task_store
            .check_with_probe("page-1", 1000, &task_probes, None)
            .await
    });
    tokio::time::timeout(Duration::from_secs(5), async {
        while !probes.busy() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    let busy = store
        .check_with_probe("page-1", 2000, &probes, None)
        .await
        .unwrap_err();
    assert_eq!(busy.to_string(), "probe_busy");
    assert_eq!(store.snapshot().unwrap(), before);
    assert_eq!(fs::read(root.join("state/follows.json")).unwrap(), bytes);
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert!(!probes.busy());
    assert_eq!(store.snapshot().unwrap(), before);
    assert_eq!(fs::read(root.join("state/follows.json")).unwrap(), bytes);
    tokio::time::sleep(Duration::from_millis(100)).await;
    let reopened = ProbeService::open(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")).into(),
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
}

#[tokio::test]
async fn failure_to_save_a_probe_error_does_not_advance_the_in_memory_check_time() {
    use std::fs;
    let root = common::directory("follow-check-error-save");
    let store = FollowStore::open(&root.join("state")).unwrap();
    store
        .add(page("https://fixture.invalid/fail"), &[])
        .unwrap();
    let probes = probes(&root);
    let before = store.snapshot().unwrap();
    let bytes = fs::read(root.join("state/follows.json")).unwrap();
    fs::create_dir(root.join("state/follows.bak")).unwrap();
    assert!(
        store
            .check_with_probe("page-1", 1000, &probes, None)
            .await
            .is_err()
    );
    assert_eq!(store.snapshot().unwrap(), before);
    assert_eq!(fs::read(root.join("state/follows.json")).unwrap(), bytes);
    assert!(!probes.busy());
    fs::remove_dir(root.join("state/follows.bak")).unwrap();
    assert_eq!(
        store
            .check_with_probe("page-1", 2000, &probes, None)
            .await
            .unwrap_err()
            .to_string(),
        "errNetwork"
    );
    assert_eq!(
        FollowStore::open(&root.join("state"))
            .unwrap()
            .snapshot()
            .unwrap()[0]
            .page
            .last_check,
        2000
    );
}
#[tokio::test]
async fn invalid_check_clock_is_rejected_before_creating_any_probe_work() {
    use std::fs;
    let root = common::directory("follow-invalid-clock");
    let store = FollowStore::open(&root.join("state")).unwrap();
    store
        .add(page("https://fixture.invalid/wait"), &[])
        .unwrap();
    let probes = probes(&root);
    let before = store.snapshot().unwrap();
    assert!(
        store
            .check_with_probe("page-1", -1, &probes, None)
            .await
            .is_err()
    );
    assert_eq!(store.snapshot().unwrap(), before);
    assert!(!probes.busy());
    assert_eq!(fs::read_dir(root.join("probe-work")).unwrap().count(), 0);
}
