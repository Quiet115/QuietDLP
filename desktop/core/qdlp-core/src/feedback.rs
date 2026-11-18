//! Builds a user-reviewed report URL; performs no network or browser action.
pub const NEW_ISSUE_URL: &str = "https://github.com/Quiet115/QuietDLP/issues/new";
pub fn windows_family_version(text: &str) -> Option<String> {
    if text.is_empty() || text.len() > 20 || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let version = text.parse::<u64>().ok()?;
    let major = version >> 48;
    (major > 0).then(|| {
        format!(
            "{major}.{}.{}.{}",
            (version >> 32) & 65535,
            (version >> 16) & 65535,
            version & 65535
        )
    })
}
#[derive(Debug, Clone, Copy)]
pub enum FeedbackKind {
    Bug,
    Suggestion,
}
pub struct DiagnosticInfo {
    pub app_version: String,
    pub windows: String,
    pub architecture: String,
    pub language: String,
}
impl DiagnosticInfo {
    pub fn text(&self) -> String {
        format!(
            "App version: {}\nWindows: {}\nArchitecture: {}\nLanguage: {}",
            self.app_version, self.windows, self.architecture, self.language
        )
    }
}
pub fn body(kind: FeedbackKind, info: &DiagnosticInfo) -> String {
    let template = match kind {
        FeedbackKind::Bug => {
            "**What happened**\n\n\n**What you expected**\n\n\n**Steps to reproduce**\n1. \n"
        }
        FeedbackKind::Suggestion => "**Your suggestion**\n\n\n**How it would help**\n\n",
    };
    format!(
        "**Diagnostic info** (added by the app)\n{}\n\n{template}",
        info.text()
    )
}
fn encode(text: &str) -> String {
    url::form_urlencoded::byte_serialize(text.as_bytes())
        .collect::<String>()
        .replace('+', "%20")
}
#[derive(Debug, PartialEq, Eq)]
pub struct UrlBudgetTooSmall;
pub fn issue_url(
    kind: FeedbackKind,
    info: &DiagnosticInfo,
    max_length: usize,
) -> Result<String, UrlBudgetTooSmall> {
    let (prefix, label) = match kind {
        FeedbackKind::Bug => ("Bug: ", "bug"),
        FeedbackKind::Suggestion => ("Suggestion: ", "enhancement"),
    };
    let head = format!(
        "{NEW_ISSUE_URL}?title={}&labels={label}&body=",
        encode(prefix)
    );
    if head.len() > max_length {
        return Err(UrlBudgetTooSmall);
    }
    let mut body = body(kind, info);
    loop {
        let address = format!("{head}{}", encode(&body));
        if address.len() <= max_length {
            return Ok(address);
        }
        let count = body.chars().count();
        let keep = count.saturating_sub(20.max(count / 10));
        let boundary = body.char_indices().nth(keep).map_or(body.len(), |(i, _)| i);
        body.truncate(boundary);
    }
}
