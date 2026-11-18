use regex::{Captures, Regex};
use std::sync::LazyLock;
pub const TOKEN_PATTERN: &str = r"\{([a-z]+)\}";
pub const TEMPLATE_PRESETS: &[(&str, &str)] = &[
    ("title", "{title}"),
    ("channel_title", "{channel} - {title}"),
    ("date_title", "{date} - {title}"),
    ("title_id", "{title} [{id}]"),
];
static TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(TOKEN_PATTERN).expect("constant template pattern"));
fn take_units(chars: impl Iterator<Item = char>, limit: usize) -> String {
    let mut units = 0;
    chars
        .take_while(|c| {
            units += c.len_utf16();
            units <= limit
        })
        .collect()
}

pub fn folder_name(value: &str) -> String {
    let clean: String = value
        .chars()
        .filter(|c| !c.is_control() && !"\\/:*?\"<>|".contains(*c))
        .collect();
    let clean = take_units(clean.trim().trim_matches('.').chars(), 40);
    let clean = clean.trim();
    if clean.is_empty() {
        "QuietDLP".into()
    } else {
        clean.into()
    }
}

pub fn windows_name(value: &str) -> String {
    let clean: String = value
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    let clean = clean.trim().trim_end_matches(['.', ' ']);
    if clean.is_empty() {
        return "untitled".into();
    }
    let stem = clean
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    let numbered = stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"));
    let reserved = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || numbered.is_some_and(|n| {
        matches!(
            n,
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
        )
    });
    let prefix = if reserved { "_" } else { "" };
    let (base, suffix) = clean
        .rsplit_once('.')
        .filter(|(base, extension)| {
            !base.is_empty()
                && !extension.is_empty()
                && extension.len() <= 10
                && extension.bytes().all(|c| c.is_ascii_alphanumeric())
        })
        .map_or((clean, ""), |(base, _)| (base, &clean[base.len()..]));
    let limited = take_units(base.chars(), 160 - prefix.len() - suffix.len());
    let base = if suffix.is_empty() {
        limited.trim_end_matches(['.', ' '])
    } else {
        limited.as_str()
    };
    format!(
        "{prefix}{}{suffix}",
        if base.is_empty() { "untitled" } else { base }
    )
}

pub fn sanitize_template(value: &str) -> String {
    take_units(
        value
            .chars()
            .filter(|c| !c.is_control() && !['/', '\\', '%'].contains(c)),
        80,
    )
}
pub fn prepared_template(value: &str) -> String {
    let clean = sanitize_template(value);
    let supported = ["title", "channel", "date", "id", "resolution"];
    let clean = TOKEN.replace_all(&clean, |c: &Captures<'_>| {
        if supported.contains(&&c[1]) {
            c[0].to_string()
        } else {
            String::new()
        }
    });
    let mut clean = clean.trim().to_owned();
    if clean.is_empty() {
        clean = "{title}".into();
    }
    if !clean.contains("{title}") && !clean.contains("{id}") {
        clean.push_str(" [{id}]");
    }
    clean
}
pub fn filename_template(value: &str) -> String {
    TOKEN
        .replace_all(&prepared_template(value), |c: &Captures<'_>| match &c[1] {
            "title" => "%(title).100B",
            "channel" => "%(uploader).60B",
            "date" => "%(upload_date>%Y-%m-%d)s",
            "id" => "%(id)s",
            "resolution" => "%(height)sp",
            _ => "",
        })
        .into_owned()
}
pub fn filename_preview(value: &str) -> String {
    TOKEN
        .replace_all(&prepared_template(value), |c: &Captures<'_>| match &c[1] {
            "title" => "My video",
            "channel" => "My channel",
            "date" => "2026-11-03",
            "id" => "aBc123xYz",
            "resolution" => "1080p",
            _ => "",
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_components_are_bounded_in_utf16_without_splitting_emoji() {
        let actual = windows_name(&"🎵".repeat(160));
        assert!(actual.encode_utf16().count() <= 160);
        assert!(actual.chars().all(|c| c == '🎵'));
        assert_eq!(windows_name(&"a".repeat(300)).len(), 160);
    }
    #[test]
    fn android_names_are_preserved_and_windows_device_names_are_guarded() {
        assert_eq!(folder_name("a:b*c?"), "abc");
        assert_eq!(folder_name("..x.."), "x");
        assert_eq!(folder_name("///"), "QuietDLP");
        for name in ["CON", "nul.txt", "COM1", "LPT9.mp4"] {
            assert!(windows_name(name).starts_with('_'));
        }
        assert_eq!(windows_name("雪 🎵.mp4"), "雪 🎵.mp4");
        assert_eq!(windows_name("name. "), "name");
    }
    #[test]
    fn kotlin_filename_template_cases() {
        assert_eq!(filename_template(""), "%(title).100B");
        assert_eq!(
            filename_template("{channel} - {title}"),
            "%(uploader).60B - %(title).100B"
        );
        assert_eq!(
            filename_template("{date} - {title}"),
            "%(upload_date>%Y-%m-%d)s - %(title).100B"
        );
        assert_eq!(filename_template("{title}{nothing}"), "%(title).100B");
        assert_eq!(filename_template("fixed"), "fixed [%(id)s]");
        assert_eq!(
            filename_template("../x\\y%(id)s{title}"),
            "..xy(id)s%(title).100B"
        );
    }
}
