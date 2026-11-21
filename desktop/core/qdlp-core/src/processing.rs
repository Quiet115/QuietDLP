use crate::{
    input::web_url,
    media::{Kind, Quality},
    selection::audio_options,
};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fragment {
    pub url: String,
    pub duration: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Storyboard {
    pub width: u32,
    pub height: u32,
    pub columns: u32,
    pub rows: u32,
    pub fragments: Vec<Fragment>,
}
impl Storyboard {
    pub fn interval(&self) -> f64 {
        let cells = u64::from(self.columns) * u64::from(self.rows);
        if cells == 0 {
            return 0.0;
        }
        self.fragments
            .first()
            .map_or(0.0, |f| f.duration / cells as f64)
    }
    pub fn locate(&self, seconds: f64, duration: u32) -> Option<(usize, u32, u32)> {
        let cells = (self.columns as usize).checked_mul(self.rows as usize)?;
        let step = self.interval();
        if cells == 0
            || self.fragments.is_empty()
            || step <= 0.0
            || !step.is_finite()
            || duration == 0
            || !seconds.is_finite()
        {
            return None;
        }
        let total = self
            .fragments
            .len()
            .checked_mul(cells)?
            .min((duration as f64 / step).ceil() as usize)
            .max(1);
        let index = ((seconds / step).floor().max(0.0) as usize).min(total - 1);
        let local = index % cells;
        Some((
            index / cells,
            local as u32 % self.columns,
            local as u32 / self.columns,
        ))
    }
    pub fn parse(root: &Value) -> Option<Self> {
        root["formats"]
            .as_array()?
            .iter()
            .filter_map(|f| {
                if !f["format_id"].as_str()?.starts_with("sb") {
                    return None;
                }
                let number = |key: &str| {
                    u32::try_from(f[key].as_u64()?)
                        .ok()
                        .filter(|n| *n > 0 && *n <= 10000)
                };
                let fragments = f["fragments"]
                    .as_array()?
                    .iter()
                    .take(10000)
                    .filter_map(|v| {
                        let url = web_url(v["url"].as_str()?)?;
                        if !url.starts_with("https://") {
                            return None;
                        }
                        Some(Fragment {
                            url,
                            duration: v["duration"].as_f64().unwrap_or(0.0),
                        })
                    })
                    .collect::<Vec<_>>();
                let sb = Self {
                    width: number("width")?,
                    height: number("height")?,
                    columns: number("columns")?,
                    rows: number("rows")?,
                    fragments,
                };
                (sb.interval() > 0.0 && sb.interval().is_finite()).then_some(sb)
            })
            .max_by_key(|sb| sb.width)
    }
}
pub fn ffmpeg_duration(line: &str) -> Option<i64> {
    static R: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"Duration:\s*(\d+):(\d{2}):(\d{2}(?:\.\d+)?)").unwrap());
    let m = R.captures(line)?;
    let h: i64 = m[1].parse().ok()?;
    let min: i64 = m[2].parse().ok()?;
    let sec: f64 = m[3].parse().ok()?;
    h.checked_mul(3600)?
        .checked_add(min.checked_mul(60)?)?
        .checked_mul(1000)?
        .checked_add((sec * 1000.0) as i64)
}
pub fn ffmpeg_done(line: &str) -> Option<i64> {
    let text = line.trim().strip_prefix("out_time_us=")?;
    if !text.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    text.parse::<i64>().ok().map(|n| n / 1000)
}
pub fn ffmpeg_percent(done: i64, total: i64) -> i32 {
    if total <= 0 {
        -1
    } else {
        ((i128::from(done) * 100) / i128::from(total)).clamp(0, 99) as i32
    }
}
pub fn ffmpeg_error(lines: &[&str]) -> String {
    static PROGRESS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z_0-9]+=\S*$").unwrap());
    static LINKER: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"^CANNOT LINK EXECUTABLE ".*?":\s*"#).unwrap());
    let line = lines
        .iter()
        .map(|s| s.trim())
        .rfind(|s| !s.is_empty() && !PROGRESS.is_match(s))
        .unwrap_or("ffmpeg failed");
    LINKER
        .replace(line, "Can't start ffmpeg: ")
        .chars()
        .take(200)
        .collect()
}
pub const SLIDESHOW_MAX_IMAGES: usize = 30;
pub const SLIDESHOW_MAX_IMAGE_PIXELS: u32 = 50_000_000;
/// English compatibility labels; application controls use translated resources.
pub const SLIDESHOW_SONG_LENGTHS: &[(u32, &str)] =
    &[(0, "Whole song"), (45, "45 s"), (30, "30 s"), (15, "15 s")];
