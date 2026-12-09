#![cfg(windows)]

use qdlp_core::media::Quality;
use qdlp_engine::queue::{Queue, State};
use std::{
    fs,
    path::{Component, PathBuf, Prefix},
    time::Duration,
};

mod common;

#[tokio::test]
#[ignore = "requires QDLP_TEST_UNC_ROOT pointing to this checkout's test-data via a Windows SMB share"]
async fn verifies_the_unc_path_of_an_output_published_by_the_queue() {
    let share = PathBuf::from(std::env::var_os("QDLP_TEST_UNC_ROOT").unwrap());
    assert!(matches!(
        share.components().next(),
        Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::UNC(..) | Prefix::VerbatimUNC(..))
    ));
    let fixture = common::directory("unc-history").canonicalize().unwrap();
    let share_fixture = share.join(fixture.file_name().unwrap());
    let marker = b"QuietDLP synthetic UNC history fixture";
    fs::write(fixture.join("marker"), marker).unwrap();
    assert_eq!(fs::read(share_fixture.join("marker")).unwrap(), marker);

    let destination = share_fixture.join("vídeos de prueba");
    let open_queue = || {
        Queue::open_at(
            fixture.join("state"),
            fixture.join("work"),
            destination.clone(),
            PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
            1,
        )
        .unwrap()
    };
    let queue = open_queue();
    let mut events = queue.subscribe();
    let id = queue
        .enqueue("https://fixture.invalid/trim", Quality::default())
        .unwrap();
    let job = tokio::time::timeout(Duration::from_secs(15), async {
        loop {
            let job = queue.items().into_iter().find(|job| job.id == id).unwrap();
            if matches!(job.state, State::Done | State::Failed) {
                break job;
            }
            events.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    queue.shutdown_checked().await.unwrap();
    assert_eq!(job.state, State::Done, "{:?}", job.message);
    let published = job.output.unwrap();
    assert_eq!(
        published.path.parent(),
        Some(destination.canonicalize().unwrap().as_path())
    );
    assert!(matches!(
        published.path.components().next(),
        Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::VerbatimUNC(..))
    ));

    let reopened = open_queue();
    let path = reopened.verified_output_path(&id).unwrap();
    assert_eq!(path, published.path);
    let original = fs::read(&path).unwrap();
    let local = fixture
        .join("vídeos de prueba")
        .join(path.file_name().unwrap());
    assert_eq!(fs::read(&local).unwrap(), original);
    assert_eq!(fs::read(fixture.join("marker")).unwrap(), marker);

    fs::write(&local, b"changed synthetic output").unwrap();
    assert!(reopened.verified_output_path(&id).is_err());
    fs::write(&local, original).unwrap();
    assert_eq!(reopened.verified_output_path(&id).unwrap(), path);
}
