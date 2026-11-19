#![cfg(windows)]
use qdlp_engine::{
    engine_update::probe_download_engine_version, engines::VerifiedBinary, storage::hash_file,
};
use std::{fs, path::Path};
mod common;

#[tokio::test]
async fn a_verified_fake_engine_reports_only_the_expected_version_through_a_managed_process() {
    let work = common::directory("engine-version-probe");
    let candidate = work.join("engine.exe");
    fs::copy(Path::new(env!("CARGO_BIN_EXE_fake-engine")), &candidate).unwrap();
    let expected = hash_file(&candidate).unwrap().0;
    let verified = VerifiedBinary::open(&candidate, &expected).unwrap();
    probe_download_engine_version(&verified, "2026.10.26")
        .await
        .unwrap();
    let error = probe_download_engine_version(&verified, "2026.11.01")
        .await
        .unwrap_err();
    assert_eq!(error.to_string(), "engine_version_probe_failed");
    assert_eq!(hash_file(&candidate).unwrap().0, expected);
}
