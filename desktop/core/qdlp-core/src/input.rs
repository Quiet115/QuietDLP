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
    let value = url::Url::parse(text.trim()).ok()?;
    if !matches!(value.scheme(), "http" | "https")
        || value.host_str().is_none()
        || !value.username().is_empty()
        || value.password().is_some()
    {
        return None;
    }
    Some(value.into())
}
pub fn extract_all(text: &str) -> Vec<String> {
    use std::{collections::HashSet, sync::LazyLock};
    static R: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r#"(?i)https?://[^\s<>"']+"#).unwrap());
    let mut seen = HashSet::new();
    R.find_iter(text)
        .map(|m| {
            m.as_str()
                .trim_end_matches(['.', ',', ')', ']', '!', ';'])
                .to_owned()
        })
        .filter(|s| web_url(s).is_some() && seen.insert(s.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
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
