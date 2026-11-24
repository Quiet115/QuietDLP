use qdlp_engine::probe::{ProbeMode, ProbeService, probe};
use std::{path::Path, time::Duration};
mod common;

#[cfg(windows)]
#[tokio::test]
async fn gallery_inspection_uses_its_own_verified_engine_selection() {
    use qdlp_engine::engines::EngineManager;
    use sha2::{Digest, Sha256};
    use std::sync::Arc;

    let root = common::directory("gallery-managed-engine");
    let gallery = Arc::new(
        EngineManager::new(root.join("gallery"))
            .unwrap()
            .with_bundled_version("1.32.20")
            .unwrap(),
    );
    let download = Arc::new(EngineManager::new(root.join("download")).unwrap());
    let service = ProbeService::open(root.join("yt-dlp.exe"), root.join("scratch"))
        .unwrap()
        .with_managed_engine(download.clone())
        .unwrap()
        .with_managed_gallery(gallery.clone())
        .unwrap();
    let image = "https://fixture.invalid/photo-post";
    assert_eq!(
        service
            .inspect_gallery(image, None)
            .await
            .err()
            .unwrap()
            .to_string(),
        "engine_missing"
    );

    let bytes = std::fs::read(env!("CARGO_BIN_EXE_fake-engine")).unwrap();
    let hash = format!("{:x}", Sha256::digest(&bytes));
    gallery
        .install("1.32.21", &bytes, &hash, |_| Ok(()))
        .unwrap();
    let photo = service
        .inspect_gallery(image, None)
        .await
        .unwrap()
        .preview();
    assert_eq!(photo.examples, ["photo-post.png"]);
    assert_eq!(gallery.pointer().unwrap().unwrap().current, "1.32.21");
    assert!(download.pointer().unwrap().is_none());
}

#[cfg(windows)]
#[tokio::test]
async fn profile_photo_and_banner_select_only_the_requested_image() {
    use qdlp_engine::probe::GalleryTarget;

    let root = common::directory("profile-photo-probe");
    let engine = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    let gallery = root.join("gallery-dl.exe");
    std::fs::copy(engine, &gallery).unwrap();
    let service = ProbeService::open(root.join("yt-dlp.exe"), root.join("scratch")).unwrap();
    let vectors: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/vectors/sites.json")).unwrap();
    let with_banner = vectors["profiles"][2][0].as_str().unwrap();
    let photo_only = vectors["profiles"][0][0].as_str().unwrap();

    for (target, expected) in [
        (GalleryTarget::ProfilePhoto, "profile-photo.png"),
        (GalleryTarget::ProfileBanner, "profile-banner.png"),
    ] {
        let result = service
            .inspect_gallery_target(with_banner, None, target)
            .await
            .unwrap()
            .preview();
        assert_eq!(result.count, 1);
        assert!(!result.limited);
        assert_eq!(result.examples, [expected]);
    }
    assert_eq!(
        service
            .inspect_gallery_target(photo_only, None, GalleryTarget::ProfileBanner)
            .await
            .err()
            .unwrap()
            .to_string(),
        "profile_banner_unavailable"
    );
    assert_eq!(
        service
            .inspect_gallery_target(
                "https://fixture.invalid/post/3",
                None,
                GalleryTarget::ProfilePhoto,
            )
            .await
            .err()
            .unwrap()
            .to_string(),
        "profile_link_required"
    );
    assert!(!service.busy());
    assert!(!service.cleanup_pending());
}

