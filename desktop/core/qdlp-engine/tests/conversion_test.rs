use qdlp_engine::conversion::{ConversionService, SelectedInput};
use qdlp_engine::gate::Gate;
use std::{path::Path, time::Duration};
mod common;
fn source(root: &Path) -> std::path::PathBuf {
    let path = root.join("source ü 🦀.mp4");
    std::fs::write(
        &path,
        include_bytes!("../../../spec/vectors/local-media.json"),
    )
    .unwrap();
    path
}
fn service(root: &Path) -> ConversionService {
    let binary = Path::new(env!("CARGO_BIN_EXE_fake-engine")).to_owned();
    ConversionService::open(
        binary.clone(),
        binary,
        root.join("work"),
        root.join("outputs"),
        Gate::new(1),
    )
    .unwrap()
}

#[tokio::test]
async fn slideshow_rejects_a_replaced_read_grant_before_starting_an_engine() {
    let root = common::directory("slideshow-replaced-input");
    let photo = source(&root);
    let audio = root.join("song.wav");
    std::fs::write(&audio, b"must not be opened by an engine").unwrap();
    let selected = SelectedInput::from_native_selection(&photo).unwrap();
    let audio_grant = SelectedInput::from_native_selection(&audio).unwrap();
    std::fs::remove_file(&photo).unwrap();
    std::fs::write(&photo, b"replacement").unwrap();
    let result = service(&root)
        .slideshow(
            &[selected],
            &audio_grant,
            15,
            |_| {},
            |_| panic!("must not publish"),
        )
        .await;
    assert_eq!(result.unwrap_err().to_string(), "local_input_changed");
    assert_eq!(std::fs::read(&photo).unwrap(), b"replacement");
    assert_eq!(std::fs::read_dir(root.join("outputs")).unwrap().count(), 0);
    assert_eq!(std::fs::read_dir(root.join("work")).unwrap().count(), 0);
}

