use qdlp_core::{connectivity::NetworkState, media::Quality};
use qdlp_engine::{
    conversion::SelectedInput,
    queue::{Queue, State},
};
use std::{fs, path::PathBuf, time::Duration};
mod common;
#[tokio::test]
async fn a_derived_network_wait_does_not_fail_an_admitted_job_when_the_backup_cannot_be_written() {
    let root = common::directory("network-wait-disk");
    let queue = open(&root);
    queue.configure_network(true, NetworkState::Offline);
    let id = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    let admitted = std::fs::read(root.join("state/queue.json")).unwrap();
    // No await before the obstacle: the admission is durable, the worker has not run.
    std::fs::create_dir(root.join("state/queue.bak")).unwrap();
    let mut changes = queue.subscribe();
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let item = queue.items().into_iter().find(|r| r.id == id).unwrap();
            if item.message.is_some() {
                assert_eq!(item.state, State::Queued);
                assert_eq!(item.message.as_deref(), Some("waiting_connection"));
                break;
            }
            changes.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    assert_eq!(
        std::fs::read(root.join("state/queue.json")).unwrap(),
        admitted
    );
    assert_eq!(queue.in_use(), 0);
    assert!(!root.join("state/work").join(&id).exists());
    queue.update_network(NetworkState::Metered);
    wait_for(&queue, &id, State::Queued, Some("waiting_unmetered")).await;
    assert_eq!(
        std::fs::read(root.join("state/queue.json")).unwrap(),
        admitted
    );
    std::fs::remove_dir(root.join("state/queue.bak")).unwrap();
    queue.update_network(NetworkState::Unmetered);
    wait_for(&queue, &id, State::Done, None).await;
    queue.shutdown().await;
    let reopened = open(&root);
    assert_eq!(reopened.items()[0].id, id);
    assert_eq!(reopened.items()[0].state, State::Done);
    assert!(
        reopened.items()[0]
            .output
            .as_ref()
            .unwrap()
            .matches()
            .unwrap()
    );
}
#[tokio::test]
async fn cancel_pause_and_shutdown_interrupt_retry_backoff_without_another_attempt() {
    for operation in ["cancel", "pause", "shutdown"] {
        let root = common::directory("retry-stop");
        let queue = open(&root);
        queue.configure_network(true, NetworkState::Unmetered);
        let id = queue
            .enqueue("https://fixture.invalid/network-retry", Quality::default())
            .unwrap();
        wait_for(&queue, &id, State::Queued, Some("waiting_retry")).await;
        match operation {
            "cancel" => queue.cancel(&id).await.unwrap(),
            "pause" => queue.pause(&id).await.unwrap(),
            _ => {}
        }
        queue.shutdown().await;
        queue.update_network(NetworkState::Unmetered);
        assert_eq!(
            queue.items()[0].state,
            if operation == "cancel" {
                State::Canceled
            } else {
                State::Paused
            }
        );
        assert_eq!(queue.in_use(), 0);
        assert!(queue.items()[0].output.is_none());
        assert!(
            queue.items()[0].message.is_none(),
            "A stopped task must not claim it is waiting to retry"
        );
        let work = root.join("state/work").join(&id);
        assert_eq!(
            std::fs::read_to_string(work.join("attempts.json")).unwrap(),
            "1"
        );
        assert_eq!(
            std::fs::read(work.join("Synthetic.part")).unwrap(),
            b"synthetic retried partial"
        );
        assert_eq!(open(&root).items()[0].state, queue.items()[0].state);
    }
}
#[tokio::test]
async fn a_network_failure_retries_the_same_job_and_reuses_partial_data() {
    let root = common::directory("network-retry");
    let queue = open(&root);
    queue.configure_network(true, NetworkState::Unmetered);
    let id = queue
        .enqueue("https://fixture.invalid/network-retry", Quality::default())
        .unwrap();
    wait_for(&queue, &id, State::Queued, Some("waiting_retry")).await;
    assert_eq!(queue.in_use(), 0);
    let work = root.join("state/work").join(&id);
    assert_eq!(
        std::fs::read_to_string(work.join("attempts.json")).unwrap(),
        "1"
    );
    let source = root.join("Synthetic.mp4");
    std::fs::write(
        &source,
        include_bytes!("../../../spec/vectors/local-media.json"),
    )
    .unwrap();
    let local = queue
        .enqueue_conversion(
            SelectedInput::from_native_selection(&source).unwrap(),
            "a-mp3-192",
        )
        .unwrap();
    wait_for(&queue, &local, State::Done, None).await;
    wait_for(&queue, &id, State::Done, None).await;
    queue.shutdown().await;
    let rows = queue.items();
    assert_eq!(rows.len(), 2);
    let row = rows.iter().find(|row| row.id == id).unwrap();
    assert_eq!(
        std::fs::read(&row.output.as_ref().unwrap().path).unwrap(),
        b"synthetic retried partial"
    );
    assert_eq!(
        std::fs::read_to_string(work.join("attempts.json")).unwrap(),
        "2"
    );
}
#[tokio::test]
async fn an_active_download_stops_on_metered_cost_and_resumes_its_retained_partial() {
    let root = common::directory("network-active");
    let queue = open(&root);
    queue.configure_network(true, NetworkState::Unmetered);
    let id = queue
        .enqueue("https://fixture.invalid/policy-active", Quality::default())
        .unwrap();
    let work = root.join("state/work").join(&id);
    tokio::time::timeout(Duration::from_secs(10), async {
        // File creation can be observed before the fake engine writes any bytes.
        while !std::fs::read(work.join("Synthetic.part"))
            .is_ok_and(|bytes| bytes == b"synthetic retained partial")
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    queue.update_network(NetworkState::Metered);
    wait_for(&queue, &id, State::Queued, Some("waiting_unmetered")).await;
    assert_eq!(queue.in_use(), 0);
    assert_eq!(
        std::fs::read(work.join("Synthetic.part")).unwrap(),
        b"synthetic retained partial"
    );
    assert_eq!(
        std::fs::read_to_string(work.join("attempts.json")).unwrap(),
        "1"
    );
    queue.update_network(NetworkState::Unmetered);
    wait_for(&queue, &id, State::Done, None).await;
    queue.shutdown().await;
    let output = queue.items()[0].output.clone().unwrap();
    assert_eq!(
        std::fs::read(output.path).unwrap(),
        b"synthetic retained partial"
    );
    assert_eq!(
        std::fs::read_to_string(work.join("attempts.json")).unwrap(),
        "2"
    );
}
fn open(root: &std::path::Path) -> Queue {
    let engine = PathBuf::from(env!("CARGO_BIN_EXE_fake-engine"));
    Queue::open_with_conversion(
        root.join("state"),
        root.join("outputs"),
        engine.clone(),
        engine.clone(),
        engine,
        1,
    )
    .unwrap()
}
async fn wait_for(queue: &Queue, id: &str, state: State, message: Option<&str>) {
    let mut changes = queue.subscribe();
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if queue.items().iter().any(|row| {
                row.id == id
                    && row.state == state
                    && (message.is_none() || row.message.as_deref() == message)
            }) {
                return;
            }
            let _ = changes.recv().await;
        }
    })
    .await
    .unwrap();
}
#[tokio::test]
async fn blocked_downloads_leave_slots_for_local_work_and_wake_on_policy_changes() {
    let root = common::directory("network-queue");
    let queue = open(&root);
    queue.configure_network(true, NetworkState::Offline);
    let download = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    wait_for(&queue, &download, State::Queued, Some("waiting_connection")).await;
    assert_eq!(queue.in_use(), 0);
    assert!(!root.join("state/work").join(&download).exists());
    let source = root.join("Synthetic.mp4");
    std::fs::write(
        &source,
        include_bytes!("../../../spec/vectors/local-media.json"),
    )
    .unwrap();
    let local = queue
        .enqueue_conversion(
            SelectedInput::from_native_selection(&source).unwrap(),
            "a-mp3-192",
        )
        .unwrap();
    wait_for(&queue, &local, State::Done, None).await;
    queue.update_network(NetworkState::Metered);
    wait_for(&queue, &download, State::Queued, Some("waiting_unmetered")).await;
    queue.update_network(NetworkState::CostUnknown);
    wait_for(
        &queue,
        &download,
        State::Queued,
        Some("network_cost_unknown"),
    )
    .await;
    queue.update_network(NetworkState::Unknown);
    wait_for(
        &queue,
        &download,
        State::Queued,
        Some("network_status_unknown"),
    )
    .await;
    queue.set_avoid_metered(false);
    assert_eq!(
        queue
            .items()
            .iter()
            .find(|row| row.id == download)
            .unwrap()
            .state,
        State::Queued
    );
    queue.update_network(NetworkState::CostUnknown);
    wait_for(&queue, &download, State::Done, None).await;
    queue.shutdown().await;
    assert_eq!(queue.items().len(), 2);
}
#[tokio::test]
async fn cancel_pause_and_shutdown_during_network_wait_never_restart_after_events() {
    let root = common::directory("network-control");
    let queue = open(&root);
    queue.configure_network(true, NetworkState::Metered);
    let canceled = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    let paused = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    wait_for(&queue, &canceled, State::Queued, Some("waiting_unmetered")).await;
    wait_for(&queue, &paused, State::Queued, Some("waiting_unmetered")).await;
    queue.cancel(&canceled).await.unwrap();
    queue.pause(&paused).await.unwrap();
    queue.shutdown().await;
    queue.update_network(NetworkState::Unmetered);
    assert_eq!(
        queue
            .items()
            .iter()
            .find(|row| row.id == canceled)
            .unwrap()
            .state,
        State::Canceled
    );
    assert_eq!(
        queue
            .items()
            .iter()
            .find(|row| row.id == paused)
            .unwrap()
            .state,
        State::Paused
    );
    assert_eq!(queue.in_use(), 0);
    queue.resume(&paused).unwrap();
    wait_for(&queue, &paused, State::Done, None).await;
    queue.shutdown().await;
}

