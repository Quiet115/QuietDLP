//! Keep a validated settings snapshot between the native selection and confirmation.
use qdlp_core::{
    profile::{Group, MAX_BYTES, Profile, ProfileError},
    settings::Settings,
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs::File,
    io::Read,
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

#[derive(Serialize)]
pub struct Preview {
    pub token: String,
    pub groups: BTreeMap<Group, usize>,
    pub history: usize,
    pub follows: usize,
    pub history_omitted: u64,
    pub palette_fallbacks: usize,
}

struct Prepared {
    token: String,
    baseline: Settings,
    next: Settings,
}

#[derive(Default)]
pub struct PendingImports {
    value: Mutex<Option<Prepared>>,
    id: AtomicU64,
}

impl PendingImports {
    pub fn review(&self, profile: Profile, current: &Settings) -> Result<Preview, &'static str> {
        let (next, palette_fallbacks) = profile
            .prepare_settings(current)
            .map_err(|_| "profile_import_invalid")?;
        let token = format!("profile-{}", self.id.fetch_add(1, Ordering::Relaxed));
        let preview = Preview {
            token: token.clone(),
            groups: Profile::prepared_changes(current, &next),
            history: profile.history.len(),
            follows: profile.follows.len(),
            history_omitted: profile.omitted_history,
            palette_fallbacks,
        };
        *self
            .value
            .lock()
            .map_err(|_| "profile_import_unavailable")? = Some(Prepared {
            token,
            baseline: current.clone(),
            next,
        });
        Ok(preview)
    }

    pub fn clear(&self, token: Option<&str>) -> Result<(), &'static str> {
        let mut value = self
            .value
            .lock()
            .map_err(|_| "profile_import_unavailable")?;
        if value
            .as_ref()
            .is_some_and(|prepared| token.is_none_or(|token| token == prepared.token))
        {
            *value = None;
        }
        Ok(())
    }

    pub fn apply(
        &self,
        token: &str,
        current: &Settings,
        save: impl FnOnce(&Settings) -> Result<(), &'static str>,
    ) -> Result<Settings, &'static str> {
        let mut value = self
            .value
            .lock()
            .map_err(|_| "profile_import_unavailable")?;
        let prepared = value
            .as_ref()
            .filter(|prepared| prepared.token == token)
            .ok_or("profile_import_expired")?;
        if prepared.baseline.values() != current.values() {
            *value = None;
            return Err("profile_import_changed");
        }
        if prepared.next.values() != current.values() {
            save(&prepared.next)?;
        }
        Ok(value.take().expect("locked profile was reviewed").next)
    }
}

