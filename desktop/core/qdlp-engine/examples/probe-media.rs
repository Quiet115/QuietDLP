use qdlp_engine::probe::{ProbeMode, ProbeService};
use std::{io, path::PathBuf};
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 3 {
        return Err(io::Error::other("probe-media <engine> <isolated-work> <url>").into());
    }
    let service = ProbeService::open(PathBuf::from(&args[0]), PathBuf::from(&args[1]))?;
    let result = service.inspect(&args[2], ProbeMode::Single).await?;
    if service.cleanup_pending() {
        return Err(io::Error::other("private scratch cleanup pending").into());
    }
    println!("{}", serde_json::to_string(&result)?);
    Ok(())
}
