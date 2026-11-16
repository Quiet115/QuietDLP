use qdlp_engine::probe::{ProbeMode, probe};
use std::{io, path::Path, time::Duration};
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 3 {
        return Err(io::Error::other("probe-media <engine> <isolated-work> <url>").into());
    }
    let result = probe(
        Path::new(&args[0]),
        &args[2],
        Path::new(&args[1]),
        ProbeMode::Single,
        Duration::from_secs(30),
    )
    .await?;
    println!("{}", serde_json::to_string(&result)?);
    Ok(())
}
