use crate::{
    input::web_url,
    media::{Kind, Quality},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AudioOption {
    pub format: &'static str,
    pub bitrate: u32,
    pub tier: &'static str,
}
pub fn audio_options() -> Vec<AudioOption> {
    [
        ("best", 0, "original"),
        ("flac", 0, "lossless"),
        ("alac", 0, "lossless"),
        ("wav", 0, "lossless"),
        ("m4a", 0, "high"),
        ("mp3", 320, "high"),
        ("opus", 192, "high"),
        ("mp3", 192, "standard"),
        ("opus", 128, "standard"),
        ("mp3", 128, "small"),
        ("opus", 64, "small"),
    ]
    .into_iter()
    .map(|(format, bitrate, tier)| AudioOption {
        format,
        bitrate,
        tier,
    })
    .collect()
}
pub fn audio_find(format: Option<&str>, bitrate: u32) -> AudioOption {
    let options = audio_options();
    *options
        .iter()
        .find(|o| Some(o.format) == format && o.bitrate == bitrate)
        .or_else(|| options.iter().find(|o| Some(o.format) == format))
        .unwrap_or(&options[4])
}
pub fn audio_by_tier() -> Vec<(&'static str, Vec<AudioOption>)> {
    let options = audio_options();
    ["original", "lossless", "high", "standard", "small"]
        .into_iter()
        .map(|tier| {
            (
                tier,
                options
                    .iter()
                    .filter(|option| option.tier == tier)
                    .copied()
                    .collect(),
            )
        })
        .collect()
}
pub fn simple_level(q: &Quality) -> &'static str {
    match q.kind {
        Kind::Photo => "high",
        Kind::Video => match q.height {
            1..=480 => "low",
            481..=720 => "medium",
            _ => "high",
        },
        Kind::Audio => match audio_find(Some(&q.audio_format), q.audio_bitrate).tier {
            "standard" => "medium",
            "small" => "low",
            _ => "high",
        },
    }
}
pub fn level_quality(level: &str, kind: Kind) -> Quality {
    let (height, format, bitrate) = match level {
        "low" => (480, "mp3", 128),
        "medium" => (720, "mp3", 192),
        _ => (0, "m4a", 0),
    };
    if kind == Kind::Audio {
        Quality {
            kind,
            height: 0,
            audio_format: format.into(),
            audio_bitrate: bitrate,
        }
    } else {
        Quality {
            height,
            ..Quality::default()
        }
    }
}
pub fn download_modes() -> Vec<(String, Option<Quality>)> {
    let mut out = vec![
        ("best_video".into(), Some(Quality::default())),
        (
            "video_1080".into(),
            Some(Quality {
                height: 1080,
                ..Quality::default()
            }),
        ),
        (
            "video_720".into(),
            Some(Quality {
                height: 720,
                ..Quality::default()
            }),
        ),
    ];
    for o in audio_options() {
        let key = match (o.format, o.bitrate) {
            ("m4a", _) => "music_best".into(),
            ("mp3", 128) => "music_mp3".into(),
            ("best", _) => "audio_original".into(),
            (f, 0) => format!("audio_{f}"),
            (f, n) => format!("audio_{f}_{n}"),
        };
        out.push((
            key,
            Some(Quality {
                kind: Kind::Audio,
                height: 0,
                audio_format: o.format.into(),
                audio_bitrate: o.bitrate,
            }),
        ));
    }
    out.push(("ask".into(), None));
    out
}
pub fn mode_quality(key: &str) -> Option<Option<Quality>> {
    download_modes()
        .into_iter()
        .find(|(k, _)| k == key)
        .map(|(_, q)| q)
}
pub fn legacy_mode(direct: bool, kind: Kind, height: u32, format: &str) -> &'static str {
    if !direct {
        "ask"
    } else if kind == Kind::Audio {
        if format == "mp3" {
            "music_mp3"
        } else {
            "music_best"
        }
    } else {
        match height {
            1..=720 => "video_720",
            721..=1080 => "video_1080",
            _ => "best_video",
        }
    }
}

