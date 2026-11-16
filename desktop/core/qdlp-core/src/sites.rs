use crate::{input::web_url, selection::normalize_host};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfilePhoto {
    pub network: String,
    pub user: String,
    pub profile_url: String,
    pub avatar_url: String,
    pub banner_url: Option<String>,
}
fn user_name(user: &str) -> bool {
    (1..=40).contains(&user.len())
        && user
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
}
fn single<'a>(segments: &[&'a str], reserved: &[&str]) -> Option<&'a str> {
    let [user] = segments else {
        return None;
    };
    (user_name(user) && !reserved.contains(&user.to_lowercase().as_str())).then_some(*user)
}
fn reference(
    network: &str,
    user: &str,
    profile: String,
    avatar: String,
    banner: Option<String>,
) -> ProfilePhoto {
    ProfilePhoto {
        network: network.into(),
        user: user.into(),
        profile_url: profile,
        avatar_url: avatar,
        banner_url: banner,
    }
}
pub fn profile_photo(text: &str) -> Option<ProfilePhoto> {
    let url = url::Url::parse(&web_url(text)?).ok()?;
    let host = url
        .host_str()?
        .strip_prefix("www.")
        .unwrap_or(url.host_str()?);
    let host = host.strip_prefix("m.").unwrap_or(host);
    let host = host.strip_prefix("mobile.").unwrap_or(host);
    let segments: Vec<_> = url.path().split('/').filter(|s| !s.is_empty()).collect();
    match host {
        "instagram.com" => {
            let u = single(
                &segments,
                &[
                    "p",
                    "reel",
                    "reels",
                    "tv",
                    "stories",
                    "explore",
                    "accounts",
                    "direct",
                    "about",
                    "legal",
                    "directory",
                    "web",
                    "developer",
                    "privacy",
                    "terms",
                    "challenge",
                    "emails",
                    "session",
                    "static",
                    "api",
                    "oauth",
                    "download",
                ],
            )?;
            Some(reference(
                "Instagram",
                u,
                format!("https://www.instagram.com/{u}/"),
                format!("https://www.instagram.com/{u}/avatar/"),
                None,
            ))
        }
        "tiktok.com" | "snapchat.com" => {
            let [segment] = segments.as_slice() else {
                return None;
            };
            let u = segment.strip_prefix('@').filter(|u| user_name(u))?;
            let network = if host == "tiktok.com" {
                "TikTok"
            } else {
                "Snapchat"
            };
            Some(reference(
                network,
                u,
                format!("https://www.{host}/@{u}"),
                format!("https://www.{host}/@{u}/avatar"),
                None,
            ))
        }
        "bsky.app" => {
            let ["profile", u] = segments.as_slice() else {
                return None;
            };
            if !user_name(u) {
                return None;
            }
            Some(reference(
                "Bluesky",
                u,
                format!("https://bsky.app/profile/{u}"),
                format!("https://bsky.app/profile/{u}/avatar"),
                Some(format!("https://bsky.app/profile/{u}/banner")),
            ))
        }
        "deviantart.com" => {
            let u = single(
                &segments,
                &[
                    "tag",
                    "search",
                    "popular",
                    "watch",
                    "shop",
                    "core-membership",
                    "join",
                    "users",
                    "journal",
                    "topic",
                    "about",
                    "forum",
                    "groups",
                    "notifications",
                    "messages",
                    "settings",
                    "developers",
                    "checkout",
                    "today",
                    "browse",
                    "daily-deviations",
                ],
            )?;
            Some(deviant_ref(u))
        }
        "vsco.co" => {
            let u = single(
                &segments,
                &[
                    "discover", "feed", "search", "explore", "about", "login", "join", "i", "grid",
                ],
            )?;
            Some(reference(
                "VSCO",
                u,
                format!("https://vsco.co/{u}"),
                format!("https://vsco.co/{u}/avatar"),
                None,
            ))
        }
        "twitter.com" | "x.com" => {
            let u = single(
                &segments,
                &[
                    "home",
                    "explore",
                    "i",
                    "search",
                    "settings",
                    "messages",
                    "notifications",
                    "intent",
                    "share",
                    "compose",
                    "login",
                    "signup",
                    "hashtag",
                    "tos",
                    "privacy",
                    "about",
                    "jobs",
                    "download",
                ],
            )?;
            Some(reference(
                "X",
                u,
                format!("https://x.com/{u}"),
                format!("https://x.com/{u}/photo"),
                Some(format!("https://x.com/{u}/header_photo")),
            ))
        }
        "facebook.com" | "fb.com" => {
            let u = single(
                &segments,
                &[
                    "watch",
                    "groups",
                    "pages",
                    "marketplace",
                    "events",
                    "reel",
                    "reels",
                    "share",
                    "photo",
                    "photos",
                    "story.php",
                    "profile.php",
                    "login",
                    "gaming",
                    "stories",
                    "help",
                    "policies",
                    "privacy",
                    "public",
                    "permalink.php",
                    "sharer",
                    "dialog",
                    "hashtag",
                    "people",
                ],
            )?;
            Some(reference(
                "Facebook",
                u,
                format!("https://www.facebook.com/{u}"),
                format!("https://www.facebook.com/{u}/avatar"),
                None,
            ))
        }
        _ => {
            let u = host.strip_suffix(".deviantart.com")?;
            if !segments.is_empty() || !user_name(u) {
                return None;
            }
            Some(deviant_ref(u))
        }
    }
}
fn deviant_ref(u: &str) -> ProfilePhoto {
    reference(
        "DeviantArt",
        u,
        format!("https://www.deviantart.com/{u}"),
        format!("https://www.deviantart.com/{u}/avatar/"),
        Some(format!("https://www.deviantart.com/{u}/banner/")),
    )
}
pub fn is_profile_title(title: &str) -> bool {
    title.ends_with(" (profile)") || title.ends_with(" (banner)")
}

