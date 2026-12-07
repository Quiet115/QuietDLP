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
    json!({"sponsor_mode":"off","sponsor_cats":"sponsor,selfpromo,interaction","name_template":"{title}","win_proxy":"","win_speed_kib":0,"cover_audio":true,"cover_video":false,"music_names":true,"site_rules":"[]","mode":"best_video","language":"en","palette":"obsidian","follow_system_mode":false,"palette_dark":"obsidian","palette_light":"paper","win_close_action":"tray","win_tray":false,"win_tray_confirmed":false,"win_taskbar_progress":false,"win_keep_awake":true,"max_parallel":3,"win_metered":true,"app_update_check":true,"auto_update":true,"advanced":false,"remember_last":false,"last_kind":"VIDEO","last_height":0,"last_audio_format":"m4a","last_audio_bitrate":0,"remember_subtitles":false,"last_subtitles":null}).as_object().expect("constant settings object").clone()
}
fn valid(key: &str, value: &Value) -> bool {
    match key {
        "sponsor_mode" => value
            .as_str()
            .is_some_and(|mode| matches!(mode, "off" | "remove" | "mark")),
        "sponsor_cats" => value.as_str().is_some_and(|text| {
            !text.is_empty()
                && text.len() <= 128
                && crate::options::clean_categories(
                    &text.split(',').map(str::to_owned).collect::<Vec<_>>(),
                )
                .join(",")
                    == text
        }),
        "name_template" => value
            .as_str()
            .is_some_and(|text| text == crate::names::sanitize_template(text)),
        "win_proxy" => value
            .as_str()
            .is_some_and(|s| s.is_empty() || crate::input::proxy_url(s).is_some()),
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
        "win_speed_kib" => value.as_u64().is_some_and(|n| n <= 1_048_576),
        "win_close_action" => value
            .as_str()
            .is_some_and(|action| matches!(action, "tray" | "exit" | "minimize")),
        "last_kind" => value
            .as_str()
            .is_some_and(|v| matches!(v, "VIDEO" | "AUDIO")),
        "last_height" => value.as_u64().is_some_and(|v| v <= 16384),
        "last_audio_format" => value.as_str().is_some_and(|v| {
            matches!(v, "best" | "m4a" | "mp3" | "opus" | "flac" | "alac" | "wav")
        }),
        "last_audio_bitrate" => value.as_u64().is_some_and(|v| u32::try_from(v).is_ok()),
        "last_subtitles" => {
            value.is_null()
                || serde_json::from_value::<crate::options::SubtitleChoice>(value.clone())
                    .ok()
                    .is_some_and(|choice| {
                        !choice.include_auto
                            && json!(choice) == *value
                            && crate::options::DownloadOptions {
                                subtitles: Some(choice),
                                ..Default::default()
                            }
                            .arguments(&Quality::default())
                            .is_ok()
                    })
        }
        "advanced"
        | "follow_system_mode"
        | "win_tray"
        | "win_tray_confirmed"
        | "win_taskbar_progress"
        | "win_keep_awake"
        | "win_metered"
        | "app_update_check"
        | "auto_update"
        | "remember_last"
        | "remember_subtitles"
        | "cover_audio"
        | "cover_video"
        | "music_names" => value.is_boolean(),
        _ => false,
    }
}

fn valid_with_palettes(key: &str, value: &Value, settings: &Map<String, Value>) -> bool {
    valid(key, value)
        || (matches!(key, "palette" | "palette_dark" | "palette_light")
            && value.as_str().is_some_and(|id| {
                custom_desktop_palettes(settings)
                    .into_iter()
                    .any(|palette| palette.id == id && palette.fits(key))
            }))
}

fn validate_values<'a>(
    keys: impl IntoIterator<Item = &'a String>,
    values: &mut Map<String, Value>,
) -> Result<(), InvalidSettings> {
    for key in keys {
        if key == "site_rules" {
            let text = values[key].as_str().ok_or(InvalidSettings)?;
            let rules = crate::rules::checked_rules(text).map_err(|_| InvalidSettings)?;
            values.insert(key.clone(), crate::selection::encode_rules(&rules).into());
        } else if !valid_with_palettes(key, &values[key], values) {
            return Err(InvalidSettings);
        }
    }
    Ok(())
}

