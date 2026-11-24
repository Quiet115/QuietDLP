use qdlp_engine::process::ManagedProcess;
use std::{path::Path, time::Duration};
use tokio::sync::mpsc;
mod common;

fn work() -> std::path::PathBuf {
    common::directory("process")
}

#[cfg(windows)]
#[tokio::test]
#[ignore = "requires the pinned Windows downloader and a volume with short aliases"]
async fn the_pinned_downloader_starts_inside_a_long_private_work_directory() {
    let root = work();
    let mut directory = root;
    while directory.as_os_str().len() < 295 {
        directory.push("long-private-fixture-directory-雪");
    }
    std::fs::create_dir_all(&directory).unwrap();
    let engine = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/release/engines/yt-dlp.exe");
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/engines.json")).unwrap();
    let expected = &manifest["yt-dlp.exe"];
    let verified =
        qdlp_engine::engines::VerifiedBinary::open(&engine, expected["sha256"].as_str().unwrap())
            .unwrap();
    let (tx, mut rx) = mpsc::channel(8);
    let mut child =
        ManagedProcess::spawn(verified.path(), &["--version".to_owned()], &directory, tx).unwrap();
    assert!(
        tokio::time::timeout(Duration::from_secs(15), child.wait())
            .await
            .unwrap()
            .unwrap()
            .success()
    );
    assert_eq!(rx.recv().await.as_deref(), expected["version"].as_str());
    assert_eq!(
        std::fs::read_dir(directory.join(".engine-temp"))
            .unwrap()
            .count(),
        0
    );
}

