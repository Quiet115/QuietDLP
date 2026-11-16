use serde_json::Value;
pub fn latest_desktop(releases: &[Value]) -> Option<Value> {
    releases
        .iter()
        .filter(|r| {
            r["tag_name"]
                .as_str()
                .is_some_and(|tag| tag.starts_with("desktop-v"))
                && !r["draft"].as_bool().unwrap_or(true)
                && !r["prerelease"].as_bool().unwrap_or(true)
        })
        .max_by_key(|r| r["published_at"].as_str().unwrap_or(""))
        .cloned()
}
pub fn newer(candidate: &str, current: &str) -> bool {
    fn parts(text: &str) -> Option<Vec<u64>> {
        text.strip_prefix('v')
            .unwrap_or(text)
            .split('.')
            .map(|v| v.parse().ok())
            .collect()
    }
    match (parts(candidate), parts(current)) {
        (Some(mut a), Some(mut b)) => {
            let n = a.len().max(b.len());
            a.resize(n, 0);
            b.resize(n, 0);
            a > b
        }
        _ => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn newer_android_release_never_masks_the_windows_update() {
        let releases = vec![
            json!({"tag_name":"v9.0.0","draft":false,"prerelease":false,"published_at":"2026-11-16"}),
            json!({"tag_name":"desktop-v0.2.0","draft":false,"prerelease":false,"published_at":"2026-11-15"}),
            json!({"tag_name":"desktop-v0.3.0","draft":false,"prerelease":true,"published_at":"2026-11-16"}),
        ];
        assert_eq!(
            latest_desktop(&releases).unwrap()["tag_name"],
            "desktop-v0.2.0"
        );
    }
    #[test]
    fn versions_compare_numerically_not_as_strings() {
        assert!(newer("0.10.0", "0.9.9"));
        assert!(!newer("v0.1", "0.1.0"));
        assert!(!newer("../x", "0.1.0"));
    }
}
