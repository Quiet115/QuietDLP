use qdlp_core::media::Quality;
use qdlp_engine::queue::{Queue, State};
use std::{fs, path::PathBuf, time::Duration};
mod common;
#[tokio::test]
async fn duplicate_warning_includes_queued_downloads_without_files_and_follows_explicit_stops() {
    use qdlp_core::{connectivity::NetworkState, media::Kind};
    let root = root();
    let queue = Queue::open(
        root.join("state"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Offline);
    let id = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    let duplicate = queue
        .find_duplicate(
            "https://fixture.invalid/trim?utm_source=synthetic",
            Kind::Video,
        )
        .unwrap();
    assert!(
        duplicate.is_some(),
        "queued work must be reported before an output exists"
    );
    let duplicate = duplicate.unwrap();
    assert_eq!(duplicate.id, id);
    assert!(duplicate.active);
    assert!(queue.items()[0].output.is_none());
    assert!(
        queue
            .find_duplicate("https://fixture.invalid/trim", Kind::Audio)
            .unwrap()
            .is_none()
    );
    queue.pause(&id).await.unwrap();
    queue.shutdown().await;
    assert_eq!(queue.items()[0].state, State::Paused);
    assert!(
        queue
            .find_duplicate("https://fixture.invalid/trim", Kind::Video)
            .unwrap()
            .is_none()
    );
    drop(queue);
    let queue = Queue::open(
        root.join("state"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Offline);
    let mut events = queue.subscribe();
    queue.resume(&id).unwrap();
    assert_eq!(
        queue
            .find_first_duplicate(&[("https://fixture.invalid/trim".into(), Kind::Video)])
            .unwrap()
            .unwrap()
            .id,
        id
    );
    queue.cancel(&id).await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while queue.items()[0].state != State::Canceled {
            events.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    assert!(
        queue
            .find_duplicate("https://fixture.invalid/trim", Kind::Video)
            .unwrap()
            .is_none()
    );
    queue.shutdown().await;
}
#[cfg(windows)]
#[tokio::test]
async fn separate_subtitles_share_the_video_collision_suffix_and_survive_reopening() {
    use qdlp_core::options::{DownloadOptions, SubtitleChoice};

    let root = root();
    let outputs = root.join("outputs");
    let open = || {
        Queue::open(
            root.join("state"),
            outputs.clone(),
            PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
            1,
        )
        .unwrap()
    };
    let queue = open();
    fs::write(outputs.join("Synthetic.en.srt"), b"unrelated caption").unwrap();
    let mut events = queue.subscribe();
    let id = queue
        .enqueue_configured(
            "https://fixture.invalid/subtitle-selection/11",
            Quality::default(),
            None,
            DownloadOptions {
                subtitles: Some(SubtitleChoice {
                    codes: vec!["es".into(), "en".into()],
                    mode: "file".into(),
                    include_auto: false,
                }),
                ..Default::default()
            },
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
    let row = &queue.items()[0];
    assert_eq!(row.state, State::Done, "{:?}", row.message);
    assert_eq!(
        fs::read(outputs.join("Synthetic (2).mp4")).unwrap(),
        b"subtitle fixture"
    );
    assert_eq!(
        fs::read(outputs.join("Synthetic (2).es.srt")).unwrap(),
        b"Spanish fixture"
    );
    assert_eq!(
        fs::read(outputs.join("Synthetic (2).en.srt")).unwrap(),
        b"English fixture"
    );
    assert_eq!(
        fs::read(outputs.join("Synthetic.en.srt")).unwrap(),
        b"unrelated caption"
    );
    assert_eq!(fs::read_dir(&outputs).unwrap().count(), 4);
    let work = root.join("state").join("work").join(&id);
    for name in ["Synthetic.mp4", "Synthetic.en.srt", "Synthetic.es.srt"] {
        assert!(!work.join(name).exists(), "private copy: {name}");
    }
    drop(queue);
    let reopened = open();
    assert_eq!(reopened.items()[0].state, State::Done);
    assert!(!reopened.items()[0].subtitles_missing);
}

#[cfg(windows)]
#[tokio::test]
#[ignore = "needs the pinned engines and a local synthetic media server"]
async fn pinned_engine_saves_numbered_chapters_and_keeps_the_video_when_none_exist() {
    use qdlp_core::options::DownloadOptions;

    let url = std::env::var("QDLP_CHAPTER_TEST_URL").expect("synthetic server address");
    assert!(url.starts_with("http://127.0.0.1:") && url.ends_with("/chapters.html"));
    let root = root();
    let output = root.join("outputs");
    let engine = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../app/src-tauri/resources/engines/yt-dlp.exe")
        .canonicalize()
        .unwrap();
    let open = || Queue::open(root.join("state"), output.clone(), engine.clone(), 1).unwrap();
    let queue = open();
    let reserved = output.join("Clip - 03 Completo [chapters]");
    fs::create_dir(&reserved).unwrap();
    fs::write(reserved.join("existing.mp4"), b"unrelated fixture").unwrap();
    let mut events = queue.subscribe();
    let mut ids = Vec::new();
    for address in [
        url.clone(),
        url.replace("/chapters.html", "/whole.html"),
        url.replace("/chapters.html", "/one.html"),
    ] {
        let id = queue
            .enqueue_configured(
                &address,
                Quality::default(),
                None,
                DownloadOptions {
                    split_chapters: true,
                    ..Default::default()
                },
            )
            .unwrap();
        tokio::time::timeout(Duration::from_secs(45), async {
            loop {
                let event = events.recv().await.unwrap();
                if event.item.id == id && matches!(event.item.state, State::Done | State::Failed) {
                    assert_eq!(event.item.state, State::Done, "{:?}", event.item.message);
                    break;
                }
            }
        })
        .await
        .unwrap();
        ids.push(id);
    }
    queue.shutdown().await;
    drop(queue);
    let queue = open();
    let visible = queue.snapshot().for_ui();
    let split = visible.items.iter().find(|row| row.id == ids[0]).unwrap();
    assert_eq!(split.title, "Clip - 03 Completo [chapters] (2)");
    assert_eq!(split.chapter_files, ["001 Inicio.mp4", "002 Final.mp4"]);
    assert!(split.output.is_none());
    assert!(queue.verified_output_path(&ids[0]).is_err());
    let backup = queue.profile_history().unwrap();
    let saved = backup.iter().find(|row| row.id == ids[0]).unwrap();
    assert_eq!(saved.details.chapters, "split");
    assert!(saved.saved_uris.is_empty());
    assert!(
        !root
            .join("state/work")
            .join(&ids[0])
            .join("Clip - 03 Completo [chapters].mp4")
            .exists()
    );
    let folder = output.join(&split.title);
    for leaf in &split.chapter_files {
        assert!(fs::metadata(folder.join(leaf)).unwrap().len() > 0);
    }
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
    for id in &ids[1..] {
        let whole = visible.items.iter().find(|row| &row.id == id).unwrap();
        assert!(whole.chapter_files.is_empty());
        assert!(whole.output.is_some());
        assert_eq!(whole.message.as_deref(), Some("chapters_unavailable"));
    }
    assert_eq!(
        fs::read(reserved.join("existing.mp4")).unwrap(),
        b"unrelated fixture"
    );
    println!("Chapter fixture: {}", root.display());
    queue.shutdown().await;
}

#[cfg(windows)]
#[tokio::test]
#[ignore = "needs the pinned engines and a local synthetic media server"]
async fn pinned_engine_downloads_a_video_and_separate_srt_files() {
    use qdlp_core::options::{DownloadOptions, SubtitleChoice};

    let url = std::env::var("QUIETDLP_SRT_TEST_URL").expect("synthetic server address");
    assert!(url.starts_with("http://127.0.0.1:") && url.ends_with("/first.html"));
    let root = root();
    let output = root.join("outputs");
    let engine = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../app/src-tauri/resources/engines/yt-dlp.exe")
        .canonicalize()
        .unwrap();
    let open = || Queue::open(root.join("state"), output.clone(), engine.clone(), 1).unwrap();
    let queue = open();
    fs::write(
        output.join("Prueba SRT [first-1].en.srt"),
        b"existing fixture",
    )
    .unwrap();
    let mut events = queue.subscribe();
    let id = queue
        .enqueue_configured(
            &url,
            Quality::default(),
            None,
            DownloadOptions {
                filename: Some("Prueba SRT".into()),
                subtitles: Some(SubtitleChoice {
                    codes: vec!["es".into(), "en".into()],
                    mode: "file".into(),
                    include_auto: false,
                }),
                ..Default::default()
            },
        )
        .unwrap();
    tokio::time::timeout(Duration::from_secs(40), async {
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
    drop(queue);

    let queue = open();
    let row = &queue.items()[0];
    assert_eq!(row.state, State::Done, "{:?}", row.message);
    assert!(!row.subtitles_missing);
    let video = row.output.as_ref().unwrap();
    assert_eq!(
        video.path.file_name().unwrap(),
        "Prueba SRT [first-1] (2).mp4"
    );
    assert_eq!(
        video.sha256,
        "d8d537df3712a7f301543300125a513310ca1cecadf5dbc24b64a52726476869"
    );
    assert!(video.strong_matches().unwrap());
    assert!(
        fs::read_to_string(output.join("Prueba SRT [first-1] (2).es.srt"))
            .unwrap()
            .contains("Una pista sintetica")
    );
    assert!(
        fs::read_to_string(output.join("Prueba SRT [first-1] (2).en.srt"))
            .unwrap()
            .contains("A synthetic caption")
    );
    assert_eq!(
        fs::read(output.join("Prueba SRT [first-1].en.srt")).unwrap(),
        b"existing fixture"
    );
    assert_eq!(fs::read_dir(&output).unwrap().count(), 4);
}

#[tokio::test]
async fn embedded_subtitles_and_chapters_survive_queue_reopening_without_sidecar_authority() {
    use qdlp_core::options::{DownloadOptions, SubtitleChoice};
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
    let mut options = DownloadOptions {
        speed_kib: 64,
        proxy: Some("http://proxy.example:8080/".into()),
        subtitles: Some(SubtitleChoice {
            codes: vec!["es".into(), "en".into()],
            mode: "archive".into(),
            include_auto: false,
        }),
        embed_chapters: true,
        ..Default::default()
    };
    assert!(
        queue
            .enqueue_configured(
                "https://fixture.invalid/trim",
                Quality::default(),
                None,
                options.clone()
            )
            .is_err()
    );
    assert!(queue.items().is_empty());
    options.subtitles.as_mut().unwrap().mode = "mkv".into();
    let mut events = queue.subscribe();
    let id = queue
        .enqueue_configured(
            "https://fixture.invalid/trim",
            Quality::default(),
            None,
            options.clone(),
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
    let args: Vec<String> =
        serde_json::from_slice(&fs::read(row.output.unwrap().path).unwrap()).unwrap();
    for flag in ["--embed-subs", "--embed-chapters", "--remux-video"] {
        assert!(args.iter().any(|arg| arg == flag));
    }
    assert!(
        !args
            .iter()
            .any(|arg| arg == "--write-subs" || arg == "--split-chapters")
    );
    assert!(
        args.windows(2)
            .any(|pair| pair == ["--limit-rate", "65536"])
    );
    assert!(
        args.windows(2)
            .any(|pair| pair == ["--proxy", "http://proxy.example:8080/"])
    );
    assert!(
        args.windows(2)
            .any(|pair| pair == ["--concurrent-fragments", "1"])
    );
    assert_eq!(open().items()[0].processing, options);
}
#[tokio::test]
async fn a_video_keeps_the_missing_subtitles_notice_after_reopening() {
    use qdlp_core::options::{DownloadOptions, SubtitleChoice};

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
    let options = DownloadOptions {
        subtitles: Some(SubtitleChoice {
            codes: vec!["es".into(), "en".into()],
            mode: "inside".into(),
            include_auto: false,
        }),
        ..Default::default()
    };
    let mut events = queue.subscribe();
    let cases = [
        ("10", true),
        ("00", true),
        ("11", false),
        ("0", false),
        ("xx", false),
    ];
    let mut expected = Vec::new();
    for (selection, missing) in cases {
        let id = queue
            .enqueue_configured(
                &format!("https://fixture.invalid/subtitle-selection/{selection}"),
                Quality::default(),
                None,
                options.clone(),
            )
            .unwrap();
        expected.push((id, missing));
    }
    tokio::time::timeout(Duration::from_secs(12), async {
        while queue
            .items()
            .iter()
            .any(|item| !matches!(item.state, State::Done | State::Failed))
        {
            events.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    queue.shutdown().await;
    let reopened = open().items();
    assert_eq!(reopened.len(), cases.len());
    for (id, missing) in expected {
        let row = reopened.iter().find(|row| row.id == id).unwrap();
        assert_eq!(row.state, State::Done);
        assert_eq!(
            fs::read(&row.output.as_ref().unwrap().path).unwrap(),
            b"subtitle fixture"
        );
        let payload = serde_json::to_value(row).unwrap();
        assert_eq!(
            payload["subtitles_missing"].as_bool().unwrap_or(false),
            missing,
            "{}",
            row.url
        );
    }
}

#[tokio::test]
async fn trimmed_downloads_reject_full_video_subtitle_and_chapter_times_before_enqueuing() {
    use qdlp_core::{media::TrimRange, options::DownloadOptions};
    let root = root();
    let queue = Queue::open(
        root.join("state"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    assert!(
        queue
            .enqueue_configured(
                "https://fixture.invalid/trim",
                Quality::default(),
                Some(TrimRange { start: 1, end: 3 }),
                DownloadOptions {
                    embed_chapters: true,
                    ..Default::default()
                }
            )
            .is_err()
    );
    assert!(queue.items().is_empty());
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn final_network_error_is_not_lost_behind_diagnostics_when_the_process_exits() {
    let root = root();
    let queue = Queue::open(
        root.join("state"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        8,
    )
    .unwrap();
    let mut events = queue.subscribe();
    for n in 0..32 {
        queue
            .enqueue(
                &format!("https://fixture.invalid/final-error/{n}"),
                Quality::default(),
            )
            .unwrap();
    }
    tokio::time::timeout(Duration::from_secs(30), async {
        while !queue
            .items()
            .iter()
            .all(|row| matches!(row.state, State::Failed | State::Done))
        {
            let _ = events.recv().await;
        }
    })
    .await
    .unwrap();
    queue.shutdown().await;
    let rows = queue.items();
    assert_eq!(rows.len(), 32);
    for row in rows {
        assert_eq!(row.state, State::Failed);
        assert_eq!(row.message.as_deref(), Some("errNetwork"), "{}", row.id);
    }
}
#[tokio::test]
async fn duplicate_warning_uses_completed_same_kind_files_and_never_changes_history() {
    use qdlp_core::media::Kind;
    let root = root().canonicalize().unwrap();
    let data = root.join("state");
    let open = || {
        Queue::open(
            data.clone(),
            root.join("outputs"),
            PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
            1,
        )
        .unwrap()
    };
    let queue = open();
    assert!(queue.find_duplicate("not a URL", Kind::Video).is_err());
    assert!(
        queue
            .find_duplicate("https://fixture.invalid/trim", Kind::Video)
            .unwrap()
            .is_none()
    );
    let mut events = queue.subscribe();
    let id = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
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
    assert_eq!(queue.items()[0].state, State::Done);
    let before = fs::read(data.join("queue.json")).unwrap();
    let seq = queue.snapshot().sequence;
    let duplicate = queue
        .find_duplicate(
            "https://fixture.invalid/trim?utm_source=synthetic#fragment",
            Kind::Video,
        )
        .unwrap()
        .unwrap();
    assert_eq!(duplicate.id, id);
    assert!(!duplicate.active);
    let sources = vec![
        ("https://fixture.invalid/unseen".into(), Kind::Audio),
        (
            "https://fixture.invalid/trim?utm_source=group".into(),
            Kind::Video,
        ),
    ];
    assert_eq!(
        queue.find_first_duplicate(&sources).unwrap().unwrap().id,
        id
    );
    assert!(
        queue
            .find_first_duplicate(&[("https://fixture.invalid/trim".into(), Kind::Audio)])
            .unwrap()
            .is_none()
    );
    assert!(
        queue
            .find_first_duplicate(&[("file:///synthetic".into(), Kind::Video)])
            .is_err()
    );
    assert!(
        queue
            .find_duplicate("https://fixture.invalid/trim", Kind::Audio)
            .unwrap()
            .is_none()
    );
    assert!(
        queue
            .find_duplicate("https://fixture.invalid/trim?different=one", Kind::Video)
            .unwrap()
            .is_none()
    );
    assert_eq!(queue.snapshot().sequence, seq);
    assert_eq!(fs::read(data.join("queue.json")).unwrap(), before);
    let rows = queue.items();
    for state in [State::Paused, State::Failed, State::Canceled] {
        let mut changed = rows.clone();
        changed[0].state = state;
        qdlp_engine::storage::AtomicStore::new(&data, "queue")
            .unwrap()
            .save(&changed)
            .unwrap();
        assert!(
            open()
                .find_duplicate("https://fixture.invalid/trim", Kind::Video)
                .unwrap()
                .is_none()
        );
    }
    let path = &rows[0].output.as_ref().unwrap().path;
    let moved = root.join("moved-synthetic.media");
    assert!(path.is_absolute() && path.starts_with(&root) && moved.starts_with(&root));
    fs::rename(path, moved).unwrap();
    assert!(
        queue
            .find_duplicate("https://fixture.invalid/trim", Kind::Video)
            .unwrap()
            .is_none()
    );
    assert_eq!(queue.items().len(), 1);
}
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
#[cfg(windows)]
#[tokio::test]
async fn copying_a_history_path_rechecks_the_finished_file_without_changing_history() {
    let root = root();
    let queue = Queue::open(
        root.join("state"),
        root.join("outputs"),
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    let mut events = queue.subscribe();
    let id = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    tokio::time::timeout(Duration::from_secs(10), async {
        while !matches!(queue.items()[0].state, State::Done | State::Failed) {
            events.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    queue.shutdown_checked().await.unwrap();
    let row = queue.items().remove(0);
    assert_eq!(row.state, State::Done);
    let output = row.output.unwrap();
    assert!(output.strong_matches().unwrap());
    let before = fs::read(root.join("state/queue.json")).unwrap();
    let seq = queue.snapshot().sequence;
    assert_eq!(queue.verified_output_path(&id).unwrap(), output.path);
    assert!(queue.verified_output_path("unknown-job").is_err());
    let original = root.join("original.media");
    fs::rename(&output.path, &original).unwrap();
    assert!(queue.verified_output_path(&id).is_err());
    assert_eq!(
        queue.reveal_output_file(&id).unwrap_err().to_string(),
        "history_output_unavailable"
    );
    fs::copy(&original, &output.path).unwrap();
    assert!(queue.verified_output_path(&id).is_err());
    assert_eq!(
        queue.reveal_output_file(&id).unwrap_err().to_string(),
        "history_output_unavailable"
    );
    assert_eq!(
        fs::read(&output.path).unwrap(),
        fs::read(&original).unwrap()
    );
    assert_eq!(fs::read(root.join("state/queue.json")).unwrap(), before);
    assert_eq!(queue.snapshot().sequence, seq);
}

#[cfg(windows)]
#[tokio::test]
async fn completed_download_removes_only_its_private_copy_after_committing_history() {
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
    let mut events = queue.subscribe();
    let id = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    tokio::time::timeout(Duration::from_secs(10), async {
        while !queue
            .items()
            .iter()
            .any(|row| matches!(row.state, State::Done | State::Failed))
        {
            events.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    queue.shutdown_checked().await.unwrap();
    drop(queue);
    let reopened = open();
    let row = reopened.items().remove(0);
    assert_eq!(row.id, id);
    assert_eq!(row.state, State::Done);
    assert!(row.pending_publication.is_none());
    let output = row.output.unwrap();
    assert!(output.strong_matches().unwrap());
    assert_eq!(fs::read_dir(root.join("outputs")).unwrap().count(), 1);
    let private = root.join("state/work").join(id).join("Synthetic.media");
    assert!(
        !private.exists(),
        "the verified download still has a private duplicate"
    );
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
    let output = publish_recorded(&source, &dest, "video.mp4", |publication| {
        store.save(&serde_json::json!([{
            "id":"safe-test","url":"https://example.test/a","title":"Video",
            "quality":Quality::default(),"state":"downloading","progress":99.0,
            "message":null,"output":null,"subtitles_missing":true,
            "processing":{
                "subtitles":{"codes":["es"],"mode":"inside","include_auto":false},
            },
            "pending_publication":publication,
        }]))
    })
    .unwrap();
    let reopened = Queue::open(
        data,
        dest,
        PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
        1,
    )
    .unwrap();
    let rows = reopened.items();
    assert_eq!(rows[0].state, State::Done);
    assert!(rows[0].subtitles_missing);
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