#[tokio::test]
async fn metadata_accepts_large_json_and_delivers_the_final_line_before_wait_returns() {
    let (tx, mut rx) = mpsc::channel(8);
    let mut child = ManagedProcess::spawn_metadata(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")),
        &["large-line".into(), "200000".into()],
        &work(),
        tx.clone(),
        tx,
    )
    .unwrap();
    assert!(
        tokio::time::timeout(Duration::from_secs(5), child.wait())
            .await
            .unwrap()
            .unwrap()
            .success()
    );
    let value: serde_json::Value = serde_json::from_str(&rx.recv().await.unwrap()).unwrap();
    assert_eq!(value["payload"].as_str().unwrap().len(), 200000);
    assert_eq!(rx.recv().await.as_deref(), Some("END"));
    assert!(rx.recv().await.is_none());
}
#[tokio::test]
async fn oversized_output_is_an_explicit_failure_instead_of_a_silent_empty_result() {
    for (mode, size) in [("large-line", 9_000_000), ("long-diagnostic", 100_000)] {
        let (tx, mut rx) = mpsc::channel(8);
        let (diagnostics, mut errors) = mpsc::channel(8);
        let args = [mode.into(), size.to_string()];
        let mut child = ManagedProcess::spawn_metadata(
            Path::new(env!("CARGO_BIN_EXE_fake-engine")),
            &args,
            &work(),
            tx,
            diagnostics,
        )
        .unwrap();
        let error = tokio::time::timeout(Duration::from_secs(5), child.wait())
            .await
            .unwrap()
            .unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
        assert_eq!(error.to_string(), "engine_output_too_large");
        drop(child);
        // Each mode writes its END marker to the same pipe as the oversized line.
        assert_eq!(rx.recv().await, None, "unexpected output for {mode}");
        assert_eq!(
            errors.recv().await,
            None,
            "unexpected diagnostic for {mode}"
        );
    }
}
#[tokio::test]
async fn long_normal_lines_are_truncated_without_losing_following_progress_or_canceling() {
    for mode in ["large-line", "long-diagnostic"] {
        let (tx, mut rx) = mpsc::channel(8);
        let mut child = ManagedProcess::spawn(
            Path::new(env!("CARGO_BIN_EXE_fake-engine")),
            &[mode.into(), "100000".into()],
            &work(),
            tx,
        )
        .unwrap();
        assert!(
            tokio::time::timeout(Duration::from_secs(5), child.wait())
                .await
                .unwrap()
                .unwrap()
                .success()
        );
        let mut output = Vec::new();
        while let Some(line) = rx.recv().await {
            assert!(line.len() <= 65536);
            output.push(line);
        }
        assert!(output.iter().any(|line| line == "END"));
        assert!(output.iter().any(|line| line.len() > 60000));
    }
}
#[tokio::test]
async fn child_temporary_scripts_stay_in_its_isolated_work_directory() {
    let root = work();
    let (tx, mut rx) = mpsc::channel(16);
    let before = std::env::var_os("TEMP");
    let mut child = ManagedProcess::spawn(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")),
        &["temp".into()],
        &root,
        tx,
    )
    .unwrap();
    assert!(child.wait().await.unwrap().success());
    let value: serde_json::Value = serde_json::from_str(&rx.recv().await.unwrap()).unwrap();
    for key in ["temp", "tmp"] {
        assert!(Path::new(value[key].as_str().unwrap()).starts_with(root.canonicalize().unwrap()));
        assert!(
            !Path::new(value[key].as_str().unwrap()).exists(),
            "finished process scratch must be removed"
        );
    }
    assert_eq!(std::env::var_os("TEMP"), before);
}
#[tokio::test]
async fn dropping_a_process_recovers_registered_scratch_and_cancel_cleans_its_own_scratch() {
    let root = work();
    let (tx, mut rx) = mpsc::channel(8);
    let child = ManagedProcess::spawn(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")),
        &["temp-hold".into()],
        &root,
        tx,
    )
    .unwrap();
    let value: serde_json::Value = serde_json::from_str(
        &tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    let previous = std::path::PathBuf::from(value["temp"].as_str().unwrap());
    drop(child);
    let (tx, mut rx) = mpsc::channel(8);
    let mut child = ManagedProcess::spawn(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")),
        &["temp-hold".into()],
        &root,
        tx,
    )
    .unwrap();
    let value: serde_json::Value = serde_json::from_str(
        &tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    let current = std::path::PathBuf::from(value["temp"].as_str().unwrap());
    assert!(!previous.exists());
    child.cancel().await.unwrap();
    assert!(!current.exists());
}

#[cfg(windows)]
#[test]
fn killing_the_owner_also_kills_its_engine_and_grandchild() {
    use std::{
        io::{BufRead, BufReader},
        os::windows::process::CommandExt,
        process::{Command, Stdio},
    };
    let mut owner = Command::new(env!("CARGO_BIN_EXE_process-owner"))
        .current_dir(work())
        .arg(env!("CARGO_BIN_EXE_fake-engine"))
        .creation_flags(0x08000000)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(owner.stdout.take().unwrap()).lines();
    let engine: u32 = lines
        .next()
        .unwrap()
        .unwrap()
        .strip_prefix("ENGINE:")
        .unwrap()
        .parse()
        .unwrap();
    let child: u32 = lines
        .next()
        .unwrap()
        .unwrap()
        .strip_prefix("CHILD:")
        .unwrap()
        .parse()
        .unwrap();
    owner.kill().unwrap();
    owner.wait().unwrap();
    std::thread::sleep(Duration::from_millis(200));
    for id in [engine, child] {
        use windows::Win32::{Foundation::CloseHandle, System::Threading::*};
        unsafe {
            if let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) {
                let mut code = 259;
                GetExitCodeProcess(handle, &mut code).unwrap();
                let _ = CloseHandle(handle);
                assert_ne!(code, 259, "orphan process {id}");
            }
        }
    }
}

#[tokio::test]
async fn arguments_are_passed_without_shell_interpretation() {
    let (tx, mut rx) = mpsc::channel(16);
    let args = vec![
        "args".into(),
        "one & two".into(),
        "雪 🎵".into(),
        "$(not-a-command)".into(),
    ];
    let mut child = ManagedProcess::spawn(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")),
        &args,
        &work(),
        tx,
    )
    .unwrap();
    assert!(child.wait().await.unwrap().success());
    assert_eq!(
        serde_json::from_str::<Vec<String>>(&rx.recv().await.unwrap()).unwrap(),
        args[1..]
    );
}

#[tokio::test]
async fn stdout_progress_is_delivered_and_process_exits_cleanly() {
    let (tx, mut rx) = mpsc::channel(128);
    let mut child = ManagedProcess::spawn(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")),
        &[],
        &work(),
        tx,
    )
    .unwrap();
    assert!(child.wait().await.unwrap().success());
    let mut progress = Vec::new();
    while let Some(line) = rx.recv().await {
        progress.push(serde_json::from_str::<serde_json::Value>(&line).unwrap());
    }
    assert_eq!(progress.len(), 101);
    assert_eq!(progress.last().unwrap()["percent"], 100);
}

#[cfg(windows)]
#[tokio::test]
async fn cancellation_terminates_both_engine_and_descendant() {
    let (tx, mut rx) = mpsc::channel(16);
    let mut child = ManagedProcess::spawn(
        Path::new(env!("CARGO_BIN_EXE_fake-engine")),
        &["tree".into()],
        &work(),
        tx,
    )
    .unwrap();
    let pid = child.id().unwrap();
    let line = tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await
        .unwrap()
        .unwrap();
    let descendant: u32 = line.trim_start_matches("CHILD:").parse().unwrap();
    child.cancel().await.unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    for id in [pid, descendant] {
        use windows::Win32::{Foundation::CloseHandle, System::Threading::*};
        unsafe {
            if let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) {
                let mut exit = 259;
                GetExitCodeProcess(handle, &mut exit).unwrap();
                let _ = CloseHandle(handle);
                assert_ne!(exit, 259, "process {id} remained alive");
            }
        }
    }
}