pub fn slideshow_total_ms(count: usize, seconds: f64) -> Option<i64> {
    if count > SLIDESHOW_MAX_IMAGES || !seconds.is_finite() || !(0.0..=90.0).contains(&seconds) {
        return None;
    }
    Some((count as f64 * seconds * 1000.0) as i64)
}
pub fn seconds_per_image(audio_ms: i64, count: usize, max_seconds: u32) -> f64 {
    if audio_ms <= 0 || count == 0 {
        return 4.0;
    }
    let mut total = (audio_ms as f64 / 1000.0).min(90.0);
    if max_seconds > 0 {
        total = total.min(max_seconds as f64);
    }
    3.0_f64.max(total / count as f64)
}
pub fn cuts_song(audio_ms: i64, video_ms: i64) -> bool {
    i128::from(audio_ms) > i128::from(video_ms) + 500
}
pub fn slideshow_image_input_options() -> Vec<String> {
    [
        "-protocol_whitelist",
        "file,pipe",
        "-format_whitelist",
        "image2",
        "-f",
        "image2",
        "-pattern_type",
        "none",
        "-max_pixels",
    ]
    .into_iter()
    .map(str::to_owned)
    .chain([SLIDESHOW_MAX_IMAGE_PIXELS.to_string()])
    .collect()
}
pub fn slideshow_command(
    images: &[String],
    audio: &str,
    output: &str,
    width: u32,
    height: u32,
    seconds: f64,
    fade: bool,
) -> Result<Vec<String>, String> {
    if images.is_empty()
        || images.len() > SLIDESHOW_MAX_IMAGES
        || !seconds.is_finite()
        || !(0.001..=90.0).contains(&seconds)
        || width < 2
        || height < 2
        || width > 1920
        || height > 1920
        || !width.is_multiple_of(2)
        || !height.is_multiple_of(2)
    {
        return Err("invalid_slideshow".into());
    }
    let mut args = vec!["-hide_banner".into(), "-nostdin".into(), "-y".into()];
    for image in images {
        args.extend(slideshow_image_input_options());
        args.extend([
            "-loop".into(),
            "1".into(),
            "-framerate".into(),
            "25".into(),
            "-t".into(),
            format!("{seconds:.3}"),
            "-i".into(),
            image.clone(),
        ]);
    }
    let fit = format!(
        "scale={width}:{height}:force_original_aspect_ratio=decrease,pad={width}:{height}:(ow-iw)/2:(oh-ih)/2:color=black,setsar=1,format=yuv420p"
    );
    let count = images.len();
    let filter = (0..count)
        .map(|i| format!("[{i}:v]{fit}[v{i}]"))
        .collect::<Vec<_>>()
        .join(";")
        + ";"
        + &(0..count).map(|i| format!("[v{i}]")).collect::<String>()
        + &format!("concat=n={count}:v=1:a=0[v]");
    args.extend([
        "-protocol_whitelist".into(),
        "file,pipe".into(),
        "-format_whitelist".into(),
        crate::local_media::LOCAL_FORMATS.into(),
        "-stream_loop".into(),
        "-1".into(),
        "-i".into(),
        audio.into(),
        "-filter_complex".into(),
        filter,
        "-map".into(),
        "[v]".into(),
        "-map".into(),
        format!("{count}:a:0"),
    ]);
    if fade {
        args.extend([
            "-af".into(),
            format!(
                "afade=t=out:st={:.3}:d=2",
                (count as f64 * seconds - 2.0).max(0.0)
            ),
        ]);
    }
    args.extend(
        [
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "23",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-shortest",
            "-movflags",
            "+faststart",
            "-progress",
            "pipe:1",
            "-nostats",
            output,
        ]
        .into_iter()
        .map(str::to_owned),
    );
    Ok(args)
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvertTarget {
    pub id: String,
    pub label: String,
    pub ext: String,
    pub slow: bool,
    pub lossless: bool,
    pub quality: Quality,
    pub arguments: Vec<String>,
}
impl ConvertTarget {
    pub fn command(&self, input: &str, output: &str) -> Vec<String> {
        let mut args = vec![
            "-hide_banner".into(),
            "-nostdin".into(),
            "-y".into(),
            "-i".into(),
            input.into(),
        ];
        args.extend(self.arguments.clone());
        args.extend([
            "-progress".into(),
            "pipe:1".into(),
            "-nostats".into(),
            output.into(),
        ]);
        args
    }
}
pub fn convert_targets() -> Vec<ConvertTarget> {
    let first = ["-map", "0:v:0", "-map", "0:a:0?"];
    let even = "scale=trunc(iw/2)*2:trunc(ih/2)*2";
    let video = |id: &str, label: &str, ext: &str, slow: bool, args: Vec<String>| ConvertTarget {
        id: id.into(),
        label: label.into(),
        ext: ext.into(),
        slow,
        lossless: false,
        quality: Quality {
            kind: if id == "v-gif" {
                Kind::Photo
            } else {
                Kind::Video
            },
            height: match id {
                "v-720" => 720,
                "v-480" => 480,
                _ => 0,
            },
            ..Quality::default()
        },
        arguments: args,
    };
    let strings = |s: &[&str]| s.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let with_first = |tail: &[&str]| {
        first
            .iter()
            .chain(tail)
            .map(|s| (*s).to_owned())
            .collect::<Vec<_>>()
    };
    let h264 = |crf: &str, filter: &str| {
        with_first(&[
            "-vf",
            filter,
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            crf,
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "160k",
            "-movflags",
            "+faststart",
        ])
    };
    let mut out = vec![
        video("v-mkv", "MKV", "mkv", false, with_first(&["-c", "copy"])),
        video(
            "v-mp4-copy",
            "MP4",
            "mp4",
            false,
            with_first(&["-c", "copy", "-movflags", "+faststart"]),
        ),
        video("v-mp4", "MP4 H.264", "mp4", true, h264("23", even)),
        video(
            "v-webm",
            "WebM VP9",
            "webm",
            true,
            with_first(&[
                "-c:v",
                "libvpx-vp9",
                "-b:v",
                "0",
                "-crf",
                "33",
                "-row-mt",
                "1",
                "-cpu-used",
                "4",
                "-c:a",
                "libopus",
                "-b:a",
                "128k",
            ]),
        ),
        video(
            "v-720",
            "720p",
            "mp4",
            true,
            h264("26", &format!("scale=-2:min(720\\,ih),{even}")),
        ),
        video(
            "v-480",
            "480p",
            "mp4",
            true,
            h264("28", &format!("scale=-2:min(480\\,ih),{even}")),
        ),
        video(
            "v-gif",
            "GIF",
            "gif",
            true,
            strings(&[
                "-map",
                "0:v:0",
                "-t",
                "15",
                "-an",
                "-loop",
                "0",
                "-vf",
                r"fps=12,scale=min(480\,iw):-1:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse",
            ]),
        ),
    ];
    for o in audio_options().into_iter().filter(|o| o.format != "best") {
        let (codec, bitrate) = match o.format {
            "flac" => ("flac", None),
            "alac" => ("alac", None),
            "wav" => ("pcm_s16le", None),
            "m4a" => ("aac", Some(256)),
            "mp3" => ("libmp3lame", Some(o.bitrate)),
            "opus" => ("libopus", Some(o.bitrate)),
            _ => unreachable!(),
        };
        let id = format!(
            "a-{}{}",
            o.format,
            if o.bitrate > 0 {
                format!("-{}", o.bitrate)
            } else {
                String::new()
            }
        );
        let label = format!(
            "{}{}",
            if o.format == "opus" {
                "Opus".into()
            } else {
                o.format.to_uppercase()
            },
            if o.bitrate > 0 {
                format!(" {}k", o.bitrate)
            } else {
                String::new()
            }
        );
        let mut arguments = strings(&["-vn", "-map", "0:a:0", "-map_metadata", "0", "-c:a", codec]);
        if let Some(rate) = bitrate {
            arguments.extend(["-b:a".into(), format!("{rate}k")]);
        }
        out.push(ConvertTarget {
            id,
            label,
            ext: if o.format == "alac" { "m4a" } else { o.format }.into(),
            slow: false,
            lossless: o.tier == "lossless",
            quality: Quality {
                kind: Kind::Audio,
                audio_format: o.format.into(),
                audio_bitrate: o.bitrate,
                ..Quality::default()
            },
            arguments,
        });
    }
    out
}
pub fn is_audio_mime(mime: Option<&str>) -> bool {
    mime.is_some_and(|value| value.starts_with("audio/"))
}
pub fn is_video_mime(mime: Option<&str>) -> bool {
    mime.is_some_and(|value| value.starts_with("video/"))
}
pub fn can_convert(mime: Option<&str>) -> bool {
    is_audio_mime(mime) || is_video_mime(mime)
}
pub fn is_lossless_source(mime: Option<&str>) -> bool {
    mime.is_some_and(|m| {
        matches!(
            m.to_ascii_lowercase().as_str(),
            "audio/flac"
                | "audio/x-flac"
                | "audio/wav"
                | "audio/x-wav"
                | "audio/wave"
                | "audio/vnd.wave"
        )
    })
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversionWarning {
    Slow,
    BiggerWithoutImprovement,
    LossyGeneration,
}
pub fn conversion_warning(target: &ConvertTarget, mime: Option<&str>) -> Option<ConversionWarning> {
    conversion_warning_for_encoding(target, is_lossless_source(mime))
}
/// Use the probed codec on desktop; a container extension does not identify its encoding.
pub fn conversion_warning_for_encoding(
    target: &ConvertTarget,
    source_lossless: bool,
) -> Option<ConversionWarning> {
    if target.slow {
        return Some(ConversionWarning::Slow);
    }
    if target.quality.kind != Kind::Audio || source_lossless {
        return None;
    }
    Some(if target.lossless {
        ConversionWarning::BiggerWithoutImprovement
    } else {
        ConversionWarning::LossyGeneration
    })
}
#[derive(Debug, Clone, Serialize)]
pub struct ConvertSection {
    pub key: String,
    pub audio_only: bool,
    pub targets: Vec<ConvertTarget>,
}
pub fn conversion_sections(mime: Option<&str>) -> Vec<ConvertSection> {
    if !can_convert(mime) {
        return vec![];
    }
    let video = mime.is_some_and(|m| m.starts_with("video/"));
    let targets = convert_targets();
    let mut sections = Vec::new();
    if video {
        for (key, ids) in [
            ("keep_quality", vec!["v-mkv", "v-mp4-copy"]),
            ("reencode", vec!["v-mp4", "v-webm"]),
            ("smaller", vec!["v-720", "v-480"]),
            ("animated", vec!["v-gif"]),
        ] {
            sections.push(ConvertSection {
                key: key.into(),
                audio_only: false,
                targets: targets
                    .iter()
                    .filter(|t| ids.contains(&t.id.as_str()))
                    .cloned()
                    .collect(),
            });
        }
    }
    for tier in ["lossless", "high", "standard", "small"] {
        let group = targets
            .iter()
            .filter(|t| {
                t.quality.kind == Kind::Audio
                    && crate::selection::audio_find(
                        Some(&t.quality.audio_format),
                        t.quality.audio_bitrate,
                    )
                    .tier
                        == tier
            })
            .cloned()
            .collect::<Vec<_>>();
        if !group.is_empty() {
            sections.push(ConvertSection {
                key: tier.into(),
                audio_only: video,
                targets: group,
            });
        }
    }
    sections
}
fn safe_title(title: &str) -> String {
    let clean: String = title
        .chars()
        .map(|c| {
            if c.is_control() || "\\/:*?\"<>|".contains(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean: String = clean
        .trim()
        .trim_end_matches('.')
        .trim()
        .chars()
        .take(100)
        .collect();
    if clean.trim().is_empty() {
        "Converted".into()
    } else {
        clean.trim().into()
    }
}
pub fn conversion_name(title: &str, target: &ConvertTarget) -> String {
    crate::names::windows_name(&format!(
        "{} ({}).{}",
        safe_title(title),
        target.label,
        target.ext
    ))
}
pub fn slideshow_name(title: &str) -> String {
    static R: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*\(\+\d+ more\)\s*$").unwrap());
    format!("{} (video).mp4", safe_title(&R.replace(title, "")))
}
