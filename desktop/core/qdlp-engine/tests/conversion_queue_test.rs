use qdlp_engine::{
    conversion::SelectedInput,
    queue::{Queue, State},
};
use std::{path::Path, time::Duration};
mod common;

fn queue(root: &Path) -> Queue {
    let engine = Path::new(env!("CARGO_BIN_EXE_fake-engine")).to_owned();
    Queue::open_with_conversion(
        root.join("data"),
        root.join("outputs"),
        engine.clone(),
        engine.clone(),
        engine,
        1,
    )
    .unwrap()
}
async fn finished(queue: &Queue, id: &str) {
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if queue
                .items()
                .iter()
                .any(|r| r.id == id && matches!(r.state, State::Done | State::Failed))
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
}

#[cfg(windows)]
#[tokio::test]
#[ignore = "uses the project's locally verified FFmpeg and FFprobe binaries"]
async fn real_conversion_keeps_the_video_bitstream_or_encodes_new_audio() {
    use std::{fs, process::Command};
    let root = common::directory("convert-copy-and-encode");
    let engines = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../app/src-tauri/resources/engines")
        .canonicalize()
        .unwrap();
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/engines.json")).unwrap();
    let engine = |name: &str| {
        let file = engines.join(name);
        qdlp_engine::engines::verify_sha256(
            &fs::read(&file).unwrap(),
            manifest[name]["sha256"].as_str().unwrap(),
        )
        .unwrap();
        file
    };
    let ffmpeg = engine("ffmpeg.exe");
    let ffprobe = engine("ffprobe.exe");
    let run = |command: &mut Command| {
        let output = command.current_dir(&root).output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    };
    run(Command::new(&ffmpeg).args([
        "-nostdin",
        "-v",
        "error",
        "-f",
        "lavfi",
        "-i",
        "testsrc2=s=160x90:r=15:d=2",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=440:duration=2",
        "-c:v",
        "libx264",
        "-threads",
        "1",
        "-c:a",
        "aac",
        "original.mp4",
    ]));
    let original = root.join("original.mp4");
    let original_bytes = fs::read(&original).unwrap();
    let open = || {
        Queue::open_with_conversion(
            root.join("state"),
            root.join("outputs"),
            ffmpeg.clone(),
            ffmpeg.clone(),
            ffprobe.clone(),
            1,
        )
        .unwrap()
    };
    let queue = open();
    let selected = SelectedInput::from_native_selection(&original).unwrap();
    let mut converted = Vec::new();
    for target in ["v-mkv", "a-mp3-192"] {
        let id = queue.enqueue_conversion(selected.clone(), target).unwrap();
        finished(&queue, &id).await;
        let item = queue.items().into_iter().find(|row| row.id == id).unwrap();
        assert_eq!(item.state, State::Done, "{:?}", item.message);
        let output = item.output.unwrap();
        assert!(output.strong_matches().unwrap());
        converted.push((id, output));
    }
    let h264 = |file: &Path| {
        run(Command::new(&ffmpeg)
            .args(["-nostdin", "-v", "error", "-i"])
            .arg(file)
            .args(["-map", "0:v:0", "-c", "copy", "-f", "h264", "pipe:1"]))
    };
    let original_bitstream = h264(&original);
    assert!(!original_bitstream.is_empty());
    assert_eq!(h264(&converted[0].1.path), original_bitstream);
    assert_eq!(converted[0].1.path.extension().unwrap(), "mkv");
    let audio = run(Command::new(&ffprobe)
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_name",
            "-of",
            "json",
        ])
        .arg(&converted[1].1.path));
    let metadata: serde_json::Value = serde_json::from_slice(&audio).unwrap();
    assert_eq!(
        metadata["streams"],
        serde_json::json!([{"codec_name": "mp3"}])
    );
    assert_eq!(fs::read(&original).unwrap(), original_bytes);
    queue.shutdown_checked().await.unwrap();
    drop(queue);
    let restored = open();
    for (id, output) in converted {
        let item = restored
            .items()
            .into_iter()
            .find(|row| row.id == id)
            .unwrap();
        assert_eq!(item.state, State::Done);
        assert_eq!(item.output.unwrap().sha256, output.sha256);
    }
}
#[tokio::test]
async fn reopening_a_slideshow_never_recovers_authority_to_read_its_original_files() {
    use qdlp_engine::queue::Job;
    let root = common::directory("slideshow-reopen");
    let old = queue(&root);
    let image = root.join("fixture-image-private.png");
    let audio = root.join("fixture-song-private.wav");
    std::fs::write(&image, b"synthetic photo bytes").unwrap();
    std::fs::write(&audio, b"synthetic audio bytes").unwrap();
    let photos = || vec![SelectedInput::from_native_selection(&image).unwrap()];
    let song = || SelectedInput::from_native_selection(&audio).unwrap();
    let id = old.enqueue_slideshow(photos(), song(), 15).unwrap();
    let persisted = std::fs::read(root.join("data/queue.json")).unwrap();
    let wire = String::from_utf8_lossy(&persisted);
    assert!(!wire.contains("fixture-song-private"));
    assert!(!wire.contains("fixture-image-private.png"));

    let new_root = common::directory("slideshow-reopen-copy");
    std::fs::create_dir(new_root.join("data")).unwrap();
    std::fs::write(new_root.join("data/queue.json"), persisted).unwrap();
    let reopened = queue(&new_root);
    let row = reopened.items().remove(0);
    assert!(matches!(
        row.job,
        Job::Slideshow {
            photo_count: 1,
            max_audio_seconds: 15
        }
    ));
    assert_eq!(row.state, State::Paused);
    assert_eq!(
        reopened.resume(&id).unwrap_err().to_string(),
        "local_input_reselect"
    );
    assert!(
        reopened
            .reselect_slideshow(&id, Vec::new(), song())
            .is_err()
    );
    assert!(reopened.reselect_conversion(&id, song()).is_err());
    reopened.reselect_slideshow(&id, photos(), song()).unwrap();
    reopened.resume(&id).unwrap();
    finished(&reopened, &id).await;
    assert_eq!(reopened.items()[0].state, State::Failed);
    assert_eq!(std::fs::read(&image).unwrap(), b"synthetic photo bytes");
    assert_eq!(std::fs::read(&audio).unwrap(), b"synthetic audio bytes");
    old.shutdown().await;
    reopened.shutdown().await;
}
#[cfg(windows)]
#[tokio::test]
async fn conversion_reports_pending_private_cleanup_as_a_warning_while_remaining_done() {
    use qdlp_engine::scratch::ScratchPool;
    use std::{fs::OpenOptions, os::windows::fs::OpenOptionsExt};
    let root = common::directory("conversion-queue-cleanup-warning");
    let pool = ScratchPool::open(root.join("data/conversion-work")).unwrap();
    let scratch = pool.create().unwrap();
    let private = scratch.path().join("input.media");
    std::fs::write(&private, b"synthetic leftover").unwrap();
    let held = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&private)
        .unwrap();
    assert!(scratch.finish().is_err());
    drop(pool);
    let active = queue(&root);
    assert!(active.cleanup_pending());
    let source = root.join("Synthetic.mp4");
    std::fs::write(
        &source,
        include_bytes!("../../../spec/vectors/local-media.json"),
    )
    .unwrap();
    let id = active
        .enqueue_conversion(
            SelectedInput::from_native_selection(&source).unwrap(),
            "a-mp3-192",
        )
        .unwrap();
    finished(&active, &id).await;
    let row = active.items().remove(0);
    assert_eq!(row.state, State::Done);
    assert_eq!(row.message.as_deref(), Some("probe_cleanup_failed"));
    assert!(row.output.as_ref().unwrap().strong_matches().unwrap());
    active.shutdown().await;
    drop(held);
    drop(active);
    let reopened = queue(&root);
    assert!(!reopened.cleanup_pending());
    assert!(!private.exists());
    assert_eq!(reopened.items()[0].state, State::Done);
    assert_eq!(std::fs::read_dir(root.join("outputs")).unwrap().count(), 1);
}
#[tokio::test]
async fn local_conversion_is_queued_journaled_and_reopened_without_a_read_grant() {
    let root = common::directory("conversion-queue");
    let source = root.join("Synthetic ü 🦀.mp4");
    let bytes = include_bytes!("../../../spec/vectors/local-media.json");
    std::fs::write(&source, bytes).unwrap();
    let active = queue(&root);
    let mut events = active.subscribe();
    let id = active
        .enqueue_conversion(
            SelectedInput::from_native_selection(&source).unwrap(),
            "a-mp3-192",
        )
        .unwrap();
    assert_eq!(events.try_recv().unwrap().item.state, State::Queued);
    finished(&active, &id).await;
    let row = active.items().remove(0);
    assert_eq!(row.state, State::Done, "{:?}", row.message);
    assert_eq!(row.progress, 100.0);
    assert!(row.output.as_ref().unwrap().strong_matches().unwrap());
    assert!(row.pending_publication.is_none());
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
    let stored = std::fs::read_to_string(root.join("data/queue.json")).unwrap();
    for path in [&source, &source.canonicalize().unwrap()] {
        assert!(!stored.contains(&serde_json::to_string(path).unwrap()));
    }
    assert!(!stored.contains("selected_input"));
    active.shutdown().await;
    assert_eq!(queue(&root).items()[0].state, State::Done);
}
async fn wait_for(queue: &Queue, id: &str, state: State) {
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if queue.items().iter().any(|r| r.id == id && r.state == state)
                && (state == State::Processing || queue.in_use() == 0)
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
}
#[tokio::test]
async fn restart_requires_a_new_native_selection_before_resuming_local_work() {
    let root = common::directory("conversion-reselect");
    let source = root.join("Synthetic.mp4");
    let mut value: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../../spec/vectors/local-media.json")).unwrap();
    value["hold"] = true.into();
    std::fs::write(&source, value.to_string()).unwrap();
    let active = queue(&root);
    let id = active
        .enqueue_conversion(
            SelectedInput::from_native_selection(&source).unwrap(),
            "a-mp3-192",
        )
        .unwrap();
    wait_for(&active, &id, State::Processing).await;
    active.pause(&id).await.unwrap();
    wait_for(&active, &id, State::Paused).await;
    active.shutdown().await;
    drop(active);
    let reopened = queue(&root);
    assert_eq!(
        reopened.items()[0].message.as_deref(),
        Some("local_input_reselect")
    );
    assert_eq!(
        reopened.resume(&id).unwrap_err().to_string(),
        "local_input_reselect"
    );
    assert_eq!(reopened.items()[0].state, State::Paused);
    value["hold"] = false.into();
    std::fs::write(&source, value.to_string()).unwrap();
    reopened
        .reselect_conversion(&id, SelectedInput::from_native_selection(&source).unwrap())
        .unwrap();
    reopened.resume(&id).unwrap();
    finished(&reopened, &id).await;
    assert_eq!(reopened.items()[0].state, State::Done);
    reopened.shutdown().await;
}
#[tokio::test]
async fn downloads_and_conversions_share_slots_and_cancel_releases_local_authority() {
    let root = common::directory("conversion-slots");
    let source = root.join("Held synthetic.mp4");
    let mut value: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../../spec/vectors/local-media.json")).unwrap();
    value["hold"] = true.into();
    let original = value.to_string();
    std::fs::write(&source, &original).unwrap();
    let active = queue(&root);
    let first = active
        .enqueue_conversion(
            SelectedInput::from_native_selection(&source).unwrap(),
            "a-mp3-192",
        )
        .unwrap();
    wait_for(&active, &first, State::Processing).await;
    let second = active
        .enqueue_conversion(
            SelectedInput::from_native_selection(&source).unwrap(),
            "a-mp3-192",
        )
        .unwrap();
    let download = active
        .enqueue("https://example.test/media", Default::default())
        .unwrap();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(active.in_use(), 1);
    for id in [&second, &download] {
        assert_eq!(
            active
                .items()
                .into_iter()
                .find(|r| &r.id == id)
                .unwrap()
                .state,
            State::Queued
        );
    }
    active.cancel(&second).await.unwrap();
    active.cancel(&first).await.unwrap();
    wait_for(&active, &first, State::Canceled).await;
    assert_eq!(
        active.resume(&first).unwrap_err().to_string(),
        "local_input_reselect"
    );
    assert_eq!(
        active.resume(&second).unwrap_err().to_string(),
        "local_input_reselect"
    );
    active.shutdown().await;
    assert_eq!(std::fs::read_to_string(source).unwrap(), original);
    assert_eq!(std::fs::read_dir(root.join("outputs")).unwrap().count(), 0);
    assert_eq!(active.in_use(), 0);
}
#[tokio::test]
async fn a_paused_conversion_can_be_cancelled_without_restarting_its_worker() {
    let root = common::directory("conversion-paused-cancel");
    let source = root.join("Synthetic.mp4");
    std::fs::write(
        &source,
        include_bytes!("../../../spec/vectors/local-media.json"),
    )
    .unwrap();
    let active = queue(&root);
    let selected = std::sync::Arc::new(SelectedInput::from_native_selection(&source).unwrap());
    let weak = std::sync::Arc::downgrade(&selected);
    let id = active.enqueue_conversion(selected, "a-mp3-192").unwrap();
    active.pause(&id).await.unwrap();
    wait_for(&active, &id, State::Paused).await;
    active.shutdown().await;
    assert!(weak.upgrade().is_some());
    active.cancel(&id).await.unwrap();
    assert_eq!(active.items()[0].state, State::Canceled);
    assert!(weak.upgrade().is_none());
    assert_eq!(
        active.resume(&id).unwrap_err().to_string(),
        "local_input_reselect"
    );
    assert_eq!(active.in_use(), 0);
    assert_eq!(std::fs::read_dir(root.join("outputs")).unwrap().count(), 0);
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cancel_immediately_after_pause_never_loses_the_request_or_retains_the_grant() {
    let root = common::directory("conversion-control-race");
    let source = root.join("Synthetic.mp4");
    std::fs::write(
        &source,
        include_bytes!("../../../spec/vectors/local-media.json"),
    )
    .unwrap();
    let active = queue(&root);
    for _ in 0..32 {
        let selected = std::sync::Arc::new(SelectedInput::from_native_selection(&source).unwrap());
        let weak = std::sync::Arc::downgrade(&selected);
        let id = active.enqueue_conversion(selected, "a-mp3-192").unwrap();
        active.pause(&id).await.unwrap();
        active.cancel(&id).await.unwrap();
        active.shutdown().await;
        assert_eq!(
            active
                .items()
                .into_iter()
                .find(|r| r.id == id)
                .unwrap()
                .state,
            State::Canceled
        );
        assert!(weak.upgrade().is_none());
    }
}
