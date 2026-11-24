//! Discover a desktop update and check its installer transport integrity.
use crate::transport::HttpsTransport;
use qdlp_core::releases::{
    candidate::{DesktopCandidate, MAX_INSTALLER_BYTES, MAX_METADATA_BYTES, release_manifest},
    latest_desktop, newer,
};
use serde_json::Value;
use std::{future::Future, io, time::Duration};

const REPOSITORY: &str = "Quiet115/QuietDLP";
const RELEASE_LIST: &str = "https://api.github.com/repos/Quiet115/QuietDLP/releases";
const PAGE_SIZE: usize = 30;
const MAX_PAGES: usize = 8;
const CHECK_TIMEOUT: Duration = Duration::from_secs(35);
const ASSET_HOSTS: &[&str] = &["github.com", "release-assets.githubusercontent.com"];

pub async fn check_desktop_update(current: &str) -> io::Result<Option<DesktopCandidate>> {
    let api = HttpsTransport::for_hosts(&["api.github.com"])?;
    let assets = HttpsTransport::for_hosts(ASSET_HOSTS)?;
    let check = check_with(current, move |address, limit| {
        let transport = if address.starts_with(RELEASE_LIST) {
            api.clone()
        } else {
            assets.clone()
        };
        async move { transport.fetch(&address, limit).await }
    });
    tokio::time::timeout(CHECK_TIMEOUT, check)
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "app update check timed out"))?
}

/// Returns the installer bytes after checking the release size and SHA-256.
/// The caller must verify the distribution signature before any installation.
pub async fn download_desktop_installer(candidate: &DesktopCandidate) -> io::Result<Vec<u8>> {
    let assets = HttpsTransport::for_hosts(ASSET_HOSTS)?;
    download_with(candidate, |address, limit| async move {
        assets.fetch(&address, limit).await
    })
    .await
}

async fn download_with<F>(
    candidate: &DesktopCandidate,
    fetch: impl FnOnce(String, usize) -> F,
) -> io::Result<Vec<u8>>
where
    F: Future<Output = io::Result<Vec<u8>>>,
{
    let asset = &candidate.installer;
    if !candidate.installer_has_release_origin(REPOSITORY) {
        return Err(io::Error::other("app_installer_origin_rejected"));
    }
    if !(1..=MAX_INSTALLER_BYTES).contains(&asset.size) {
        return Err(io::Error::other("app_installer_size_rejected"));
    }
    if asset.sha256.len() != 64 || !asset.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(io::Error::other("app_installer_checksum_invalid"));
    }
    let size = asset.size as usize;
    let bytes = fetch(asset.url.clone(), size).await?;
    if bytes.len() != size {
        return Err(io::Error::other("app_installer_size_mismatch"));
    }
    crate::engines::verify_sha256(&bytes, &asset.sha256)
        .map_err(|_| io::Error::other("app_installer_checksum_mismatch"))?;
    Ok(bytes)
}

