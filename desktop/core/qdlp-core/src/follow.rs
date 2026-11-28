use crate::{
    input::web_url,
    media::{Kind, Quality},
    selection::PlaylistEntry,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;

pub fn interval_label(days: f64) -> String {
    let d = clamp_days(days);
    if d >= 1.0 {
        if d == 1.0 {
            "1 day".into()
        } else {
            format!("{d:.0} days")
        }
    } else {
        let minutes = (d * 1440.0).round();
        if minutes >= 60.0 {
            format!("{:.0} h", (minutes / 60.0).round())
        } else {
            format!("{minutes:.0} min")
        }
    }
}
pub fn interval_text(days: f64) -> String {
    clamp_days(days).to_string()
}
pub fn normalize_url(address: &str) -> String {
    let Ok(u) = url::Url::parse(address.trim()) else {
        return address.into();
    };
    let Some(host) = u.host_str() else {
        return address.into();
    };
    let host = host.strip_prefix("www.").unwrap_or(host);
    let host = host.strip_prefix("m.").unwrap_or(host);
    let path = u.path().trim_end_matches('/');
    let parts: Vec<_> = path.trim_start_matches('/').split('/').collect();
    let root = matches!(parts.as_slice(),[u] if u.starts_with('@')&&u.len()>1)
        || matches!(parts.as_slice(),["channel"|"c"|"user",u] if !u.is_empty());
    if host == "youtube.com"
        && root
        && matches!(u.scheme(), "https" | "http")
        && u.username().is_empty()
        && u.password().is_none()
    {
        format!("https://www.youtube.com{path}/videos")
    } else {
        address.into()
    }
}
pub fn clean_title(title: &str) -> String {
    let t = title.trim();
    for tab in [" - Videos", " - Shorts", " - Live", " - Streams"] {
        if let Some(prefix) = t.strip_suffix(tab).filter(|v| !v.is_empty()) {
            return prefix.into();
        }
    }
    t.into()
}
pub fn gallery_title(address: &str) -> String {
    let Ok(u) = url::Url::parse(address.trim()) else {
        return address.chars().take(40).collect();
    };
    let Some(host) = u.host_str() else {
        return address.chars().take(40).collect();
    };
    let host = host.strip_prefix("www.").unwrap_or(host);
    let tags = u
        .query_pairs()
        .find(|(k, _)| k == "tags")
        .map(|(_, v)| v.into_owned());
    let last =
        u.path().split('/').rev().find(|s| {
            !s.is_empty() && !s.chars().all(|c| c.is_ascii_digit()) && !s.ends_with(".php")
        });
    let decoded = tags.or_else(|| {
        last.map(|p| {
            url::form_urlencoded::parse(format!("p={p}").as_bytes())
                .next()
                .map(|(_, v)| v.into_owned())
                .unwrap_or_else(|| p.into())
        })
    });
    let part = decoded
        .unwrap_or_default()
        .replace(['_', '+'], " ")
        .trim()
        .chars()
        .take(50)
        .collect::<String>();
    if part.is_empty() {
        host.into()
    } else {
        format!("{host} - {part}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FollowEngine {
    /// Videos and audio.
    YtDlp,
    /// Photos.
    Gallery,
    /// Videos and photos of the same page. Saved the way Android writes it.
    Mixed,
}
/// The identity of a media file whose address changes signature or host between
/// checks: its path, only when the name looks unique (long and with digits).
pub fn file_key(address: &str) -> Option<String> {
    let plain = address.split(['?', '#']).next()?;
    let (_, rest) = plain.split_once("://")?;
    let (_, path) = rest.split_once('/')?;
    let name = path.rsplit('/').next()?;
    let (stem, extension) = name.rsplit_once('.')?;
    let media = [
        "jpg", "jpeg", "png", "webp", "gif", "avif", "heic", "bmp", "mp4", "webm", "mov", "m4v",
        "mkv",
    ];
    (media.contains(&extension.to_ascii_lowercase().as_str())
        && stem.len() >= 8
        && stem.bytes().any(|byte| byte.is_ascii_digit()))
    .then(|| format!("mediapath:{path}"))
}
/// A pending photo is listed with itself as thumbnail and its file name as title.
/// Returns the name without the extension, and the extension.
pub fn pending_photo(entry: &PlaylistEntry) -> Option<(&str, &str)> {
    if entry.thumbnail.as_deref() != Some(entry.url.as_str()) {
        return None;
    }
    let (stem, extension) = entry.title.rsplit_once('.')?;
    ["jpg", "jpeg", "png", "webp", "gif", "avif", "heic", "bmp"]
        .contains(&extension)
        .then_some((stem, extension))
}
#[derive(Debug, Clone, PartialEq)]
pub struct FollowedPage {
    pub id: String,
    pub url: String,
    pub title: String,
    pub thumbnail: Option<String>,
    pub engine: FollowEngine,
    pub quality: Quality,
    pub auto: bool,
    pub days: f64,
    pub last_check: i64,
    pub last_error: Option<String>,
    pub counter: i32,
    pub pending: Vec<PlaylistEntry>,
}
impl FollowedPage {
    pub fn group_id(&self) -> String {
        format!("follow-{}", self.id)
    }
    pub fn is_due(&self, now: i64) -> bool {
        now.saturating_sub(self.last_check) >= interval_ms(self.days)
    }
    pub fn pending_overflow(&self) -> bool {
        self.pending.len() > 500
    }
    fn parse(row: &Value) -> Option<Self> {
        let id = row["id"].as_str().filter(|s| safe_id(s))?.to_owned();
        let url = web_url(row["url"].as_str()?)?;
        let string = |key: &str| {
            row[key]
                .as_str()
                .filter(|s| !s.trim().is_empty() && *s != "null")
                .map(str::to_owned)
        };
        let unsigned = |key: &str| {
            row[key]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(0)
        };
        let mut known = HashSet::new();
        let pending = row["pending"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|e| {
                let url = web_url(e["u"].as_str()?)?;
                if !known.insert(url.clone()) {
                    return None;
                }
                Some(PlaylistEntry {
                    title: e["t"]
                        .as_str()
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or(&url)
                        .into(),
                    url,
                    thumbnail: e["i"].as_str().and_then(web_url),
                })
            })
            .collect();
        Some(Self {
            id,
            title: string("title").unwrap_or_else(|| url.clone()),
            url,
            thumbnail: row["thumb"].as_str().and_then(web_url),
            engine: if row["engine"] == "GALLERY" {
                FollowEngine::Gallery
            } else if row["media"] == "BOTH" {
                FollowEngine::Mixed
            } else {
                FollowEngine::YtDlp
            },
            quality: Quality {
                kind: match row["kind"].as_str() {
                    Some("AUDIO") => Kind::Audio,
                    Some("PHOTO") => Kind::Photo,
                    _ => Kind::Video,
                },
                height: unsigned("height"),
                audio_format: string("audioFmt").unwrap_or_else(|| "m4a".into()),
                audio_bitrate: unsigned("audioBr"),
            },
            auto: row["auto"].as_bool().unwrap_or(true),
            days: clamp_days(row["days"].as_f64().unwrap_or(1.0)),
            last_check: row["last"].as_i64().unwrap_or(0),
            last_error: string("error"),
            counter: row["counter"]
                .as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .unwrap_or(0),
            pending,
        })
    }
    fn value(&self) -> Value {
        let mut row = self.description();
        row["last"] = json!(self.last_check);
        row["error"] = json!(self.last_error);
        row["counter"] = json!(self.counter);
        row["pending"] = json!(
            self.pending
                .iter()
                .map(|entry| { json!({"u":entry.url,"t":entry.title,"i":entry.thumbnail}) })
                .collect::<Vec<_>>()
        );
        row
    }
    pub(crate) fn description(&self) -> Value {
        let mut row = json!({"id":self.id,"url":self.url,"title":self.title,"thumb":self.thumbnail,"engine":match self.engine{FollowEngine::YtDlp|FollowEngine::Mixed=>"YTDLP",FollowEngine::Gallery=>"GALLERY"},"kind":match self.quality.kind{Kind::Video=>"VIDEO",Kind::Audio=>"AUDIO",Kind::Photo=>"PHOTO"},"height":self.quality.height,"audioFmt":self.quality.audio_format,"audioBr":self.quality.audio_bitrate,"auto":self.auto,"days":clamp_days(self.days)});
        if self.engine == FollowEngine::Mixed {
            row["media"] = json!("BOTH");
        }
        row
    }
}
pub fn job_period_ms(pages: &[FollowedPage]) -> i64 {
    pages
        .iter()
        .map(|p| interval_ms(p.days))
        .min()
        .unwrap_or(86_400_000)
        .clamp(900_000, 86_400_000)
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FollowError {
    Invalid,
    TooLarge,
}
pub struct DecodedPages {
    pub pages: Vec<FollowedPage>,
    pub omitted: usize,
}
pub fn decode_pages(text: &str) -> Result<DecodedPages, FollowError> {
    if text.len() > 8_000_000 {
        return Err(FollowError::TooLarge);
    }
    let root: Value = serde_json::from_str(text).map_err(|_| FollowError::Invalid)?;
    let rows = root.as_array().ok_or(FollowError::Invalid)?;
    let mut ids = HashSet::new();
    let mut omitted = 0;
    let pages = rows
        .iter()
        .filter_map(|r| {
            if let Some(p) = FollowedPage::parse(r)
                && ids.insert(p.id.clone())
            {
                return Some(p);
            }
            omitted += 1;
            None
        })
        .collect();
    Ok(DecodedPages { pages, omitted })
}
pub fn encode_pages(pages: &[FollowedPage]) -> Result<String, FollowError> {
    let text = serde_json::to_string(&pages.iter().map(FollowedPage::value).collect::<Vec<_>>())
        .map_err(|_| FollowError::Invalid)?;
    let decoded = decode_pages(&text)?;
    if decoded.omitted > 0 {
        return Err(FollowError::Invalid);
    }
    Ok(text)
}

pub fn safe_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}
pub fn interval(text: &str) -> Option<f64> {
    let value: f64 = text.trim().replace(',', ".").parse().ok()?;
    if !value.is_finite() {
        None
    } else {
        Some(clamp_days(value))
    }
}
pub fn clamp_days(value: f64) -> f64 {
    if !value.is_finite() {
        1.0
    } else if value < 0.02 {
        0.02
    } else if value < 1.0 {
        (value * 100.0).round() / 100.0
    } else {
        value.round().min(3650.0)
    }
}
pub fn interval_ms(days: f64) -> i64 {
    (clamp_days(days) * 86_400_000.0) as i64
}
pub fn fresh(listed: &[String], seen: &HashSet<String>) -> Vec<String> {
    let mut known = seen.clone();
    listed
        .iter()
        .filter(|url| known.insert((*url).clone()))
        .cloned()
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct FollowState {
    pub seen: HashSet<String>,
    pub pending: Vec<String>,
    pub overflow: bool,
}
impl FollowState {
    // Pending and seen are one value, committed together by the engine store.
    pub fn discover(&self, listed: &[String]) -> Self {
        let mut next = self.clone();
        let known: HashSet<_> = self
            .seen
            .iter()
            .chain(self.pending.iter())
            .cloned()
            .collect();
        next.pending.extend(fresh(listed, &known));
        next.overflow = next.pending.len() > 500;
        next
    }
    pub fn accepted(&self, urls: &HashSet<String>) -> Self {
        let mut next = self.clone();
        for url in &self.pending {
            if urls.contains(url) {
                next.seen.insert(url.clone());
            }
        }
        next.pending.retain(|url| !urls.contains(url));
        next.overflow = next.pending.len() > 500;
        next
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn android_interval_cases() {
        for (text, value) in [
            ("0.25", 0.25),
            ("0,5", 0.5),
            ("2.6", 3.0),
            ("0", 0.02),
            ("-3", 0.02),
        ] {
            assert_eq!(interval(text), Some(value));
        }
        for text in ["", "abc", "NaN", "inf"] {
            assert_eq!(interval(text), None);
        }
        assert_eq!(interval_ms(0.02), 1_728_000);
    }
    #[test]
    fn ids_cannot_choose_paths() {
        for id in ["abc-123_", "a"] {
            assert!(safe_id(id));
        }
        for id in ["../x", "a/b", "a\\b", "", "雪"] {
            assert!(!safe_id(id));
        }
    }
    #[test]
    fn five_hundred_and_one_discoveries_are_retained_and_acknowledged_only_after_acceptance() {
        let urls: Vec<_> = (0..501)
            .map(|n| format!("https://example.test/{n}"))
            .collect();
        let state = FollowState::default().discover(&urls);
        assert_eq!(state.pending.len(), 501);
        assert!(state.overflow);
        assert!(state.seen.is_empty());
        assert_eq!(state.discover(&urls), state);
        let accepted = HashSet::from([urls[0].clone()]);
        let next = state.accepted(&accepted);
        assert_eq!(next.pending.len(), 500);
        assert_eq!(next.seen.len(), 1);
        assert!(!next.overflow);
    }
}
