use qdlp_engine::probe::{ProbeMode, ProbeService, probe};
use std::{path::Path, time::Duration};
mod common;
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
        let error = probe(
            Path::new(env!("CARGO_BIN_EXE_fake-engine")),
            address,
            &root,
            ProbeMode::Single,
            Duration::from_millis(150),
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