async fn check_with<F>(
    current: &str,
    mut fetch: impl FnMut(String, usize) -> F,
) -> io::Result<Option<DesktopCandidate>>
where
    F: Future<Output = io::Result<Vec<u8>>>,
{
    let mut latest = None;
    for page in 1..=MAX_PAGES {
        let address = format!("{RELEASE_LIST}?per_page={PAGE_SIZE}&page={page}");
        let bytes = fetch(address, MAX_METADATA_BYTES).await?;
        if bytes.len() > MAX_METADATA_BYTES {
            return Err(io::Error::other("release list too large"));
        }
        let releases: Vec<Value> = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
        if releases.len() > PAGE_SIZE || releases.iter().any(|release| !release.is_object()) {
            return Err(io::Error::other("invalid release list page"));
        }
        if let Some(selection) = latest_desktop(&releases) {
            latest = match latest {
                Some(previous) => latest_desktop(&[previous, selection]),
                None => Some(selection),
            };
        }
        if releases.len() < PAGE_SIZE {
            break;
        }
        if page == MAX_PAGES {
            return Err(io::Error::other("release list exceeded page budget"));
        }
    }
    let Some(release) = latest else {
        return Ok(None);
    };
    let version = release["tag_name"]
        .as_str()
        .and_then(|tag| tag.strip_prefix("desktop-v"))
        .ok_or_else(|| io::Error::other("invalid desktop release tag"))?;
    if !newer(version, current) {
        return Ok(None);
    }
    let source =
        release_manifest(&release.to_string(), REPOSITORY, None).map_err(io::Error::other)?;
    let manifest = source.manifest();
    let bytes = fetch(manifest.url.clone(), manifest.size as usize).await?;
    let text = std::str::from_utf8(&bytes).map_err(io::Error::other)?;
    source.candidate(text).map(Some).map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::future::ready;

    fn fixture() -> (Value, Vec<u8>) {
        let sample: Value =
            serde_json::from_str(include_str!("../../../spec/vectors/desktop-release.json"))
                .unwrap();
        let mut release = sample["release"].clone();
        release["published_at"] = json!("2026-11-17T12:00:00Z");
        (
            release,
            sample["manifestText"].as_str().unwrap().as_bytes().to_vec(),
        )
    }

    #[tokio::test]
    async fn windows_discovery_reads_through_android_and_only_fetches_validated_metadata() {
        let (release, manifest) = fixture();
        let mut requests = Vec::new();
        let outcome = check_with("0.1.0", |address, limit| {
            requests.push((address, limit));
            let bytes = match requests.len() {
                1 => serde_json::to_vec(&vec![
                    json!({"tag_name":"v9.0.0","draft":false,"prerelease":false,"published_at":"2026-11-18T12:00:00Z"}); 30
                ]).unwrap(),
                2 => serde_json::to_vec(&vec![
                    release.clone(),
                    json!({"tag_name":"desktop-v0.3.0","draft":false,"prerelease":true,"published_at":"2026-11-19T12:00:00Z"}),
                ]).unwrap(),
                3 => manifest.clone(),
                _ => panic!("a check must not fetch an installer"),
            };
            ready(Ok(bytes))
        }).await.unwrap().unwrap();
        assert_eq!(outcome.version, "0.2.0");
        assert_eq!(
            requests[0].0,
            "https://api.github.com/repos/Quiet115/QuietDLP/releases?per_page=30&page=1"
        );
        assert!(requests[1].0.ends_with("page=2"));
        assert!(requests[2].0.ends_with("/desktop-v0.2.0/latest.json"));
        assert_eq!(requests[2].1, manifest.len());
    }

    #[tokio::test]
    async fn current_versions_and_damaged_metadata_never_expose_an_update() {
        let (release, _) = fixture();
        let list = serde_json::to_vec(&[release]).unwrap();
        let mut count = 0;
        let current = check_with("0.2.0", |_, _| {
            count += 1;
            ready(Ok(list.clone()))
        })
        .await
        .unwrap();
        assert!(current.is_none());
        assert_eq!(count, 1);
        let damaged = check_with("0.1.0", |address, _| {
            ready(Ok(if address.ends_with("latest.json") {
                b"{}".to_vec()
            } else {
                list.clone()
            }))
        })
        .await;
        assert!(damaged.is_err());
    }

    #[tokio::test]
    async fn installer_download_accepts_only_exact_bytes_at_the_release_size_limit() {
        use sha2::{Digest, Sha256};

        let (release, manifest) = fixture();
        let mut candidate = release_manifest(&release.to_string(), REPOSITORY, None)
            .unwrap()
            .candidate(std::str::from_utf8(&manifest).unwrap())
            .unwrap();
        let installer = b"synthetic installer bytes";
        candidate.installer.size = installer.len() as u64;
        candidate.installer.sha256 = format!("{:x}", Sha256::digest(installer));
        for (response, valid) in [
            (installer.to_vec(), true),
            (vec![0; installer.len()], false),
            (installer[..installer.len() - 1].to_vec(), false),
            ([installer.as_slice(), &[0]].concat(), false),
        ] {
            let result = download_with(&candidate, |address, limit| {
                assert_eq!(address, candidate.installer.url);
                assert_eq!(limit, installer.len());
                ready(Ok(response))
            })
            .await;
            if valid {
                assert_eq!(result.unwrap(), installer);
            } else {
                assert!(result.is_err());
            }
        }
    }

    #[tokio::test]
    async fn invalid_installer_source_or_budget_is_rejected_before_fetching() {
        let (release, manifest) = fixture();
        let candidate = release_manifest(&release.to_string(), REPOSITORY, None)
            .unwrap()
            .candidate(std::str::from_utf8(&manifest).unwrap())
            .unwrap();
        let mut wrong_release = candidate.clone();
        wrong_release.version = "0.3.0".into();
        let mut wrong_repository = candidate.clone();
        wrong_repository.installer.url =
            wrong_repository.installer.url.replace("Quiet115", "other");
        let mut missing_size = candidate.clone();
        missing_size.installer.size = 0;
        let mut too_large = candidate.clone();
        too_large.installer.size = MAX_INSTALLER_BYTES + 1;
        let mut bad_digest = candidate;
        bad_digest.installer.sha256.clear();

        for invalid in [
            wrong_release,
            wrong_repository,
            missing_size,
            too_large,
            bad_digest,
        ] {
            let result = download_with(&invalid, |_, _| -> std::future::Ready<_> {
                panic!("invalid installer metadata must never reach the transport");
            })
            .await;
            assert!(result.is_err());
        }
    }
}
