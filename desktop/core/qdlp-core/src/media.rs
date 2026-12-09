use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Video,
    Audio,
    Photo,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Quality {
    pub kind: Kind,
    pub height: u32,
    pub audio_format: String,
    pub audio_bitrate: u32,
}
impl Default for Quality {
    fn default() -> Self {
        Self {
            kind: Kind::Video,
            height: 0,
            audio_format: "m4a".into(),
            audio_bitrate: 0,
        }
    }
}
impl Quality {
    /// English compatibility text for legacy data. The UI uses its language resources.
    pub fn label(&self) -> String {
        match self.kind {
            Kind::Photo => "Photos".into(),
            Kind::Video => {
                if self.height == 0 {
                    "Video (best quality)".into()
                } else {
                    format!("Video {}p", self.height)
                }
            }
            Kind::Audio => {
                if self.audio_format == "best" {
                    "Audio (original)".into()
                } else {
                    format!(
                        "Audio {}{}",
                        self.audio_format.to_uppercase(),
                        if self.audio_bitrate > 0 {
                            format!(" {}k", self.audio_bitrate)
                        } else {
                            String::new()
                        }
                    )
                }
            }
        }
    }
    pub fn arguments(&self) -> Result<Vec<String>, String> {
        self.download_arguments("")
    }

    /// Private sessions use only direct HTTPS media handled by the engine itself.
    pub fn direct_https_arguments(&self) -> Result<Vec<String>, String> {
        self.download_arguments("[protocol=https]")
    }

    fn download_arguments(&self, protocol: &str) -> Result<Vec<String>, String> {
        let mut args: Vec<String> = Vec::new();
        if self.kind == Kind::Photo {
            return Err("photo_engine_required".into());
        }
        if self.kind == Kind::Audio {
            if !["best", "m4a", "mp3", "opus", "flac", "alac", "wav"]
                .contains(&self.audio_format.as_str())
            {
                return Err("invalid_audio_format".into());
            }
            args.extend([
                "-f".into(),
                if self.audio_format == "m4a" {
                    format!("ba[ext=m4a]{protocol}/ba{protocol}/b{protocol}")
                } else {
                    format!("ba{protocol}/b{protocol}")
                },
                "-x".into(),
                "--audio-format".into(),
                self.audio_format.clone(),
                "--audio-quality".into(),
                if self.audio_bitrate == 0 {
                    "0".into()
                } else {
                    format!("{}K", self.audio_bitrate)
                },
                "--embed-metadata".into(),
            ]);
            if self.audio_format == "alac" {
                // The pinned engine drops its ALAC encoder option while applying audio quality.
                // Scope the fixed override to extraction, leaving later metadata copies untouched.
                args.extend([
                    "--postprocessor-args".into(),
                    "ExtractAudio+ffmpeg_o:-c:a alac".into(),
                ]);
            }
        } else {
            if self.height > 16384 {
                return Err("invalid_video_height".into());
            }
            let resolution = if self.height > 0 {
                format!("res:{}", self.height)
            } else {
                "res".into()
            };
            args.extend([
                "-f".into(),
                format!("bv*[format_note!*=?watermarked]{protocol}+ba{protocol}/b[format_note!*=?watermarked]{protocol}/bv*{protocol}+ba{protocol}/b{protocol}"),
                "-S".into(),
                format!("{resolution},vcodec:h264,acodec:m4a"),
                "--merge-output-format".into(),
                "mp4".into(),
            ]);
        }
        Ok(args)
    }
}

