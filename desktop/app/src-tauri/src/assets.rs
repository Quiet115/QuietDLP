//! Inspect the generated production context without creating an application or WebView.
#[test]
fn packaged_frontend_contains_only_product_assets() {
    let context: tauri::Context<tauri::test::MockRuntime> = tauri::generate_context!();
    let assets = context.assets();
    let mut keys: Vec<_> = assets.iter().map(|(key, _)| key.to_string()).collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "/css/app.css",
            "/index.html",
            "/js/app-update.js",
            "/js/app.js",
            "/js/confirmation.js",
            "/js/conversion.js",
            "/js/duplicate.js",
            "/js/feedback.js",
            "/js/follow-pending.js",
            "/js/following.js",
            "/js/groups.js",
            "/js/job-details.js",
            "/js/model.js",
            "/js/palette-editor.js",
            "/js/phone-settings.js",
            "/js/sessions.js",
            "/js/shutdown.js",
            "/js/site-rules.js",
            "/js/strings-en.js",
            "/js/strings-es.js",
        ]
    );
    assert!(assets.get(&"/tests/model.test.mjs".into()).is_none());
}
