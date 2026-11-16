//! Synthetic local-fixture adapter: no UI and no imported path grants.
use qdlp_core::gate::Gate;
use qdlp_engine::{
    conversion::{ConversionService, SelectedInput},
    storage::AtomicStore,
};
use std::{io, path::PathBuf};
#[tokio::main]
async fn main() -> io::Result<()> {
    let args = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    if args.len() != 5 {
        return Err(io::Error::other(
            "expected ffmpeg ffprobe data synthetic-input target",
        ));
    }
    let service = ConversionService::open(
        args[0].clone(),
        args[1].clone(),
        args[2].join("work"),
        args[2].join("outputs"),
        Gate::new(1),
    )?;
    let selected = SelectedInput::from_native_selection(&args[3])?;
    let info = service.inspect(&selected).await?;
    let store = AtomicStore::new(&args[2], "conversion")?;
    let mut progress = Vec::new();
    let output = service
        .convert(
            &selected,
            args[4]
                .to_str()
                .ok_or_else(|| io::Error::other("invalid target"))?,
            |value| progress.push(value),
            |journal| store.save(&serde_json::json!({"pending":journal})),
        )
        .await?;
    store.save(&serde_json::json!({"output":output,"pending":null}))?;
    if service.cleanup_pending() {
        return Err(io::Error::other("cleanup pending"));
    }
    println!(
        "{}",
        serde_json::json!({"info":info,"output":output,"progress":progress})
    );
    Ok(())
}
