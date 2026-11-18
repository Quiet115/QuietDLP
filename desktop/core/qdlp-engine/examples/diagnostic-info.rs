//! Print only the allowlisted local OS version; never opens an application or network connection.
fn main() {
    println!(
        "{}",
        serde_json::json!({"windowsVersion":qdlp_engine::diagnostics::windows_version()})
    );
}
