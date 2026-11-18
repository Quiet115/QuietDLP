//! Display names from the local OS catalog. Never reads the user's locale.
pub fn english_name(tag: &str) -> Option<String> {
    if tag.is_empty()
        || tag.len() > 64
        || !tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return None;
    }
    platform_name(tag)
}

#[cfg(windows)]
fn platform_name(tag: &str) -> Option<String> {
    use windows::{
        Win32::Globalization::{GetLocaleInfoEx, LOCALE_SENGLISHDISPLAYNAME},
        core::PCWSTR,
    };
    let locale: Vec<u16> = tag.encode_utf16().chain(Some(0)).collect();
    let mut output = [0_u16; 256];
    // Both buffers remain alive for this call. The binding passes the output's
    // exact capacity; count includes the terminating NUL on success.
    let count = unsafe {
        GetLocaleInfoEx(
            PCWSTR(locale.as_ptr()),
            LOCALE_SENGLISHDISPLAYNAME,
            Some(&mut output),
        )
    };
    if count <= 1 || count as usize > output.len() {
        return None;
    }
    String::from_utf16(&output[..count as usize - 1]).ok()
}

#[cfg(not(windows))]
fn platform_name(_tag: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_tags_do_not_query_a_default_locale() {
        for tag in ["", "\0", "en\0-US", "en_US", "--", "unknown-language-tag"] {
            assert_eq!(english_name(tag), None, "{tag:?}");
        }
        assert_eq!(english_name(&"x".repeat(65)), None);
    }
    #[cfg(windows)]
    #[test]
    fn windows_catalog_supplies_languages_and_regions() {
        for (tag, expected) in [
            ("nl", "Dutch"),
            ("tr", "Turkish"),
            ("uk", "Ukrainian"),
            ("en-US", "English (United States)"),
        ] {
            assert_eq!(english_name(tag).as_deref(), Some(expected));
        }
        assert!(english_name("es-419").is_some());
        assert!(english_name("zh-Hans").is_some());
    }
}