pub fn normalize_host(input: &str) -> Option<String> {
    let t = input.trim().to_lowercase();
    let rest = t.split_once("://").map_or(t.as_str(), |(_, r)| r);
    let t = rest
        .split(['/', '?', '#', ':'])
        .next()?
        .trim_start_matches("www.")
        .trim_start_matches("m.");
    (t.contains('.')
        && !t.starts_with('.')
        && !t.ends_with('.')
        && t.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '.' | '-')))
    .then(|| t.to_owned())
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SiteRule {
    pub host: String,
    pub quality: Quality,
}
pub fn match_rule<'a>(rules: &'a [SiteRule], url: &str) -> Option<&'a SiteRule> {
    let host = normalize_host(url)?;
    rules
        .iter()
        .filter(|r| host == r.host || host.ends_with(&format!(".{}", r.host)))
        .max_by_key(|r| r.host.len())
}
pub fn upsert_rule(rules: &mut Vec<SiteRule>, rule: SiteRule) {
    rules.retain(|r| r.host != rule.host);
    rules.push(rule);
    if rules.len() > 50 {
        rules.drain(..rules.len() - 50);
    }
}
pub fn remove_rule(rules: &mut Vec<SiteRule>, host: &str) {
    rules.retain(|rule| rule.host != host);
}
pub fn encode_rules(rules: &[SiteRule]) -> String {
    Value::Array(rules.iter().take(50).map(|r|json!({"host":r.host,"kind":format!("{:?}",r.quality.kind).to_uppercase(),"height":r.quality.height,"fmt":r.quality.audio_format,"br":r.quality.audio_bitrate})).collect()).to_string()
}
pub fn decode_rules(text: &str) -> Vec<SiteRule> {
    let Ok(Value::Array(rows)) = serde_json::from_str(text) else {
        return vec![];
    };
    rows.iter()
        .filter_map(|r| {
            Some(SiteRule {
                host: normalize_host(r["host"].as_str()?)?,
                quality: Quality {
                    kind: match r["kind"].as_str()? {
                        "VIDEO" => Kind::Video,
                        "AUDIO" => Kind::Audio,
                        "PHOTO" => Kind::Photo,
                        _ => return None,
                    },
                    height: r["height"]
                        .as_u64()
                        .and_then(|n| u32::try_from(n).ok())
                        .unwrap_or(0),
                    audio_format: r["fmt"].as_str().unwrap_or("m4a").into(),
                    audio_bitrate: r["br"]
                        .as_u64()
                        .and_then(|n| u32::try_from(n).ok())
                        .unwrap_or(0),
                },
            })
        })
        .take(50)
        .collect()
}
const TRACKING: &[&str] = &[
    "si",
    "igsh",
    "igshid",
    "is_from_webapp",
    "sender_device",
    "feature",
    "fbclid",
    "gclid",
    "ref",
    "ref_src",
    "ref_url",
    "share_id",
    "share_app_id",
    "share_item_id",
    "source",
    "t",
];
const PATH_ONLY: &[&str] = &[
    "instagram.com",
    "tiktok.com",
    "x.com",
    "twitter.com",
    "reddit.com",
    "vimeo.com",
    "soundcloud.com",
    "twitch.tv",
    "pinterest.com",
];
pub fn duplicate_key(url: &str) -> String {
    let no_fragment = url.trim().split('#').next().unwrap_or("");
    let (base, query) = no_fragment.split_once('?').unwrap_or((no_fragment, ""));
    let (scheme, rest) = base.split_once("://").unwrap_or(("https", base));
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let host = host.strip_prefix("m.").unwrap_or(host);
    let path = path.trim_end_matches('/');
    let query = if PATH_ONLY
        .iter()
        .any(|h| host == *h || host.ends_with(&format!(".{h}")))
    {
        String::new()
    } else {
        query
            .split('&')
            .filter(|p| {
                let name = p.split('=').next().unwrap_or("").to_lowercase();
                !p.trim().is_empty()
                    && !TRACKING.contains(&name.as_str())
                    && !name.starts_with("utm_")
            })
            .collect::<Vec<_>>()
            .join("&")
    };
    format!(
        "{}://{}{}{}",
        scheme.to_lowercase().trim_end_matches('s'),
        host,
        if path.is_empty() {
            String::new()
        } else {
            format!("/{path}")
        },
        if query.is_empty() {
            String::new()
        } else {
            format!("?{query}")
        }
    )
}
pub fn duplicate_hash(url: &str) -> String {
    format!("{:x}", Sha256::digest(duplicate_key(url).as_bytes()))
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlaylistEntry {
    pub url: String,
    pub title: String,
    pub thumbnail: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub title: String,
    pub entries: Vec<PlaylistEntry>,
    pub overflow: bool,
}
pub const PLAYLIST_PREVIEW_LIMIT: usize = 1000;
fn title(value: &Value) -> Option<&str> {
    value
        .as_str()
        .filter(|s| !s.trim().is_empty() && *s != "null")
}
fn page(url: &str) -> String {
    url.split(['#', '?'])
        .next()
        .unwrap_or("")
        .trim_end_matches('/')
        .to_lowercase()
}
pub fn playlist(text: &str, source: Option<&str>) -> Option<Playlist> {
    let root: Value = serde_json::from_str(&text[text.find('{')?..]).ok()?;
    if root["_type"] != "playlist" {
        return None;
    }
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    let rows = root["entries"].as_array()?;
    // A row beyond the scan limit marks an incomplete listing even if it is invalid or repeated.
    let overflow = rows.len() > PLAYLIST_PREVIEW_LIMIT;
    for row in rows.iter().take(PLAYLIST_PREVIEW_LIMIT) {
        let Some(url) = ["url", "webpage_url"]
            .into_iter()
            .filter_map(|key| row[key].as_str())
            .find_map(web_url)
        else {
            continue;
        };
        if !seen.insert(url.clone()) {
            continue;
        }
        let thumbnail = row["thumbnail"].as_str().and_then(web_url).or_else(|| {
            row["thumbnails"]
                .as_array()?
                .iter()
                .rev()
                .filter_map(|v| v["url"].as_str())
                .find_map(web_url)
        });
        entries.push(PlaylistEntry {
            title: title(&row["title"]).unwrap_or(&url).to_owned(),
            url,
            thumbnail,
        });
    }
    if let Some(source) = source
        && (entries.len() < 2 || entries.iter().all(|e| page(&e.url) == page(source)))
    {
        return None;
    }
    Some(Playlist {
        title: title(&root["title"])
            .or_else(|| {
                if source.is_none() {
                    title(&root["uploader"])
                } else {
                    None
                }
            })
            .unwrap_or("Playlist")
            .into(),
        entries,
        overflow,
    })
}
