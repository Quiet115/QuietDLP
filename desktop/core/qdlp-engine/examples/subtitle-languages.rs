//! Read a fixed, public set of language tags from the local Windows catalog.
fn main() {
    let names: serde_json::Map<String, serde_json::Value> = [
        "nl",
        "tr",
        "uk",
        "es-419",
        "zh-Hans",
        "en-US",
        "unknown-language-tag",
    ]
    .into_iter()
    .map(|tag| {
        (
            tag.to_owned(),
            serde_json::json!(qdlp_engine::languages::english_name(tag)),
        )
    })
    .collect();
    println!("{}", serde_json::Value::Object(names));
}
