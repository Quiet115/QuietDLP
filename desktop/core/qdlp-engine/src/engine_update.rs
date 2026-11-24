//! Fetch and authenticate a candidate before handing it to the version manager.
use crate::{
    engines::{EngineManager, VerifiedBinary, verify_sha256},
    transport::HttpsTransport,
};
use qdlp_core::releases::{
    candidate::MAX_METADATA_BYTES,
    engine::{DOWNLOAD_ENGINE_LATEST, select_download_engine, select_gallery_engine},
};
use std::{future::Future, io, sync::Arc, time::Duration};

const METADATA_HOSTS: &[&str] = &["api.github.com"];
// GitHub documents this CDN as the release asset origin.
const ASSET_HOSTS: &[&str] = &["github.com", "release-assets.githubusercontent.com"];
const GALLERY_ENGINE_LATEST: &str =
    "https://codeberg.org/api/v1/repos/mikf/gallery-dl/releases/latest";
const GALLERY_HOSTS: &[&str] = &["codeberg.org"];

#[derive(Debug, Clone, Copy)]
enum EngineChannel {
    Download,
    Gallery,
}
impl EngineChannel {
    fn latest(self) -> &'static str {
        match self {
            Self::Download => DOWNLOAD_ENGINE_LATEST,
            Self::Gallery => GALLERY_ENGINE_LATEST,
        }
    }
}

#[derive(Debug)]
pub struct PreparedEngine {
    channel: EngineChannel,
    version: String,
    baseline: String,
    bytes: Vec<u8>,
    checksum: String,
}
impl PreparedEngine {
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn checksum(&self) -> &str {
        &self.checksum
    }
    pub async fn install(self, manager: Arc<EngineManager>) -> io::Result<()> {
        Arc::new(self).install_shared(manager).await
    }

    pub(super) async fn install_shared(
        self: Arc<Self>,
        manager: Arc<EngineManager>,
    ) -> io::Result<()> {
        let runtime = tokio::runtime::Handle::current();
        tokio::task::spawn_blocking(move || {
            manager.install_upgrade(
                &self.version,
                &self.bytes,
                &self.checksum,
                &self.baseline,
                |verified| {
                    runtime.block_on(probe_engine_version(verified, &self.version, self.channel))
                },
            )
        })
        .await
        .map_err(|_| io::Error::other("engine_update_failed"))?
    }
}

/// Probe a read-locked, already verified engine with fixed arguments and a time limit.
pub async fn probe_download_engine_version(
    engine: &VerifiedBinary,
    expected: &str,
) -> io::Result<()> {
    probe_engine_version(engine, expected, EngineChannel::Download).await
}

async fn probe_engine_version(
    engine: &VerifiedBinary,
    expected: &str,
    channel: EngineChannel,
) -> io::Result<()> {
    let failure = || io::Error::other("engine_version_probe_failed");
    let work = engine.path().parent().ok_or_else(failure)?;
    let args = match channel {
        EngineChannel::Download => ["--ignore-config", "--no-plugin-dirs", "--version"],
        EngineChannel::Gallery => ["--config-ignore", "--no-input", "--version"],
    }
    .map(str::to_owned);
    let (status, version) =
        crate::capture::metadata(engine.path(), &args, work, Duration::from_secs(15), |_| {})
            .await
            .map_err(|_| failure())?;
    if !status.success() || version.trim() != expected {
        return Err(failure());
    }
    Ok(())
}

pub async fn prepare_download_engine(current: &str) -> io::Result<Option<PreparedEngine>> {
    let metadata = HttpsTransport::for_hosts(METADATA_HOSTS)?;
    let assets = HttpsTransport::for_hosts(ASSET_HOSTS)?;
    prepare_with(EngineChannel::Download, current, move |address, limit| {
        let client = if address == DOWNLOAD_ENGINE_LATEST {
            metadata.clone()
        } else {
            assets.clone()
        };
        async move { client.fetch(&address, limit).await }
    })
    .await
}

pub async fn prepare_gallery_engine(current: &str) -> io::Result<Option<PreparedEngine>> {
    let transport = HttpsTransport::for_hosts(GALLERY_HOSTS)?;
    prepare_with(EngineChannel::Gallery, current, move |address, limit| {
        let client = transport.clone();
        async move { client.fetch(&address, limit).await }
    })
    .await
}

