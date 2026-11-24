/// Credential-free HTTP(S) proxy origin. Paths, parameters and control bytes
/// are not proxy configuration and must not travel to an engine command.
pub fn proxy_url(text: &str) -> Option<String> {
    if text.len() > 2048 || text.chars().any(char::is_control) {
        return None;
    }
    let value = url::Url::parse(&web_url(text)?).ok()?;
    if value.path() != "/"
        || value.query().is_some()
        || value.fragment().is_some()
        || value.port_or_known_default() == Some(0)
    {
        return None;
    }
    Some(value.into())
}
pub fn web_url(text: &str) -> Option<String> {
    parsed_web_url(text).map(Into::into)
}

pub(crate) fn parsed_web_url(text: &str) -> Option<url::Url> {
    let value = url::Url::parse(text.trim()).ok()?;
    if !matches!(value.scheme(), "http" | "https")
        || value.host_str().is_none()
        || !value.username().is_empty()
        || value.password().is_some()
    {
        return None;
    }
    Some(value)
}

/// Classify the address supplied by the user without contacting DNS.
pub fn is_local_web_url(text: &str) -> bool {
    fn local_ipv4(address: std::net::Ipv4Addr) -> bool {
        address.is_loopback()
            || address.is_private()
            || address.is_link_local()
            || address.is_unspecified()
    }

    let Some(value) = parsed_web_url(text) else {
        return false;
    };
    match value.host() {
        Some(url::Host::Ipv4(address)) => local_ipv4(address),
        Some(url::Host::Ipv6(address)) => {
            address.is_loopback()
                || address.is_unspecified()
                || address.is_unique_local()
                || address.is_unicast_link_local()
                || address.to_ipv4_mapped().is_some_and(local_ipv4)
        }
        Some(url::Host::Domain(host)) => {
            let host = host.trim_end_matches('.');
            !host.contains('.')
                || host.ends_with(".localhost")
                || host.ends_with(".local")
                || host == "home.arpa"
                || host.ends_with(".home.arpa")
        }
        None => false,
    }
}
fn link_tokens(text: &str) -> impl Iterator<Item = &str> {
    use std::sync::LazyLock;
    static R: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r#"(?i)https?://[^\s<>"']+"#).unwrap());
    R.find_iter(text)
        .map(|m| m.as_str().trim_end_matches(['.', ',', ')', ']', '!', ';']))
}

/// First lexical link in shared text. The result still requires `web_url`
/// validation before it can become an input to a process or network request.
pub fn extract_first(text: &str) -> Option<String> {
    link_tokens(text).next().map(str::to_owned)
}

pub fn extract_all(text: &str) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    link_tokens(text)
        .map(str::to_owned)
        .filter(|s| web_url(s).is_some() && seen.insert(s.clone()))
        .collect()
}

pub fn host_of(text: &str) -> Option<String> {
    let value = url::Url::parse(&web_url(text)?).ok()?;
    value.host().map(|host| match host {
        url::Host::Domain(name) => name.to_owned(),
        url::Host::Ipv4(address) => address.to_string(),
        url::Host::Ipv6(address) => address.to_string(),
    })
}

pub fn single_video_link(text: &str) -> bool {
    let Some(value) = web_url(text).and_then(|value| url::Url::parse(&value).ok()) else {
        return false;
    };
    let host = value.host_str().unwrap_or_default();
    let under = |domain: &str| host == domain || host.ends_with(&format!(".{domain}"));
    if under("youtu.be") {
        return value
            .path_segments()
            .is_some_and(|mut parts| parts.any(|part| !part.trim().is_empty()));
    }
    under("youtube.com")
        && value.path() == "/watch"
        && value
            .query_pairs()
            .any(|(key, value)| key == "v" && !value.trim().is_empty())
}

/// Display heuristic inherited from Android, not a public-suffix lookup.
/// Never use this value to scope cookies, credentials, sessions or permissions.
pub fn display_domain_hint(host: &str) -> String {
    let lower = host.to_ascii_lowercase();
    let host = lower.strip_prefix("www.").unwrap_or(&lower);
    if host.parse::<std::net::IpAddr>().is_ok() {
        return host.into();
    }
    let parts: Vec<_> = host.split('.').collect();
    let count = parts.len();
    let country = count >= 3
        && parts[count - 1].len() == 2
        && matches!(
            parts[count - 2],
            "co" | "com" | "org" | "net" | "gov" | "edu" | "ac"
        );
    parts[count.saturating_sub(if country { 3 } else { 2 })..].join(".")
}

/// Display-only shortening with an Android-compatible UTF-16 length budget.
pub fn shortened_url(text: &str, max_units: usize) -> String {
    let text = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"))
        .unwrap_or(text);
    let text = text.strip_prefix("www.").unwrap_or(text);
    if max_units == 0 {
        return String::new();
    }
    if text.encode_utf16().count() <= max_units {
        return text.into();
    }
    let mut result = String::new();
    let mut used = 0;
    for ch in text.chars() {
        if used + ch.len_utf16() > max_units - 1 {
            break;
        }
        result.push(ch);
        used += ch.len_utf16();
    }
    result.push('…');
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_links_need_consent_and_public_links_do_not() {
        for address in [
            "http://localhost:8080/video",
            "http://media.localhost./video",
            "http://nas.local/video",
            "http://nas/video",
            "http://192.168.1.10/video",
            "http://169.254.20.1/video",
            "http://[::1]/video",
            "http://[fd12::1]/video",
            "http://[::ffff:127.0.0.1]/video",
        ] {
            assert!(is_local_web_url(address), "{address}");
        }
        for address in [
            "https://localhost.example.com/video",
            "https://example.com/localhost",
            "https://93.184.215.14/video",
            "https://[2606:4700::1111]/video",
            "file:///synthetic/localhost",
        ] {
            assert!(!is_local_web_url(address), "{address}");
        }
    }

    #[test]
    fn only_public_web_schemes_are_inputs() {
        assert!(web_url("file:///synthetic").is_none());
        assert!(web_url("--exec=anything").is_none());
        assert!(web_url("https://user:password@example.test/").is_none());
        assert_eq!(
            web_url("https://example.test/a"),
            Some("https://example.test/a".into())
        );
    }
}
