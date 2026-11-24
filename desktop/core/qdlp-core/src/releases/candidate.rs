//! Bounded update metadata, without network, keys or installer execution.
//! A candidate still requires the official updater's signature verification.
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub const MAX_METADATA_BYTES: usize = 1024 * 1024;
pub const MAX_INSTALLER_BYTES: u64 = 256 * 1024 * 1024;
const MAX_ASSETS: usize = 128;
const MAX_NOTES_BYTES: usize = 200_000;
const MAX_SIGNATURE_BYTES: usize = 16_384;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CandidateError {
    Invalid,
    UntrustedOrigin,
    Incomplete,
    TooLarge,
    NotStableDesktop,
    Integrity,
}
impl std::fmt::Display for CandidateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Invalid => "invalid_update_metadata",
            Self::UntrustedOrigin => "untrusted_update_origin",
            Self::Incomplete => "incomplete_update_metadata",
            Self::TooLarge => "update_metadata_too_large",
            Self::NotStableDesktop => "not_stable_desktop_release",
            Self::Integrity => "update_metadata_integrity",
        })
    }
}
impl std::error::Error for CandidateError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoteAsset {
    pub url: String,
    pub size: u64,
    pub sha256: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DesktopCandidate {
    pub version: String,
    pub notes: String,
    pub installer: RemoteAsset,
    /// Transported to the official updater; not a verified signature here.
    pub signature: String,
}
impl DesktopCandidate {
    pub fn installer_has_release_origin(&self, repository: &str) -> bool {
        if !stable_version(&self.version) {
            return false;
        }
        release_base(repository, &format!("desktop-v{}", self.version), None)
            .is_ok_and(|base| installer_name(&self.version, &base, &self.installer.url).is_some())
    }
}
#[derive(Debug, Clone)]
pub struct ManifestSource {
    version: String,
    base: String,
    manifest: RemoteAsset,
    assets: Vec<Value>,
    release_notes: String,
}
fn metadata(text: &str) -> Result<Value, CandidateError> {
    if text.len() > MAX_METADATA_BYTES {
        return Err(CandidateError::TooLarge);
    }
    let value: Value = serde_json::from_str(text).map_err(|_| CandidateError::Invalid)?;
    if !value.is_object() {
        return Err(CandidateError::Invalid);
    }
    Ok(value)
}
fn notes(value: Option<&Value>) -> Result<Option<&str>, CandidateError> {
    let text = match value {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::String(s)) => s,
        _ => return Err(CandidateError::Invalid),
    };
    if text.len() > MAX_NOTES_BYTES {
        return Err(CandidateError::TooLarge);
    }
    Ok(Some(text))
}
pub(super) fn stable_version(version: &str) -> bool {
    let parts: Vec<_> = version.split('.').collect();
    version.len() <= 32
        && parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_digit())
                && !(part.len() > 1 && part.starts_with('0'))
                && part.parse::<u32>().is_ok()
        })
}
fn release_base(
    repo: &str,
    tag: &str,
    development_origin: Option<&str>,
) -> Result<String, CandidateError> {
    let parts: Vec<_> = repo.split('/').collect();
    if parts.len() != 2
        || parts.iter().any(|part| {
            part.is_empty()
                || part.len() > 100
                || [".", ".."].contains(part)
                || !part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        })
    {
        return Err(CandidateError::UntrustedOrigin);
    }
    if let Some(origin) = development_origin {
        let parsed = url::Url::parse(origin).map_err(|_| CandidateError::UntrustedOrigin)?;
        let loopback = match parsed.host() {
            Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
            Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
            _ => false,
        };
        if !loopback
            || parsed.scheme() != "http"
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.path() != "/"
            || parsed.query().is_some()
            || parsed.fragment().is_some()
            || !parsed.port_or_known_default().is_some_and(|port| port > 0)
        {
            return Err(CandidateError::UntrustedOrigin);
        }
        return Ok(parsed.into());
    }
    Ok(format!(
        "https://github.com/{repo}/releases/download/{tag}/"
    ))
}
fn unique_asset<'a>(assets: &'a [Value], name: &str) -> Result<&'a Value, CandidateError> {
    let mut found = assets
        .iter()
        .filter(|asset| asset["name"].as_str() == Some(name));
    let first = found.next().ok_or(CandidateError::Incomplete)?;
    if found.next().is_some() {
        return Err(CandidateError::Invalid);
    }
    Ok(first)
}
fn installer_name(version: &str, base: &str, address: &str) -> Option<String> {
    [
        format!("QuietDLP_{version}_x64-setup.exe"),
        format!("QuietDLP-Setup-{version}-x64.exe"),
    ]
    .into_iter()
    .find(|name| address.strip_prefix(base) == Some(name.as_str()))
}
fn asset(
    value: &Value,
    name: &str,
    base: &str,
    max_size: u64,
) -> Result<RemoteAsset, CandidateError> {
    if value
        .get("state")
        .is_some_and(|v| v.as_str() != Some("uploaded"))
    {
        return Err(CandidateError::Incomplete);
    }
    let address = value["browser_download_url"]
        .as_str()
        .ok_or(CandidateError::Invalid)?;
    // Exact known names under an already validated base avoid query, credential,
    // encoded traversal, alternate-port and lookalike-host prefix exceptions.
    if address != format!("{base}{name}") {
        return Err(CandidateError::UntrustedOrigin);
    }
    let size = value["size"]
        .as_u64()
        .filter(|size| *size > 0)
        .ok_or(CandidateError::Invalid)?;
    if size > max_size {
        return Err(CandidateError::TooLarge);
    }
    let sha256 = value["digest"]
        .as_str()
        .and_then(|s| s.strip_prefix("sha256:"))
        .filter(|s| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .ok_or(CandidateError::Invalid)?;
    Ok(RemoteAsset {
        url: address.into(),
        size,
        sha256: sha256.into(),
    })
}
/// With a development origin, every selected URL must stay on that loopback
/// source. None means only the exact requested repository/release path.
pub fn release_manifest(
    text: &str,
    repo: &str,
    development_origin: Option<&str>,
) -> Result<ManifestSource, CandidateError> {
    let root = metadata(text)?;
    if root["draft"].as_bool() != Some(false) || root["prerelease"].as_bool() != Some(false) {
        return Err(CandidateError::NotStableDesktop);
    }
    let tag = root["tag_name"].as_str().ok_or(CandidateError::Invalid)?;
    let version = tag
        .strip_prefix("desktop-v")
        .filter(|v| stable_version(v))
        .ok_or(CandidateError::NotStableDesktop)?;
    let base = release_base(repo, tag, development_origin)?;
    let assets = root["assets"].as_array().ok_or(CandidateError::Invalid)?;
    if assets.len() > MAX_ASSETS {
        return Err(CandidateError::TooLarge);
    }
    let manifest = asset(
        unique_asset(assets, "latest.json")?,
        "latest.json",
        &base,
        MAX_METADATA_BYTES as u64,
    )?;
    let release_notes = notes(root.get("body"))?.unwrap_or("").into();
    Ok(ManifestSource {
        version: version.into(),
        base,
        manifest,
        assets: assets.clone(),
        release_notes,
    })
}
impl ManifestSource {
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn manifest(&self) -> &RemoteAsset {
        &self.manifest
    }
    pub fn candidate(&self, text: &str) -> Result<DesktopCandidate, CandidateError> {
        if text.len() > MAX_METADATA_BYTES {
            return Err(CandidateError::TooLarge);
        }
        if text.len() as u64 != self.manifest.size
            || super::hex_lower(&Sha256::digest(text.as_bytes())) != self.manifest.sha256
        {
            return Err(CandidateError::Integrity);
        }
        let root = metadata(text)?;
        if root["version"].as_str() != Some(self.version.as_str()) {
            return Err(CandidateError::Invalid);
        }
        let target = match root.get("platforms") {
            None => &root,
            Some(Value::Object(platforms)) => platforms
                .get("windows-x86_64-nsis")
                .or_else(|| platforms.get("windows-x86_64"))
                .ok_or(CandidateError::Incomplete)?,
            _ => return Err(CandidateError::Invalid),
        };
        let signature = target["signature"]
            .as_str()
            .filter(|s| {
                !s.is_empty()
                    && s.len() <= MAX_SIGNATURE_BYTES
                    && s.is_ascii()
                    && !s.chars().any(char::is_control)
                    && s.trim() == *s
            })
            .ok_or(CandidateError::Invalid)?;
        let address = target["url"].as_str().ok_or(CandidateError::Invalid)?;
        let name = installer_name(&self.version, &self.base, address)
            .ok_or(CandidateError::UntrustedOrigin)?;
        let installer = asset(
            unique_asset(&self.assets, &name)?,
            &name,
            &self.base,
            MAX_INSTALLER_BYTES,
        )?;
        let notes = notes(root.get("notes"))?
            .unwrap_or(&self.release_notes)
            .into();
        Ok(DesktopCandidate {
            version: self.version.clone(),
            notes,
            installer,
            signature: signature.into(),
        })
    }
}
