use qdlp_core::media::Quality;
use qdlp_engine::queue::{Download, GroupEntry, Queue, State};
use std::{fs, path::PathBuf, time::Duration};
mod common;

async fn until(queue: &Queue, predicate: impl Fn(&[Download]) -> bool) {
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if predicate(&queue.items()) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("group worker state did not arrive");
}
fn fixture(first: &str) -> (PathBuf, Queue, Vec<String>) {
    let root = common::directory("group-order");
    let queue = Queue::open(
        root.join("state"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        2,
    )
    .unwrap();
    let entries = [first, "https://fixture.invalid/group-fast"]
        .into_iter()
        .map(|url| GroupEntry {
            url: url.into(),
            title: "Synthetic".into(),
            quality: Quality::default(),
            processing: Default::default(),
        })
        .collect();
    let ids = queue
        .enqueue_group(entries, "Synthetic group".into())
        .unwrap()
        .ids;
    (root, queue, ids)
}
async fn second_finished_engine(queue: &Queue, ids: &[String]) {
    until(queue, |rows| {
        rows.iter().any(|row| {
            row.id == ids[1]
                && (row.state == State::Done
                    || row.message.as_deref() == Some("waiting_group_order"))
        })
    })
    .await;
}

#[tokio::test]
async fn an_earlier_running_group_member_publishes_before_the_finished_later_member() {
    let (root, queue, ids) = fixture("https://fixture.invalid/group-first");
    second_finished_engine(&queue, &ids).await;
    let rows = queue.items();
    assert_eq!(
        rows.iter().find(|row| row.id == ids[0]).unwrap().state,
        State::Downloading
    );
    let published_early = rows
        .iter()
        .find(|row| row.id == ids[1])
        .unwrap()
        .output
        .is_some();
    fs::write(
        root.join("state/work")
            .join(&ids[0])
            .join("release-group.json"),
        b"release",
    )
    .unwrap();
    until(&queue, |rows| {
        rows.iter().all(|row| row.state == State::Done)
    })
    .await;
    queue.shutdown().await;
    assert!(
        !published_early,
        "a later group file was published while the earlier worker was still active"
    );
    let rows = queue.items();
    let first = rows
        .iter()
        .find(|row| row.id == ids[0])
        .unwrap()
        .output
        .as_ref()
        .unwrap();
    let second = rows
        .iter()
        .find(|row| row.id == ids[1])
        .unwrap()
        .output
        .as_ref()
        .unwrap();
    assert_eq!(first.path.file_name().unwrap(), "shared.bin");
    assert_eq!(fs::read(&first.path).unwrap(), b"first");
    assert_eq!(fs::read(&second.path).unwrap(), b"second");
    assert_ne!(first.path, second.path);
    assert!(first.strong_matches().unwrap() && second.strong_matches().unwrap());
}

#[tokio::test]
async fn an_earlier_failure_or_cancellation_releases_a_finished_group_member() {
    for fail in [false, true] {
        let (root, queue, ids) = fixture(if fail {
            "https://fixture.invalid/group-first-fail"
        } else {
            "https://fixture.invalid/group-first"
        });
        second_finished_engine(&queue, &ids).await;
        assert!(
            queue
                .items()
                .iter()
                .find(|row| row.id == ids[1])
                .unwrap()
                .output
                .is_none()
        );
        if fail {
            fs::write(
                root.join("state/work")
                    .join(&ids[0])
                    .join("release-group.json"),
                b"release",
            )
            .unwrap();
        } else {
            queue.cancel(&ids[0]).await.unwrap();
        }
        until(&queue, |rows| {
            rows.iter().find(|row| row.id == ids[1]).unwrap().state == State::Done
        })
        .await;
        queue.shutdown().await;
        let rows = queue.items();
        let first = rows.iter().find(|row| row.id == ids[0]).unwrap();
        assert_eq!(
            first.state,
            if fail { State::Failed } else { State::Canceled }
        );
        assert!(first.output.is_none());
        let output = rows
            .iter()
            .find(|row| row.id == ids[1])
            .unwrap()
            .output
            .as_ref()
            .unwrap();
        assert_eq!(fs::read(&output.path).unwrap(), b"second");
        assert_eq!(fs::read_dir(root.join("outputs")).unwrap().count(), 1);
    }
}

#[tokio::test]
async fn cancelling_a_group_member_while_it_waits_never_publishes_its_ready_file() {
    let (root, queue, ids) = fixture("https://fixture.invalid/group-first");
    second_finished_engine(&queue, &ids).await;
    queue.cancel(&ids[1]).await.unwrap();
    until(&queue, |rows| {
        rows.iter().find(|row| row.id == ids[1]).unwrap().state == State::Canceled
    })
    .await;
    assert_eq!(fs::read_dir(root.join("outputs")).unwrap().count(), 0);
    fs::write(
        root.join("state/work")
            .join(&ids[0])
            .join("release-group.json"),
        b"release",
    )
    .unwrap();
    until(&queue, |rows| {
        rows.iter().find(|row| row.id == ids[0]).unwrap().state == State::Done
    })
    .await;
    queue.shutdown().await;
    let canceled = queue
        .items()
        .into_iter()
        .find(|row| row.id == ids[1])
        .unwrap();
    assert!(
        canceled.output.is_none()
            && canceled.pending_publication.is_none()
            && canceled.message.is_none()
    );
    assert_eq!(fs::read_dir(root.join("outputs")).unwrap().count(), 1);
}

#[tokio::test]
async fn a_paused_ready_group_member_can_resume_without_overwriting_the_first_output() {
    let (root, queue, ids) = fixture("https://fixture.invalid/group-first");
    second_finished_engine(&queue, &ids).await;
    queue.pause(&ids[1]).await.unwrap();
    until(&queue, |rows| {
        rows.iter().find(|row| row.id == ids[1]).unwrap().state == State::Paused
    })
    .await;
    fs::write(
        root.join("state/work")
            .join(&ids[0])
            .join("release-group.json"),
        b"release",
    )
    .unwrap();
    until(&queue, |rows| {
        rows.iter().find(|row| row.id == ids[0]).unwrap().state == State::Done
    })
    .await;
    queue.shutdown().await;
    queue.resume(&ids[1]).unwrap();
    until(&queue, |rows| {
        rows.iter().all(|row| row.state == State::Done)
    })
    .await;
    queue.shutdown().await;
    let rows = queue.items();
    let first = rows
        .iter()
        .find(|row| row.id == ids[0])
        .unwrap()
        .output
        .as_ref()
        .unwrap();
    let second = rows
        .iter()
        .find(|row| row.id == ids[1])
        .unwrap()
        .output
        .as_ref()
        .unwrap();
    assert_eq!(fs::read(&first.path).unwrap(), b"first");
    assert_eq!(fs::read(&second.path).unwrap(), b"second");
    assert_ne!(first.path, second.path);
}

#[tokio::test]
async fn an_earlier_retry_wait_does_not_deadlock_a_finished_later_group_member() {
    let (root, queue, ids) = fixture("https://fixture.invalid/group-first-retry");
    queue.configure_network(true, qdlp_core::connectivity::NetworkState::Unmetered);
    second_finished_engine(&queue, &ids).await;
    fs::write(
        root.join("state/work")
            .join(&ids[0])
            .join("release-group.json"),
        b"release",
    )
    .unwrap();
    until(&queue, |rows| {
        rows.iter().find(|row| row.id == ids[1]).unwrap().state == State::Done
    })
    .await;
    let earlier = queue
        .items()
        .into_iter()
        .find(|row| row.id == ids[0])
        .unwrap();
    assert_eq!(earlier.state, State::Queued);
    assert_eq!(earlier.message.as_deref(), Some("waiting_retry"));
    queue.cancel(&ids[0]).await.unwrap();
    until(&queue, |rows| {
        rows.iter().find(|row| row.id == ids[0]).unwrap().state == State::Canceled
    })
    .await;
    queue.shutdown().await;
}

#[tokio::test]
async fn a_loose_download_can_publish_while_an_unrelated_group_waits() {
    let (root, queue, ids) = fixture("https://fixture.invalid/group-first");
    second_finished_engine(&queue, &ids).await;
    queue.set_parallel(3);
    let loose = queue
        .enqueue("https://fixture.invalid/group-fast", Quality::default())
        .unwrap();
    until(&queue, |rows| {
        rows.iter()
            .any(|row| row.id == loose && row.state == State::Done)
    })
    .await;
    assert_eq!(
        queue
            .items()
            .iter()
            .find(|row| row.id == ids[0])
            .unwrap()
            .state,
        State::Downloading
    );
    assert!(
        queue
            .items()
            .iter()
            .find(|row| row.id == ids[1])
            .unwrap()
            .output
            .is_none()
    );
    fs::write(
        root.join("state/work")
            .join(&ids[0])
            .join("release-group.json"),
        b"release",
    )
    .unwrap();
    until(&queue, |rows| {
        rows.iter().all(|row| row.state == State::Done)
    })
    .await;
    queue.shutdown().await;
    assert_eq!(fs::read_dir(root.join("outputs")).unwrap().count(), 3);
}