/// Only call with the result of the application-owned native file chooser.
pub fn read_selected(path: &Path) -> Result<Profile, &'static str> {
    let file = File::open(path).map_err(|_| "profile_import_unavailable")?;
    let metadata = file.metadata().map_err(|_| "profile_import_unavailable")?;
    if !metadata.is_file() {
        return Err("profile_import_invalid");
    }
    if metadata.len() > MAX_BYTES as u64 {
        return Err("profile_import_too_large");
    }
    let mut bytes = Vec::new();
    file.take((MAX_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "profile_import_unavailable")?;
    if bytes.len() > MAX_BYTES {
        return Err("profile_import_too_large");
    }
    let text = std::str::from_utf8(&bytes).map_err(|_| "profile_import_invalid")?;
    Profile::check(text.trim_start_matches('\u{feff}')).map_err(|error| match error {
        ProfileError::Invalid => "profile_import_invalid",
        ProfileError::Newer => "profile_import_newer",
        ProfileError::TooLarge => "profile_import_too_large",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use qdlp_engine::storage::{AtomicStore, write_new_profile};
    use serde_json::json;
    use std::fs;

    #[test]
    fn an_android_profile_with_an_unavailable_palette_can_import_its_other_settings() {
        let current = Settings::default();
        let custom = r#"[{"id":"c1731000000000","name":"Fixture","bg":-15987701,"surface":-14277082,"accent":-1,"accent2":-1}]"#;
        let profile = Profile::check(
            &json!({
                "app":"QuietDLP","format":1,
                "settings":{"palette":"wallpaper","palette_dark":"c1731000000000",
                    "palette_light":"sky","custom_palettes":custom,"language":"es","max_parallel":5}
            })
            .to_string(),
        )
        .unwrap();
        let pending = PendingImports::default();
        let review = pending.review(profile, &current).unwrap();
        assert_eq!(review.palette_fallbacks, 1);
        let applied = pending.apply(&review.token, &current, |_| Ok(())).unwrap();
        assert_eq!(applied.values()["palette"], "obsidian");
        assert_eq!(applied.values()["palette_dark"], "c1731000000000");
        assert_eq!(applied.values()["palette_light"], "sky");
        assert_eq!(applied.values()["custom_palettes"], custom);
        assert_eq!(applied.values()["language"], "es");
        assert_eq!(applied.values()["max_parallel"], 5);
    }

    #[test]
    fn a_native_selection_can_be_reviewed_and_saved_without_reopening_the_file() {
        let directory = directory();
        let path = directory.join("profile.json");
        let original: Settings = serde_json::from_value(json!({
            "site_key": "synthetic", "language": "es", "cover_video": true,
        }))
        .unwrap();
        let foreign: Settings =
            serde_json::from_value(json!({"max_parallel": 6, "language": "en"})).unwrap();
        write_new_profile(&path, &foreign).unwrap();
        let store = AtomicStore::new(&directory, "settings").unwrap();
        store.save(&original).unwrap();
        let pending = PendingImports::default();
        let preview = pending
            .review(read_selected(&path).unwrap(), &original)
            .unwrap();
        assert_eq!(preview.groups[&Group::Queue], 1);
        assert_eq!(preview.groups[&Group::Language], 1);
        assert_eq!(preview.groups[&Group::Downloads], 1);
        assert_eq!(load(&store).values(), original.values());
        fs::write(&path, "replaced after preview").unwrap();
        let restored = pending
            .apply(&preview.token, &original, |next| {
                store.save(next).map_err(|_| "settings_save_failed")
            })
            .unwrap();
        assert_eq!(restored.values(), load(&store).values());
        assert_eq!(restored.values()["site_key"], "synthetic");
        assert_eq!(restored.values()["max_parallel"], 6);
        assert_eq!(restored.values()["cover_video"], false);
        assert!(
            pending
                .apply(&preview.token, &original, |_| unreachable!())
                .is_err()
        );
    }

    #[test]
    fn preview_counts_real_defaults_and_does_not_apply_stale_or_cancelled_settings() {
        let original = Settings::default();
        let newer = original.updated(&json!({"max_parallel": 6})).unwrap();
        let profile =
            Profile::check(r#"{"app":"QuietDLP","format":1,"settings":{},"historyOmitted":3}"#)
                .unwrap();
        let pending = PendingImports::default();
        let first = pending.review(profile.clone(), &original).unwrap();
        assert!(first.groups.is_empty());
        assert_eq!(first.history_omitted, 3);
        assert_eq!(
            pending
                .apply(&first.token, &newer, |_| unreachable!())
                .err(),
            Some("profile_import_changed"),
        );
        let second = pending.review(profile, &newer).unwrap();
        assert_eq!(second.groups[&Group::Queue], 1);
        pending.clear(Some(&first.token)).unwrap();
        assert_eq!(
            pending
                .apply(&second.token, &newer, |_| Err("settings_save_failed"))
                .err(),
            Some("settings_save_failed"),
        );
        assert!(pending.apply(&second.token, &newer, |_| Ok(())).is_ok());
        let cancelled = pending
            .review(
                Profile::check(r#"{"app":"QuietDLP","format":1,"settings":{}}"#).unwrap(),
                &newer,
            )
            .unwrap();
        pending.clear(Some(&cancelled.token)).unwrap();
        assert_eq!(
            pending
                .apply(&cancelled.token, &newer, |_| unreachable!())
                .err(),
            Some("profile_import_expired"),
        );
    }

    #[test]
    fn selected_files_are_bounded_and_unsupported_formats_are_distinguished() {
        let directory = directory();
        let path = directory.join("profile.json");
        for (bytes, error) in [
            (&b"not json"[..], "profile_import_invalid"),
            (&[0xff][..], "profile_import_invalid"),
            (
                &br#"{"app":"QuietDLP","format":2,"settings":{}}"#[..],
                "profile_import_newer",
            ),
        ] {
            fs::write(&path, bytes).unwrap();
            assert_eq!(read_selected(&path).err(), Some(error));
        }
        fs::write(&path, vec![b' '; qdlp_core::profile::MAX_BYTES + 1]).unwrap();
        assert_eq!(read_selected(&path).err(), Some("profile_import_too_large"));
        assert_eq!(
            read_selected(&directory.join("absent.json")).err(),
            Some("profile_import_unavailable"),
        );
        let invalid =
            Profile::check(r#"{"app":"QuietDLP","format":1,"settings":{"max_parallel":99}}"#)
                .unwrap();
        assert_eq!(
            PendingImports::default()
                .review(invalid, &Settings::default())
                .err(),
            Some("profile_import_invalid"),
        );
    }

    fn load(store: &AtomicStore) -> Settings {
        store.load::<Settings>().unwrap().unwrap().value
    }

    fn directory() -> std::path::PathBuf {
        let directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-fixtures/settings-profiles")
            .join(format!(
                "{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        fs::create_dir_all(&directory).unwrap();
        directory
    }
}
