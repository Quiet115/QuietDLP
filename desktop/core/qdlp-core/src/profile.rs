use crate::settings::{InvalidSettings, Settings};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashSet};
pub const MAX_BYTES: usize = 8_000_000;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    Invalid,
    Newer,
    TooLarge,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Downloads,
    Queue,
    Sites,
    Advanced,
    Appearance,
    Language,
    Updates,
    About,
}
/// Same sections as Android, with Windows-only preferences placed explicitly.
pub fn group_of(key: &str) -> Option<Group> {
    schema().contains_key(key).then(|| portable_group(key))
}
fn portable_group(key: &str) -> Group {
    match key {
        "max_parallel" | "wifi_only" | "ask_multi" | "follow_wifi" | "win_metered"
        | "win_speed_kib" | "win_keep_awake" => Group::Queue,
        "site_rules" | "win_proxy" => Group::Sites,
        "advanced" | "name_template" | "sponsor_mode" | "sponsor_cats" | "chapter_mode" => {
            Group::Advanced
        }
        "palette"
        | "custom_palettes"
        | "follow_system_mode"
        | "palette_dark"
        | "palette_light"
        | "win_close_action"
        | "win_tray"
        | "win_taskbar_progress" => Group::Appearance,
        "language" => Group::Language,
        "app_update_check" | "auto_update" => Group::Updates,
        "support_card" => Group::About,
        _ => Group::Downloads,
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub settings: Map<String, Value>,
    pub history: Vec<Value>,
    pub follows: Vec<Value>,
    pub omitted_history: u64,
    #[serde(skip)]
    pub omitted_follow_items: usize,
}
fn schema() -> Map<String, Value> {
    serde_json::from_str(
        include_str!("../../../spec/vectors/profile-keys.json").trim_start_matches('\u{feff}'),
    )
    .expect("profile schema")
}
fn settings(values: &Map<String, Value>) -> Map<String, Value> {
    schema()
        .iter()
        .filter_map(|(key, kind)| {
            let value = values.get(key)?;
            let valid = match kind.as_str()? {
                "b" => value.is_boolean(),
                "i" => value.as_i64().is_some_and(|n| i32::try_from(n).is_ok()),
                "s" => value
                    .as_str()
                    .is_some_and(|v| v.encode_utf16().take(200001).count() <= 200_000),
                _ => false,
            };
            (valid
                && (key != "language" || value.as_str().is_some_and(|v| matches!(v, "en" | "es")))
                && (key != "win_proxy"
                    || value
                        .as_str()
                        .is_some_and(|v| v.is_empty() || super::input::web_url(v).is_some())))
            .then(|| (key.clone(), value.clone()))
        })
        .collect()
}
impl Profile {
    pub fn records_for_restore(
        &self,
    ) -> Result<
        (
            Vec<crate::history::HistoryItem>,
            Vec<crate::follow::FollowedPage>,
        ),
        ProfileError,
    > {
        let history = self
            .history
            .iter()
            .map(crate::history::HistoryItem::parse)
            .collect::<Option<Vec<_>>>()
            .ok_or(ProfileError::Invalid)?;
        let follows = crate::follow::decode_pages(&Value::Array(self.follows.clone()).to_string())
            .map_err(|_| ProfileError::Invalid)?;
        if follows.omitted != 0 {
            return Err(ProfileError::Invalid);
        }
        Ok((history, follows.pages))
    }

    /// Apply desktop defaults to unlisted preferences and validate the final state.
    pub fn prepare_settings(
        &self,
        current: &Settings,
    ) -> Result<(Settings, usize), InvalidSettings> {
        let mut values = self.restored_settings(current.values());
        let custom = values
            .get("custom_palettes")
            .and_then(Value::as_str)
            .and_then(|text| crate::palettes::decode_custom(text).ok());
        let mut fallback_count = 0;
        for key in ["palette", "palette_dark", "palette_light"] {
            if values.get(key).and_then(Value::as_str).is_some_and(|id| {
                matches!(id, "system" | "wallpaper")
                    || custom.as_ref().is_some_and(|decoded| {
                        decoded.palettes.iter().any(|palette| {
                            palette.id == id
                                && !palette.desktop().is_some_and(|palette| palette.fits(key))
                        })
                    })
            }) {
                values.remove(key);
                fallback_count += 1;
            }
        }
        let settings = Settings::from_value(Value::Object(values))?;
        Ok((settings, fallback_count))
    }

    /// Compare materialized desktop preferences so implicit defaults are counted correctly.
    pub fn prepared_changes(current: &Settings, next: &Settings) -> BTreeMap<Group, usize> {
        let mut changes = BTreeMap::new();
        for key in schema().keys() {
            if current.values().get(key) != next.values().get(key) {
                *changes.entry(portable_group(key)).or_default() += 1;
            }
        }
        changes
    }

    /// Count omitted preferences as resets, including implicit English, so the
    /// preview describes exactly the portable replacement that will be staged.
    pub fn settings_changes(&self, current: &Map<String, Value>) -> BTreeMap<Group, usize> {
        let next = self.restored_settings(current);
        let mut changes = BTreeMap::new();
        for key in schema().keys() {
            let fallback = (key == "language").then(|| json!("en"));
            let previous = current
                .get(key)
                .filter(|v| !v.is_null())
                .or(fallback.as_ref());
            if previous != next.get(key) {
                *changes
                    .entry(group_of(key).expect("portable key section"))
                    .or_default() += 1;
            }
        }
        changes
    }
    /// Stage a complete preference replacement without writing anything. The
    /// caller must validate and persist the replacement atomically before use.
    /// Only portable keys are reset; unknown/device fields remain untouched.
    pub fn restored_settings(&self, current: &Map<String, Value>) -> Map<String, Value> {
        let mut next = current.clone();
        for key in schema().keys() {
            next.remove(key);
        }
        next.insert("language".into(), json!("en"));
        next.extend(settings(&self.settings));
        next
    }
    pub fn check(text: &str) -> Result<Self, ProfileError> {
        if text.len() > MAX_BYTES {
            return Err(ProfileError::TooLarge);
        }
        let root: Value = serde_json::from_str(text).map_err(|_| ProfileError::Invalid)?;
        if root["app"] != "QuietDLP" {
            return Err(ProfileError::Invalid);
        }
        let format = root["format"].as_u64().ok_or(ProfileError::Invalid)?;
        if format > 1 {
            return Err(ProfileError::Newer);
        }
        if format != 1 {
            return Err(ProfileError::Invalid);
        }
        let values = root["settings"].as_object().ok_or(ProfileError::Invalid)?;
        let mut history = Vec::new();
        let mut known = HashSet::new();
        let mut omitted = root["historyOmitted"].as_u64().unwrap_or(0);
        if let Some(rows) = root.get("history") {
            for row in rows.as_array().ok_or(ProfileError::Invalid)? {
                let Some(parsed) = crate::history::HistoryItem::parse(row) else {
                    omitted = omitted.saturating_add(1);
                    continue;
                };
                let url = parsed.url.clone();
                let valid = super::follow::safe_id(&parsed.id)
                    && (super::input::web_url(&url).is_some()
                        || url.starts_with("quietdlp-convert:"));
                if !valid || !known.insert(parsed.id.clone()) {
                    omitted = omitted.saturating_add(1);
                    continue;
                }
                let mut item = parsed.value();
                let object = item.as_object_mut().ok_or(ProfileError::Invalid)?;
                const PORTABLE_FIELDS: &[&str] = &[
                    "id",
                    "url",
                    "title",
                    "thumb",
                    "kind",
                    "height",
                    "audioFmt",
                    "audioBr",
                    "state",
                    "mime",
                    "photoVideo",
                    "groupId",
                    "groupIndex",
                    "groupTitle",
                    "wifiOnly",
                    "subs",
                    "trim",
                    "cover",
                    "sponsor",
                    "chapters",
                    "followId",
                    "fresh",
                    "photoLimit",
                ];
                object.retain(|key, _| PORTABLE_FIELDS.contains(&key.as_str()));
                object.insert("savedUris".into(), json!([]));
                if url.starts_with("quietdlp-convert:") {
                    object.insert("url".into(), json!("quietdlp-convert:"));
                }
                if object
                    .get("thumb")
                    .and_then(Value::as_str)
                    .is_some_and(|u| super::input::web_url(u).is_none())
                {
                    object.remove("thumb");
                }
                history.push(item);
            }
        }
        if history.len() > 3000 {
            return Err(ProfileError::TooLarge);
        }
        let mut follows = Vec::new();
        let mut omitted_follow_items = 0;
        if let Some(rows) = root.get("follows") {
            for row in rows.as_array().ok_or(ProfileError::Invalid)? {
                if !row["id"].as_str().is_some_and(super::follow::safe_id)
                    || !row["url"]
                        .as_str()
                        .is_some_and(|u| super::input::web_url(u).is_some())
                {
                    return Err(ProfileError::Invalid);
                }
                omitted_follow_items += row["pending"].as_array().map_or(0, Vec::len);
                const FOLLOW_FIELDS: &[&str] = &[
                    "id", "url", "title", "thumb", "engine", "kind", "height", "audioFmt",
                    "audioBr", "auto", "days",
                ];
                let mut fields: Map<String, Value> = FOLLOW_FIELDS
                    .iter()
                    .filter_map(|&key| row.get(key).map(|value| (key.to_owned(), value.clone())))
                    .collect();
                if fields
                    .get("thumb")
                    .and_then(Value::as_str)
                    .is_some_and(|u| super::input::web_url(u).is_none())
                {
                    fields.remove("thumb");
                }
                fields.insert("pending".into(), json!([]));
                fields.insert("counter".into(), json!(0));
                fields.insert("error".into(), Value::Null);
                fields.insert("last".into(), json!(0));
                follows.push(Value::Object(fields));
            }
        }
        Ok(Self {
            settings: settings(values),
            history,
            follows,
            omitted_history: omitted,
            omitted_follow_items,
        })
    }
    pub fn fresh_follow_ids(
        &self,
        mut next: impl FnMut() -> String,
    ) -> Result<Vec<Value>, ProfileError> {
        let mut used: HashSet<String> = self
            .follows
            .iter()
            .filter_map(|r| r["id"].as_str().map(str::to_owned))
            .collect();
        self.follows
            .iter()
            .map(|row| {
                for _ in 0..32 {
                    let id = next();
                    if super::follow::safe_id(&id) && used.insert(id.clone()) {
                        let mut row = row.clone();
                        row["id"] = json!(id);
                        return Ok(row);
                    }
                }
                Err(ProfileError::Invalid)
            })
            .collect()
    }
    pub fn encode_records(
        values: &Map<String, Value>,
        history: &[crate::history::HistoryItem],
        follows: &[crate::follow::FollowedPage],
    ) -> Result<String, ProfileError> {
        let history = history
            .iter()
            .filter(|item| !item.is_active() && item.state != crate::history::HistoryState::Paused)
            .map(|item| {
                let mut row = item.value();
                row["savedUris"] = json!([]);
                row["loginHost"] = Value::Null;
                row["message"] = Value::Null;
                row
            })
            .collect();
        let follows = follows
            .iter()
            .map(crate::follow::FollowedPage::description)
            .collect();
        Self::encode(values, history, follows)
    }

    pub fn encode(
        values: &Map<String, Value>,
        history: Vec<Value>,
        follows: Vec<Value>,
    ) -> Result<String, ProfileError> {
        for (key, kind) in schema() {
            let Some(value) = values.get(&key).filter(|v| !v.is_null()) else {
                continue;
            };
            if kind == "s"
                && value
                    .as_str()
                    .is_some_and(|v| v.encode_utf16().take(200001).count() > 200000)
            {
                return Err(ProfileError::TooLarge);
            }
            let valid = match kind.as_str() {
                Some("b") => value.is_boolean(),
                Some("i") => value.as_i64().is_some_and(|n| i32::try_from(n).is_ok()),
                Some("s") => value.is_string(),
                _ => false,
            };
            if !valid {
                return Err(ProfileError::Invalid);
            }
        }
        let history: Vec<_> = history
            .into_iter()
            .filter(|r| {
                !matches!(
                    r["state"].as_str(),
                    Some("QUEUED" | "PREPARING" | "DOWNLOADING" | "PROCESSING" | "PAUSED")
                )
            })
            .collect();
        let initial=json!({"app":"QuietDLP","format":1,"platform":"windows","settings":settings(values),"history":history,"follows":follows}).to_string();
        let clean = Self::check(&initial)?;
        let result=json!({"app":"QuietDLP","format":1,"platform":"windows","settings":clean.settings,"history":clean.history,"follows":clean.follows,"historyOmitted":clean.omitted_history}).to_string();
        if result.len() > MAX_BYTES {
            Err(ProfileError::TooLarge)
        } else {
            Ok(result)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_counts_changes_and_resets_by_section_as_android_does() {
        let profile = Profile::check(
            r#"{"app":"QuietDLP","format":1,"settings":{"mode":"audio","language":"es","max_parallel":3}}"#,
        ).unwrap();
        let current = json!({"mode":"audio","language":"en","max_parallel":2});
        assert_eq!(
            profile.settings_changes(current.as_object().unwrap()),
            [(Group::Language, 1), (Group::Queue, 1)]
                .into_iter()
                .collect()
        );
        let profile =
            Profile::check(r#"{"app":"QuietDLP","format":1,"settings":{"mode":"audio"}}"#).unwrap();
        let current = json!({"mode":"audio","wifi_only":true,"site_key":"synthetic"});
        assert_eq!(
            profile.settings_changes(current.as_object().unwrap()),
            [(Group::Queue, 1)].into_iter().collect()
        );
        assert!(
            profile
                .settings_changes(json!({"mode":"audio","language":null}).as_object().unwrap())
                .is_empty()
        );
    }
    #[test]
    fn restore_resets_omitted_preferences_without_touching_device_data() {
        let current = json!({"mode":"video","wifi_only":true,"language":"es",
            "site_key":"synthetic-secret","folder_uri":"content://synthetic/folder",
            "future_device_state":{"kept":true}});
        let profile =
            Profile::check(r#"{"app":"QuietDLP","format":1,"settings":{"mode":"audio"}}"#).unwrap();
        let restored = profile.restored_settings(current.as_object().unwrap());
        assert_eq!(
            Value::Object(restored),
            json!({"mode":"audio","language":"en",
            "site_key":"synthetic-secret","folder_uri":"content://synthetic/folder",
            "future_device_state":{"kept":true}})
        );
        assert_eq!(current["language"], "es");
        assert_eq!(current["wifi_only"], true);
    }
    #[test]
    fn malformed_history_kind_is_omitted_and_foreign_active_history_is_interrupted() {
        let value = json!({"app":"QuietDLP","format":1,"settings":{},"history":[{"id":"bad","url":"https://example.test/a","title":"Bad kind","kind":"EXEC","state":"DONE"},{"id":"active","url":"https://example.test/b","title":"Active","kind":"VIDEO","state":"DOWNLOADING"}]});
        let profile = Profile::check(&value.to_string()).unwrap();
        assert_eq!(profile.omitted_history, 1);
        assert_eq!(profile.history.len(), 1);
        assert_eq!(profile.history[0]["id"], "active");
        assert_eq!(profile.history[0]["state"], "FAILED");
    }
    #[test]
    fn exporting_wrong_types_and_android_utf16_overflow_is_explicit() {
        assert!(matches!(
            Profile::encode(
                json!({"max_parallel":"wrong"}).as_object().unwrap(),
                vec![],
                vec![]
            ),
            Err(ProfileError::Invalid)
        ));
        assert!(matches!(
            Profile::encode(
                json!({"name_template":"🎵".repeat(100001)})
                    .as_object()
                    .unwrap(),
                vec![],
                vec![]
            ),
            Err(ProfileError::TooLarge)
        ));
    }
    #[test]
    fn portable_settings_exclude_machine_keys_and_secrets() {
        let values = json!({"language":"es","palette":"paper","folder_uri":"content://synthetic","site_key":"synthetic-secret","win_metered":true,"orientation":"portrait"});
        let encoded = Profile::encode(values.as_object().unwrap(), vec![], vec![]).unwrap();
        assert!(!encoded.contains("synthetic"));
        assert!(!encoded.contains("orientation"));
        let profile = Profile::check(&encoded).unwrap();
        assert_eq!(profile.settings["language"], "es");
        assert_eq!(profile.settings["win_metered"], true);
    }
    #[test]
    fn exported_native_records_keep_descriptions_and_discard_file_authority_and_follow_activity() {
        use crate::{
            follow::{FollowEngine, FollowedPage},
            history::{HistoryItem, HistoryState},
            selection::PlaylistEntry,
        };
        let mut row = HistoryItem::new(
            "completed",
            "https://example.test/media",
            "Synthetic video",
            crate::media::Quality::default(),
            HistoryState::Done,
        );
        row.saved_uris
            .push("file:///synthetic/private-output".into());
        row.details.login_host = Some("synthetic-login".into());
        row.message = Some("synthetic-private-diagnostic".into());
        let active = HistoryItem::new(
            "active",
            "https://example.test/active",
            "Active transfer",
            crate::media::Quality::default(),
            HistoryState::Downloading,
        );
        let page = FollowedPage {
            id: "page-1".into(),
            url: "https://example.test/channel".into(),
            title: "Synthetic channel".into(),
            thumbnail: None,
            engine: FollowEngine::YtDlp,
            quality: crate::media::Quality::default(),
            auto: false,
            days: 7.0,
            last_check: 100,
            last_error: Some("synthetic-private-follow-error".into()),
            counter: 2,
            pending: vec![PlaylistEntry {
                url: "https://example.test/private-pending".into(),
                title: "Pending".into(),
                thumbnail: None,
            }],
        };
        let text = Profile::encode_records(&Map::new(), &[row, active], &[page]).unwrap();
        for absent in [
            "private-output",
            "synthetic-login",
            "private-diagnostic",
            "private-pending",
            "private-follow-error",
            "Active transfer",
        ] {
            assert!(!text.contains(absent), "{absent}");
        }
        let profile = Profile::check(&text).unwrap();
        assert_eq!(profile.history.len(), 1);
        assert_eq!(profile.history[0]["id"], "completed");
        assert_eq!(profile.history[0]["savedUris"], json!([]));
        assert_eq!(profile.follows.len(), 1);
        assert_eq!(profile.follows[0]["title"], "Synthetic channel");
        assert_eq!(profile.follows[0]["days"], 7.0);
        assert_eq!(profile.follows[0]["auto"], false);
        assert_eq!(profile.follows[0]["counter"], 0);
        assert_eq!(profile.follows[0]["pending"], json!([]));
    }
    #[test]
    fn imported_history_never_authorizes_local_files_and_bad_rows_are_counted() {
        let value = json!({"app":"QuietDLP","format":1,"settings":{},"history":[{"id":"a","url":"https://example.test/video","title":"Video","kind":"VIDEO","state":"DONE","savedUris":["file:///synthetic"]},{"id":"b","url":"file:///synthetic","title":"bad","kind":"VIDEO","state":"DONE"}]});
        let profile = Profile::check(&value.to_string()).unwrap();
        assert_eq!(profile.history.len(), 1);
        assert_eq!(profile.omitted_history, 1);
        assert_eq!(profile.history[0]["savedUris"], json!([]));
    }
    #[test]
    fn newer_and_damaged_profiles_are_rejected() {
        assert!(matches!(Profile::check("bad"), Err(ProfileError::Invalid)));
        assert!(matches!(
            Profile::check(r#"{"app":"QuietDLP","format":99,"settings":{}}"#),
            Err(ProfileError::Newer)
        ));
    }
    #[test]
    fn followed_pages_cannot_smuggle_machine_paths_or_private_fields() {
        let value = json!({"app":"QuietDLP","format":1,"settings":{},"follows":[{"id":"old","url":"https://example.test/page","title":"Page","engine":"YTDLP","kind":"VIDEO","thumb":"file:///synthetic/avatar","savedUris":["file:///synthetic"],"token":"synthetic-private","pending":[{"u":"https://example.test/a"}]}]});
        let profile = Profile::check(&value.to_string()).unwrap();
        let text = serde_json::to_string(&profile.follows).unwrap();
        assert!(!text.contains("synthetic"));
        assert!(!text.contains("savedUris"));
        assert_eq!(profile.follows[0]["pending"], json!([]));
        assert_eq!(profile.omitted_follow_items, 1);
        let mut next = 0;
        let imported = profile
            .fresh_follow_ids(|| {
                next += 1;
                format!("new-{next}")
            })
            .unwrap();
        assert_eq!(imported[0]["id"], "new-1");
        assert_eq!(imported[0]["last"], 0);
    }
}
