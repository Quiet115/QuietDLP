use regex::Regex;
use std::sync::LazyLock;
fn last_error(raw: &str) -> &str {
    raw.lines()
        .rfind(|line| line.to_ascii_lowercase().contains("error"))
        .unwrap_or(raw)
}
/// Stable Windows message keys, plus Android's legacy English history marker.
/// Presentation stays localized and never decides policy from translated text.
pub fn needs_engine_update(message: Option<&str>) -> bool {
    message.is_some_and(|text| {
        matches!(text, "errBlocked" | "errExtractor") || text.contains("Update the engine")
    })
}
pub fn bad_session(raw: &str) -> bool {
    let s = last_error(raw).to_lowercase();
    s.contains("failed to parse json") && s.contains("expecting value")
}
pub fn login_required(raw: &str) -> bool {
    let s = last_error(raw).to_lowercase();
    bad_session(raw)
        || [
            "no longer valid",
            "available to everyone",
            "certain audiences",
            "sign in",
            "log in",
            "login",
            "private",
            "cookies",
            "empty media response",
        ]
        .iter()
        .any(|p| s.contains(p))
        || (s.contains("expired") && s.contains("cookie"))
        || (s.contains("age") && s.contains("restrict"))
}
pub fn cover_problem(raw: &str) -> bool {
    let s = last_error(raw).to_lowercase();
    s.contains("postprocessing")
        && ["thumbnail", "cover", "embed"]
            .iter()
            .any(|p| s.contains(p))
}
pub fn rate_limited(raw: &str) -> bool {
    static R: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(http error|status code|status|error|code) ?:? ?429\b|\b429 (client error|too many)",
        )
        .unwrap()
    });
    let s = last_error(raw).to_lowercase();
    R.is_match(&s)
        || ["too many requests", "rate limit", "rate-limit", "ratelimit"]
            .iter()
            .any(|p| s.contains(p))
}
pub fn network_error(raw: &str) -> bool {
    let s = last_error(raw).to_lowercase();
    [
        "unable to resolve host",
        "network is unreachable",
        "temporary failure in name resolution",
        "name or service not known",
        "failed to resolve",
        "failed to establish a new connection",
        "timed out",
        "connection reset",
        "connection aborted",
        "connection refused",
        "remote end closed connection",
        "incompleteread",
        "unexpected end of stream",
        "eof occurred in violation",
    ]
    .iter()
    .any(|p| s.contains(p))
}
pub fn no_video(raw: &str) -> bool {
    let s = last_error(raw).to_lowercase();
    ["no video", "unsupported url", "no video formats"]
        .iter()
        .any(|p| s.contains(p))
}
pub fn friendly_key(raw: &str) -> &'static str {
    for key in [
        "engine_output_too_large",
        "engine_work_path_too_long",
        "engine_output_invalid_utf8",
        "space_unknown",
        "errSpace",
        "probe_cleanup_failed",
        "gallery_probe_failed",
        "session_transport_unavailable",
        "session_proxy_conflict",
        "session_site_changed",
        "session_download_options",
        "session_direct_media_unavailable",
        "errLogin",
        "gallery_no_photos",
        "gallery_invalid_count",
        "gallery_photo_too_large",
        "gallery_transfer_failed",
        "gallery_photo_redirected",
        "gallery_photo_destination_rejected",
        "gallery_photo_access_denied",
        "gallery_photo_missing",
        "errRateLimit",
        "phone_destination_blocked",
        "invalid_gallery_photo",
        "invalid_chapter_outputs",
        "publication_review_required",
        "invalid_local_input",
        "local_input_changed",
        "input_identity_unavailable",
        "local_input_reselect",
        "unsupported_local_media",
        "incompatible_conversion_target",
        "invalid_conversion_target",
        "conversion_failed",
        "conversion_unavailable",
        "conversion_busy",
        "invalid_slideshow",
        "slideshow_inputs_too_large",
        "slideshow_invalid_photo",
        "slideshow_invalid_audio",
        "slideshow_failed",
        "engine_checksum_mismatch",
        "engine_verification_failed",
    ] {
        if raw == key {
            return key;
        }
    }
    let s = last_error(raw).to_lowercase();
    if s.contains("unsupported url") {
        "errUnsupported"
    } else if login_required(raw) {
        "errLogin"
    } else if network_error(raw) {
        "errNetwork"
    } else if rate_limited(raw) {
        "errRateLimit"
    } else if s.contains("video unavailable") || s.contains("not available") {
        "errUnavailable"
    } else if s.contains("http error 403") {
        "errBlocked"
    } else if s.contains("unable to extract") {
        "errExtractor"
    } else if s.contains("http error 404") {
        "errPageMissing"
    } else if s.contains("no space left") {
        "errSpace"
    } else if cover_problem(raw) {
        "errCover"
    } else {
        "download_failed"
    }
}
pub const SEPARATOR: &str = "\n---\n";
fn utf16_prefix(text: &str, limit: usize) -> String {
    let mut used = 0;
    text.chars()
        .take_while(|character| {
            used += character.len_utf16();
            used <= limit
        })
        .collect()
}
pub fn log_entry(stamp: &str, host: Option<&str>, kind: &str, raw: &str) -> String {
    let header = |value: &str| {
        let flattened = value
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect::<String>();
        utf16_prefix(&sanitize_log(&flattened), 100)
    };
    let host = host
        .and_then(|value| url::Host::parse(value).ok())
        .map(|host| host.to_string())
        .unwrap_or_else(|| "?".into());
    let clean = sanitize_log(raw);
    format!(
        "{} · {} · {}\n{}",
        header(stamp),
        host,
        header(kind),
        if clean.is_empty() {
            "(no details)"
        } else {
            &clean
        }
    )
}
pub fn sanitize_log(raw: &str) -> String {
    DiagnosticFilter::default().sanitize(raw)
}
/// One filter per diagnostic stream. Calls contain complete lines, not byte chunks.
/// Folded header suppression survives calls without retaining credential text.
#[derive(Default)]
pub struct DiagnosticFilter {
    hidden_continuation: bool,
}
impl DiagnosticFilter {
    pub fn sanitize(&mut self, raw: &str) -> String {
        static URL: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"(?i)https?://[^\s<>]+").unwrap());
        static LOCAL: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"(?i)(?:\b[a-z]:[\\/]|\\\\)[^\r\n]*").unwrap());
        static PRIVATE_HEADER: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r#"(?i)\b(?:cookie|set-cookie|authorization|proxy-authorization)['"]?\s*:"#)
                .unwrap()
        });
        let text = raw
            .lines()
            .filter(|line| {
                if self.hidden_continuation && line.starts_with([' ', '\t']) {
                    return false;
                }
                let lower = line.to_lowercase();
                let private = PRIVATE_HEADER.is_match(line)
                    || [
                        "--cookies",
                        "cookie:",
                        "authorization:",
                        "set-cookie",
                        "password",
                        "token=",
                        "api_key",
                        "apikey",
                        "secret=",
                    ]
                    .iter()
                    .any(|key| lower.contains(key));
                self.hidden_continuation = private;
                !private
            })
            .collect::<Vec<_>>()
            .join("\n");
        let text = URL.replace_all(&text, |captures: &regex::Captures<'_>| {
            let clean = captures[0].split(['?', '#']).next().unwrap_or("");
            if let Ok(mut url) = url::Url::parse(clean) {
                let _ = url.set_username("");
                let _ = url.set_password(None);
                url.to_string()
            } else {
                "[web address]".into()
            }
        });
        utf16_prefix(LOCAL.replace_all(&text, "[local path]").trim(), 2000)
    }
}
pub fn append_log(existing: &str, entry: &str) -> String {
    let mut all = if existing.trim().is_empty() {
        vec![]
    } else {
        existing.split(SEPARATOR).collect::<Vec<_>>()
    };
    all.push(entry);
    let start = all.len().saturating_sub(20);
    let mut all = all[start..].to_vec();
    while all.len() > 1 && all.join(SEPARATOR).len() > 32768 {
        all.remove(0);
    }
    let mut text = all.join(SEPARATOR);
    if text.len() > 32768 {
        let mut end = 32768;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    text
}
pub fn log_count(text: &str) -> usize {
    if text.trim().is_empty() {
        0
    } else {
        text.split(SEPARATOR).count()
    }
}
