use tauri::test::{mock_builder, mock_context, noop_assets};
use tauri_plugin_updater::UpdaterExt;

// This uses Tauri's in-memory mock runtime. It never creates a window or installs an update.
#[tokio::test]
#[ignore = "run tools/verify-updater.mjs with loopback permission and generated test keys"]
async fn official_updater_rejects_bad_signature_truncation_and_version_substitution() {
    let root = std::path::PathBuf::from(
        std::env::var_os("QDLP_UPDATE_FIXTURE").expect("isolated test fixture"),
    );
    let base = std::env::var("QDLP_UPDATE_SERVER").expect("loopback fixture server");
    assert!(base.starts_with("http://127.0.0.1:"));
    let mut context = mock_context(noop_assets());
    context.config_mut().plugins.0.insert("updater".into(),serde_json::json!({"pubkey":std::fs::read_to_string(root.join("test-only.key.pub")).unwrap().trim(),"dangerousInsecureTransportProtocol":true,"requireSignedVersion":true}));
    let app = mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(context)
        .unwrap();
    for (scenario, success) in [
        ("good", true),
        ("bad-signature", false),
        ("cut", false),
        ("inflated-version", false),
    ] {
        let updater = app
            .updater_builder()
            .endpoints(vec![format!("{base}/manifest/{scenario}").parse().unwrap()])
            .unwrap()
            .timeout(std::time::Duration::from_secs(10))
            .no_proxy()
            .build()
            .unwrap();
        let update = updater
            .check()
            .await
            .unwrap()
            .expect("synthetic newer release");
        let result = update.download(|_, _| {}, || {}).await;
        assert_eq!(result.is_ok(), success, "{scenario}");
        if let Ok(bytes) = result {
            let hash = std::fs::read_to_string(root.join("payload.sha256")).unwrap();
            qdlp_engine::engines::verify_sha256(&bytes, hash.trim()).unwrap();
            assert!(qdlp_engine::engines::verify_sha256(&bytes, &"0".repeat(64)).is_err());
        }
    }
}
