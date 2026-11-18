use qdlp_core::media::Quality;
use qdlp_engine::queue::{Queue, State};
use std::{fs, path::PathBuf, time::Duration};
mod common;
#[tokio::test]
async fn filename_patterns_are_cleaned_before_persistence_and_keep_validated_trim_arguments() {
    use qdlp_core::{media::TrimRange, options::DownloadOptions};
    let root = root();
    let open = || {
        Queue::open(
            root.join("state"),
            root.join("outputs"),
            PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
            1,
        )
        .unwrap()
    };
    let queue = open();
    assert!(
        queue
            .enqueue_configured(
                "https://fixture.invalid/trim",
                Quality::default(),
                None,
                DownloadOptions {
                    filename: Some("x".repeat(513)),
                    ..Default::default()
                }
            )
            .is_err()
    );
    assert!(queue.items().is_empty());
    let mut events = queue.subscribe();
    let id = queue
        .enqueue_configured(
            "https://fixture.invalid/trim",
            Quality::default(),
            Some(TrimRange { start: 2, end: 5 }),
            DownloadOptions {
                filename: Some("../x\\y%(id)s{title}".into()),
                ..Default::default()
            },
        )
        .unwrap();
    tokio::time::timeout(Duration::from_secs(10), async {
        while !queue
            .items()
            .iter()
            .any(|row| row.id == id && matches!(row.state, State::Done | State::Failed))
        {
            events.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    queue.shutdown().await;
    let row = queue.items().into_iter().find(|row| row.id == id).unwrap();
    assert_eq!(row.state, State::Done);
    assert_eq!(row.processing.filename.as_deref(), Some("..xy(id)s{title}"));
    let args: Vec<String> =
        serde_json::from_slice(&fs::read(row.output.unwrap().path).unwrap()).unwrap();
    assert_eq!(
        args[args.iter().position(|arg| arg == "-o").unwrap() + 1],
        "..xy(id)s%(title).100B (0m02s-0m05s).%(ext)s"
    );
    assert_eq!(open().items()[0].processing, row.processing);
}
#[tokio::test]
async fn music_and_cover_choices_are_validated_persisted_and_sent_as_fixed_arguments() {
    use qdlp_core::{media::Kind, options::DownloadOptions};
    let root = root();
    let open = || {
        Queue::open(
            root.join("state"),
            root.join("outputs"),
            PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
            1,
        )
        .unwrap()
    };
    let queue = open();
    let processing = DownloadOptions {
        cover: true,
        music_tags: true,
        ..Default::default()
    };
    assert!(
        queue
            .enqueue_configured(
                "https://fixture.invalid/trim",
                Quality::default(),
                None,
                processing.clone()
            )
            .is_err()
    );
    assert!(queue.items().is_empty());
    let quality = Quality {
        kind: Kind::Audio,
        audio_format: "mp3".into(),
        audio_bitrate: 192,
        ..Default::default()
    };
    let mut events = queue.subscribe();
    let id = queue
        .enqueue_configured(
            "https://fixture.invalid/trim",
            quality,
            None,
            processing.clone(),
        )
        .unwrap();
    tokio::time::timeout(Duration::from_secs(10), async {
        while !queue
            .items()
            .iter()
            .any(|item| item.id == id && matches!(item.state, State::Done | State::Failed))
        {
            events.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    queue.shutdown().await;
    let row = queue.items().into_iter().find(|row| row.id == id).unwrap();
    assert_eq!(row.state, State::Done);
    assert_eq!(row.processing, processing);
    let args: Vec<String> =
        serde_json::from_slice(&fs::read(row.output.unwrap().path).unwrap()).unwrap();
    for flag in [
        "--no-plugin-dirs",
        "--parse-metadata",
        "--replace-in-metadata",
        "--embed-thumbnail",
    ] {
        assert!(args.iter().any(|arg| arg == flag));
    }
    assert!(
        args[args.iter().position(|arg| arg == "-o").unwrap() + 1].starts_with("%(meta_artist)")
    );
    assert_eq!(open().items()[0].processing, processing);
}
#[tokio::test]
async fn trimming_is_persisted_and_invalid_ranges_do_not_create_jobs() {
    use qdlp_core::media::TrimRange;
    let root = root();
    let open = || {
        Queue::open(
            root.join("state"),
            root.join("outputs"),
            PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
            1,
        )
        .unwrap()
    };
    let queue = open();
    assert!(
        queue
            .enqueue_trimmed(
                "https://fixture.invalid/trim",
                Quality::default(),
                Some(TrimRange { start: 20, end: 10 })
            )
            .is_err()
    );
    assert!(queue.items().is_empty());
    let range = TrimRange { start: 1, end: 3 };
    let id = queue
        .enqueue_trimmed(
            "https://fixture.invalid/trim",
            Quality::default(),
            Some(range),
        )
        .unwrap();
    let mut updates = queue.subscribe();
    tokio::time::timeout(Duration::from_secs(10), async {
        while !queue
            .items()
            .iter()
            .any(|item| item.id == id && matches!(item.state, State::Done | State::Failed))
        {
            updates.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    queue.shutdown().await;
    let row = queue.items().into_iter().find(|row| row.id == id).unwrap();
    assert_eq!(row.state, State::Done);
    assert_eq!(row.trim, Some(range));
    let output = row.output.unwrap();
    // The synthetic engine writes a fixed name; the template sent to real engines carries the range.
    let args: Vec<String> = serde_json::from_slice(&fs::read(output.path).unwrap()).unwrap();
    assert_eq!(
        args[args
            .iter()
            .position(|arg| arg == "--download-sections")
            .unwrap()
            + 1],
        "*1-3"
    );
    assert!(args.iter().any(|arg| arg == "--force-keyframes-at-cuts"));
    assert!(args[args.iter().position(|arg| arg == "-o").unwrap() + 1].contains("0m01s-0m03s"));
    let reopened = open();
    assert_eq!(reopened.items()[0].trim, Some(range));
}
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
