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