async fn prepare_with<F>(
    channel: EngineChannel,
    current: &str,
    mut fetch: impl FnMut(String, usize) -> F,
) -> io::Result<Option<PreparedEngine>>
where
    F: Future<Output = io::Result<Vec<u8>>>,
{
    let invalid = || io::Error::other("invalid_engine_release_metadata");
    let metadata = fetch(channel.latest().into(), MAX_METADATA_BYTES).await?;
    let metadata = std::str::from_utf8(&metadata).map_err(|_| invalid())?;
    let release = match channel {
        EngineChannel::Download => select_download_engine(metadata, current),
        EngineChannel::Gallery => select_gallery_engine(metadata, current),
    };
    let Some(release) = release.map_err(io::Error::other)? else {
        return Ok(None);
    };
    let checksums = fetch(release.checksums().url().into(), release.checksums().size()).await?;
    let checksum = release
        .executable_checksum(&checksums)
        .map_err(io::Error::other)?;
    let bytes = fetch(release.binary().url().into(), release.binary().size()).await?;
    if bytes.len() != release.binary().size() || verify_sha256(&bytes, &checksum).is_err() {
        return Err(io::Error::other("engine_release_checksum_invalid"));
    }
    Ok(Some(PreparedEngine {
        channel,
        version: release.version().into(),
        baseline: current.into(),
        bytes,
        checksum,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use sha2::{Digest, Sha256};
    use std::future::ready;

    const CURRENT: &str = "2026.09.30";
    const NEW: &str = "2026.10.26";
    const BINARY: &[u8] = b"synthetic bytes never executed";

    #[tokio::test]
    async fn gallery_preparation_uses_the_official_manifest_and_checks_the_downloaded_bytes() {
        const BASE: &str = "https://codeberg.org/mikf/gallery-dl/releases/download/v1.32.20/";
        let hash = format!("{:x}", Sha256::digest(BINARY));
        let checksums = format!("{hash} *gallery-dl.exe\n");
        let manifest = json!({
            "tag_name": "v1.32.20",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name":"SHA256SUMS", "size":checksums.len(), "browser_download_url":format!("{BASE}SHA256SUMS")},
                {"name":"gallery-dl.exe", "size":BINARY.len(), "browser_download_url":format!("{BASE}gallery-dl.exe")}
            ]
        })
        .to_string();
        for payload in [BINARY, b"synthetic bytes never executeD", b"truncated"] {
            let mut calls = Vec::new();
            let candidate = prepare_with(EngineChannel::Gallery, "1.32.19", |address, limit| {
                calls.push((address.clone(), limit));
                ready(if address == GALLERY_ENGINE_LATEST {
                    Ok(manifest.as_bytes().into())
                } else if address == format!("{BASE}SHA256SUMS") {
                    Ok(checksums.as_bytes().into())
                } else {
                    Ok(payload.into())
                })
            })
            .await;
            assert_eq!(
                calls,
                [
                    (GALLERY_ENGINE_LATEST.into(), MAX_METADATA_BYTES),
                    (format!("{BASE}SHA256SUMS"), checksums.len()),
                    (format!("{BASE}gallery-dl.exe"), BINARY.len())
                ]
            );
            if payload == BINARY {
                let candidate = candidate.unwrap().unwrap();
                assert_eq!(candidate.version(), "1.32.20");
                assert_eq!(candidate.checksum(), hash);
                assert_eq!(candidate.bytes(), BINARY);
            } else {
                assert_eq!(
                    candidate.unwrap_err().to_string(),
                    "engine_release_checksum_invalid"
                );
            }
        }
    }
    const BASE: &str = "https://github.com/yt-dlp/yt-dlp/releases/download/2026.10.26/";

    fn fixture(checksums: &[u8]) -> String {
        json!({
            "tag_name":NEW,"draft":false,"prerelease":false,
            "assets":[
                {"name":"SHA2-256SUMS","state":"uploaded","browser_download_url":format!("{BASE}SHA2-256SUMS"),"size":checksums.len()},
                {"name":"yt-dlp.exe","state":"uploaded","browser_download_url":format!("{BASE}yt-dlp.exe"),"size":BINARY.len()}
            ]
        }).to_string()
    }

    #[tokio::test]
    async fn restricted_transport_never_accepts_local_destinations_or_unapproved_ports() {
        let transport = HttpsTransport::for_hosts(ASSET_HOSTS).unwrap();
        for origin in [
            "https://127.0.0.1:443/a",
            "https://localhost/a",
            "https://github.com:444/a",
            "https://github.com.example.invalid/a",
        ] {
            assert_eq!(
                transport.fetch(origin, 1024).await.unwrap_err().to_string(),
                "transport_origin_rejected"
            );
        }
    }

    #[tokio::test]
    async fn a_candidate_is_available_only_after_bound_metadata_checksums_and_equal_binary_bytes() {
        let hash = format!("{:x}", Sha256::digest(BINARY));
        let checksums = format!("{hash} *yt-dlp.exe\n");
        let metadata = fixture(checksums.as_bytes());
        let mut calls = Vec::new();
        let result = prepare_with(EngineChannel::Download, CURRENT, |address, limit| {
            calls.push((address.clone(), limit));
            ready(if address == DOWNLOAD_ENGINE_LATEST {
                Ok(metadata.as_bytes().into())
            } else if address.ends_with("SHA2-256SUMS") {
                Ok(checksums.as_bytes().into())
            } else {
                Ok(BINARY.into())
            })
        })
        .await
        .unwrap()
        .unwrap();
        assert_eq!(result.version(), NEW);
        assert_eq!(result.bytes(), BINARY);
        assert_eq!(result.checksum(), hash);
        assert_eq!(
            calls,
            [
                (DOWNLOAD_ENGINE_LATEST.into(), MAX_METADATA_BYTES),
                (format!("{BASE}SHA2-256SUMS"), checksums.len()),
                (format!("{BASE}yt-dlp.exe"), BINARY.len()),
            ]
        );
    }

    #[tokio::test]
    async fn a_missing_checksum_prevents_fetching_the_executable_and_a_wrong_hash_prevents_preparation()
     {
        let missing = format!("{} *another.exe\n", "0".repeat(64));
        let metadata = fixture(missing.as_bytes());
        let error = prepare_with(EngineChannel::Download, CURRENT, |address, _| {
            ready(if address == DOWNLOAD_ENGINE_LATEST {
                Ok(metadata.as_bytes().into())
            } else if address.ends_with("SHA2-256SUMS") {
                Ok(missing.as_bytes().into())
            } else {
                panic!("binary fetch before obtaining the checksum")
            })
        })
        .await
        .unwrap_err();
        assert_eq!(error.to_string(), "engine_release_checksum_invalid");
        let wrong = format!("{} *yt-dlp.exe\n", "0".repeat(64));
        let metadata = fixture(wrong.as_bytes());
        let error = prepare_with(EngineChannel::Download, CURRENT, |address, _| {
            ready(if address == DOWNLOAD_ENGINE_LATEST {
                Ok(metadata.as_bytes().into())
            } else if address.ends_with("SHA2-256SUMS") {
                Ok(wrong.as_bytes().into())
            } else {
                Ok(BINARY.into())
            })
        })
        .await
        .unwrap_err();
        assert_eq!(error.to_string(), "engine_release_checksum_invalid");
    }

    #[tokio::test]
    async fn a_failed_managed_probe_keeps_the_previous_engine_selected() {
        let hash = format!("{:x}", Sha256::digest(BINARY));
        let checksums = format!("{hash} *yt-dlp.exe\n");
        let metadata = fixture(checksums.as_bytes());
        let candidate = prepare_with(EngineChannel::Download, CURRENT, |address, _| {
            ready(if address == DOWNLOAD_ENGINE_LATEST {
                Ok(metadata.as_bytes().into())
            } else if address.ends_with("SHA2-256SUMS") {
                Ok(checksums.as_bytes().into())
            } else {
                Ok(BINARY.into())
            })
        })
        .await
        .unwrap()
        .unwrap();
        let fixture_parent =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/test-fixtures");
        std::fs::create_dir_all(&fixture_parent).unwrap();
        let root = loop {
            let root = crate::storage::temporary(&fixture_parent, "prepared-engine");
            match std::fs::create_dir(&root) {
                Ok(()) => break root,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("{error}"),
            }
        };
        let manager = Arc::new(EngineManager::new(root.clone()).unwrap());
        let existing = b"previous synthetic engine";
        let existing_hash = format!("{:x}", Sha256::digest(existing));
        manager
            .install(CURRENT, existing, &existing_hash, |_| Ok(()))
            .unwrap();
        let error = candidate.install(manager.clone()).await.unwrap_err();
        assert_eq!(error.to_string(), "engine_version_probe_failed");
        assert_eq!(manager.pointer().unwrap().unwrap().current, CURRENT);
        assert_eq!(
            std::fs::read(root.join(CURRENT).join("engine.exe")).unwrap(),
            existing
        );
    }
}
