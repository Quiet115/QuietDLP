use qdlp_engine::process::ManagedProcess;
use std::{path::Path, time::Duration};
use tokio::sync::mpsc;
mod common;

fn work() -> std::path::PathBuf {
    common::directory("process")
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
    }
    assert_eq!(std::env::var_os("TEMP"), before);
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
