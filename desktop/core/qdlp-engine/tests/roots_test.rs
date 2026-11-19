#![cfg(windows)]
use qdlp_engine::roots::DataRoots;
use std::fs;
mod common;

#[test]
fn injected_known_folders_and_isolated_roots_keep_state_and_work_separate() {
    let root = common::directory("data-roots").canonicalize().unwrap();
    let roots = DataRoots::from_known_folders(&root.join("Roaming"), &root.join("Local"))
        .unwrap()
        .prepare()
        .unwrap();
    assert_eq!(roots.state_root, root.join("Roaming/QuietDLP"));
    assert_eq!(roots.work_root, root.join("Local/QuietDLP"));
    assert!(roots.state_root.is_dir() && roots.work_root.is_dir());
    assert_eq!(
        roots.work_dir("webview/main").unwrap(),
        roots.work_root.join("webview/main")
    );
    for relative in ["", "../state", "webview/../../state"] {
        assert!(roots.work_dir(relative).is_err());
    }
    assert!(!root.join("app.quietdlp.desktop").exists());
    let isolated = DataRoots::isolated(&root.join("fixture"))
        .unwrap()
        .prepare()
        .unwrap();
    assert_eq!(isolated.state_root, root.join("fixture/state"));
    assert_eq!(isolated.work_root, root.join("fixture/work"));
}

#[test]
fn invalid_or_overlapping_roots_fail_before_creating_state_or_work() {
    let root = common::directory("invalid-roots").canonicalize().unwrap();
    fs::write(root.join("file"), b"preserve").unwrap();
    for (state, work) in [
        (root.join("same"), root.join("same")),
        (root.join("parent"), root.join("parent/child")),
        (root.join("child/work"), root.join("child")),
        (root.join("new-state"), root.join("file/work")),
        (
            root.join("another-state"),
            std::path::PathBuf::from(format!(r"{}\missing\..\work", root.display())),
        ),
    ] {
        let description = format!("{} / {}", state.display(), work.display());
        assert!(
            DataRoots {
                state_root: state,
                work_root: work
            }
            .prepare()
            .is_err(),
            "invalid roots accepted: {description}"
        );
    }
    assert!(!root.join("same").exists());
    assert!(!root.join("parent").exists());
    assert!(!root.join("child").exists());
    assert!(!root.join("new-state").exists());
    assert!(!root.join("another-state").exists());
    assert_eq!(fs::read(root.join("file")).unwrap(), b"preserve");
    assert!(DataRoots::from_known_folders(std::path::Path::new("relative"), &root).is_err());
}

#[cfg(windows)]
#[test]
#[ignore = "requires a Windows host that allows creating a junction; restricted runner returns Access is denied"]
fn junction_roots_and_linked_ancestors_are_rejected_without_writing_their_targets() {
    use std::{os::windows::process::CommandExt, process::Command};
    let root = common::directory("junction-roots").canonicalize().unwrap();
    let target = root.join("foreign-target");
    let link = root.join("junction");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("preserve"), b"foreign synthetic content").unwrap();
    let output = Command::new("cmd.exe")
        .args(["/D", "/C", "mklink", "/J"])
        .arg(link.to_str().unwrap().trim_start_matches(r"\\?\"))
        .arg(target.to_str().unwrap().trim_start_matches(r"\\?\"))
        .creation_flags(0x08000000)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "fixture junction could not be created: {} {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    for work in [link.clone(), link.join("nested")] {
        assert!(
            DataRoots {
                state_root: root.join("state"),
                work_root: work
            }
            .prepare()
            .is_err()
        );
    }
    assert!(!root.join("state").exists());
    assert!(!target.join("nested").exists());
    assert_eq!(
        fs::read(target.join("preserve")).unwrap(),
        b"foreign synthetic content"
    );
}
