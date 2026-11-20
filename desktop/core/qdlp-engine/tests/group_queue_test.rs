use qdlp_core::{connectivity::NetworkState, media::Quality};
use qdlp_engine::queue::{GroupControl, GroupEntry, Queue, State};
use std::{fs, path::PathBuf, time::Duration};
mod common;

fn entry(url: &str) -> GroupEntry {
    GroupEntry {
        url: url.into(),
        title: "Synthetic entry".into(),
        quality: Quality::default(),
        processing: Default::default(),
    }
}

async fn wait_for_states(queue: &Queue, expected: &[(&str, State)]) {
    let mut changes = queue.subscribe();
    tokio::time::timeout(Duration::from_secs(8), async {
        loop {
            let rows = queue.items();
            if expected.iter().all(|(id, state)| {
                rows.iter()
                    .any(|item| item.id == *id && &item.state == state)
            }) {
                return;
            }
            changes.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn group_controls_preserve_unrelated_jobs_and_never_resume_a_canceled_member() {
    let root = common::directory("group-controls");
    let open = || {
        Queue::open(
            root.join("state"),
            root.join("outputs"),
            PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
            2,
        )
        .unwrap()
    };
    let queue = open();
    queue.configure_network(true, NetworkState::Offline);
    let group = queue
        .enqueue_group(
            vec![
                entry("https://fixture.invalid/one"),
                entry("https://fixture.invalid/two"),
            ],
            "Group controls".into(),
        )
        .unwrap();
    let separate = queue
        .enqueue("https://fixture.invalid/separate", Quality::default())
        .unwrap();
    let first = group.ids[0].as_str();
    let second = group.ids[1].as_str();
    let group_id = queue
        .items()
        .into_iter()
        .find(|item| item.id == first)
        .unwrap()
        .group
        .unwrap()
        .id;

    let paused = queue
        .control_group(&group_id, GroupControl::Pause)
        .await
        .unwrap();
    assert_eq!((paused.requested, paused.failed), (2, 0));
    wait_for_states(
        &queue,
        &[
            (first, State::Paused),
            (second, State::Paused),
            (&separate, State::Queued),
        ],
    )
    .await;

    queue.cancel(first).await.unwrap();
    let resumed = queue
        .control_group(&group_id, GroupControl::Resume)
        .await
        .unwrap();
    assert_eq!((resumed.requested, resumed.failed), (1, 0));
    wait_for_states(
        &queue,
        &[
            (first, State::Canceled),
            (second, State::Queued),
            (&separate, State::Queued),
        ],
    )
    .await;

    let canceled = queue
        .control_group(&group_id, GroupControl::Cancel)
        .await
        .unwrap();
    assert_eq!((canceled.requested, canceled.failed), (1, 0));
    wait_for_states(
        &queue,
        &[
            (first, State::Canceled),
            (second, State::Canceled),
            (&separate, State::Queued),
        ],
    )
    .await;
    assert!(
        queue
            .control_group("missing-group", GroupControl::Cancel)
            .await
            .is_err()
    );
    queue.shutdown_checked().await.unwrap();
    let reopened = open().items();
    assert!(
        reopened
            .iter()
            .filter(|item| group.ids.contains(&item.id))
            .all(|item| item.state == State::Canceled)
    );
}

#[tokio::test]
async fn a_group_cancel_reports_failed_writes_without_losing_the_paused_jobs() {
    let root = common::directory("group-control-write-failure");
    let queue = Queue::open(
        root.join("state"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Offline);
    let group = queue
        .enqueue_group(
            vec![
                entry("https://fixture.invalid/a"),
                entry("https://fixture.invalid/b"),
            ],
            "Paused pair".into(),
        )
        .unwrap();
    queue.shutdown_checked().await.unwrap();
    let rows = queue.items();
    assert!(rows.iter().all(|item| item.state == State::Paused));
    let group_id = &rows[0].group.as_ref().unwrap().id;
    let main = root.join("state/queue.json");
    let before = fs::read(&main).unwrap();
    let backup = root.join("state/queue.bak");
    let held = root.join("state/fixture-backup");
    fs::rename(&backup, &held).unwrap();
    fs::create_dir(&backup).unwrap();

    let blocked = queue
        .control_group(group_id, GroupControl::Cancel)
        .await
        .unwrap();
    assert_eq!((blocked.requested, blocked.failed), (0, 2));
    assert_eq!(fs::read(&main).unwrap(), before);
    assert!(queue.items().iter().all(|item| item.state == State::Paused));

    fs::remove_dir(&backup).unwrap();
    fs::rename(&held, &backup).unwrap();
    let retried = queue
        .control_group(group_id, GroupControl::Cancel)
        .await
        .unwrap();
    assert_eq!((retried.requested, retried.failed), (2, 0));
    assert_eq!(queue.items().len(), group.ids.len());
    assert!(
        queue
            .items()
            .iter()
            .all(|item| item.state == State::Canceled)
    );
}
#[tokio::test]
async fn a_group_is_validated_and_saved_as_one_unit_before_any_work_starts() {
    let root = common::directory("group-atomic");
    let open = || {
        Queue::open(
            root.join("state"),
            root.join("outputs"),
            PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
            2,
        )
        .unwrap()
    };
    let queue = open();
    queue.configure_network(true, NetworkState::Offline);
    assert!(
        queue
            .enqueue_group(
                vec![
                    entry("https://fixture.invalid/one"),
                    entry("file:///not-allowed")
                ],
                "Synthetic group".into()
            )
            .is_err()
    );
    assert!(queue.items().is_empty());
    assert!(!root.join("state/queue.json").exists());
    let accepted = queue
        .enqueue_group(
            vec![
                entry("https://fixture.invalid/one"),
                entry("https://fixture.invalid/two"),
            ],
            "Synthetic group".into(),
        )
        .unwrap();
    assert_eq!(accepted.ids.len(), 2);
    assert!(accepted.warning.is_none());
    let rows = queue.items();
    assert_eq!(rows.len(), 2);
    let first = rows.iter().find(|row| row.id == accepted.ids[0]).unwrap();
    let second = rows.iter().find(|row| row.id == accepted.ids[1]).unwrap();
    assert_eq!(
        first.group.as_ref().unwrap().id,
        second.group.as_ref().unwrap().id
    );
    assert_eq!(first.group.as_ref().unwrap().index, 0);
    assert_eq!(second.group.as_ref().unwrap().index, 1);
    assert_eq!(first.group.as_ref().unwrap().title, "Synthetic group");
    queue.shutdown().await;
    let before = fs::read(root.join("state/queue.json")).unwrap();
    fs::rename(
        root.join("state/queue.bak"),
        root.join("state/queue.saved-backup"),
    )
    .unwrap();
    fs::create_dir(root.join("state/queue.bak")).unwrap();
    assert!(
        queue
            .enqueue_group(
                vec![
                    entry("https://fixture.invalid/three"),
                    entry("https://fixture.invalid/four")
                ],
                "Another group".into()
            )
            .is_err()
    );
    assert_eq!(fs::read(root.join("state/queue.json")).unwrap(), before);
    assert_eq!(queue.items().len(), 2);
    let reopened = open().items();
    assert_eq!(reopened.len(), 2);
    assert!(
        reopened
            .iter()
            .all(|row| row.group.as_ref().unwrap().id == first.group.as_ref().unwrap().id)
    );
    assert_eq!(
        reopened
            .iter()
            .map(|row| row.group.as_ref().unwrap().index)
            .collect::<Vec<_>>(),
        vec![0, 1]
    );
}
#[tokio::test]
async fn invalid_group_limits_and_repeated_links_never_create_jobs() {
    let root = common::directory("group-invalid");
    let queue = Queue::open(
        root.join("state"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    for entries in [
        vec![],
        vec![
            entry("https://fixture.invalid/"),
            entry("https://fixture.invalid"),
        ],
        (0..1001)
            .map(|n| entry(&format!("https://fixture.invalid/{n}")))
            .collect(),
    ] {
        assert!(
            queue
                .enqueue_group(entries, "Synthetic group".into())
                .is_err()
        );
    }
    assert!(
        queue
            .enqueue_group(vec![entry("https://fixture.invalid/one")], "x".repeat(201))
            .is_err()
    );
    assert!(queue.items().is_empty());
    assert!(!root.join("state/queue.json").exists());
}
#[test]
#[ignore = "explicit 5000-row engine lookup measurement; not a native window benchmark"]
fn measure_group_duplicate_lookup_with_five_thousand_history_rows() {
    use qdlp_engine::{queue::Download, storage::AtomicStore};
    let root = common::directory("group-lookup-5000");
    let rows=(0..5000).map(|index|serde_json::from_value::<Download>(serde_json::json!({"id":format!("history-{index}"),"url":format!("https://fixture.invalid/history/{index}"),"title":"Synthetic historical description","quality":Quality::default(),"state":"done","progress":100.0,"message":null,"output":null})).unwrap()).collect::<Vec<_>>();
    AtomicStore::new(&root.join("state"), "queue")
        .unwrap()
        .save(&rows)
        .unwrap();
    let queue = Queue::open(
        root.join("state"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    let sources = (0..1000)
        .map(|index| {
            (
                format!("https://fixture.invalid/request/{index}"),
                qdlp_core::media::Kind::Video,
            )
        })
        .collect::<Vec<_>>();
    let started = std::time::Instant::now();
    for (url, kind) in &sources {
        assert!(queue.find_duplicate(url, *kind).unwrap().is_none());
    }
    let repeated_ms = started.elapsed().as_secs_f64() * 1000.0;
    let mut measurements = Vec::new();
    for _ in 0..5 {
        let started = std::time::Instant::now();
        assert!(queue.find_first_duplicate(&sources).unwrap().is_none());
        measurements.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    measurements.sort_by(f64::total_cmp);
    assert_eq!(queue.items().len(), 5000);
    println!(
        "{}",
        serde_json::json!({"historyRows":5000,"requestedLinks":1000,"repeatedLookupMs":repeated_ms,"batchMedianMs":measurements[2],"batchMaxMs":measurements[4],"nativeWindow":false})
    );
}
