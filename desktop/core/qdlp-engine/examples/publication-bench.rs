//! Reproducible, warm-cache synthetic benchmark. Never accepts a user input file.
use qdlp_engine::{
    scratch::ScratchPool,
    storage::{AtomicStore, publish_recorded},
};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::PathBuf,
    time::Instant,
};
fn main() -> io::Result<()> {
    let label = std::env::args()
        .nth(1)
        .ok_or_else(|| io::Error::other("expected before or after"))?;
    if !matches!(label.as_str(), "before" | "after") {
        return Err(io::Error::other("invalid benchmark label"));
    }
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/publication-benchmark");
    let pool = ScratchPool::open(base.clone())?;
    if pool.cleanup_pending() {
        return Err(io::Error::other("benchmark cleanup pending"));
    }
    let mut samples = Vec::new();
    let bytes = 1024_u64 * 1024 * 1024;
    let buffer = (0..1024 * 1024)
        .map(|index| ((index * 31 + 17) % 251) as u8)
        .collect::<Vec<_>>();
    for _ in 0..3 {
        let work = pool.create()?;
        let source = work.path().join("generated.bin");
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&source)?;
        let mut expected = Sha256::new();
        for _ in 0..1024 {
            file.write_all(&buffer)?;
            expected.update(&buffer);
        }
        file.sync_all()?;
        drop(file);
        let expected = format!("{:x}", expected.finalize());
        let store = AtomicStore::new(work.path(), "journal")?;
        let start = Instant::now();
        let output = publish_recorded(
            &source,
            &work.path().join("outputs"),
            "generated.bin",
            |journal| store.save(journal),
        )?;
        samples.push(start.elapsed().as_secs_f64() * 1000.0);
        if fs::metadata(&source)?.len() != bytes
            || output.bytes != bytes
            || output.sha256 != expected
            || !output.strong_matches()?
        {
            return Err(io::Error::other("benchmark integrity failure"));
        }
        work.finish()?;
    }
    let mut sorted = samples.clone();
    sorted.sort_by(f64::total_cmp);
    let result = serde_json::json!({"phase":label,"profile":if cfg!(debug_assertions){"debug"}else{"release"},"bytesPerSample":bytes,"samplesMillis":samples,"medianMillis":sorted[1],"cache":"warm; synthetic source just generated","method":"publish_recorded with durable journal","sourcePreserved":true,"hashAndIdentityVerified":true,"privateWorkCleaned":true,"ui":"not exercised"});
    fs::write(
        base.join(format!("{label}.json")),
        serde_json::to_vec_pretty(&result).map_err(io::Error::other)?,
    )?;
    println!("{result}");
    Ok(())
}