fn custom_desktop_palettes(settings: &Map<String, Value>) -> Vec<crate::palettes::DesktopPalette> {
    settings
        .get("custom_palettes")
        .and_then(Value::as_str)
        .and_then(|text| crate::palettes::decode_custom(text).ok())
        .map(|decoded| {
            decoded
                .palettes
                .iter()
                .filter_map(|palette| palette.desktop())
                .collect()
        })
        .unwrap_or_default()
}
impl Default for Settings {
    fn default() -> Self {
        Self(defaults())
    }
}
impl Settings {
    /// Capture optional third-party segment processing only for an eligible link.
    pub fn processing_for_link(
        &self,
        quality: &Quality,
        provided: Option<crate::options::DownloadOptions>,
        address: &str,
    ) -> crate::options::DownloadOptions {
        let mut processing = self.processing_for_download(quality, provided);
        if processing.sponsor.is_none()
            && self.0["advanced"] == true
            && quality.kind != Kind::Photo
            && crate::options::sponsor_supports(address)
        {
            let mode = self.0["sponsor_mode"]
                .as_str()
                .expect("validated sponsor mode");
            if mode == "remove" || (mode == "mark" && quality.kind == Kind::Video) {
                processing.sponsor = crate::options::SponsorChoice::decode(&format!(
                    "{mode}|{}",
                    self.0["sponsor_cats"]
                        .as_str()
                        .expect("validated sponsor categories")
                ));
            }
        }
        processing
    }
    pub fn proxy(&self) -> Option<String> {
        self.0["win_proxy"]
            .as_str()
            .filter(|s| !s.is_empty())
            .and_then(crate::input::proxy_url)
    }
    pub fn photos_enabled(&self) -> bool {
        self.0
            .get("photos_enabled")
            .and_then(Value::as_bool)
            .unwrap_or(true)
    }
    /// Capture the current transfer policy while preserving explicit per-job processing choices.
    pub fn processing_for_download(
        &self,
        quality: &Quality,
        provided: Option<crate::options::DownloadOptions>,
    ) -> crate::options::DownloadOptions {
        let mut processing = provided.unwrap_or_else(|| self.processing_defaults(quality));
        if processing.filename.is_none() {
            processing.filename = self.global_filename(quality, processing.music_tags);
        }
        processing.speed_kib = self.0["win_speed_kib"].as_u64().expect("validated speed") as u32;
        processing.proxy = self.proxy();
        processing
    }
    pub fn processing_defaults(&self, quality: &Quality) -> crate::options::DownloadOptions {
        let music_tags = quality.kind == Kind::Audio && self.0["music_names"] == true;
        crate::options::DownloadOptions {
            cover: match quality.kind {
                Kind::Audio => self.0["cover_audio"] == true && quality.audio_format != "wav",
                Kind::Video => self.0["cover_video"] == true,
                Kind::Photo => false,
            },
            music_tags,
            filename: self.global_filename(quality, music_tags),
            speed_kib: self.0["win_speed_kib"].as_u64().expect("validated speed") as u32,
            proxy: self.proxy(),
            ..Default::default()
        }
    }
    fn global_filename(&self, quality: &Quality, music_tags: bool) -> Option<String> {
        (self.0["advanced"] == true && !music_tags && quality.kind != Kind::Photo).then(|| {
            self.0["name_template"]
                .as_str()
                .expect("validated filename template")
                .to_owned()
        })
    }
    pub fn site_rules(&self) -> Vec<crate::selection::SiteRule> {
        crate::rules::checked_rules(
            self.0["site_rules"]
                .as_str()
                .expect("validated rules string"),
        )
        .expect("validated site rules")
    }
    pub fn with_site_rule(&self, host: &str, mode: &str) -> Result<Self, crate::rules::RuleError> {
        use crate::{
            rules::{RuleError, canonical_host},
            selection::{SiteRule, encode_rules, mode_quality, upsert_rule},
        };
        let host = canonical_host(host)?;
        let quality = mode_quality(mode).flatten().ok_or(RuleError::Invalid)?;
        let mut rules = self.site_rules();
        if rules.len() == 50 && !rules.iter().any(|rule| rule.host == host) {
            return Err(RuleError::Limit);
        }
        upsert_rule(&mut rules, SiteRule { host, quality });
        self.updated(&json!({"site_rules":encode_rules(&rules)}))
            .map_err(|_| RuleError::Invalid)
    }
    pub fn without_site_rule(&self, host: &str) -> Result<Self, crate::rules::RuleError> {
        let host = crate::rules::canonical_host(host)?;
        let mut rules = self.site_rules();
        crate::selection::remove_rule(&mut rules, &host);
        self.updated(&json!({"site_rules":crate::selection::encode_rules(&rules)}))
            .map_err(|_| crate::rules::RuleError::Invalid)
    }
    pub fn quality_for_link(&self, address: &str) -> Quality {
        let rules = self.site_rules();
        let rule = crate::input::web_url(address).and_then(|url| {
            crate::selection::match_rule(&rules, &url).map(|rule| rule.quality.clone())
        });
        rule.or_else(|| self.last_quality())
            .or_else(|| {
                crate::selection::mode_quality(self.0["mode"].as_str().expect("validated mode"))
                    .flatten()
            })
            .unwrap_or_default()
    }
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
    pub fn remember_subtitles(
        &self,
        choice: &crate::options::SubtitleChoice,
    ) -> Result<Option<Self>, InvalidSettings> {
        if self.0["remember_subtitles"] != true {
            return Ok(None);
        }
        let remembered = crate::options::SubtitleChoice {
            include_auto: false,
            ..choice.clone()
        };
        let values = json!({"last_subtitles": remembered});
        if values["last_subtitles"] == self.0["last_subtitles"] {
            return Ok(None);
        }
        self.updated(&values).map(Some)
    }
    pub(crate) fn from_value(value: Value) -> Result<Self, InvalidSettings> {
        let Value::Object(mut values) = value else {
            return Err(InvalidSettings);
        };
        let defaults = defaults();
        for (key, value) in &defaults {
            values.entry(key.clone()).or_insert_with(|| value.clone());
        }
        validate_values(defaults.keys(), &mut values)?;
        Ok(Self(values))
    }
    pub fn updated(&self, changes: &Value) -> Result<Self, InvalidSettings> {
        let changes = changes.as_object().ok_or(InvalidSettings)?;
        let mut next = self.0.clone();
        next.extend(changes.clone());
        validate_values(changes.keys(), &mut next)?;
        Ok(Self(next))
    }
    pub fn custom_desktop_palettes(&self) -> Vec<crate::palettes::DesktopPalette> {
        custom_desktop_palettes(&self.0)
    }
    pub fn editable_palettes(&self) -> Vec<crate::palettes::Palette> {
        self.0
            .get("custom_palettes")
            .and_then(Value::as_str)
            .and_then(|text| crate::palettes::decode_custom(text).ok())
            .map(|decoded| decoded.palettes)
            .unwrap_or_default()
    }
    pub fn edit_desktop_palette(
        &self,
        edit: &crate::palettes::DesktopPaletteChange,
    ) -> Result<Self, crate::palettes::DesktopPaletteEditError> {
        let raw = match self.0.get("custom_palettes") {
            Some(value) => value
                .as_str()
                .ok_or(crate::palettes::DesktopPaletteEditError::Invalid)?,
            None => "[]",
        };
        let updated = edit.apply(raw)?;
        let mut next = self.0.clone();
        next.insert("custom_palettes".into(), updated.json.into());
        for (key, fallback, active) in [
            ("palette", "obsidian", updated.dark.is_some()),
            ("palette_dark", "obsidian", updated.dark == Some(true)),
            ("palette_light", "paper", updated.dark == Some(false)),
        ] {
            if active && (key == "palette" || self.0["follow_system_mode"] == true) {
                next.insert(key.into(), updated.id.clone().into());
            } else if !active && self.0[key] == updated.id {
                next.insert(key.into(), fallback.into());
            }
        }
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