// Intentionally not serializable or Debug: credentials do not belong in profiles or diagnostics.
#[derive(Clone)]
pub struct SiteCredentials {
    pub user: String,
    pub key: String,
}
pub fn site_category(address: &str) -> Option<String> {
    let host = normalize_host(address)?;
    let category = host.split('.').next()?;
    (!category.is_empty()
        && category.len() <= 30
        && category
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'))
    .then(|| category.into())
}
pub fn clean_site_user(text: &str) -> String {
    text.trim()
        .chars()
        .filter(char::is_ascii_digit)
        .take(12)
        .collect()
}
pub fn clean_site_key(text: &str) -> String {
    text.trim()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(200)
        .collect()
}
pub fn valid_site_keys(user: &str, key: &str) -> bool {
    (1..=12).contains(&user.len())
        && user.bytes().all(|c| c.is_ascii_digit())
        && (16..=200).contains(&key.len())
        && key.bytes().all(|c| c.is_ascii_alphanumeric())
}
fn field(patterns: &[Regex], text: &str) -> Option<String> {
    patterns.iter().find_map(|r| {
        r.captures_iter(text).find_map(|c| {
            let m = c.get(1)?;
            let boundary = text[m.end()..]
                .chars()
                .next()
                .is_none_or(|ch| !ch.is_ascii_alphanumeric() && !matches!(ch, '_' | '-'));
            boundary.then(|| m.as_str().to_owned())
        })
    })
}
pub fn parse_site_keys(text: &str) -> Option<SiteCredentials> {
    static KEYS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
        [
            r"api_key=([A-Za-z0-9]{16,200})",
            r"(?i)api[ _-]?key\W{1,12}([A-Za-z0-9]{32,200})",
        ]
        .into_iter()
        .map(|p| Regex::new(p).unwrap())
        .collect()
    });
    static USERS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
        [
            r"user_id=([0-9]{1,12})",
            r"(?i)user[ _-]?id\W{1,12}([0-9]{1,12})",
        ]
        .into_iter()
        .map(|p| Regex::new(p).unwrap())
        .collect()
    });
    let key = field(&KEYS, text)?;
    let user = field(&USERS, text)?;
    valid_site_keys(&user, &key).then_some(SiteCredentials { user, key })
}
/// Android-compatible argument formatting. The native engine's secret transport must keep
/// these values out of command logging and diagnostics when the session feature is connected.
pub fn site_key_arguments(address: &str, user: &str, key: &str) -> Vec<String> {
    let Some(site) = site_category(address) else {
        return vec![];
    };
    if !valid_site_keys(user, key) {
        return vec![];
    }
    vec![
        "-o".into(),
        format!("extractor.{site}.user-id=\"{user}\""),
        "-o".into(),
        format!("extractor.{site}.api-key=\"{key}\""),
    ]
}
