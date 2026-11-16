use qdlp_core::media::Quality;
use qdlp_engine::queue::{Queue, State};
use std::{fs, path::PathBuf, time::Duration};
mod common;
fn root() -> PathBuf {
    common::directory("queue")
}
fn paused_row() -> serde_json::Value {
    serde_json::json!([{"id":"safe-test","url":"https://example.test/a","title":"T","quality":Quality::default(),"state":"paused","progress":0.,"message":null,"output":null}])
}
#[test]
fn backup_recovery_is_exposed_to_the_application() {
    let root = root();
    let data = root.join("data");
    let store = qdlp_engine::storage::AtomicStore::new(&data, "queue").unwrap();
    store.save(&paused_row()).unwrap();
    store.save(&paused_row()).unwrap();
    fs::write(data.join("queue.json"), b"broken").unwrap();
    let queue = Queue::open(
        data,
        root.join("out"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    assert!(queue.recovered_from_backup());
    assert_eq!(queue.items()[0].id, "safe-test");
}
#[cfg(windows)]
#[test]
fn startup_cleans_registered_engine_scratch_and_exposes_cleanup_blockage() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = root();
    let data = root.join("data");
    qdlp_engine::storage::AtomicStore::new(&data, "queue")
        .unwrap()
        .save(&paused_row())
        .unwrap();
    let pool =
        qdlp_engine::scratch::ScratchPool::open(data.join("work/safe-test/.engine-temp")).unwrap();
    let work = pool.create().unwrap();
    let path = work.path().to_owned();
    let file = path.join("synthetic");
    fs::write(&file, b"synthetic").unwrap();
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(file)
        .unwrap();
    assert!(work.finish().is_err());
    let queue = Queue::open(
        data.clone(),
        root.join("out"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    assert!(queue.cleanup_pending());
    assert!(path.exists());
    drop(held);
    let queue = Queue::open(
        data,
        root.join("out"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    assert!(!queue.cleanup_pending());
    assert!(!path.exists());
    assert_eq!(queue.items()[0].state, State::Paused);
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

#[test]
fn reopening_recovers_a_published_file_when_the_last_history_commit_was_lost() {
    use qdlp_engine::storage::{AtomicStore, publish_recorded};
    let root = root();
    let data = root.join("data");
    let dest = root.join("outputs");
    let source = root.join("source.mp4");
    fs::write(&source, b"synthetic media").unwrap();
    let store = AtomicStore::new(&data, "queue").unwrap();
    let output=publish_recorded(&source,&dest,"video.mp4",|publication|store.save(&serde_json::json!([{"id":"safe-test","url":"https://example.test/a","title":"Video","quality":Quality::default(),"state":"downloading","progress":99.0,"message":null,"output":null,"pending_publication":publication}]))).unwrap();
    let reopened = Queue::open(
        data,
        dest,
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    let rows = reopened.items();
    assert_eq!(rows[0].state, State::Done);
    assert_eq!(rows[0].output.as_ref().unwrap().path, output.path);
    assert!(rows[0].output.as_ref().unwrap().strong_matches().unwrap());
}

#[test]
fn a_damaged_queue_identifier_cannot_select_a_work_directory_outside_the_queue() {
    let root = root();
    let data = root.join("data");
    qdlp_engine::storage::AtomicStore::new(&data,"queue").unwrap().save(&serde_json::json!([{"id":"../outside","url":"https://example.test/a","title":"Video","quality":Quality::default(),"state":"paused","progress":0.0,"message":null,"output":null}])).unwrap();
    assert!(
        Queue::open(
            data,
            root.join("outputs"),
            PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
            1
        )
        .is_err()
    );
    assert!(!root.join("outside").exists());
}
