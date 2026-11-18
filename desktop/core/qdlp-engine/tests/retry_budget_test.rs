use qdlp_core::{connectivity::NetworkState, media::Quality};
use qdlp_engine::queue::{Queue, State};
use std::{path::PathBuf, time::Duration};
mod common;
#[tokio::test]
#[ignore = "Exercises the six real 5–30-second backoffs; run explicitly for retry-policy changes"]
async fn persistent_network_failure_stops_after_six_retries_without_creating_new_jobs() {
    let root = common::directory("retry-budget");
    let queue = Queue::open(
        root.join("state"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Unmetered);
    let mut changes = queue.subscribe();
    let id = queue
        .enqueue(
            "https://fixture.invalid/final-error/retry-budget",
            Quality::default(),
        )
        .unwrap();
    let mut starts = 0;
    tokio::time::timeout(Duration::from_secs(150), async {
        loop {
            let change = changes.recv().await.unwrap();
            assert_eq!(change.item.id, id);
            if change.item.state == State::Downloading {
                starts += 1;
            }
            if change.item.state == State::Failed {
                break;
            }
        }
    })
    .await
    .unwrap();
    queue.shutdown().await;
    assert_eq!(starts, 7);
    assert_eq!(queue.items().len(), 1);
    let row = queue.items().remove(0);
    assert_eq!(row.state, State::Failed);
    assert_eq!(row.message.as_deref(), Some("errNetwork"));
    assert!(row.output.is_none());
    assert!(row.pending_publication.is_none());
    assert_eq!(queue.in_use(), 0);
}
