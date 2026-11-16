//! Portable history references are descriptive data. File operations require the engine's
//! independently recorded OwnedOutput identity; these strings never grant file access.
use crate::{
    media::{Kind, Quality, TrimRange},
    options::{SponsorChoice, SubtitleChoice},
    selection::{duplicate_key, normalize_host},
};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
pub const MAX_ITEMS: usize = 3000;
const MAX_BYTES: usize = 8_000_000;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryState {
    Queued,
    Preparing,
    Downloading,
    Processing,
    Paused,
    Done,
    Failed,
    Canceled,
}
impl HistoryState {
    pub fn name(self) -> &'static str {
        match self {
            Self::Queued => "QUEUED",
            Self::Preparing => "PREPARING",
            Self::Downloading => "DOWNLOADING",
            Self::Processing => "PROCESSING",
            Self::Paused => "PAUSED",
            Self::Done => "DONE",
            Self::Failed => "FAILED",
            Self::Canceled => "CANCELED",
        }
    }
    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "QUEUED" => Self::Queued,
            "PREPARING" => Self::Preparing,
            "DOWNLOADING" => Self::Downloading,
            "PROCESSING" => Self::Processing,
            "PAUSED" => Self::Paused,
            "DONE" => Self::Done,
            "FAILED" => Self::Failed,
            "CANCELED" => Self::Canceled,
            _ => return None,
        })
    }
    pub fn is_active(self) -> bool {
        matches!(
            self,
            Self::Queued | Self::Preparing | Self::Downloading | Self::Processing
        )
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryDetails {
    pub thumbnail: Option<String>,
    pub mime: Option<String>,
    pub login_host: Option<String>,
    pub photo_video: bool,
    pub group_id: Option<String>,
    pub group_index: i32,
    pub group_title: Option<String>,
    pub wifi_only: bool,
    pub subs: Option<SubtitleChoice>,
    pub trim: Option<TrimRange>,
    pub cover: bool,
    pub sponsor: Option<SponsorChoice>,
    pub chapters: String,
    pub follow_id: Option<String>,
    pub fresh: bool,
    pub photo_limit: u32,
}
impl Default for HistoryDetails {
    fn default() -> Self {
        Self {
            thumbnail: None,
            mime: None,
            login_host: None,
            photo_video: false,
            group_id: None,
            group_index: 0,
            group_title: None,
            wifi_only: false,
            subs: None,
            trim: None,
            cover: false,
            sponsor: None,
            chapters: "off".into(),
            follow_id: None,
            fresh: false,
            photo_limit: 100,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryItem {
    pub id: String,
    pub url: String,
    pub title: String,
    pub quality: Quality,
    pub state: HistoryState,
    pub progress: u8,
    pub message: Option<String>,
    pub saved_uris: Vec<String>,
    pub details: HistoryDetails,
}
impl HistoryItem {
    pub fn new(
        id: impl Into<String>,
        url: impl Into<String>,
        title: impl Into<String>,
        quality: Quality,
        state: HistoryState,
    ) -> Self {
        Self {
            id: id.into(),
            url: url.into(),
            title: title.into(),
            quality,
            state,
            progress: if state == HistoryState::Done { 100 } else { 0 },
            message: None,
            saved_uris: vec![],
            details: HistoryDetails::default(),
        }
    }
    pub fn is_active(&self) -> bool {
        self.state.is_active()
    }
    pub fn is_conversion(&self) -> bool {
        self.url.starts_with("quietdlp-convert:")
    }
    pub(crate) fn value(&self) -> Value {
        let d = &self.details;
        json!({"id":self.id,"url":self.url,"title":self.title,"kind":match self.quality.kind{Kind::Video=>"VIDEO",Kind::Audio=>"AUDIO",Kind::Photo=>"PHOTO"},"height":self.quality.height,"audioFmt":self.quality.audio_format,"audioBr":self.quality.audio_bitrate,"state":self.state.name(),"message":self.message,"savedUris":self.saved_uris,"thumb":d.thumbnail,"mime":d.mime,"loginHost":d.login_host,"photoVideo":d.photo_video,"groupId":d.group_id,"groupIndex":d.group_index,"groupTitle":d.group_title,"wifiOnly":d.wifi_only,"subs":d.subs.as_ref().map(SubtitleChoice::encode),"trim":d.trim.as_ref().map(TrimRange::encode),"cover":d.cover,"sponsor":d.sponsor.as_ref().map(SponsorChoice::encode),"chapters":d.chapters,"followId":d.follow_id,"fresh":d.fresh,"photoLimit":d.photo_limit})
    }
    pub(crate) fn parse(row: &Value) -> Option<Self> {
        let state = HistoryState::from_name(row["state"].as_str()?)?;
        let quality = Quality {
            kind: match row["kind"].as_str()? {
                "VIDEO" => Kind::Video,
                "AUDIO" => Kind::Audio,
                "PHOTO" => Kind::Photo,
                _ => return None,
            },
            height: row["height"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(0),
            audio_format: row["audioFmt"].as_str().unwrap_or("m4a").into(),
            audio_bitrate: row["audioBr"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(0),
        };
        let mut item = Self::new(
            row["id"].as_str()?,
            row["url"].as_str()?,
            row["title"].as_str()?,
            quality,
            state,
        );
        let text = |key: &str| row[key].as_str().map(str::to_owned);
        let flag = |key: &str| row[key].as_bool().unwrap_or(false);
        item.message = if state.is_active() || state == HistoryState::Paused {
            item.state = HistoryState::Failed;
            Some("Interrupted".into())
        } else {
            text("message")
        };
        item.saved_uris = if let Some(uris) = row.get("savedUris") {
            uris.as_array()?
                .iter()
                .map(|v| v.as_str().map(str::to_owned))
                .collect::<Option<Vec<_>>>()?
        } else {
            text("savedUri").into_iter().collect()
        };
        item.details = HistoryDetails {
            thumbnail: text("thumb"),
            mime: text("mime"),
            login_host: text("loginHost"),
            photo_video: flag("photoVideo"),
            group_id: text("groupId"),
            group_index: row["groupIndex"]
                .as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .unwrap_or(0),
            group_title: text("groupTitle"),
            wifi_only: flag("wifiOnly"),
            subs: row["subs"].as_str().and_then(SubtitleChoice::decode),
            trim: row["trim"].as_str().and_then(TrimRange::decode),
            cover: flag("cover"),
            sponsor: row["sponsor"].as_str().and_then(SponsorChoice::decode),
            chapters: match row["chapters"].as_str() {
                Some("embed") => "embed",
                Some("split") => "split",
                _ => "off",
            }
            .into(),
            follow_id: text("followId"),
            fresh: flag("fresh"),
            photo_limit: row["photoLimit"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(100),
        };
        Some(item)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryError {
    Invalid,
    TooLarge,
}
pub struct DecodedHistory {
    pub items: Vec<HistoryItem>,
    pub omitted: usize,
}
pub fn encode_history(items: &[HistoryItem]) -> Result<String, HistoryError> {
    if items.len() > MAX_ITEMS {
        return Err(HistoryError::TooLarge);
    }
    let text = Value::Array(items.iter().map(HistoryItem::value).collect()).to_string();
    if text.len() > MAX_BYTES {
        Err(HistoryError::TooLarge)
    } else {
        Ok(text)
    }
}
pub fn decode_history(text: &str) -> Result<DecodedHistory, HistoryError> {
    if text.len() > MAX_BYTES {
        return Err(HistoryError::TooLarge);
    }
    let root: Value = serde_json::from_str(text).map_err(|_| HistoryError::Invalid)?;
    let mut items = Vec::new();
    let mut omitted = 0;
    for row in root.as_array().ok_or(HistoryError::Invalid)? {
        if let Some(item) = HistoryItem::parse(row) {
            if items.len() == MAX_ITEMS {
                return Err(HistoryError::TooLarge);
            }
            items.push(item);
        } else {
            omitted += 1;
        }
    }
    Ok(DecodedHistory { items, omitted })
}

pub struct HistoryRow<'a> {
    pub key: String,
    pub title: String,
    pub group: bool,
    pub items: Vec<&'a HistoryItem>,
}
impl<'a> HistoryRow<'a> {
    pub fn cover(&self) -> Option<&'a HistoryItem> {
        self.items
            .iter()
            .copied()
            .find(|i| !i.saved_uris.is_empty())
            .or_else(|| self.items.first().copied())
    }
    pub fn done(&self) -> usize {
        self.items
            .iter()
            .filter(|i| i.state == HistoryState::Done)
            .count()
    }
    pub fn failed(&self) -> usize {
        self.items
            .iter()
            .filter(|i| i.state == HistoryState::Failed)
            .count()
    }
    pub fn active(&self) -> usize {
        self.items.iter().filter(|i| i.is_active()).count()
    }
}
pub fn history_rows(items: &[HistoryItem]) -> Vec<HistoryRow<'_>> {
    let mut grouped: HashMap<&str, Vec<&HistoryItem>> = HashMap::new();
    for i in items {
        if let Some(id) = i.details.group_id.as_deref() {
            grouped.entry(id).or_default().push(i);
        }
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for i in items {
        let mut members = if let Some(id) = i.details.group_id.as_deref() {
            if !seen.insert(id) {
                continue;
            }
            grouped[id].clone()
        } else {
            vec![i]
        };
        members.sort_by_key(|m| m.details.group_index);
        let group = members.len() > 1;
        let key = if group {
            format!("g:{}", i.details.group_id.as_deref().unwrap())
        } else {
            format!("i:{}", members[0].id)
        };
        let title = if group {
            members
                .iter()
                .find_map(|i| i.details.group_title.clone())
                .unwrap_or_else(|| format!("{} files", members.len()))
        } else {
            members[0].title.clone()
        };
        out.push(HistoryRow {
            key,
            title,
            group,
            items: members,
        });
    }
    out
}
pub fn must_wait(
    items: &[HistoryItem],
    item: &HistoryItem,
    started: impl Fn(&str) -> bool,
) -> bool {
    let Some(gid) = item.details.group_id.as_deref() else {
        return false;
    };
    items.iter().any(|i| {
        i.details.group_id.as_deref() == Some(gid)
            && i.details.group_index < item.details.group_index
            && i.is_active()
            && started(&i.id)
    })
}
pub fn filter_history<'a>(items: &'a [HistoryItem], query: &str) -> Vec<&'a HistoryItem> {
    let lower = query.trim().to_lowercase();
    let words: Vec<_> = lower.split_whitespace().collect();
    items
        .iter()
        .filter(|i| {
            let kind = match i.quality.kind {
                Kind::Video => "video vídeo",
                Kind::Audio => "audio",
                Kind::Photo => "photos fotos",
            };
            let text = format!(
                "{} {} {} {kind} {} {}",
                i.title,
                i.details.group_title.as_deref().unwrap_or(""),
                normalize_host(&i.url).unwrap_or_default(),
                i.quality.audio_format,
                i.quality.height
            )
            .to_lowercase();
            words.iter().all(|w| text.contains(w))
        })
        .collect()
}
pub fn find_duplicate<'a>(
    items: &'a [HistoryItem],
    url: &str,
    kind: Kind,
    file_exists: impl Fn(&str) -> bool,
) -> Option<&'a HistoryItem> {
    let key = duplicate_key(url);
    items.iter().find(|i| {
        i.quality.kind == kind
            && duplicate_key(&i.url) == key
            && (i.is_active()
                || i.state == HistoryState::Paused
                || (i.state == HistoryState::Done
                    && !i.saved_uris.is_empty()
                    && i.saved_uris.iter().all(|u| file_exists(u))))
    })
}
