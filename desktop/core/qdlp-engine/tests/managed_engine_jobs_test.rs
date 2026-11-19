#![cfg(windows)]
use qdlp_core::media::Quality;
use qdlp_engine::{
    engines::EngineManager,
    probe::{ProbeMode, ProbeService},
    queue::{Queue, State},
};
use sha2::{Digest, Sha256};
use std::{fs, sync::Arc, time::Duration};
mod common;

#[tokio::test]
async fn download_and_inspection_use_the_verified_managed_binary_with_packaged_companions() {
    let root = common::directory("managed-engine-jobs");
    let bundled = root.join("bundled");
    fs::create_dir(&bundled).unwrap();
    let old = bundled.join("yt-dlp.exe");
    fs::write(&old, b"unrunnable synthetic fallback").unwrap();
    fs::write(bundled.join("ffmpeg.exe"), b"synthetic path marker").unwrap();
    fs::write(bundled.join("qjs.exe"), b"synthetic path marker").unwrap();
    let manager = Arc::new(EngineManager::new(root.join("updates")).unwrap());
    let engine = fs::read(env!("CARGO_BIN_EXE_fake-engine")).unwrap();
    let hash = format!("{:x}", Sha256::digest(&engine));
    manager
        .install("2026.10.26", &engine, &hash, |_| Ok(()))
        .unwrap();

    let probes = ProbeService::open(old.clone(), root.join("probe-work"))
        .unwrap()
        .with_managed_engine(manager.clone())
        .unwrap();
    let report = probes
        .inspect("https://fixture.invalid/verify", ProbeMode::Single)
        .await
        .unwrap();
    assert!(report.media.is_some());

    let queue = Queue::open(root.join("state"), root.join("outputs"), old, 1)
        .unwrap()
        .with_managed_engine(manager)
        .unwrap();
    let mut events = queue.subscribe();
    queue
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
    let item = queue.items().remove(0);
    assert_eq!(item.state, State::Done, "{:?}", item.message);
    let args: Vec<String> =
        serde_json::from_slice(&fs::read(item.output.unwrap().path).unwrap()).unwrap();
    let ffmpeg = args
        .iter()
        .position(|value| value == "--ffmpeg-location")
        .unwrap();
    let qjs = args
        .iter()
        .position(|value| value == "--js-runtimes")
        .unwrap();
    assert_eq!(args[ffmpeg + 1], bundled.to_string_lossy());
    assert_eq!(
        args[qjs + 1],
        format!("quickjs:{}", bundled.join("qjs.exe").display())
    );
    let version = root.join("updates/2026.10.26");
    assert!(!version.join("ffmpeg.exe").exists());
    assert!(!version.join("qjs.exe").exists());
}
