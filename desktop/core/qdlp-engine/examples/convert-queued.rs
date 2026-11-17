//! Exercise the queue with generated media inside the isolated fixture tree.
use qdlp_engine::{
    conversion::SelectedInput,
    engines::VerifiedBinary,
    queue::{Queue, State},
};
use std::{
    io,
    path::{Path, PathBuf},
    time::Duration,
};

fn open(data: &Path, binaries: &[VerifiedBinary]) -> io::Result<Queue> {
    Queue::open_with_conversion(
        data.join("state"),
        data.join("outputs"),
        binaries[0].path().into(),
        binaries[1].path().into(),
        binaries[2].path().into(),
        1,
    )
}
#[tokio::main]
async fn main() -> io::Result<()> {
    let args = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    if args.len() != 6 {
        return Err(io::Error::other(
            "expected yt-dlp ffmpeg ffprobe fixture input target",
        ));
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-data")
        .canonicalize()?;
    let data = args[3].canonicalize()?;
    let input = args[4].canonicalize()?;
    if data == root || !data.starts_with(&root) || !input.starts_with(&data) {
        return Err(io::Error::other("fixture paths required"));
    }
    let spec: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/engines.json")).unwrap();
    let binaries = ["yt-dlp.exe", "ffmpeg.exe", "ffprobe.exe"]
        .iter()
        .zip(&args)
        .map(|(name, path)| VerifiedBinary::open(path, spec[name]["sha256"].as_str().unwrap()))
        .collect::<io::Result<Vec<_>>>()?;
    let queue = open(&data, &binaries)?;
    let selected = SelectedInput::from_native_selection(&input)?;
    let info = queue.inspect_conversion(&selected).await?;
    let mut updates = queue.subscribe();
    let id = queue.enqueue_conversion(
        selected,
        args[5]
            .to_str()
            .ok_or_else(|| io::Error::other("invalid target"))?,
    )?;
    let mut events = Vec::new();
    let row = tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            let update = updates.recv().await.map_err(io::Error::other)?;
            if update.item.id != id {
                continue;
            }
            events.push(
                serde_json::json!({"state":update.item.state,"progress":update.item.progress}),
            );
            if matches!(update.item.state, State::Done | State::Failed) {
                break Ok::<_, io::Error>(update.item);
            }
        }
    })
    .await
    .map_err(io::Error::other)??;
    queue.shutdown().await;
    if row.state != State::Done {
        return Err(io::Error::other(
            row.message.unwrap_or_else(|| "conversion_failed".into()),
        ));
    }
    if !row
        .output
        .as_ref()
        .is_some_and(|output| output.strong_matches().unwrap_or(false))
    {
        return Err(io::Error::other("output identity mismatch"));
    }
    drop(queue);
    let reopened = open(&data, &binaries)?;
    if !reopened
        .items()
        .iter()
        .any(|item| item.id == id && item.state == State::Done)
    {
        return Err(io::Error::other("history did not reopen"));
    }
    println!(
        "{}",
        serde_json::json!({"info":info,"row":row,"events":events,"historyReopened":true})
    );
    Ok(())
}
