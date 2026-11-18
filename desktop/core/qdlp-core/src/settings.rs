//! Validated application settings. Unknown stored fields survive round trips;
//! commands may update only the currently supported keys.
use crate::media::{Kind, Quality};
use serde::{Deserialize, Deserializer, Serialize, de::Error};
use serde_json::{Map, Value, json};
#[derive(Clone, Serialize)]
#[serde(transparent)]
pub struct Settings(Map<String, Value>);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidSettings;
impl std::fmt::Display for InvalidSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("invalid_settings")
    }
}
impl std::error::Error for InvalidSettings {}
fn defaults() -> Map<String, Value> {
    json!({"mode":"best_video","language":"en","palette":"obsidian","follow_system_mode":false,"palette_dark":"obsidian","palette_light":"paper","max_parallel":3,"win_metered":true,"app_update_check":true,"advanced":false,"remember_last":false,"last_kind":"VIDEO","last_height":0,"last_audio_format":"m4a","last_audio_bitrate":0}).as_object().expect("constant settings object").clone()
}
fn valid(key: &str, value: &Value) -> bool {
    match key {
        "mode" => value
            .as_str()
            .is_some_and(|mode| crate::selection::mode_quality(mode).is_some()),
        "language" => value.as_str().is_some_and(|v| matches!(v, "en" | "es")),
        "palette" | "palette_dark" | "palette_light" => value.as_str().is_some_and(|v| {
            matches!(
                v,
                "obsidian" | "midnight" | "sunset" | "neon" | "paper" | "sky"
            )
        }),
        "max_parallel" => value.as_u64().is_some_and(|n| (1..=8).contains(&n)),
        "last_kind" => value
            .as_str()
            .is_some_and(|v| matches!(v, "VIDEO" | "AUDIO")),
        "last_height" => value.as_u64().is_some_and(|v| v <= 16384),
        "last_audio_format" => value.as_str().is_some_and(|v| {
            matches!(v, "best" | "m4a" | "mp3" | "opus" | "flac" | "alac" | "wav")
        }),
        "last_audio_bitrate" => value.as_u64().is_some_and(|v| u32::try_from(v).is_ok()),
        "advanced" | "follow_system_mode" | "win_metered" | "app_update_check"
        | "remember_last" => value.is_boolean(),
        _ => false,
    }
}
impl Default for Settings {
    fn default() -> Self {
        Self(defaults())
    }
}
impl Settings {
    pub fn last_quality(&self) -> Option<Quality> {
        if self.0["remember_last"] != true {
            return None;
        }
        Some(Quality {
            kind: if self.0["last_kind"] == "AUDIO" {
                Kind::Audio
            } else {
                Kind::Video
            },
            height: self.0["last_height"].as_u64().expect("validated height") as u32,
            audio_format: self.0["last_audio_format"]
                .as_str()
                .expect("validated audio format")
                .into(),
            audio_bitrate: self.0["last_audio_bitrate"]
                .as_u64()
                .expect("validated bitrate") as u32,
        })
    }
    pub fn remember_quality(&self, quality: &Quality) -> Result<Option<Self>, InvalidSettings> {
        if self.0["remember_last"] != true {
            return Ok(None);
        }
        quality.arguments().map_err(|_| InvalidSettings)?;
        self.updated(&json!({"last_kind":if quality.kind==Kind::Audio {"AUDIO"} else {"VIDEO"},"last_height":quality.height,"last_audio_format":quality.audio_format,"last_audio_bitrate":quality.audio_bitrate})).map(Some)
    }
    fn from_value(value: Value) -> Result<Self, InvalidSettings> {
        let Value::Object(mut values) = value else {
            return Err(InvalidSettings);
        };
        for (key, default) in defaults() {
            let value = values.entry(key.clone()).or_insert(default);
            if !valid(&key, value) {
                return Err(InvalidSettings);
            }
        }
        Ok(Self(values))
    }
    pub fn updated(&self, changes: &Value) -> Result<Self, InvalidSettings> {
        let changes = changes.as_object().ok_or(InvalidSettings)?;
        if changes.iter().any(|(key, value)| !valid(key, value)) {
            return Err(InvalidSettings);
        }
        let mut next = self.0.clone();
        next.extend(changes.clone());
        Ok(Self(next))
    }
    pub fn max_parallel(&self) -> usize {
        self.0["max_parallel"]
            .as_u64()
            .expect("validated parallel limit") as usize
    }
    pub fn values(&self) -> &Map<String, Value> {
        &self.0
    }
}
impl<'de> Deserialize<'de> for Settings {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        Self::from_value(value).map_err(|_| D::Error::custom("invalid_settings"))
    }
}
