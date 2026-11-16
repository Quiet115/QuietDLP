//! Local containers accepted without playlist or network demuxers.
use crate::media::Kind;
use serde::Serialize;
use serde_json::Value;

pub const LOCAL_FORMATS: &str =
    "mov,mp4,m4a,3gp,3g2,mj2,matroska,webm,avi,flv,mp3,flac,wav,aac,ogg,mpeg,mpegts,aiff,ape,wv";

#[derive(Debug, Clone, Serialize)]
pub struct LocalMediaInfo {
    pub kind: Kind,
    pub duration_ms: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub has_audio: bool,
    pub audio_codec: Option<String>,
    pub title: Option<String>,
}
impl LocalMediaInfo {
    pub fn parse(root: &Value) -> Option<Self> {
        let format = root["format"]["format_name"].as_str()?;
        if !format
            .split(',')
            .any(|name| LOCAL_FORMATS.split(',').any(|allowed| allowed == name))
        {
            return None;
        }
        let streams = root["streams"].as_array()?;
        let video = streams.iter().find(|stream| {
            stream["codec_type"] == "video"
                && stream["disposition"]["attached_pic"].as_u64().unwrap_or(0) == 0
        });
        let audio = streams
            .iter()
            .find(|stream| stream["codec_type"] == "audio");
        let kind = if video.is_some() {
            Kind::Video
        } else if audio.is_some() {
            Kind::Audio
        } else {
            return None;
        };
        let duration = &root["format"]["duration"];
        let seconds = duration
            .as_str()
            .and_then(|v| v.parse::<f64>().ok())
            .or_else(|| duration.as_f64());
        let duration_ms = seconds
            .filter(|v| v.is_finite() && *v >= 0.0 && *v * 1000.0 < u64::MAX as f64)
            .map(|v| (v * 1000.0).round() as u64);
        let dimension = |key: &str| {
            video
                .and_then(|v| u32::try_from(v[key].as_u64()?).ok())
                .filter(|v| *v > 0)
        };
        Some(Self {
            kind,
            duration_ms,
            width: dimension("width"),
            height: dimension("height"),
            has_audio: audio.is_some(),
            audio_codec: audio
                .and_then(|v| v["codec_name"].as_str())
                .map(str::to_owned),
            title: root["format"]["tags"]["title"]
                .as_str()
                .map(|v| v.chars().take(1000).collect()),
        })
    }
    /// Describes this encoding, without claiming the recording was originally lossless.
    pub fn lossless_encoding(&self) -> bool {
        self.audio_codec.as_deref().is_some_and(|codec| {
            matches!(codec, "flac" | "alac" | "ape" | "wavpack") || codec.starts_with("pcm_")
        })
    }
}