#[cfg(windows)]
#[tokio::test]
#[ignore = "requires an explicit loopback socket test"]
async fn profile_media_keeps_its_own_name_when_published_and_reopened() {
    use qdlp_core::connectivity::NetworkState;
    use qdlp_engine::{
        probe::GalleryTarget,
        queue::{Queue, State},
    };
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    let root = common::directory("profile-photo-publish");
    let fake = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    let engine = root.join("yt-dlp.exe");
    let gallery = root.join("gallery-dl.exe");
    std::fs::copy(fake, &gallery).unwrap();
    std::fs::copy(fake, &engine).unwrap();
    let service = ProbeService::open(engine.clone(), root.join("scratch")).unwrap();
    let state = root.join("state");
    let output = root.join("output");
    let queue = Queue::open(state.clone(), output.clone(), engine.clone(), 1).unwrap();
    queue.configure_network(true, NetworkState::Unmetered);
    let vectors: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/vectors/sites.json")).unwrap();
    let profile = vectors["profiles"][2][0].as_str().unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy = format!("http://{}", listener.local_addr().unwrap());
    let png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
    let server = tokio::spawn(async move {
        for name in ["profile-photo.png", "profile-banner.png"] {
            let (socket, _) = listener.accept().await.unwrap();
            let mut stream = BufReader::new(socket);
            let mut line = String::new();
            stream.read_line(&mut line).await.unwrap();
            assert_eq!(
                line,
                format!("GET http://fixture.invalid/{name} HTTP/1.1\r\n")
            );
            loop {
                line.clear();
                assert!(stream.read_line(&mut line).await.unwrap() > 0);
                if line == "\r\n" {
                    break;
                }
            }
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                png.len()
            );
            stream.write_all(header.as_bytes()).await.unwrap();
            stream.write_all(png).await.unwrap();
        }
    });
    let mut changes = queue.subscribe();
    for target in [GalleryTarget::ProfilePhoto, GalleryTarget::ProfileBanner] {
        let selection = service
            .inspect_gallery_target(profile, Some(&proxy), target)
            .await
            .unwrap();
        let accepted = queue.enqueue_gallery(&selection, 1).unwrap();
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let item = changes.recv().await.unwrap().item;
                if accepted.ids.contains(&item.id)
                    && matches!(item.state, State::Done | State::Failed)
                {
                    assert_eq!(item.state, State::Done, "{:?}", item.message);
                    break;
                }
            }
        })
        .await
        .unwrap();
    }
    server.await.unwrap();
    queue.shutdown().await;
    drop(queue);
    let reopened = Queue::open(state, output, engine, 1).unwrap();
    let history = reopened.items();
    assert_eq!(history.len(), 2);
    let mut names = Vec::new();
    for item in history {
        let file = item.output.unwrap();
        assert!(file.matches().unwrap());
        assert_eq!(std::fs::read(&file.path).unwrap(), png);
        names.push(
            file.path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned(),
        );
    }
    names.sort();
    assert_eq!(names, ["profile-banner.png", "profile-photo.png"]);
    reopened.shutdown().await;
}

#[cfg(windows)]
#[tokio::test]
#[ignore = "requires a public-domain collection and the project's verified gallery engine"]
async fn real_gallery_queues_one_photo_and_verifies_the_published_file() {
    use qdlp_core::connectivity::NetworkState;
    use qdlp_engine::queue::{Queue, State};

    let root = common::directory("gallery-public");
    let address = std::env::var("QDLP_PUBLIC_GALLERY").expect("public-domain test gallery");
    let engine = std::path::PathBuf::from(
        std::env::var_os("QDLP_GALLERY_TEST_DOWNLOADER").expect("verified downloader path"),
    );
    let service = ProbeService::open(engine.clone(), root.join("probe")).unwrap();
    let selection = service
        .inspect_gallery(&address, None)
        .await
        .expect("public gallery inspection");
    let preview = selection.preview();
    assert!(preview.count > 0);
    println!("Gallery preview: {} photos.", preview.count);

    let state_dir = root.join("state");
    let output_dir = root.join("output");
    let queue = Queue::open(state_dir.clone(), output_dir.clone(), engine.clone(), 1).unwrap();
    queue.configure_network(true, NetworkState::Unmetered);
    let mut changes = queue.subscribe();
    queue.enqueue_gallery(&selection, 1).unwrap();
    let finished = tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            let change = changes.recv().await.unwrap();
            if matches!(
                change.item.state,
                State::Done | State::Failed | State::Canceled
            ) {
                break change.item;
            }
        }
    })
    .await;
    queue.shutdown().await;
    let finished = finished.expect("public transfer within the 30-second test budget");
    assert_eq!(finished.state, State::Done, "{:?}", finished.message);
    let output = finished.output.expect("registered photo");
    assert!(output.matches().unwrap());
    let bytes = std::fs::metadata(&output.path).unwrap().len();
    drop(queue);

    let reopened = Queue::open(state_dir, output_dir, engine, 1).unwrap();
    let history = reopened.items();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].id, finished.id);
    assert!(history[0].output.as_ref().unwrap().matches().unwrap());
    reopened.shutdown().await;
    println!("Published and reopened a photo of {bytes} bytes.");
}

