//! Native IPC fixture without WebViews, accounts, protocol registration or a real app identifier.
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
fn test_directory(path: &Path) -> io::Result<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-data")
        .canonicalize()?;
    let path = path.canonicalize()?;
    if !path.starts_with(&root) || path == root {
        return Err(io::Error::other(
            "fixture data must be in its own test directory",
        ));
    }
    Ok(path)
}
fn test_identifier(identifier: &str) -> io::Result<()> {
    if !identifier.starts_with("app.quietdlp.fixturecheck.")
        || !identifier
            .bytes()
            .all(|v| v.is_ascii_alphanumeric() || matches!(v, b'.' | b'-'))
    {
        return Err(io::Error::other(
            "real instance identifiers are forbidden in fixtures",
        ));
    }
    Ok(())
}
fn main() -> io::Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|v| v == "--identity") && args.len() == 3 {
        test_identifier(&args[1])?;
        println!(
            "{}",
            qdlp_engine::instance::fixture_identifier(
                &args[1],
                &test_directory(Path::new(&args[2]))?
            )?
        );
        return Ok(());
    }
    if args.len() < 3 || args.len() > 4 {
        return Err(io::Error::other(
            "expected identifier test-root label optional-link",
        ));
    }
    let identifier = &args[0];
    test_identifier(identifier)?;
    let root = test_directory(Path::new(&args[1]))?;
    let label = &args[2];
    if !qdlp_core::follow::safe_id(label) {
        return Err(io::Error::other("invalid fixture label"));
    }
    let ready = root.join(format!("{label}.ready"));
    let stop = root.join(format!("{label}.stop"));
    let events = root.join(format!("{label}.events"));
    if ready.exists() || stop.exists() || events.exists() {
        return Err(io::Error::other("fixture labels must be new"));
    }
    let mut context: tauri::Context<tauri::test::MockRuntime> =
        tauri::test::mock_context(tauri::test::noop_assets());
    context.config_mut().identifier = identifier.clone();
    context.config_mut().app.windows.clear();
    let plugin = tauri_plugin_single_instance::init(move |_, arguments, _| {
        let result =
            qdlp_core::launch::incoming_links(arguments.iter().skip(1).map(String::as_str));
        let row = match result {
            Ok(urls) => serde_json::json!({"urls":urls}),
            Err(error) => serde_json::json!({"error":error}),
        };
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&events) {
            let _ = writeln!(file, "{row}");
            let _ = file.sync_all();
        }
    });
    let app = tauri::test::mock_builder()
        .plugin(plugin)
        .build(context)
        .map_err(io::Error::other)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&ready)?;
    writeln!(file, "{}", std::process::id())?;
    file.sync_all()?;
    drop(file);
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline && !stop.exists() {
        qdlp_engine::windows_fixture::pump_messages();
        std::thread::sleep(Duration::from_millis(10));
    }
    tauri_plugin_single_instance::destroy(&app);
    if !stop.exists() {
        return Err(io::Error::other("fixture timed out"));
    }
    fs::write(root.join(format!("{label}.stopped")), b"stopped")?;
    Ok(())
}
