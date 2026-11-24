use crate::{input::web_url, media::Kind};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DownloadOptions {
    pub cover: bool,
    pub music_tags: bool,
    pub filename: Option<String>,
    pub subtitles: Option<SubtitleChoice>,
    pub embed_chapters: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub split_chapters: bool,
    pub speed_kib: u32,
    pub proxy: Option<String>,
    pub sponsor: Option<SponsorChoice>,
}
impl DownloadOptions {
    pub fn validate_source(&self, address: &str) -> Result<(), String> {
        if let Some(sponsor) = &self.sponsor {
            sponsor.validate()?;
            if !sponsor_supports(address) {
                return Err("unsupported_sponsor_link".into());
            }
        }
        Ok(())
    }
    pub fn validate_timing(&self, trim: Option<crate::media::TrimRange>) -> Result<(), String> {
        if trim.is_some()
            && (self.subtitles.is_some()
                || self.embed_chapters
                || self.split_chapters
                || self.sponsor.is_some())
        {
            return Err("video_options_with_trim".into());
        }
        Ok(())
    }
    pub fn cleaned(mut self) -> Result<Self, String> {
        if let Some(sponsor) = &mut self.sponsor {
            sponsor.validate()?;
            sponsor.categories = clean_categories(&sponsor.categories);
        }
        self.proxy = self
            .proxy
            .map(|text| crate::input::proxy_url(&text).ok_or_else(|| "invalid_proxy".to_owned()))
            .transpose()?;
        self.filename = self
            .filename
            .map(|value| {
                if value.len() > 512 {
                    Err("invalid_filename_template".to_owned())
                } else {
                    Ok(crate::names::sanitize_template(&value))
                }
            })
            .transpose()?;
        Ok(self)
    }
    pub fn arguments(&self, quality: &crate::media::Quality) -> Result<Vec<String>, String> {
        if self.speed_kib > 1_048_576 {
            return Err("invalid_speed_limit".into());
        }
        if (self.subtitles.is_some() || self.embed_chapters || self.split_chapters)
            && quality.kind != Kind::Video
        {
            return Err("invalid_video_options".into());
        }
        if self.split_chapters && (self.embed_chapters || self.subtitles.is_some()) {
            return Err("chapter_split_conflict".into());
        }
        if self.music_tags && quality.kind != Kind::Audio {
            return Err("invalid_processing_options".into());
        }
        if let Some(sponsor) = &self.sponsor {
            sponsor.validate()?;
            if quality.kind == Kind::Photo
                || (sponsor.mode == "mark" && quality.kind != Kind::Video)
            {
                return Err("invalid_sponsor_choice".into());
            }
        }
        let mut args = if self.music_tags {
            music_arguments()
        } else {
            Vec::new()
        };
        if let Some(proxy) = &self.proxy {
            args.extend([
                "--proxy".into(),
                crate::input::proxy_url(proxy).ok_or_else(|| "invalid_proxy".to_owned())?,
            ]);
        }
        if self.speed_kib != 0 {
            // One fragment at a time keeps the engine's per-downloader budget
            // from multiplying across concurrent fragment workers.
            args.extend([
                "--limit-rate".into(),
                (u64::from(self.speed_kib) * 1024).to_string(),
                "--concurrent-fragments".into(),
                "1".into(),
            ]);
        }
        if self.cover {
            args.extend(cover_arguments(quality.kind, &quality.audio_format));
            if quality.kind == Kind::Audio && quality.audio_format != "wav" {
                // A same-format thumbnail conversion is skipped by the pinned engine.
                // Two fixed built-in stages guarantee that at least one applies the crop.
                args.extend([
                    "--convert-thumbnails".into(),
                    "none".into(),
                    "--use-postprocessor".into(),
                    "FFmpegThumbnailsConvertor:format=png;when=before_dl".into(),
                    "--use-postprocessor".into(),
                    "FFmpegThumbnailsConvertor:format=jpg;when=before_dl".into(),
                ]);
            }
        }
        if let Some(subtitles) = &self.subtitles {
            if !["inside", "mkv", "file"].contains(&subtitles.mode.as_str())
                || subtitles.codes.is_empty()
                || subtitles.codes.len() > 8
                || subtitles.codes.iter().enumerate().any(|(index, code)| {
                    code.is_empty()
                        || matches!(code.as_str(), "all" | "live_chat")
                        || code.len() > 64
                        || !code.as_bytes()[0].is_ascii_alphanumeric()
                        || !code
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
                        || subtitles.codes[..index].iter().any(|prior| {
                            prior == code
                                || (subtitles.mode == "file" && prior.eq_ignore_ascii_case(code))
                        })
                })
            {
                return Err("invalid_subtitle_choice".into());
            }
            args.extend(subtitles.arguments()?);
            if subtitles.mode != "file" {
                args.extend([
                    "--merge-output-format".into(),
                    subtitles.container().into(),
                    "--remux-video".into(),
                    subtitles.container().into(),
                ]);
            }
        }
        if let Some(sponsor) = &self.sponsor {
            args.extend([
                if sponsor.mode == "remove" {
                    "--sponsorblock-remove"
                } else {
                    "--sponsorblock-mark"
                }
                .into(),
                clean_categories(&sponsor.categories).join(","),
            ]);
        }
        if self.split_chapters {
            args.push("--split-chapters".into());
        }
        if self.embed_chapters
            || self
                .sponsor
                .as_ref()
                .is_some_and(|choice| choice.mode == "mark")
        {
            args.push("--embed-chapters".into());
        }
        Ok(args)
    }
    pub fn filename_template(
        &self,
        trim: Option<crate::media::TrimRange>,
    ) -> Result<String, String> {
        let label = if let Some(range) = trim {
            range.arguments()?;
            range.file_label()
        } else {
            String::new()
        };
        Ok(if let Some(pattern) = &self.filename {
            if pattern.len() > 512 {
                return Err("invalid_filename_template".into());
            }
            format!(
                "{}{label}.%(ext)s",
                crate::names::filename_template(pattern)
            )
        } else if self.music_tags {
            music_template(&label)
        } else {
            format!("%(title).100B [%(id)s]{label}.%(ext)s")
        })
    }
}
pub const TITLE_NOISE: &str = r"(?i)\s*[\(\[]\s*(official|lyrics?|lyric video|audio|video|music video|hd|hq|\d+k|visualizer|visualiser)[^\)\]]*[\)\]]";
pub const ARTIST_NOISE: &str = r"(?i)(\s*-\s*topic|vevo|\s+official)$";
pub fn clean_music_title(text: &str) -> String {
    static R: LazyLock<Regex> = LazyLock::new(|| Regex::new(TITLE_NOISE).unwrap());
    R.replace_all(text, "").trim_end().into()
}
pub fn clean_music_artist(text: &str) -> String {
    static R: LazyLock<Regex> = LazyLock::new(|| Regex::new(ARTIST_NOISE).unwrap());
    R.replace_all(text, "").into()
}
pub fn music_arguments() -> Vec<String> {
    vec![
        "--parse-metadata",
        r"title:(?P<nameA>.+?) [-\u2013\u2014] (?P<nameT>.+)",
        "--parse-metadata",
        "%(artist,nameA,uploader)s:%(meta_artist)s",
        "--parse-metadata",
        "%(track,nameT,title)s:%(meta_title)s",
        "--replace-in-metadata",
        "meta_title",
        TITLE_NOISE,
        "",
        "--replace-in-metadata",
        "meta_artist",
        ARTIST_NOISE,
        "",
        "--replace-in-metadata",
        "meta_title",
        r"\s+$",
        "",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}
pub fn music_template(part: &str) -> String {
    format!("%(meta_artist).60B - %(meta_title).100B{part}%(playlist_index& - {{}}|)s.%(ext)s")
}
pub fn audio_cover_supported(format: &str) -> bool {
    format != "wav"
}
pub fn cover_available(kind: Kind, format: &str) -> bool {
    match kind {
        Kind::Video => true,
        Kind::Audio => audio_cover_supported(format),
        Kind::Photo => false,
    }
}
pub fn cover_arguments(kind: Kind, format: &str) -> Vec<String> {
    if !cover_available(kind, format) {
        return vec![];
    }
    let mut args = vec!["--embed-thumbnail", "--convert-thumbnails", "jpg"];
    if kind == Kind::Audio {
        args.extend([
            "--ppa",
            r#"ThumbnailsConvertor:-vf "crop='min(iw,ih)':'min(iw,ih)'""#,
        ]);
    }
    args.into_iter().map(str::to_owned).collect()
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubtitleChoice {
    pub codes: Vec<String>,
    pub mode: String,
    pub include_auto: bool,
}
impl SubtitleChoice {
    pub fn decode(text: &str) -> Option<Self> {
        let p: Vec<_> = text.split('|').collect();
        if p.len() < 3 {
            return None;
        }
        let codes: Vec<_> = p[1]
            .split(',')
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned)
            .collect();
        if codes.is_empty() {
            return None;
        }
        let mode = if ["inside", "mkv", "file"].contains(&p[0]) {
            p[0]
        } else {
            "inside"
        };
        Some(Self {
            codes,
            mode: mode.into(),
            include_auto: p[2] == "1",
        })
    }
    pub fn encode(&self) -> String {
        format!(
            "{}|{}|{}",
            self.mode,
            self.codes.join(","),
            u8::from(self.include_auto)
        )
    }
    pub fn container(&self) -> &'static str {
        if self.mode == "mkv" && !self.codes.is_empty() {
            "mkv"
        } else {
            "mp4"
        }
    }
    pub fn arguments(&self) -> Result<Vec<String>, String> {
        if self.codes.is_empty() {
            return Ok(vec![]);
        }
        if !["inside", "mkv", "file"].contains(&self.mode.as_str())
            || self.codes.iter().any(|s| {
                s.is_empty()
                    || s.len() > 64
                    || !s.chars().next().unwrap().is_alphanumeric()
                    || !s
                        .chars()
                        .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
            })
        {
            return Err("invalid_subtitle_choice".into());
        }
        let mut out = vec![
            if self.mode == "file" {
                "--write-subs"
            } else {
                "--embed-subs"
            }
            .into(),
        ];
        if self.include_auto {
            out.push("--write-auto-subs".into());
        }
        out.extend([
            "--sub-langs".into(),
            self.codes.join(","),
            "--convert-subs".into(),
            "srt".into(),
        ]);
        Ok(out)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleTrack {
    pub code: String,
    pub name: String,
    pub auto: bool,
}
impl SubtitleTrack {
    /// Compatibility label used by Android's portable subtitle model.
    pub fn label(&self) -> String {
        if self.auto {
            format!("{} (auto)", self.name)
        } else {
            self.name.clone()
        }
    }
}
pub const SUBTITLE_FILE_EXTENSIONS: &[&str] = &["srt", "vtt", "ass", "ttml", "lrc"];
pub fn subtitle_arguments(choice: Option<&SubtitleChoice>) -> Result<Vec<String>, String> {
    choice.map_or_else(|| Ok(Vec::new()), SubtitleChoice::arguments)
}
/// Default mode for a missing or unknown preference ID. Executable choices
/// still pass the separate strict argument validation.
pub fn subtitle_mode(id: Option<&str>) -> &'static str {
    match id {
        Some("mkv") => "mkv",
        Some("file") => "file",
        _ => "inside",
    }
}
pub fn subtitle_container(choice: Option<&SubtitleChoice>) -> &'static str {
    choice.map_or("mp4", SubtitleChoice::container)
}
pub fn language_of(code: &str) -> String {
    code.trim_end_matches("-orig")
        .split('-')
        .next()
        .unwrap_or("")
        .to_lowercase()
}
fn language_name(code: &str, site: Option<&str>) -> String {
    let name = match language_of(code).as_str() {
        "en" => "English",
        "es" => "Spanish",
        "pt" => "Portuguese",
        "fr" => "French",
        "de" => "German",
        "zh" => "Chinese",
        "ja" => "Japanese",
        "ko" => "Korean",
        "it" => "Italian",
        "ar" => "Arabic",
        "ru" => "Russian",
        "hi" => "Hindi",
        _ => {
            return site
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(code.trim_end_matches("-orig"))
                .into();
        }
    };
    if code.starts_with("es-419") {
        format!("{name} (Latin America)")
    } else if code.starts_with("zh-Hans") {
        format!("{name} (Simplified)")
    } else {
        name.into()
    }
}
pub fn subtitle_tracks(root: &Value) -> Vec<SubtitleTrack> {
    subtitle_tracks_with_names(root, |_| None)
}
/// Resolve display names without coupling the portable parser to an OS catalog.
/// The provider receives a tag without the engine's `-orig` suffix; IDs stay intact.
pub fn subtitle_tracks_with_names(
    root: &Value,
    name: impl Fn(&str) -> Option<String>,
) -> Vec<SubtitleTrack> {
    let tracks = |key: &str, auto: bool| -> Vec<SubtitleTrack> {
        root[key]
            .as_object()
            .into_iter()
            .flat_map(|o| o.iter())
            .filter_map(|(code, rows)| {
                if code.trim().is_empty() || code == "live_chat" || rows.as_array()?.is_empty() {
                    return None;
                }
                Some(SubtitleTrack {
                    code: code.clone(),
                    name: name(code.trim_end_matches("-orig"))
                        .filter(|s| {
                            !s.trim().is_empty()
                                && s.len() <= 512
                                && !s.chars().any(char::is_control)
                        })
                        .unwrap_or_else(|| language_name(code, rows[0]["name"].as_str())),
                    auto,
                })
            })
            .collect()
    };
    let mut manual = tracks("subtitles", false);
    let mut auto = tracks("automatic_captions", true);
    if auto.iter().any(|t| t.code.ends_with("-orig")) {
        auto.retain(|t| t.code.ends_with("-orig"));
    }
    manual.sort_by(|a, b| a.name.cmp(&b.name));
    auto.sort_by(|a, b| a.name.cmp(&b.name));
    manual.extend(auto);
    manual
}
pub fn subtitle_preselect(
    tracks: &[SubtitleTrack],
    remembered: &[String],
    language: &str,
) -> Vec<String> {
    let same: Vec<_> = remembered
        .iter()
        .filter(|code| tracks.iter().any(|t| t.code == **code))
        .cloned()
        .collect();
    if !same.is_empty() {
        return same;
    }
    for lang in [language, "en"] {
        if let Some(t) = tracks
            .iter()
            .find(|t| !t.auto && language_of(&t.code) == lang)
            .or_else(|| tracks.iter().find(|t| language_of(&t.code) == lang))
        {
            return vec![t.code.clone()];
        }
    }
    vec![]
}
pub const DEFAULT_CATEGORIES: &[&str] = &["sponsor", "selfpromo", "interaction"];
pub fn sponsor_mode(id: Option<&str>) -> Option<&'static str> {
    match id {
        Some("remove") => Some("remove"),
        Some("mark") => Some("mark"),
        _ => None,
    }
}
pub fn chapter_mode(id: Option<&str>) -> &'static str {
    match id {
        Some("embed") => "embed",
        Some("split") => "split",
        _ => "off",
    }
}
pub const CATEGORIES: &[&str] = &[
    "sponsor",
    "selfpromo",
    "interaction",
    "intro",
    "outro",
    "preview",
    "filler",
    "music_offtopic",
];
pub fn clean_categories(codes: &[String]) -> Vec<String> {
    CATEGORIES
        .iter()
        .filter(|c| codes.iter().any(|s| s == **c))
        .map(|s| (*s).into())
        .collect()
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SponsorChoice {
    pub mode: String,
    pub categories: Vec<String>,
}
impl SponsorChoice {
    pub fn validate(&self) -> Result<(), String> {
        if !["remove", "mark"].contains(&self.mode.as_str())
            || self.categories.is_empty()
            || self.categories.len() > CATEGORIES.len()
            || self.categories.iter().enumerate().any(|(index, category)| {
                !CATEGORIES.contains(&category.as_str())
                    || self.categories[..index].contains(category)
            })
        {
            return Err("invalid_sponsor_choice".into());
        }
        Ok(())
    }
    pub fn decode(text: &str) -> Option<Self> {
        let p: Vec<_> = text.split('|').collect();
        if p.len() != 2 || !["remove", "mark"].contains(&p[0]) {
            return None;
        }
        let categories = clean_categories(&p[1].split(',').map(str::to_owned).collect::<Vec<_>>());
        if categories.is_empty() {
            None
        } else {
            Some(Self {
                mode: p[0].into(),
                categories,
            })
        }
    }
    pub fn encode(&self) -> String {
        format!("{}|{}", self.mode, self.categories.join(","))
    }
}
pub fn sponsor_supports(text: &str) -> bool {
    let Some(url) = web_url(text).and_then(|u| url::Url::parse(&u).ok()) else {
        return false;
    };
    let host = url.host_str().unwrap_or("");
    host == "youtu.be"
        || ["youtube.com", "youtube-nocookie.com"]
            .iter()
            .any(|h| host == *h || host.ends_with(&format!(".{h}")))
}
pub fn is_chapter_file(name: &str) -> bool {
    static R: LazyLock<Regex> = LazyLock::new(|| Regex::new(r" - \d{2} ").unwrap());
    R.is_match(name)
}
pub fn chapter_arguments(
    sponsor: Option<&SponsorChoice>,
    chapters: &str,
    dir: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(s) = sponsor {
        let cats = clean_categories(&s.categories);
        if !cats.is_empty() && ["remove", "mark"].contains(&s.mode.as_str()) {
            out.extend([
                if s.mode == "remove" {
                    "--sponsorblock-remove"
                } else {
                    "--sponsorblock-mark"
                }
                .into(),
                cats.join(","),
            ]);
        }
    }
    let embed = chapters == "embed" || sponsor.is_some_and(|s| s.mode == "mark");
    if embed && chapters != "split" {
        out.push("--embed-chapters".into());
    }
    if chapters == "split" {
        out.extend([
            "--split-chapters".into(),
            "-o".into(),
            format!(
                "chapter:{dir}/%(title).50B - %(section_number)02d %(section_title).60B.%(ext)s"
            ),
        ]);
    }
    out
}
