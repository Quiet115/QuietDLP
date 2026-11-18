use qdlp_core::{
    media::{Kind, Quality, TrimRange},
    options::{DownloadOptions, SponsorChoice},
};
use qdlp_engine::queue::{GroupEntry, Queue, State};
use std::{fs, path::PathBuf, time::Duration};
mod common;
const SUPPORTED: &str = "https://www.youtube.com/watch?v=synthetic";
fn choice(mode: &str) -> DownloadOptions {
    DownloadOptions {
        sponsor: Some(SponsorChoice {
            mode: mode.into(),
            categories: vec!["sponsor".into(), "intro".into()],
        }),
        ..Default::default()
    }
}

#[tokio::test]
async fn sponsor_choices_survive_queue_reopen_and_reach_the_process_as_literal_arguments() {
    let root = common::directory("sponsor-queue");
    let open = || {
        Queue::open(
            root.join("state"),
            root.join("outputs"),
            PathBuf::from(env!("CARGO_BIN_EXE_fake-engine")),
            2,
        )
        .unwrap()
    };
    let queue = open();
    let mut events = queue.subscribe();
    for (kind, mode) in [
        (Kind::Video, "remove"),
        (Kind::Video, "mark"),
        (Kind::Audio, "remove"),
    ] {
        queue
            .enqueue_configured(
                SUPPORTED,
                Quality {
                    kind,
                    ..Default::default()
                },
                None,
                choice(mode),
            )
            .unwrap();
    }
    tokio::time::timeout(Duration::from_secs(15), async {
        while queue
            .items()
            .iter()
            .any(|row| !matches!(row.state, State::Done | State::Failed))
        {
            events.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    queue.shutdown().await;
    let rows = queue.items();
    assert_eq!(rows.len(), 3);
    let reopened = open().items();
    for row in rows {
        assert_eq!(row.state, State::Done);
        let sponsor = row.processing.sponsor.as_ref().unwrap();
        let output = row.output.as_ref().unwrap();
        assert!(output.strong_matches().unwrap());
        let args: Vec<String> = serde_json::from_slice(&fs::read(&output.path).unwrap()).unwrap();
        let flag = if sponsor.mode == "mark" {
            "--sponsorblock-mark"
        } else {
            "--sponsorblock-remove"
        };
        assert!(args.windows(2).any(|pair| pair == [flag, "sponsor,intro"]));
        assert_eq!(
            args.iter()
                .filter(|arg| arg.as_str() == "--embed-chapters")
                .count(),
            usize::from(sponsor.mode == "mark")
        );
        assert!(!args.iter().any(|arg| arg == "--sponsorblock-api"));
        assert_eq!(
            reopened
                .iter()
                .find(|saved| saved.id == row.id)
                .unwrap()
                .processing,
            row.processing
        );
    }
}
#[tokio::test]
async fn incompatible_sponsor_jobs_and_groups_do_not_persist_partial_work() {
    let root = common::directory("sponsor-invalid");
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
                "https://example.test/video",
                Quality::default(),
                None,
                choice("remove")
            )
            .is_err()
    );
    assert!(
        queue
            .enqueue_configured(
                SUPPORTED,
                Quality::default(),
                Some(TrimRange { start: 2, end: 4 }),
                choice("mark")
            )
            .is_err()
    );
    assert!(
        queue
            .enqueue_group(
                vec![
                    GroupEntry {
                        url: SUPPORTED.into(),
                        title: "One".into(),
                        quality: Quality::default(),
                        processing: choice("mark")
                    },
                    GroupEntry {
                        url: "https://example.test/video".into(),
                        title: "Two".into(),
                        quality: Quality::default(),
                        processing: choice("mark")
                    },
                ],
                "Synthetic group".into()
            )
            .is_err()
    );
    assert!(queue.items().is_empty());
    assert!(!root.join("state/queue.json").exists());
    queue.shutdown().await;
}
