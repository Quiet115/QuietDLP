use tauri::test::{mock_builder, mock_context, noop_assets};
use tauri_plugin_updater::UpdaterExt;

// Signature verification only: mock runtime, no windows, no installer execution.
#[tokio::test]
#[ignore = "run tools/verify-installer-signature.mjs with a generated test key"]
async fn official_updater_verifies_the_test_installer_and_rejects_modified_evidence() {
    let root =
        std::path::PathBuf::from(std::env::var_os("QDLP_INSTALLER_FIXTURE").expect("test fixture"));
    let base = std::env::var("QDLP_INSTALLER_SERVER").expect("loopback fixture");
    assert!(base.starts_with("http://127.0.0.1:"));
    let metadata: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("artifact.json")).unwrap()).unwrap();
    let mut context = mock_context(noop_assets());
    context.config_mut().plugins.0.insert(
        "updater".into(),
        serde_json::json!({
        "pubkey":std::fs::read_to_string(root.join("test-only.key.pub")).unwrap().trim(),
        "dangerousInsecureTransportProtocol":true,"requireSignedVersion":true}),
    );
    let app = mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(context)
        .unwrap();
    let mut verified_package = None;
    for (scenario, success) in [
        ("good", true),
        ("bad-signature", false),
        ("untrusted-key", false),
        ("tampered", false),
        ("cut", false),
        ("inflated-version", false),
    ] {
        let updater = app
            .updater_builder()
            .endpoints(vec![format!("{base}/manifest/{scenario}").parse().unwrap()])
            .unwrap()
            // A fixture may test the same version as this build. Only the
            // fixture bypasses ordering; signed-version checking remains on.
            .version_comparator(|_, _| true)
            .timeout(std::time::Duration::from_secs(30))
            .no_proxy()
            .build()
            .unwrap();
        let update = updater.check().await.unwrap().expect("fixture manifest");
        let bytes = update.download(|_, _| {}, || {}).await;
        assert_eq!(bytes.is_ok(), success, "{scenario}");
        // The application can use its bounded HTTPS transport, then hand the bytes
        // to the updater rather than downloading the installer twice.
        let restored = updater
            .restore_update(update.raw_json)
            .unwrap()
            .expect("restored fixture manifest");
        if let Ok(bytes) = bytes {
            assert_eq!(bytes.len() as u64, metadata["bytes"].as_u64().unwrap());
            qdlp_engine::engines::verify_sha256(&bytes, metadata["sha256"].as_str().unwrap())
                .unwrap();
            assert_eq!(restored.version, metadata["version"].as_str().unwrap());
            restored.verify(&bytes).unwrap();
            verified_package = Some(bytes);
        } else {
            let valid = verified_package
                .as_deref()
                .expect("previously verified fixture");
            match scenario {
                "bad-signature" | "untrusted-key" | "inflated-version" => {
                    assert!(restored.verify(valid).is_err())
                }
                "tampered" => {
                    let mut tampered = valid.to_vec();
                    tampered[0] ^= 1;
                    assert!(restored.verify(&tampered).is_err());
                }
                "cut" => assert!(restored.verify(&valid[..valid.len() - 1]).is_err()),
                _ => unreachable!("unexpected failing scenario"),
            }
        }
    }
}