#[cfg(windows)]
#[tokio::test]
#[ignore = "requires the project's verified gallery engine and a public profile with both images"]
async fn real_public_profile_keeps_the_avatar_and_banner_distinct_after_reopening() {
    use qdlp_core::connectivity::NetworkState;
    use qdlp_engine::{
        probe::GalleryTarget,
        queue::{Queue, State},
    };

    let root = common::directory("gallery-public-profile");
    let address = std::env::var("QDLP_PUBLIC_PROFILE").expect("public profile URL");
    let engine = std::path::PathBuf::from(
        std::env::var_os("QDLP_GALLERY_TEST_DOWNLOADER").expect("verified downloader path"),
    );
    let service = ProbeService::open(engine.clone(), root.join("probe")).unwrap();
    let state_dir = root.join("state");
    let output_dir = root.join("output");
    let queue = Queue::open(state_dir.clone(), output_dir.clone(), engine.clone(), 1).unwrap();
    queue.configure_network(true, NetworkState::Unmetered);
    let mut changes = queue.subscribe();
    let mut files = std::collections::BTreeMap::new();
    for target in [GalleryTarget::ProfilePhoto, GalleryTarget::ProfileBanner] {
        let selection = service
            .inspect_gallery_target(&address, None, target)
            .await
            .unwrap();
        assert_eq!(selection.preview().count, 1);
        queue.enqueue_gallery(&selection, 1).unwrap();
        let row = tokio::time::timeout(Duration::from_secs(30), async {
            loop {
                let row = changes.recv().await.unwrap().item;
                if matches!(row.state, State::Done | State::Failed | State::Canceled) {
                    break row;
                }
            }
        })
        .await
        .expect("public profile transfer within the test budget");
        assert_eq!(row.state, State::Done, "{:?}", row.message);
        let output = row.output.expect("registered profile image");
        assert!(output.matches().unwrap());
        assert!(output.bytes > 0);
        assert!(
            files
                .insert(row.id, (output.sha256, output.bytes))
                .is_none()
        );
    }
    let mut hashes = files.values().map(|(hash, _bytes)| hash);
    assert_ne!(hashes.next().unwrap(), hashes.next().unwrap());
    queue.shutdown().await;
    drop(queue);

    let reopened = Queue::open(state_dir, output_dir, engine, 1).unwrap();
    let rows = reopened.items();
    assert_eq!(rows.len(), 2);
    for row in rows {
        let output = row.output.unwrap();
        assert!(output.matches().unwrap());
        assert_eq!(
            files.remove(&row.id).unwrap(),
            (output.sha256, output.bytes)
        );
        println!("Reopened verified profile photo of {} bytes.", output.bytes);
    }
    assert!(files.is_empty());
    reopened.shutdown().await;
}

#[cfg(windows)]
#[tokio::test]
#[ignore = "requires a large public-domain collection and the verified gallery engine"]
async fn real_large_gallery_reports_the_preview_limit_without_downloading() {
    let root = common::directory("gallery-public-large");
    let address = std::env::var("QDLP_PUBLIC_GALLERY").expect("large public-domain test gallery");
    let engine = std::path::PathBuf::from(
        std::env::var_os("QDLP_GALLERY_TEST_DOWNLOADER").expect("verified downloader path"),
    );
    let work = root.join("probe");
    let service = ProbeService::open(engine, work.clone()).unwrap();
    let selection = service
        .inspect_gallery(&address, None)
        .await
        .expect("large public gallery inspection");
    let preview = selection.preview();
    println!(
        "Gallery preview: {} accepted, limit {}, limited {}.",
        preview.count, preview.scanned_limit, preview.limited
    );
    assert_eq!(preview.scanned_limit, 1_000);
    assert!(preview.limited);
    assert!((1..=preview.scanned_limit).contains(&preview.count));
    assert!(!service.cleanup_pending());
    assert_eq!(std::fs::read_dir(&work).unwrap().count(), 0);
}

