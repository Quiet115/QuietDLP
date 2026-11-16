use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
pub const MAX_BYTES: usize = 8_000_000;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    Invalid,
    Newer,
    TooLarge,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub settings: Map<String, Value>,
    pub history: Vec<Value>,
    pub follows: Vec<Value>,
    pub omitted_history: u64,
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
                "s" => value.as_str().is_some_and(|v| v.chars().count() <= 200_000),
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
                let id = row["id"].as_str().filter(|v| !v.is_empty());
                let url = row["url"].as_str();
                let valid = id.is_some()
                    && url.is_some_and(|u| {
                        super::input::web_url(u).is_some() || u.starts_with("quietdlp-convert:")
                    })
                    && row["title"].is_string()
                    && matches!(row["state"].as_str(), Some("DONE" | "FAILED" | "CANCELED"));
                if !valid || !known.insert(id.unwrap_or("").to_owned()) {
                    omitted = omitted.saturating_add(1);
                    continue;
                }
                let mut item = row.clone();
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
                object.entry("kind").or_insert(json!("VIDEO"));
                object.insert("savedUris".into(), json!([]));
                if url.is_some_and(|u| u.starts_with("quietdlp-convert:")) {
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
        if let Some(rows) = root.get("follows") {
            for row in rows.as_array().ok_or(ProfileError::Invalid)? {
                if !row["id"].as_str().is_some_and(super::follow::safe_id)
                    || !row["url"]
                        .as_str()
                        .is_some_and(|u| super::input::web_url(u).is_some())
                {
                    return Err(ProfileError::Invalid);
                }
                let mut row = row.clone();
                row["pending"] = json!([]);
                row["counter"] = json!(0);
                row["error"] = Value::Null;
                follows.push(row);
            }
        }
        Ok(Self {
            settings: settings(values),
            history,
            follows,
            omitted_history: omitted,
        })
    }
    pub fn encode(
        values: &Map<String, Value>,
        history: Vec<Value>,
        follows: Vec<Value>,
    ) -> Result<String, ProfileError> {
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
    fn imported_history_never_authorizes_local_files_and_bad_rows_are_counted() {
        let value = json!({"app":"QuietDLP","format":1,"settings":{},"history":[{"id":"a","url":"https://example.test/video","title":"Video","state":"DONE","savedUris":["file:///synthetic"]},{"id":"b","url":"file:///synthetic","title":"bad","state":"DONE"}]});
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
}