#[cfg(windows)]
#[tokio::test]
#[ignore = "uses the project's locally verified FFmpeg and FFprobe binaries"]
async fn slideshow_renders_real_photos_and_audio_and_commits_an_owned_output() {
    use std::process::Command;
    let root = common::directory("slideshow-native-real");
    let assets = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../app/src-tauri/resources/engines")
        .canonicalize()
        .unwrap();
    let ffmpeg = assets.join("ffmpeg.exe");
    let ffprobe = assets.join("ffprobe.exe");
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/engines.json")).unwrap();
    for executable in [&ffmpeg, &ffprobe] {
        let name = executable.file_name().unwrap().to_str().unwrap();
        qdlp_engine::engines::verify_sha256(
            &std::fs::read(executable).unwrap(),
            manifest[name]["sha256"].as_str().unwrap(),
        )
        .unwrap();
    }
    let generate = |source: &str, extra: &[&str], file: &str| {
        let result = Command::new(&ffmpeg)
            .current_dir(&root)
            .args([
                "-hide_banner",
                "-nostdin",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                source,
            ])
            .args(extra)
            .arg(file)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    };
    generate(
        "color=red:s=320x180",
        &["-frames:v", "1", "-update", "1", "-threads", "1"],
        "red.png",
    );
    generate(
        "color=blue:s=180x320",
        &["-frames:v", "1", "-update", "1", "-threads", "1"],
        "blue.jpg",
    );
    generate(
        "color=yellow:s=180x180",
        &["-frames:v", "1", "-update", "1", "-threads", "1"],
        "yellow.webp",
    );
    generate(
        "color=green:s=240x180",
        &["-frames:v", "1", "-update", "1", "-threads", "1"],
        "green.bmp",
    );
    generate("sine=frequency=550:duration=1", &[], "song.wav");
    let sources = [
        root.join("red.png"),
        root.join("blue.jpg"),
        root.join("yellow.webp"),
        root.join("green.bmp"),
        root.join("song.wav"),
    ];
    let expected = sources.each_ref().map(|file| std::fs::read(file).unwrap());
    let (song_path, photo_paths) = sources.split_last().unwrap();
    let photos: Vec<_> = photo_paths
        .iter()
        .map(|path| SelectedInput::from_native_selection(path).unwrap())
        .collect();
    let song = SelectedInput::from_native_selection(song_path).unwrap();
    let output_root = root.join("outputs");
    let service = ConversionService::open(
        ffmpeg.clone(),
        ffprobe.clone(),
        root.join("work"),
        output_root.clone(),
        Gate::new(1),
    )
    .unwrap();
    let used = output_root.join("red (video).mp4");
    std::fs::write(&used, b"owned by someone else").unwrap();
    let failure = service
        .slideshow(
            &photos,
            &song,
            0,
            |_| {},
            |_| Err(std::io::Error::other("blocked journal")),
        )
        .await;
    assert_eq!(failure.unwrap_err().to_string(), "blocked journal");
    assert_eq!(std::fs::read_dir(&output_root).unwrap().count(), 1);
    let mut journal = None;
    let mut progress = Vec::new();
    let output = service
        .slideshow(
            &photos,
            &song,
            0,
            |percent| progress.push(percent),
            |entry| {
                if entry.output.path.file_name() == used.file_name() {
                    assert_eq!(std::fs::read(&used).unwrap(), b"owned by someone else");
                } else {
                    assert!(!entry.output.path.exists());
                }
                journal = Some(entry.clone());
                Ok(())
            },
        )
        .await
        .unwrap();
    assert_eq!(output.path, journal.unwrap().output.path);
    assert_ne!(output.path.file_name(), used.file_name());
    assert!(output.strong_matches().unwrap());
    assert_eq!(progress.last(), Some(&100));
    assert_eq!(std::fs::read_dir(root.join("work")).unwrap().count(), 0);
    assert_eq!(std::fs::read(used).unwrap(), b"owned by someone else");
    assert_eq!(
        sources.each_ref().map(|file| std::fs::read(file).unwrap()),
        expected
    );
    let result = Command::new(&ffprobe)
        .args([
            "-v",
            "error",
            "-show_format",
            "-show_streams",
            "-of",
            "json",
        ])
        .arg(&output.path)
        .output()
        .unwrap();
    assert!(result.status.success());
    let metadata: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(metadata["streams"][0]["codec_name"], "h264");
    assert_eq!(metadata["streams"][0]["width"], 320);
    assert_eq!(metadata["streams"][0]["height"], 180);
    assert_eq!(metadata["streams"][1]["codec_name"], "aac");
    let seconds = metadata["format"]["duration"]
        .as_str()
        .unwrap()
        .parse::<f64>()
        .unwrap();
    assert!((11.95..=12.10).contains(&seconds), "duration was {seconds}");
    let colors = ["0.6", "3.6", "6.6", "9.6"].map(|time| {
        let frame = Command::new(&ffmpeg)
            .args(["-hide_banner", "-v", "error", "-nostdin", "-ss", time, "-i"])
            .arg(&output.path)
            .args([
                "-vf",
                "crop=2:2:160:90",
                "-frames:v",
                "1",
                "-threads",
                "1",
                "-pix_fmt",
                "rgb24",
                "-f",
                "rawvideo",
                "pipe:1",
            ])
            .output()
            .unwrap();
        assert!(frame.status.success());
        assert_eq!(frame.stdout.len(), 12);
        [frame.stdout[0], frame.stdout[1], frame.stdout[2]]
    });
    let [red, blue, yellow, green] = colors;
    assert!(red[0] > 200 && red[1] < 30 && red[2] < 30, "{colors:?}");
    assert!(blue[0] < 30 && blue[1] < 30 && blue[2] > 200, "{colors:?}");
    assert!(
        yellow[0] > 200 && yellow[1] > 200 && yellow[2] < 35,
        "{colors:?}"
    );
    assert!(
        green[0] < 30 && green[1] > 95 && green[2] < 30,
        "{colors:?}"
    );
    println!(
        "{}: 320x180 H.264 + AAC, {seconds:.3} seconds",
        output.path.file_name().unwrap().to_string_lossy()
    );

    use qdlp_engine::queue::{Job, Queue, State};
    let queue_root = root.join("queue");
    let open_queue = || {
        Queue::open_with_conversion(
            queue_root.join("state"),
            queue_root.join("outputs"),
            ffmpeg.clone(),
            ffmpeg.clone(),
            ffprobe.clone(),
            1,
        )
        .unwrap()
    };
    let queue = open_queue();
    queue.configure_network(true, qdlp_core::connectivity::NetworkState::Offline);
    let mut events = queue.subscribe();
    let id = queue.enqueue_slideshow(photos, song, 0).unwrap();
    let queued = events.try_recv().unwrap().item;
    assert_eq!(queued.id, id);
    assert_eq!(queued.state, State::Queued);
    assert!(matches!(
        queued.job,
        Job::Slideshow {
            photo_count: 4,
            max_audio_seconds: 0
        }
    ));
    let stored = tokio::time::timeout(Duration::from_secs(15), async {
        loop {
            let event = events.recv().await.unwrap().item;
            if event.id == id && matches!(event.state, State::Done | State::Failed) {
                break event;
            }
        }
    })
    .await
    .unwrap();
    assert_eq!(stored.state, State::Done, "{:?}", stored.message);
    assert_eq!(stored.progress, 100.0);
    assert!(stored.pending_publication.is_none());
    let queued_output = stored.output.unwrap();
    assert!(queued_output.strong_matches().unwrap());
    queue.shutdown_checked().await.unwrap();
    drop(queue);
    let restored = open_queue().items().remove(0);
    assert_eq!(restored.id, id);
    assert_eq!(restored.state, State::Done);
    assert_eq!(restored.output.unwrap().sha256, queued_output.sha256);
    assert_eq!(
        sources.each_ref().map(|file| std::fs::read(file).unwrap()),
        expected
    );
    println!("Offline queue: published once and reopened at 100% with the same SHA-256");
}
#[cfg(windows)]
#[tokio::test]
async fn published_conversion_stays_successful_when_private_input_cleanup_is_blocked() {
    use std::{fs::OpenOptions, os::windows::fs::OpenOptionsExt};
    let root = common::directory("conversion-cleanup-blocked");
    let path = source(&root);
    let original = std::fs::read(&path).unwrap();
    let selected = SelectedInput::from_native_selection(&path).unwrap();
    let active = service(&root);
    let mut held = None;
    let mut journal = None;
    let result = active
        .convert(
            &selected,
            "a-mp3-192",
            |_| {},
            |publication| {
                let private = std::fs::read_dir(root.join("work"))?
                    .flatten()
                    .map(|entry| entry.path().join("input.media"))
                    .find(|path| path.is_file())
                    .unwrap();
                held = Some(OpenOptions::new().read(true).share_mode(1).open(private)?);
                journal = Some(publication.clone());
                Ok(())
            },
        )
        .await;
    assert!(
        result.is_ok(),
        "published conversion became an error: {result:?}"
    );
    let output = result.unwrap();
    assert_eq!(output.path, journal.unwrap().output.path);
    assert!(output.strong_matches().unwrap());
    assert!(active.cleanup_pending());
    assert_eq!(std::fs::read_dir(root.join("outputs")).unwrap().count(), 1);
    assert_eq!(std::fs::read(&path).unwrap(), original);
    drop(held);
    drop(active);
    let reopened = service(&root);
    assert!(!reopened.cleanup_pending());
    assert_eq!(std::fs::read_dir(root.join("work")).unwrap().count(), 0);
    assert!(output.strong_matches().unwrap());
}
#[tokio::test]
async fn changed_or_replaced_selected_input_is_rejected_before_processing() {
    let root = common::directory("local-input");
    let path = source(&root);
    let selected = SelectedInput::from_native_selection(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::write(&path, b"replacement").unwrap();
    assert_eq!(
        service(&root)
            .inspect(&selected)
            .await
            .unwrap_err()
            .to_string(),
        "local_input_changed"
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"replacement");
    assert_eq!(std::fs::read_dir(root.join("work")).unwrap().count(), 0);
}
#[tokio::test]
async fn conversion_uses_private_snapshot_literal_arguments_and_journaled_nonoverwrite_publication()
{
    let root = common::directory("conversion");
    let path = source(&root);
    let before = std::fs::read(&path).unwrap();
    let selected = SelectedInput::from_native_selection(&path).unwrap();
    let service = service(&root);
    assert!(service.inspect(&selected).await.unwrap().has_audio);
    assert_eq!(
        service
            .convert(&selected, "arbitrary-argument", |_| {}, |_| Ok(()))
            .await
            .unwrap_err()
            .to_string(),
        "invalid_conversion_target"
    );
    let mut recorded = false;
    let first = service
        .convert(
            &selected,
            "a-mp3-192",
            |_| {},
            |journal| {
                assert!(!journal.output.path.exists());
                assert!(journal.staging.is_file());
                recorded = true;
                Ok(())
            },
        )
        .await
        .unwrap();
    assert!(recorded);
    assert!(first.strong_matches().unwrap());
    let args: Vec<String> = serde_json::from_slice(&std::fs::read(&first.path).unwrap()).unwrap();
    let index = args.iter().position(|v| v == "-i").unwrap();
    assert!(args[index + 1].ends_with("input.media"));
    assert_ne!(args[index + 1], path.to_str().unwrap());
    assert!(
        args.windows(2)
            .any(|v| v == ["-protocol_whitelist", "file,pipe"])
    );
    assert!(args.contains(&"-format_whitelist".into()));
    let second = service
        .convert(&selected, "a-mp3-192", |_| {}, |_| Ok(()))
        .await
        .unwrap();
    assert_ne!(first.path, second.path);
    assert!(first.strong_matches().unwrap());
    assert!(
        service
            .convert(
                &selected,
                "a-mp3-192",
                |_| {},
                |_| Err(std::io::Error::other("injected_journal_failure"))
            )
            .await
            .is_err()
    );
    assert_eq!(std::fs::read_dir(root.join("outputs")).unwrap().count(), 2);
    assert_eq!(std::fs::read(path).unwrap(), before);
    assert_eq!(std::fs::read_dir(root.join("work")).unwrap().count(), 0);
}
#[tokio::test]
async fn aborted_conversion_kills_work_and_leaves_source_and_foreign_files() {
    let root = common::directory("conversion-abort");
    let path = source(&root);
    let mut value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    value["hold"] = true.into();
    std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    let selected = SelectedInput::from_native_selection(&path).unwrap();
    let service = service(&root);
    std::fs::write(root.join("work/foreign"), b"preserve").unwrap();
    let active = service.clone();
    let task = tokio::spawn(async move {
        active
            .convert(&selected, "a-mp3-192", |_| {}, |_| Ok(()))
            .await
    });
    for _ in 0..100 {
        if service.busy() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(service.busy());
    tokio::time::sleep(Duration::from_millis(100)).await;
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(!service.busy());
    assert!(path.is_file());
    assert_eq!(
        std::fs::read(root.join("work/foreign")).unwrap(),
        b"preserve"
    );
    assert!(!service.cleanup_pending());
    assert_eq!(std::fs::read_dir(root.join("work")).unwrap().count(), 1);
    assert_eq!(std::fs::read_dir(root.join("outputs")).unwrap().count(), 0);
}

#[tokio::test]
async fn audio_with_cover_rejects_video_targets_without_creating_outputs() {
    let root = common::directory("conversion-audio");
    let value: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/vectors/local-media.json")).unwrap();
    let path = root.join("audio.flac");
    std::fs::write(&path, serde_json::to_vec(&value["audioWithCover"]).unwrap()).unwrap();
    let selected = SelectedInput::from_native_selection(&path).unwrap();
    let service = service(&root);
    assert_eq!(
        service
            .convert(&selected, "v-mkv", |_| {}, |_| Ok(()))
            .await
            .unwrap_err()
            .to_string(),
        "incompatible_conversion_target"
    );
    assert_eq!(std::fs::read_dir(root.join("outputs")).unwrap().count(), 0);
    assert_eq!(std::fs::read_dir(root.join("work")).unwrap().count(), 0);
}
