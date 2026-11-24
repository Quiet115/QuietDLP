//! Wire values shared by the Windows receiver and the phone client.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{borrow::Cow, sync::LazyLock};

pub const MAX_BODY_BYTES: usize = 8 * 1024;
const MAX_URL_CHARACTERS: usize = 2048;

/// Exclude invisible controls and line separators from phone names shown on the PC.
pub fn strip_phone_name_controls(name: &str) -> Cow<'_, str> {
    static CONTROLS: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]").expect("Unicode name controls")
    });
    CONTROLS.replace_all(name, "")
}

#[derive(Debug, PartialEq, Eq)]
pub enum RequestError {
    BadRequest,
    TooLarge,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadKind {
    #[default]
    Auto,
    Video,
    Audio,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkBody {
    v: u8,
    id: String,
    url: String,
    title: Option<String>,
    #[serde(default)]
    kind: DownloadKind,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LinkRequest {
    pub id: String,
    pub url: String,
    pub title: Option<String>,
    pub kind: DownloadKind,
    body_sha256: [u8; 32],
}

impl LinkRequest {
    pub fn parse(body: &[u8]) -> Result<Self, RequestError> {
        if body.len() > MAX_BODY_BYTES {
            return Err(RequestError::TooLarge);
        }
        let body_sha256 = Sha256::digest(body).into();
        let body: LinkBody = serde_json::from_slice(body).map_err(|_| RequestError::BadRequest)?;
        if body.v != 1 || !valid_uuid(&body.id) || body.url.chars().count() > MAX_URL_CHARACTERS {
            return Err(RequestError::BadRequest);
        }
        let url =
            crate::launch::validated_web_link(&body.url).map_err(|_| RequestError::BadRequest)?;
        if !Self::has_valid_destination(&url) {
            return Err(RequestError::BadRequest);
        }
        Ok(Self {
            id: body.id.to_ascii_lowercase(),
            url,
            title: body.title,
            kind: body.kind,
            body_sha256,
        })
    }

    /// Receipt of a local URL alone never authorizes contacting that address.
    pub fn requires_local_confirmation(&self) -> bool {
        crate::input::is_local_web_url(&self.url)
    }

    /// Shared with queue recovery so older accepted receipts obey the same destination rules.
    pub fn has_valid_destination(address: &str) -> bool {
        url::Url::parse(address).is_ok_and(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.host().is_some()
                && url.username().is_empty()
                && url.password().is_none()
                && url.port() != Some(0)
        })
    }

    pub fn same_body(&self, other: &Self) -> bool {
        self.body_sha256 == other.body_sha256
    }
}

pub fn valid_uuid(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

/// Assemble the signed bytes from the request as received. The HTTP adapter
/// must validate the route and header formats before calling this function.
pub fn signed_message(
    method: &str,
    path: &str,
    timestamp: &str,
    nonce: &str,
    body: &[u8],
) -> String {
    format!(
        "{method}\n{path}\n{timestamp}\n{nonce}\n{:x}",
        Sha256::digest(body)
    )
}
