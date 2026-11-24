//! Validation of stable Windows media-engine releases, without network I/O.
use super::candidate::{MAX_METADATA_BYTES, stable_version};
use serde_json::Value;
use sha2::{Digest, Sha256};

pub const DOWNLOAD_ENGINE_LATEST: &str =
    "https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest";
const DOWNLOAD_BASE: &str = "https://github.com/yt-dlp/yt-dlp/releases/download";
const GALLERY_BASE: &str = "https://codeberg.org/mikf/gallery-dl/releases/download";
const MAX_BINARY_BYTES: usize = 128 * 1024 * 1024;
const MAX_CHECKSUM_BYTES: usize = 64 * 1024;
const MAX_ASSETS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineReleaseError {
    Metadata,
    Origin,
    Bounds,
    Integrity,
}
impl std::fmt::Display for EngineReleaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Metadata => "invalid_engine_release_metadata",
            Self::Origin => "untrusted_engine_release_origin",
            Self::Bounds => "engine_release_size_invalid",
            Self::Integrity => "engine_release_checksum_invalid",
        })
    }
}
impl std::error::Error for EngineReleaseError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineAsset {
    url: String,
    size: usize,
    digest: Option<String>,
}
impl EngineAsset {
    pub fn url(&self) -> &str {
        &self.url
    }
    pub fn size(&self) -> usize {
        self.size
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineRelease {
    version: String,
    binary: EngineAsset,
    checksums: EngineAsset,
    binary_name: &'static str,
}
impl EngineRelease {
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn binary(&self) -> &EngineAsset {
        &self.binary
    }
    pub fn checksums(&self) -> &EngineAsset {
        &self.checksums
    }
    pub fn executable_checksum(&self, bytes: &[u8]) -> Result<String, EngineReleaseError> {
        use EngineReleaseError::Integrity;
        if bytes.len() != self.checksums.size
            || self
                .checksums
                .digest
                .as_ref()
                .is_some_and(|digest| format!("{:x}", Sha256::digest(bytes)) != *digest)
        {
            return Err(Integrity);
        }
        let text = std::str::from_utf8(bytes).map_err(|_| Integrity)?;
        let mut selected: Option<&str> = None;
        for line in text.lines() {
            let mut fields = line.split_ascii_whitespace();
            let Some(hash) = fields.next() else { continue };
            let Some(name) = fields.next() else { continue };
            if name.strip_prefix('*').unwrap_or(name) != self.binary_name {
                continue;
            }
            if selected.is_some() || fields.next().is_some() || !valid_digest(hash) {
                return Err(Integrity);
            }
            selected = Some(hash);
        }
        let digest = selected.ok_or(Integrity)?.to_ascii_lowercase();
        if self
            .binary
            .digest
            .as_ref()
            .is_some_and(|expected| expected != &digest)
        {
            return Err(Integrity);
        }
        Ok(digest)
    }
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn version_parts(tag: &str) -> Option<[u32; 3]> {
    let mut parts = tag.split('.');
    let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some()
        || year.len() != 4
        || month.len() > 2
        || day.len() > 2
        || ![year, month, day]
            .iter()
            .all(|part| part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return None;
    }
    let year = year.parse().ok()?;
    let month = month.parse().ok()?;
    let day = day.parse().ok()?;
    (year >= 2000 && (1..=12).contains(&month) && (1..=31).contains(&day))
        .then_some([year, month, day])
}

fn asset(
    assets: &[Value],
    base: &'static str,
    tag: &str,
    name: &str,
    max_size: usize,
) -> Result<EngineAsset, EngineReleaseError> {
    use EngineReleaseError::{Bounds, Integrity, Metadata, Origin};
    let mut matches = assets
        .iter()
        .filter(|asset| asset["name"].as_str() == Some(name));
    let asset = matches.next().ok_or(Metadata)?;
    let uploaded = asset["state"].as_str() == Some("uploaded");
    let state_matches = uploaded || (base == GALLERY_BASE && asset.get("state").is_none());
    if matches.next().is_some() || !state_matches {
        return Err(Metadata);
    }
    let url = format!("{base}/{tag}/{name}");
    if asset["browser_download_url"].as_str() != Some(&url) {
        return Err(Origin);
    }
    let size = asset["size"]
        .as_u64()
        .and_then(|size| usize::try_from(size).ok())
        .filter(|size| (1..=max_size).contains(size))
        .ok_or(Bounds)?;
    let digest = match asset.get("digest") {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_str()
                .and_then(|value| value.strip_prefix("sha256:"))
                .filter(|hash| valid_digest(hash))
                .ok_or(Integrity)?
                .to_ascii_lowercase(),
        ),
    };
    Ok(EngineAsset { url, size, digest })
}

pub fn select_download_engine(
    text: &str,
    current: &str,
) -> Result<Option<EngineRelease>, EngineReleaseError> {
    select_engine(
        text,
        current,
        DOWNLOAD_BASE,
        "yt-dlp.exe",
        "SHA2-256SUMS",
        |tag| Some((tag, version_parts(tag)?)),
    )
}

pub fn select_gallery_engine(
    text: &str,
    current: &str,
) -> Result<Option<EngineRelease>, EngineReleaseError> {
    let current = format!("v{current}");
    select_engine(
        text,
        &current,
        GALLERY_BASE,
        "gallery-dl.exe",
        "SHA256SUMS",
        |tag| {
            let version = tag.strip_prefix('v')?;
            if !stable_version(version) {
                return None;
            }
            let mut parts = version.split('.');
            Some((
                version,
                [
                    parts.next()?.parse().ok()?,
                    parts.next()?.parse().ok()?,
                    parts.next()?.parse().ok()?,
                ],
            ))
        },
    )
}

fn select_engine(
    text: &str,
    current: &str,
    base: &'static str,
    binary_name: &'static str,
    checksum_name: &'static str,
    version: impl Fn(&str) -> Option<(&str, [u32; 3])>,
) -> Result<Option<EngineRelease>, EngineReleaseError> {
    use EngineReleaseError::{Bounds, Metadata};
    if text.len() > MAX_METADATA_BYTES {
        return Err(Bounds);
    }
    let (_, current) = version(current).ok_or(Metadata)?;
    let release: Value = serde_json::from_str(text).map_err(|_| Metadata)?;
    if release["draft"].as_bool() != Some(false) || release["prerelease"].as_bool() != Some(false) {
        return Err(Metadata);
    }
    let tag = release["tag_name"].as_str().ok_or(Metadata)?;
    let (displayed_version, numeric_version) = version(tag).ok_or(Metadata)?;
    if numeric_version <= current {
        return Ok(None);
    }
    let assets = release["assets"].as_array().ok_or(Metadata)?;
    if assets.len() > MAX_ASSETS {
        return Err(Bounds);
    }
    Ok(Some(EngineRelease {
        version: displayed_version.to_owned(),
        binary: asset(assets, base, tag, binary_name, MAX_BINARY_BYTES)?,
        checksums: asset(assets, base, tag, checksum_name, MAX_CHECKSUM_BYTES)?,
        binary_name,
    }))
}
