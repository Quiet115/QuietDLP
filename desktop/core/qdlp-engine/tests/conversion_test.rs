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
