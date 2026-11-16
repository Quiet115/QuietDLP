use regex::{Captures, Regex};

pub fn folder_name(value: &str) -> String {
    let clean: String = value
        .chars()
        .filter(|c| !c.is_control() && !"\\/:*?\"<>|".contains(*c))
        .collect();
    let clean: String = clean.trim().trim_matches('.').chars().take(40).collect();
    let clean = clean.trim();
    if clean.is_empty() {
        "QuietDLP".into()
    } else {
        clean.into()
    }
}

pub fn windows_name(value: &str) -> String {
    let mut units = 0;
    let clean: String = value
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .take_while(|c| {
            units += c.len_utf16();
            units <= 160
        })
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
    let reserved = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || (stem.len() == 4
        && (stem.starts_with("COM") || stem.starts_with("LPT"))
        && matches!(stem.as_bytes()[3], b'1'..=b'9'));
    if reserved {
        format!("_{clean}")
    } else {
        clean.into()
    }
}

pub fn filename_template(value: &str) -> String {
    let clean: String = value
        .chars()
        .filter(|c| !c.is_control() && !['/', '\\', '%'].contains(c))
        .take(80)
        .collect();
    let token = Regex::new(r"\{([a-z]+)\}").expect("constant expression");
    let supported = ["title", "channel", "date", "id", "resolution"];
    let clean = token.replace_all(&clean, |c: &Captures<'_>| {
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
    token
        .replace_all(&clean, |c: &Captures<'_>| match &c[1] {
            "title" => "%(title).100B",
            "channel" => "%(uploader).60B",
            "date" => "%(upload_date>%Y-%m-%d)s",
            "id" => "%(id)s",
            "resolution" => "%(height)sp",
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
