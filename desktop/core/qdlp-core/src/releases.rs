use serde_json::Value;
pub mod candidate;
pub mod engine;
/// Format bytes for a public fingerprint. This performs no signature verification.
pub fn hex_lower(bytes: &[u8]) -> String {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut text = String::new();
    for &byte in bytes {
        text.push(DIGITS[(byte >> 4) as usize] as char);
        text.push(DIGITS[(byte & 15) as usize] as char);
    }
    text
}
/// Group an already formatted fingerprint for display, without changing its value.
pub fn grouped_hex(text: &str) -> String {
    let mut result = String::new();
    for (index, character) in text.chars().enumerate() {
        if index > 0 && index % 8 == 0 {
            result.push(' ');
        }
        result.push(character);
    }
    result
}
pub fn latest_desktop(releases: &[Value]) -> Option<Value> {
    releases
        .iter()
        .filter(|r| {
            r["tag_name"]
                .as_str()
                .and_then(|tag| tag.strip_prefix("desktop-v"))
                .is_some_and(candidate::stable_version)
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
    fn identity_hex_and_grouping_match_android_without_reading_a_certificate() {
        assert_eq!(hex_lower(&[0, 255, 10, 155]), "00ff0a9b");
        assert_eq!(
            grouped_hex("9a9bd88d2c2e581f6d51ff790e340c2874412a619d315c3bad5e3f3b32d01ac1"),
            "9a9bd88d 2c2e581f 6d51ff79 0e340c28 74412a61 9d315c3b ad5e3f3b 32d01ac1"
        );
        assert_eq!(grouped_hex(""), "");
    }
    #[test]
    fn newer_android_release_never_masks_the_windows_update() {
        let releases = vec![
            json!({"tag_name":"v9.0.0","draft":false,"prerelease":false,"published_at":"2026-11-16"}),
            json!({"tag_name":"desktop-v0.2.0","draft":false,"prerelease":false,"published_at":"2026-11-15"}),
            json!({"tag_name":"desktop-v0.3.0","draft":false,"prerelease":true,"published_at":"2026-11-16"}),
            json!({"tag_name":"desktop-v99.0.0","draft":true,"prerelease":false,"published_at":"2026-11-18"}),
            json!({"tag_name":"desktop-v1.0.0-rc.1","draft":false,"prerelease":false,"published_at":"2026-11-19"}),
        ];
        assert_eq!(
            latest_desktop(&releases).unwrap()["tag_name"],
            "desktop-v0.2.0"
        );
    }
    #[test]
    fn versions_compare_numerically_not_as_strings() {
        for (candidate, current, expected) in [
            ("0.10.0", "0.9.2", true),
            ("v1.0.1", "1.0.0", true),
            ("1.2", "1.1.9", true),
            ("1.0.0", "1.0.0", false),
            ("1.2.0", "1.2", false),
            ("0.2.0", "0.10.0", false),
        ] {
            assert_eq!(newer(candidate, current), expected);
        }
        // Desktop's stable update channel excludes prerelease versions.
        assert!(!newer("0.2.1-beta", "0.2.0"));
        assert!(newer("0.10.0", "0.9.9"));
        assert!(!newer("v0.1", "0.1.0"));
        assert!(!newer("../x", "0.1.0"));
    }
}
