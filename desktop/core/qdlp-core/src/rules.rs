//! Strict Windows preference adapter for the Android portable rule representation.
use crate::{
    input::parsed_web_url,
    media::{Kind, Quality},
    selection::SiteRule,
};
use serde::Deserialize;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleError {
    Invalid,
    Limit,
}
impl RuleError {
    pub fn key(self) -> &'static str {
        match self {
            Self::Invalid => "invalid_site_rule",
            Self::Limit => "site_rules_limit",
        }
    }
}
pub fn canonical_host(input: &str) -> Result<String, RuleError> {
    if input.len() > 2048 || input.trim().chars().any(char::is_control) {
        return Err(RuleError::Invalid);
    }
    let input = input.trim();
    let has_scheme = input
        .split_once("://")
        .is_some_and(|(scheme, _)| !scheme.contains(['/', '?', '#']));
    let url = if has_scheme {
        parsed_web_url(input)
    } else {
        parsed_web_url(&format!("https://{input}"))
    }
    .ok_or(RuleError::Invalid)?;
    let mut host = url.host_str().ok_or(RuleError::Invalid)?;
    while let Some(rest) = host
        .strip_prefix("www.")
        .or_else(|| host.strip_prefix("m."))
    {
        host = rest;
    }
    if !host.contains('.')
        || host.len() > 253
        || host.split('.').any(|part| {
            part.is_empty()
                || part.len() > 63
                || part.starts_with('-')
                || part.ends_with('-')
                || !part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
    {
        return Err(RuleError::Invalid);
    }
    Ok(host.into())
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PortableRule {
    host: String,
    kind: String,
    #[serde(default)]
    height: u32,
    #[serde(default = "default_format")]
    fmt: String,
    #[serde(default)]
    br: u32,
}
fn default_format() -> String {
    "m4a".into()
}
pub fn checked_rules(text: &str) -> Result<Vec<SiteRule>, RuleError> {
    if text.len() > 65536 {
        return Err(RuleError::Invalid);
    }
    let rows: Vec<PortableRule> = serde_json::from_str(text).map_err(|_| RuleError::Invalid)?;
    if rows.len() > 50 {
        return Err(RuleError::Limit);
    }
    let mut hosts = std::collections::HashSet::new();
    rows.into_iter()
        .map(|row| {
            let host = canonical_host(&row.host)?;
            if !hosts.insert(host.clone()) {
                return Err(RuleError::Invalid);
            }
            let kind = match row.kind.as_str() {
                "VIDEO" => Kind::Video,
                "AUDIO" => Kind::Audio,
                _ => return Err(RuleError::Invalid),
            };
            if row.height > 16384
                || !["best", "m4a", "mp3", "opus", "flac", "alac", "wav"]
                    .contains(&row.fmt.as_str())
            {
                return Err(RuleError::Invalid);
            }
            let quality = Quality {
                kind,
                height: row.height,
                audio_format: row.fmt,
                audio_bitrate: row.br,
            };
            quality.arguments().map_err(|_| RuleError::Invalid)?;
            Ok(SiteRule { host, quality })
        })
        .collect()
}