#[cfg(windows)]
#[tokio::test]
async fn single_inspection_offers_photos_only_after_a_confident_no_video_result() {
    use qdlp_engine::probe::MediaInspection;
    let root = common::directory("probe-photo-fallback");
    let engine = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    let gallery = root.join("gallery-dl.exe");
    let downloader = root.join("yt-dlp.exe");
    std::fs::copy(engine, &gallery).unwrap();
    std::fs::copy(engine, &downloader).unwrap();
    let service = ProbeService::open(downloader, root.join("scratch")).unwrap();

    let result = service
        .inspect_media_or_gallery("https://fixture.invalid/photo-post", None)
        .await
        .unwrap();
    let MediaInspection::Gallery(gallery) = result else {
        panic!("expected a gallery choice");
    };
    assert_eq!(gallery.preview().examples, ["photo-post.png"]);
    assert!(matches!(
        service
            .inspect_media_or_gallery("https://fixture.invalid/single", None)
            .await
            .unwrap(),
        MediaInspection::Media(_)
    ));
    for (address, key) in [
        (
            "https://fixture.invalid/photo-post-unavailable",
            "errUnsupported",
        ),
        ("https://fixture.invalid/photo-post-auth", "errLogin"),
        ("https://fixture.invalid/photo-post-timeout", "errNetwork"),
    ] {
        assert_eq!(
            service
                .inspect_media_or_gallery(address, None)
                .await
                .err()
                .unwrap()
                .to_string(),
            key
        );
    }
    assert!(!service.busy());
    assert!(!service.cleanup_pending());
}
#[tokio::test]
async fn streaming_probe_never_returns_quoted_or_folded_credentials_in_warnings() {
    let root = common::directory("probe-private-headers");
    let result = probe(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")),
        "https://fixture.invalid/private-diagnostics",
        &root,
        ProbeMode::Single,
        Duration::from_secs(5),
    )
    .await
    .unwrap();
    assert!(result.media.is_some());
    assert!(!result.warnings.contains("synthetic-private-header"));
    assert!(!result.warnings.contains("synthetic-folded-header"));
    assert!(
        result
            .warnings
            .contains("WARNING: safe diagnostic after header")
    );
}
#[tokio::test]
async fn proxy_is_a_validated_literal_and_invalid_policy_creates_no_work() {
    let root = common::directory("proxy-probe");
    let engine = Path::new(env!("CARGO_BIN_EXE_fake-engine"));
    let service = ProbeService::open(engine.into(), root.clone()).unwrap();
    assert_eq!(
        service
            .inspect_with_proxy(
                "https://fixture.invalid/single",
                ProbeMode::Single,
                Some("https://user:password@proxy.example")
            )
            .await
            .unwrap_err()
            .to_string(),
        "invalid_proxy"
    );
    assert!(!service.busy());
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    qdlp_engine::probe::probe_with_proxy(
        engine,
        "https://fixture.invalid/single",
        &root.join("direct"),
        ProbeMode::Single,
        Duration::from_secs(5),
        Some("http://PROXY.example:8080"),
    )
    .await
    .unwrap();
    let args: Vec<String> =
        serde_json::from_slice(&std::fs::read(root.join("direct/arguments.json")).unwrap())
            .unwrap();
    assert!(
        args.windows(2)
            .any(|pair| pair == ["--proxy", "http://proxy.example:8080/"])
    );
    assert_eq!(
        &args[args.len() - 2..],
        ["--", "https://fixture.invalid/single"]
    );
}
#[tokio::test]
async fn service_serializes_probes_and_cleans_only_its_registered_work() {
    let root = common::directory("probe-service");
    let service = ProbeService::open(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")).to_owned(),
        root.clone(),
    )
    .unwrap();
    std::fs::create_dir(root.join("foreign")).unwrap();
    std::fs::write(root.join("foreign/preserve"), b"preserve").unwrap();
    let active = service.clone();
    let task = tokio::spawn(async move {
        active
            .inspect("https://fixture.invalid/wait", ProbeMode::Single)
            .await
    });
    for _ in 0..100 {
        if service.busy() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(service.busy());
    assert_eq!(
        service
            .inspect("https://fixture.invalid/single", ProbeMode::Single)
            .await
            .unwrap_err()
            .to_string(),
        "probe_busy"
    );
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert!(!service.busy());
    let result = service
        .inspect("https://fixture.invalid/single", ProbeMode::Single)
        .await
        .unwrap();
    assert!(result.media.is_some());
    assert!(root.join("foreign/preserve").exists());
    tokio::time::sleep(Duration::from_millis(100)).await;
    let reopened = ProbeService::open(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")).to_owned(),
        root.clone(),
    )
    .unwrap();
    assert!(!reopened.cleanup_pending());
    assert_eq!(std::fs::read_dir(root).unwrap().count(), 1);
}
#[tokio::test]
async fn single_probe_reads_large_stdout_json_separately_from_private_diagnostics() {
    let root = common::directory("probe");
    let result = probe(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")),
        "https://fixture.invalid/single",
        &root,
        ProbeMode::Single,
        Duration::from_secs(5),
    )
    .await
    .unwrap();
    assert_eq!(result.media.as_ref().unwrap()["title"], "Synthetic media");
    assert_eq!(
        result.media.as_ref().unwrap()["heights"],
        serde_json::json!([1080, 720])
    );
    assert!(result.playlist.is_none());
    assert!(!result.warnings.contains("test-secret"));
    assert!(!result.warnings.contains("C:\\private"));
    assert!(result.warnings.contains("WARNING"));
    let args: Vec<String> =
        serde_json::from_slice(&std::fs::read(root.join("arguments.json")).unwrap()).unwrap();
    assert!(args.contains(&"--ignore-config".into()));
    assert!(args.contains(&"--no-js-runtimes".into()));
    assert!(args.contains(&"--no-remote-components".into()));
    assert_eq!(
        &args[args.len() - 2..],
        ["--", "https://fixture.invalid/single"]
    );
    assert!(args.contains(&"--no-playlist".into()));
}
#[tokio::test]
async fn playlist_probe_retains_order_and_exposes_limit_instead_of_hiding_it() {
    let root = common::directory("probe");
    let result = probe(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")),
        "https://fixture.invalid/playlist",
        &root,
        ProbeMode::Playlist,
        Duration::from_secs(5),
    )
    .await
    .unwrap();
    let list = result.playlist.unwrap();
    assert!(result.media.is_none());
    assert_eq!(list.title, "Synthetic playlist");
    assert_eq!(list.entries.len(), 1000);
    assert!(list.overflow);
    assert_eq!(list.entries[0].url, "https://example.test/0");
    let args: Vec<String> =
        serde_json::from_slice(&std::fs::read(root.join("arguments.json")).unwrap()).unwrap();
    assert!(args.contains(&"--flat-playlist".into()));
    assert!(args.contains(&"1001".into()));
}
#[tokio::test]
async fn invalid_links_broken_json_failure_and_timeout_never_become_empty_success() {
    for (address, key) in [
        ("file:///synthetic", "invalid_url"),
        ("https://fixture.invalid/broken", "probe_invalid_data"),
        ("https://fixture.invalid/fail", "errNetwork"),
        ("https://fixture.invalid/wait", "probe_timeout"),
    ] {
        let root = common::directory("probe");
        let budget = if key == "probe_timeout" {
            Duration::from_millis(150)
        } else {
            Duration::from_secs(5)
        };
        let error = probe(
            Path::new(env!("CARGO_BIN_EXE_fake-engine")),
            address,
            &root,
            ProbeMode::Single,
            budget,
        )
        .await
        .unwrap_err();
        assert_eq!(error.to_string(), key);
        if key == "invalid_url" {
            assert!(!root.join("arguments.json").exists());
        }
    }
}
#[tokio::test]
async fn playlist_selection_does_not_treat_a_carousel_or_one_entry_as_independent_links() {
    for source in [
        "https://fixture.invalid/carousel",
        "https://fixture.invalid/one-entry",
    ] {
        let root = common::directory("probe-non-playlist");
        let error = probe(
            Path::new(env!("CARGO_BIN_EXE_fake-engine")),
            source,
            &root,
            ProbeMode::Playlist,
            Duration::from_secs(5),
        )
        .await
        .unwrap_err();
        assert_eq!(error.to_string(), "probe_invalid_data");
    }
}

#[tokio::test]
async fn followed_pages_accept_a_single_entry_without_relaxing_playlist_selection() {
    let root = common::directory("follow-single-probe");
    let service = ProbeService::open(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")).into(),
        root.clone(),
    )
    .unwrap();
    let result = service
        .inspect("https://fixture.invalid/one-entry", ProbeMode::Follow)
        .await
        .unwrap();
    let list = result.playlist.unwrap();
    assert_eq!(list.title, "Synthetic single");
    assert_eq!(list.entries.len(), 1);
    assert_eq!(list.entries[0].url, "https://fixture.invalid/one");
    assert!(!list.overflow);
    assert!(
        service
            .inspect("https://fixture.invalid/one-entry", ProbeMode::Playlist)
            .await
            .is_err()
    );
    assert!(!service.busy());
    assert!(!service.cleanup_pending());
}
