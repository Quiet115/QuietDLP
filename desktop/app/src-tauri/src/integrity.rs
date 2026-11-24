//! Verify the shipped bundle off the UI thread and retain its read locks.
use qdlp_engine::engines::VerifiedBinary;
use std::path::PathBuf;

pub struct Bundle {
    directory: PathBuf,
    verified: tokio::sync::OnceCell<Vec<VerifiedBinary>>,
}
fn manifest() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../spec/engines.json"))
        .expect("bundled engine manifest")
}
pub fn bundled_downloader_version() -> String {
    bundled_version("yt-dlp.exe")
}
pub fn bundled_gallery_version() -> String {
    bundled_version("gallery-dl.exe")
}
fn bundled_version(name: &str) -> String {
    manifest()[name]["version"]
        .as_str()
        .expect("bundled engine version")
        .to_owned()
}
impl Bundle {
    pub fn new(directory: PathBuf) -> Self {
        Self {
            directory,
            verified: tokio::sync::OnceCell::new(),
        }
    }
    pub async fn ensure(&self) -> Result<(), String> {
        self.verified
            .get_or_try_init(|| async {
                let directory = self.directory.clone();
                tokio::task::spawn_blocking(move || {
                    manifest()
                        .as_object()
                        .expect("bundle object")
                        .iter()
                        .map(|(name, entry)| {
                            let expected = entry["sha256"].as_str().expect("bundle checksum");
                            VerifiedBinary::open(&directory.join(name), expected).map_err(|error| {
                                if error.kind() == std::io::ErrorKind::NotFound {
                                    "engine_missing"
                                } else {
                                    "engine_checksum_mismatch"
                                }
                                .to_owned()
                            })
                        })
                        .collect::<Result<Vec<_>, String>>()
                })
                .await
                .map_err(|_| "engine_verification_failed".to_owned())?
            })
            .await
            .map(|_| ())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packaged_manifest_contains_exactly_the_five_required_engines_and_sha256_values() {
        let value = manifest();
        let entries = value.as_object().unwrap();
        assert_eq!(
            entries.keys().map(String::as_str).collect::<Vec<_>>(),
            [
                "ffmpeg.exe",
                "ffprobe.exe",
                "gallery-dl.exe",
                "qjs.exe",
                "yt-dlp.exe"
            ]
        );
        for (name, entry) in entries {
            assert!(!name.contains(['/', '\\', ':']));
            let sha = entry["sha256"].as_str().unwrap();
            assert_eq!(sha.len(), 64);
            assert!(sha.bytes().all(|c| c.is_ascii_hexdigit()));
        }
    }
}
