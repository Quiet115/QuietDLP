use qdlp_core::{
    follow::{FollowEngine, FollowedPage},
    media::Quality,
    selection::PlaylistEntry,
};
use qdlp_engine::following::FollowStore;
use std::{fs, sync::Arc};
mod common;
fn page() -> FollowedPage {
    FollowedPage {
        id: "page-1".into(),
        url: "https://example.test/channel".into(),
        title: "Synthetic page".into(),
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
fn listed(first: usize, count: usize) -> Vec<PlaylistEntry> {
    (first..first + count)
        .map(|n| PlaylistEntry {
            url: format!("https://example.test/item/{n}"),
            title: format!("Item {n}"),
            thumbnail: None,
        })
        .collect()
}
#[test]
fn changing_quality_keeps_pending_seen_counter_and_other_options_and_preserves_old_state_on_failure()
 {
    let root = common::directory("follow-quality-option");
    let store = FollowStore::open(&root).unwrap();
    store
        .add(page(), &["https://example.test/baseline".into()])
        .unwrap();
    let entries = listed(0, 2);
    store.discover("page-1", &entries, 1000).unwrap();
    let before = store
        .acknowledge_accepted("page-1", &[entries[0].url.clone()])
        .unwrap();
    let quality = Quality {
        kind: qdlp_core::media::Kind::Audio,
        height: 0,
        audio_format: "mp3".into(),
        audio_bitrate: 128,
    };
    let changed = store.set_quality("page-1", quality.clone()).unwrap();
    assert_eq!(changed.page.quality, quality);
    assert_eq!(changed.page.pending, before.page.pending);
    assert_eq!(changed.seen_count, before.seen_count);
    assert_eq!(changed.page.counter, 1);
    assert_eq!(changed.page.auto, before.page.auto);
    assert_eq!(changed.page.days, before.page.days);
    assert_eq!(changed.page.last_check, before.page.last_check);
    assert_eq!(
        FollowStore::open(&root).unwrap().get("page-1").unwrap(),
        changed
    );
    let bytes = fs::read(root.join("follows.json")).unwrap();
    fs::rename(root.join("follows.bak"), root.join("held-backup")).unwrap();
    fs::create_dir(root.join("follows.bak")).unwrap();
    assert_eq!(store.set_quality("page-1", quality).unwrap(), changed);
    assert!(store.set_quality("page-1", Quality::default()).is_err());
    assert_eq!(store.get("page-1").unwrap(), changed);
    assert_eq!(fs::read(root.join("follows.json")).unwrap(), bytes);
    assert!(
        store
            .set_quality(
                "page-1",
                Quality {
                    kind: qdlp_core::media::Kind::Photo,
                    ..Default::default()
                }
            )
            .is_err()
    );
}
#[test]
fn changing_automatic_mode_preserves_discoveries_seen_and_the_download_counter() {
    let root = common::directory("follow-automatic-option");
    let store = FollowStore::open(&root).unwrap();
    store
        .add(page(), &["https://example.test/baseline".into()])
        .unwrap();
    let entries = listed(0, 3);
    store.discover("page-1", &entries, 1000).unwrap();
    let before = store
        .acknowledge_accepted("page-1", &[entries[0].url.clone()])
        .unwrap();
    let changed = store.set_automatic("page-1", false).unwrap();
    assert!(!changed.page.auto);
    assert_eq!(changed.page.pending, before.page.pending);
    assert_eq!(changed.page.counter, 1);
    assert_eq!(changed.seen_count, 2);
    assert_eq!(changed.page.last_check, 1000);
    assert_eq!(changed.page.days, 1.0);
    assert_eq!(changed.page.quality, before.page.quality);
    assert_eq!(
        FollowStore::open(&root).unwrap().get("page-1").unwrap(),
        changed
    );
}
#[test]
fn changing_the_interval_uses_the_portable_limits_without_resetting_discoveries() {
    let root = common::directory("follow-interval-option");
    let store = FollowStore::open(&root).unwrap();
    store.add(page(), &[]).unwrap();
    store.discover("page-1", &listed(0, 2), 1000).unwrap();
    let before = store.get("page-1").unwrap();
    let changed = store.set_interval("page-1", 0.026).unwrap();
    assert_eq!(changed.page.days, 0.03);
    assert_eq!(changed.page.pending, before.page.pending);
    assert_eq!(changed.page.last_check, 1000);
    assert_eq!(changed.page.auto, before.page.auto);
    assert_eq!(changed.seen_count, 0);
    assert_eq!(changed.page.counter, 0);
    assert_eq!(store.set_interval("page-1", 0.0).unwrap().page.days, 0.02);
    assert_eq!(
        store.set_interval("page-1", 5000.0).unwrap().page.days,
        3650.0
    );
    let fallback = store.set_interval("page-1", f64::NAN).unwrap();
    assert_eq!(fallback.page.days, 1.0);
    assert_eq!(
        FollowStore::open(&root).unwrap().get("page-1").unwrap(),
        fallback
    );
}
#[test]
fn failed_or_noop_option_changes_do_not_publish_a_change_or_advance_memory() {
    let root = common::directory("follow-option-failure");
    let store = FollowStore::open(&root).unwrap();
    store.add(page(), &[]).unwrap();
    store.discover("page-1", &listed(0, 2), 1000).unwrap();
    let before = store.get("page-1").unwrap();
    let bytes = fs::read(root.join("follows.json")).unwrap();
    let mut changes = store.subscribe_changes();
    store.set_automatic("page-1", true).unwrap();
    store.set_interval("page-1", 1.0).unwrap();
    assert!(!changes.has_changed().unwrap());
    assert_eq!(fs::read(root.join("follows.json")).unwrap(), bytes);
    fs::rename(root.join("follows.bak"), root.join("held-backup")).unwrap();
    fs::create_dir(root.join("follows.bak")).unwrap();
    assert!(store.set_automatic("page-1", false).is_err());
    assert!(store.set_interval("page-1", 2.0).is_err());
    assert!(!changes.has_changed().unwrap());
    assert_eq!(store.get("page-1").unwrap(), before);
    assert_eq!(fs::read(root.join("follows.json")).unwrap(), bytes);
    fs::remove_dir(root.join("follows.bak")).unwrap();
    fs::rename(root.join("held-backup"), root.join("follows.bak")).unwrap();
    store.set_automatic("page-1", false).unwrap();
    assert!(changes.has_changed().unwrap());
    changes.borrow_and_update();
    let saved = fs::read(root.join("follows.json")).unwrap();
    assert_eq!(
        store.set_interval("../missing", 2.0).unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
    assert!(!changes.has_changed().unwrap());
    assert_eq!(fs::read(root.join("follows.json")).unwrap(), saved);
}
#[test]
fn concurrent_option_changes_do_not_replace_each_others_fields() {
    let root = common::directory("follow-options-concurrent");
    let store = FollowStore::open(&root).unwrap();
    store
        .add(page(), &["https://example.test/baseline".into()])
        .unwrap();
    store.discover("page-1", &listed(0, 2), 1000).unwrap();
    let start = std::sync::Barrier::new(3);
    std::thread::scope(|scope| {
        let automatic = scope.spawn(|| {
            start.wait();
            store.set_automatic("page-1", false).unwrap();
        });
        let interval = scope.spawn(|| {
            start.wait();
            store.set_interval("page-1", 2.0).unwrap();
        });
        start.wait();
        automatic.join().unwrap();
        interval.join().unwrap();
    });
    let result = FollowStore::open(&root).unwrap().get("page-1").unwrap();
    assert!(!result.page.auto);
    assert_eq!(result.page.days, 2.0);
    assert_eq!(result.page.last_check, 1000);
    assert_eq!(result.seen_count, 1);
    assert_eq!(result.page.pending, listed(0, 2));
}
#[test]
fn five_hundred_and_one_pending_items_survive_reopen_without_being_marked_seen() {
    let root = common::directory("follow-overflow");
    let store = FollowStore::open(&root).unwrap();
    store.add(page(), &[]).unwrap();
    let entries = listed(0, 501);
    let snapshot = store.discover("page-1", &entries, 1000).unwrap();
    assert_eq!(snapshot.page.pending, entries);
    assert!(snapshot.overflow);
    assert_eq!(snapshot.seen_count, 0);
    drop(store);
    let store = FollowStore::open(&root).unwrap();
    let first = store.snapshot().unwrap().remove(0);
    assert_eq!(first.page.pending, entries);
    assert!(first.overflow);
    store.discover("page-1", &entries, 2000).unwrap();
    assert_eq!(store.snapshot().unwrap()[0].page.pending.len(), 501);
    let accepted = store
        .acknowledge_accepted("page-1", &[entries[0].url.clone()])
        .unwrap();
    assert_eq!(accepted.seen_count, 1);
    assert_eq!(accepted.page.pending, entries[1..]);
    assert!(!accepted.overflow);
    let store = FollowStore::open(&root).unwrap();
    let after = store.discover("page-1", &entries, 3000).unwrap();
    assert_eq!(after.seen_count, 1);
    assert_eq!(after.page.pending, entries[1..]);
}
#[test]
fn failed_discovery_or_acceptance_write_never_advances_memory_or_marks_unqueued_items_seen() {
    let root = common::directory("follow-commit-failure");
    let store = FollowStore::open(&root).unwrap();
    store.add(page(), &[]).unwrap();
    let primary = fs::read(root.join("follows.json")).unwrap();
    fs::create_dir(root.join("follows.bak")).unwrap();
    assert!(store.discover("page-1", &listed(0, 2), 1000).is_err());
    assert_eq!(fs::read(root.join("follows.json")).unwrap(), primary);
    assert!(store.snapshot().unwrap()[0].page.pending.is_empty());
    fs::remove_dir(root.join("follows.bak")).unwrap();
    let pending = store.discover("page-1", &listed(0, 2), 1000).unwrap();
    let primary = fs::read(root.join("follows.json")).unwrap();
    fs::rename(root.join("follows.bak"), root.join("held-backup")).unwrap();
    fs::create_dir(root.join("follows.bak")).unwrap();
    assert!(
        store
            .acknowledge_accepted("page-1", &[listed(0, 1)[0].url.clone()])
            .is_err()
    );
    assert_eq!(fs::read(root.join("follows.json")).unwrap(), primary);
    assert_eq!(store.snapshot().unwrap()[0], pending);
    fs::remove_dir(root.join("follows.bak")).unwrap();
    fs::rename(root.join("held-backup"), root.join("follows.bak")).unwrap();
    assert_eq!(
        FollowStore::open(&root).unwrap().snapshot().unwrap()[0],
        pending
    );
    assert_eq!(
        store
            .acknowledge_accepted("page-1", &[listed(0, 1)[0].url.clone()])
            .unwrap()
            .seen_count,
        1
    );
}
#[test]
fn invalid_inputs_and_unconfirmed_links_cannot_change_a_follow_record() {
    let root = common::directory("follow-invalid");
    let store = FollowStore::open(&root).unwrap();
    let mut invalid = page();
    invalid.id = "../outside".into();
    assert!(store.add(invalid, &[]).is_err());
    assert!(!root.join("follows.json").exists());
    store
        .add(page(), &["https://example.test/item/0".into()])
        .unwrap();
    assert!(store.add(page(), &[]).is_err());
    let before = fs::read(root.join("follows.json")).unwrap();
    for url in [
        "file:///synthetic",
        "https://name:secret@example.test/a",
        "not a link",
    ] {
        let mut bad = listed(0, 1);
        bad[0].url = url.into();
        assert!(store.discover("page-1", &bad, 1000).is_err());
    }
    assert!(store.discover("../outside", &listed(0, 1), 1000).is_err());
    assert!(store.discover("page-1", &listed(0, 1), -1).is_err());
    assert!(
        store
            .acknowledge_accepted("page-1", &["https://example.test/not-pending".into()])
            .is_err()
    );
    assert_eq!(fs::read(root.join("follows.json")).unwrap(), before);
    assert_eq!(store.snapshot().unwrap()[0].seen_count, 1);
    assert!(store.snapshot().unwrap()[0].page.pending.is_empty());
}
#[test]
fn typed_corruption_recovers_backup_and_a_future_store_is_never_downgraded() {
    let root = common::directory("follow-recovery");
    let store = FollowStore::open(&root).unwrap();
    store.add(page(), &[]).unwrap();
    store.discover("page-1", &listed(0, 1), 1000).unwrap();
    let original = fs::read(root.join("follows.json")).unwrap();
    let mut invalid: serde_json::Value = serde_json::from_slice(&original).unwrap();
    invalid["value"]["records"][0]["seen"] = serde_json::json!(["file:///forbidden"]);
    fs::write(
        root.join("follows.json"),
        serde_json::to_vec(&invalid).unwrap(),
    )
    .unwrap();
    let recovered = FollowStore::open(&root).unwrap();
    assert!(recovered.recovered_from_backup());
    assert_eq!(recovered.snapshot().unwrap().len(), 1);
    assert!(recovered.snapshot().unwrap()[0].page.pending.is_empty());
    let backup = fs::read(root.join("follows.bak")).unwrap();
    recovered.discover("page-1", &listed(0, 1), 2000).unwrap();
    assert_eq!(fs::read(root.join("follows.bak")).unwrap(), backup);
    let future = serde_json::json!({"version":2,"value":{"records":[]}}).to_string();
    fs::write(root.join("follows.json"), &future).unwrap();
    assert!(matches!(FollowStore::open(&root),Err(e) if e.kind()==std::io::ErrorKind::Unsupported));
    assert!(recovered.discover("page-1", &listed(1, 1), 3000).is_err());
    assert_eq!(
        fs::read_to_string(root.join("follows.json")).unwrap(),
        future
    );
}
#[test]
fn concurrent_discoveries_do_not_lose_pending_items_or_duplicate_the_same_link() {
    let root = common::directory("follow-concurrent");
    let store = Arc::new(FollowStore::open(&root).unwrap());
    store.add(page(), &[]).unwrap();
    let threads: Vec<_> = (0..8)
        .map(|n| {
            let store = store.clone();
            std::thread::spawn(move || store.discover("page-1", &listed(n * 70, 70), 1000).unwrap())
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    let snapshot = store.snapshot().unwrap().remove(0);
    assert_eq!(snapshot.page.pending.len(), 560);
    assert!(snapshot.overflow);
    let store = FollowStore::open(&root).unwrap();
    assert_eq!(
        store
            .discover("page-1", &listed(0, 560), 2000)
            .unwrap()
            .page
            .pending
            .len(),
        560
    );
}

#[test]
fn malformed_pending_rows_and_duplicate_ids_are_recovered_without_silent_omission() {
    for fault in [
        "pending-local",
        "pending-duplicate",
        "unknown-field",
        "duplicate-id",
    ] {
        let root = common::directory(fault);
        let store = FollowStore::open(&root).unwrap();
        store.add(page(), &[]).unwrap();
        store.discover("page-1", &listed(0, 2), 1000).unwrap();
        let mut damaged: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join("follows.json")).unwrap()).unwrap();
        match fault {
            "pending-local" => {
                damaged["value"]["records"][0]["page"]["pending"][0]["u"] =
                    "file:///synthetic".into()
            }
            "pending-duplicate" => {
                let duplicate = damaged["value"]["records"][0]["page"]["pending"][0].clone();
                damaged["value"]["records"][0]["page"]["pending"]
                    .as_array_mut()
                    .unwrap()
                    .push(duplicate);
            }
            "unknown-field" => {
                damaged["value"]["records"][0]["page"]["unrecognized_future_data"] = true.into()
            }
            _ => {
                let duplicate = damaged["value"]["records"][0].clone();
                damaged["value"]["records"]
                    .as_array_mut()
                    .unwrap()
                    .push(duplicate);
            }
        }
        fs::write(
            root.join("follows.json"),
            serde_json::to_vec(&damaged).unwrap(),
        )
        .unwrap();
        let recovered = FollowStore::open(&root).unwrap();
        assert!(recovered.recovered_from_backup(), "{fault}");
        assert_eq!(recovered.snapshot().unwrap().len(), 1);
        assert!(recovered.snapshot().unwrap()[0].page.pending.is_empty());
        let backup = fs::read(root.join("follows.bak")).unwrap();
        recovered.discover("page-1", &listed(0, 2), 2000).unwrap();
        assert_eq!(fs::read(root.join("follows.bak")).unwrap(), backup);
    }
}
#[test]
fn no_op_acknowledgment_and_repeated_poll_do_not_write_the_store() {
    let root = common::directory("follow-no-op");
    let store = FollowStore::open(&root).unwrap();
    store.add(page(), &[]).unwrap();
    let expected = store.discover("page-1", &listed(0, 2), 1000).unwrap();
    let primary = fs::read(root.join("follows.json")).unwrap();
    let backup = fs::read(root.join("follows.bak")).unwrap();
    // A real write would fail here. No-ops must preserve both files and memory.
    fs::rename(root.join("follows.bak"), root.join("held-backup")).unwrap();
    fs::create_dir(root.join("follows.bak")).unwrap();
    assert_eq!(store.acknowledge_accepted("page-1", &[]).unwrap(), expected);
    assert_eq!(
        store.discover("page-1", &listed(0, 2), 1000).unwrap(),
        expected
    );
    assert_eq!(fs::read(root.join("follows.json")).unwrap(), primary);
    assert_eq!(fs::read(root.join("held-backup")).unwrap(), backup);
}

#[test]
fn rich_portable_page_metadata_is_kept_without_inventing_an_executable_job() {
    let root = common::directory("follow-rich-reference");
    let vectors: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/vectors/follow.json")).unwrap();
    let decoded = qdlp_core::follow::decode_pages(&vectors["rich"].to_string()).unwrap();
    assert_eq!(decoded.omitted, 0);
    let page = decoded.pages[0].clone();
    let store = FollowStore::open(&root).unwrap();
    store.add(page.clone(), &[]).unwrap();
    let snapshot = FollowStore::open(&root)
        .unwrap()
        .snapshot()
        .unwrap()
        .remove(0);
    assert_eq!(snapshot.page, page);
    assert_eq!(snapshot.seen_count, 0);
}

#[test]
fn retrying_a_committed_ack_is_idempotent_and_cannot_ack_an_unlisted_link() {
    let root = common::directory("follow-ack-retry");
    let store = FollowStore::open(&root).unwrap();
    store.add(page(), &[]).unwrap();
    store.discover("page-1", &listed(0, 2), 1000).unwrap();
    let url = listed(0, 1)[0].url.clone();
    let committed = store
        .acknowledge_accepted("page-1", std::slice::from_ref(&url))
        .unwrap();
    let primary = fs::read(root.join("follows.json")).unwrap();
    let backup = fs::read(root.join("follows.bak")).unwrap();
    let store = FollowStore::open(&root).unwrap();
    assert_eq!(
        store
            .acknowledge_accepted("page-1", std::slice::from_ref(&url))
            .unwrap(),
        committed
    );
    assert_eq!(fs::read(root.join("follows.json")).unwrap(), primary);
    assert_eq!(fs::read(root.join("follows.bak")).unwrap(), backup);
    assert!(
        store
            .acknowledge_accepted("page-1", &[url, "https://example.test/unlisted".into()])
            .is_err()
    );
    assert_eq!(store.snapshot().unwrap()[0], committed);
}