pub fn resolution_name(height: u32) -> String {
    format!(
        "{height}p{}",
        match height {
            4320 => " · 8K",
            2160 => " · 4K",
            1440 => " · 2K",
            1080 => " · Full HD",
            720 => " · HD",
            _ => "",
        }
    )
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrimRange {
    pub start: i32,
    pub end: i32,
}
impl TrimRange {
    pub fn length(&self) -> Option<i32> {
        (self.start >= 0 && self.end > self.start).then(|| self.end - self.start)
    }
    pub fn arguments(&self) -> Result<Vec<String>, String> {
        self.length().ok_or("invalid_trim_range")?;
        Ok(vec![
            "--download-sections".into(),
            self.section(),
            "--force-keyframes-at-cuts".into(),
        ])
    }
    pub fn from_times(start: &str, end: &str, duration: i32) -> Result<Option<Self>, String> {
        let start = Self::parse_time(start).ok_or("invalid_trim_range")?;
        let end = Self::parse_time(end).ok_or("invalid_trim_range")?;
        if duration <= 0 || start >= end || end > duration {
            return Err("invalid_trim_range".into());
        }
        Ok(Self::choose(start, end, duration))
    }
    pub fn decode(text: &str) -> Option<Self> {
        let (a, b) = text.split_once('-')?;
        let start = a.parse::<i32>().ok()?;
        let end = b.parse::<i32>().ok()?;
        (start >= 0 && end > start).then_some(Self { start, end })
    }
    pub fn encode(&self) -> String {
        format!("{}-{}", self.start, self.end)
    }
    pub fn file_label(&self) -> String {
        fn part(sec: i32) -> String {
            if sec >= 3600 {
                format!("{}h{:02}m{:02}s", sec / 3600, sec % 3600 / 60, sec % 60)
            } else {
                format!("{}m{:02}s", sec / 60, sec % 60)
            }
        }
        format!(" ({}-{})", part(self.start), part(self.end))
    }
    pub fn parse_time(text: &str) -> Option<i32> {
        let parts: Vec<&str> = text.trim().split(':').collect();
        if !(1..=3).contains(&parts.len())
            || parts
                .iter()
                .any(|p| p.is_empty() || p.len() > 6 || !p.bytes().all(|c| c.is_ascii_digit()))
        {
            return None;
        }
        let mut total = 0_i64;
        for (i, part) in parts.iter().enumerate() {
            let n: i64 = part.parse().ok()?;
            if i > 0 && n > 59 {
                return None;
            }
            total = total.checked_mul(60)?.checked_add(n)?;
        }
        i32::try_from(total).ok()
    }
    pub fn choose(start: i32, end: i32, duration: i32) -> Option<Self> {
        if duration <= 0
            || start < 0
            || end > duration
            || end <= start
            || (start == 0 && end == duration)
        {
            None
        } else {
            Some(Self { start, end })
        }
    }
    pub fn section(&self) -> String {
        format!("*{}-{}", self.start, self.end)
    }
    pub fn format_time(seconds: i32) -> String {
        let seconds = seconds.max(0);
        if seconds >= 3600 {
            format!(
                "{}:{:02}:{:02}",
                seconds / 3600,
                seconds % 3600 / 60,
                seconds % 60
            )
        } else {
            format!("{}:{:02}", seconds / 60, seconds % 60)
        }
    }
}

pub fn media_probe(text: &str) -> Option<serde_json::Value> {
    media_probe_with_names(text, |_| None)
}
pub fn media_probe_with_names(
    text: &str,
    name: impl Fn(&str) -> Option<String>,
) -> Option<serde_json::Value> {
    let root: serde_json::Value = serde_json::from_str(text).ok().or_else(|| {
        text.lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .find(|v: &serde_json::Value| v.is_object())
    })?;
    root.as_object()?;
    let mut heights: Vec<u64> = root["formats"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|format| format["vcodec"].as_str().is_some_and(|c| c != "none"))
        .filter_map(|f| {
            let height = f["height"].as_u64()?;
            let width = f["width"].as_u64().filter(|w| *w > 0).unwrap_or(height);
            Some(height.min(width))
        })
        .filter(|h| *h >= 144)
        .collect();
    heights.sort_unstable_by(|a, b| b.cmp(a));
    heights.dedup();
    let title = root["title"]
        .as_str()
        .filter(|v| !v.trim().is_empty())
        .or_else(|| root["fulltitle"].as_str().filter(|v| !v.trim().is_empty()));
    Some(
        serde_json::json!({"title":title,"thumbnail":root["thumbnail"].as_str().and_then(crate::input::web_url),"duration":root["duration"].as_f64().unwrap_or(0.0).clamp(0.0,i32::MAX as f64)as i32,"heights":heights,"uploader":root["uploader"],"subtitles":crate::options::subtitle_tracks_with_names(&root,name),"storyboard":crate::processing::Storyboard::parse(&root),"chapterCount":root["chapters"].as_array().map_or(0,Vec::len)}),
    )
}

pub fn slideshow_canvas(width: u32, height: u32) -> (u32, u32) {
    if width == 0 || height == 0 {
        return (1080, 1080);
    }
    let scale = 1_f64
        .min(1080.0 / width.min(height) as f64)
        .min(1920.0 / width.max(height) as f64);
    let even = |v: f64| (((v * scale).round() as u32 / 2) * 2).max(2);
    (even(width as f64), even(height as f64))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trim_kotlin_cases_and_overflow_regression() {
        for (input, expected) in [
            ("90", 90),
            ("1:30", 90),
            (" 01:30 ", 90),
            ("1:02:03", 3723),
            ("596523:14:07", i32::MAX),
        ] {
            assert_eq!(TrimRange::parse_time(input), Some(expected));
        }
        for input in ["", "1:60", "1::3", "-5", "999999:59:59", "596523:14:08"] {
            assert_eq!(TrimRange::parse_time(input), None);
        }
        assert_eq!(TrimRange::choose(30, 40, 200).unwrap().section(), "*30-40");
        assert_eq!(TrimRange::choose(0, 200, 200), None);
        assert_eq!(TrimRange::format_time(3725), "1:02:05");
    }
    #[test]
    fn audio_quality_is_a_validated_argument_array() {
        let quality = Quality {
            kind: Kind::Audio,
            audio_format: "mp3".into(),
            audio_bitrate: 192,
            ..Quality::default()
        };
        assert!(quality.arguments().unwrap().contains(&"192K".into()));
        assert!(
            Quality {
                audio_format: "--exec".into(),
                ..quality
            }
            .arguments()
            .is_err()
        );
    }
    #[test]
    fn rotated_formats_use_short_side_and_unique_heights() {
        let missing_width =
            media_probe(r#"{"title":"x","formats":[{"vcodec":"h264","width":0,"height":720}]}"#)
                .unwrap();
        assert_eq!(missing_width["heights"], serde_json::json!([720]));
        let probe = media_probe(r#"{"title":"x","formats":[{"vcodec":"h264","width":1080,"height":1920},{"vcodec":"h264","width":1920,"height":1080},{"vcodec":"none","height":2000}]}"#).unwrap();
        assert_eq!(probe["heights"], serde_json::json!([1080]));
        assert_eq!(slideshow_canvas(1920, 1080), (1920, 1080));
        assert_eq!(slideshow_canvas(4000, 2000), (1920, 960));
    }
    #[test]
    fn video_selection_uses_short_side_sorting_like_android_not_a_landscape_filter() {
        let args = Quality {
            height: 720,
            ..Quality::default()
        }
        .arguments()
        .unwrap();
        assert!(args.contains(&"res:720,vcodec:h264,acodec:m4a".into()));
        assert!(!args.iter().any(|s| s.contains("[height<=")));
        assert!(
            Quality {
                height: u32::MAX,
                ..Quality::default()
            }
            .arguments()
            .is_err()
        );
        let probe=media_probe(r#"{"title":null,"fulltitle":"Full","duration":123.4,"subtitles":{"en":[{}]},"chapters":[{},{}]}"#).unwrap();
        assert_eq!(probe["title"], "Full");
        assert_eq!(probe["duration"], 123);
        assert_eq!(probe["subtitles"][0]["code"], "en");
        assert_eq!(probe["chapterCount"], 2);
    }
}
