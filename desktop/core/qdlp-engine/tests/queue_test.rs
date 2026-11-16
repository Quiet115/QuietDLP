use qdlp_core::media::Quality;
use qdlp_engine::queue::{Queue, State};
use std::{fs, path::PathBuf, time::Duration};
fn root() -> PathBuf {
    let path = std::env::current_dir()
        .unwrap()
        .join("../../test-data")
        .join(format!(
            "queue-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
    fs::create_dir_all(&path).unwrap();
    path
}
#[tokio::test]
async fn pause_and_resume_preserve_quality_and_identity_without_real_network() {
    let root = root();
    let queue = Queue::open(
        root.join("data"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    let quality = Quality {
        height: 720,
        ..Quality::default()
    };
    let id = queue
        .enqueue("https://example.test/media", quality.clone())
        .unwrap();
    queue.pause(&id).await.unwrap();
    for _ in 0..100 {
        if queue.items()[0].state == State::Paused {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(queue.items()[0].state, State::Paused);
    assert_eq!(queue.items()[0].quality, quality);
    queue.shutdown().await;
    let reopened = Queue::open(
        root.join("data"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    assert_eq!(reopened.items()[0].id, id);
    assert_eq!(reopened.items()[0].state, State::Paused);
    reopened.resume(&id).unwrap();
    reopened.shutdown().await;
}
#[tokio::test]
async fn invalid_input_is_rejected_before_history_changes() {
    let root = root();
    let queue = Queue::open(
        root.join("data"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    assert!(
        queue
            .enqueue("file:///synthetic", Quality::default())
            .is_err()
    );
    assert!(queue.items().is_empty());
}