#[tokio::test]
async fn seeded_queue_actions_preserve_state_and_never_overwrite_an_existing_file() {
    const JOBS: usize = 6;
    const WAITING: &str = "waiting_connection";
    let root = common::directory("queue-action-sequence");
    let mut queue = open(&root);
    queue.configure_network(true, NetworkState::Offline);
    let neighbor = root.join("outputs/Synthetic.media");
    fs::write(&neighbor, b"existing unrelated file").unwrap();
    let mut ids = Vec::with_capacity(JOBS);
    let mut expected = vec![State::Queued; JOBS];
    for _ in 0..JOBS {
        let id = queue
            .enqueue("https://fixture.invalid/trim", Quality::default())
            .unwrap();
        wait_for(&queue, &id, State::Queued, Some(WAITING)).await;
        ids.push(id);
    }

    let mut random = 0x5144_4c50_u32;
    let mut accepted = [0; 3];
    for batch in 0..4 {
        for _ in 0..12 {
            // An explicit seed reproduces both the operation and the target.
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            let index = random as usize % JOBS;
            let id = &ids[index];
            let operation = (random >> 16) % 3;
            let next = match (operation, &expected[index]) {
                (0, State::Queued) => {
                    queue.pause(id).await.unwrap();
                    State::Paused
                }
                (1, State::Queued | State::Paused) => {
                    queue.cancel(id).await.unwrap();
                    State::Canceled
                }
                (2, State::Paused | State::Canceled) => {
                    tokio::time::timeout(Duration::from_secs(3), async {
                        loop {
                            match queue.resume(id) {
                                Ok(()) => break,
                                Err(error) if error.to_string() == "already_running" => {
                                    tokio::task::yield_now().await;
                                }
                                Err(error) => panic!("resume failed: {error}"),
                            }
                        }
                    })
                    .await
                    .unwrap();
                    State::Queued
                }
                _ => continue,
            };
            accepted[operation as usize] += 1;
            let message = (next == State::Queued).then_some(WAITING);
            wait_for(&queue, id, next.clone(), message).await;
            expected[index] = next;
        }

        queue.shutdown_checked().await.unwrap();
        assert_eq!(queue.in_use(), 0);
        for state in &mut expected {
            if *state == State::Queued {
                *state = State::Paused;
            }
        }
        drop(queue);
        queue = open(&root);
        queue.configure_network(true, NetworkState::Offline);
        let reopened = queue.items();
        assert_eq!(reopened.len(), JOBS);
        for (id, state) in ids.iter().zip(&expected) {
            let row = reopened.iter().find(|row| &row.id == id).unwrap();
            assert_eq!(&row.state, state, "batch {batch}, job {id}");
            assert!(row.output.is_none());
        }
        assert_eq!(fs::read(&neighbor).unwrap(), b"existing unrelated file");
    }
    assert!(accepted.iter().all(|count| *count > 0), "{accepted:?}");

    // Release exactly two jobs after the sequence and force a filename collision.
    queue.update_network(NetworkState::Unmetered);
    for id in &ids[..2] {
        queue.resume(id).unwrap();
        wait_for(&queue, id, State::Done, None).await;
    }
    queue.shutdown_checked().await.unwrap();
    assert_eq!(queue.in_use(), 0);
    drop(queue);
    let final_queue = open(&root);
    let rows = final_queue.items();
    let mut published = Vec::new();
    for id in &ids[..2] {
        let row = rows.iter().find(|row| &row.id == id).unwrap();
        let output = row.output.as_ref().unwrap();
        assert_eq!(row.state, State::Done);
        assert!(output.matches().unwrap());
        published.push(output.path.file_name().unwrap().to_str().unwrap());
    }
    assert_eq!(published, ["Synthetic (2).media", "Synthetic (3).media"]);
    assert_eq!(fs::read(&neighbor).unwrap(), b"existing unrelated file");
    assert_eq!(fs::read_dir(root.join("outputs")).unwrap().count(), 3);
    println!("48 operations, four reopens, accepted pause/cancel/resume: {accepted:?}");
}
