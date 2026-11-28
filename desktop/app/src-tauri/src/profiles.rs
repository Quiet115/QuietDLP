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
    pub follow_items_omitted: usize,
    pub palette_fallbacks: usize,
}

struct Prepared {
    token: String,
    baseline: Settings,
    next: Settings,
    profile: Profile,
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
            follow_items_omitted: profile.omitted_follow_items,
            palette_fallbacks,
        };
        *self
            .value
            .lock()
            .map_err(|_| "profile_import_unavailable")? = Some(Prepared {
            token,
            baseline: current.clone(),
            next,
            profile,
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

    pub fn schedule_restore(
        &self,
        token: &str,
        current: &Settings,
        store: &qdlp_engine::storage::AtomicStore,
    ) -> Result<(), &'static str> {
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
        prepared
            .profile
            .records_for_restore()
            .map_err(|_| "profile_import_invalid")?;
        let prior = store
            .load::<Option<Profile>>()
            .map_err(|_| "settings_save_failed")?;
        if prior.is_some_and(|entry| entry.recovered || entry.value.is_some()) {
            return Err("profile_restore_already_pending");
        }
        store
            .save(&Some(prepared.profile.clone()))
            .map_err(|_| "settings_save_failed")?;
        *value = None;
        Ok(())
    }
}

pub fn recover_restore(
    store: &qdlp_engine::storage::AtomicStore,
    settings_store: &qdlp_engine::storage::AtomicStore,
    mut settings: Settings,
    queue: &qdlp_engine::queue::Queue,
    follows: &qdlp_engine::following::FollowStore,
) -> std::io::Result<Settings> {
    let Some(entry) = store.load::<Option<Profile>>()? else {
        return Ok(settings);
    };
    // A backup might be an earlier intent that had already completed.
    if entry.recovered {
        return Err(std::io::Error::other("profile_restore_journal_invalid"));
    }
    if let Some(profile) = entry.value {
        let invalid = |_| std::io::Error::other("profile_restore_journal_invalid");
        let (next, _) = profile.prepare_settings(&settings).map_err(invalid)?;
        let (history, followed_pages) = profile
            .records_for_restore()
            .map_err(|_| std::io::Error::other("profile_restore_journal_invalid"))?;
        queue.merge_profile_history(&history)?;
        follows.merge_profile_pages(&followed_pages)?;
        if settings.values() != next.values() {
            settings_store.save(&next)?;
            settings = next;
        }
        store.save(&Option::<Profile>::None)?;
    }
    Ok(settings)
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

#[derive(Debug, Serialize)]
pub struct ExportSummary {
    pub follow_items_omitted: usize,
}

pub fn export_selected(
    path: &Path,
    settings: &Settings,
    history: Option<&qdlp_engine::queue::Queue>,
    follows: Option<&qdlp_engine::following::FollowStore>,
) -> std::io::Result<ExportSummary> {
    let history = history
        .map(qdlp_engine::queue::Queue::profile_history)
        .transpose()?
        .unwrap_or_default();
    let follows = follows
        .map(qdlp_engine::following::FollowStore::snapshot)
        .transpose()?
        .unwrap_or_default()
        .into_iter()
        .map(|row| row.page)
        .collect::<Vec<_>>();
    let follow_items_omitted = follows.iter().map(|page| page.pending.len()).sum();
    qdlp_engine::storage::write_new_profile_with_records(path, settings, &history, &follows)?;
    Ok(ExportSummary {
        follow_items_omitted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use qdlp_engine::storage::{AtomicStore, write_new_profile};
    use serde_json::json;
    use std::{fs, io};

    #[tokio::test]
    async fn full_restore_recovers_after_the_second_store_fails_without_duplicating_records() {
        use qdlp_core::follow::decode_pages;
        use qdlp_engine::{
            following::FollowStore,
            queue::{Queue, State},
        };
        let root = directory().canonicalize().unwrap();
        let open_queue = || {
            Queue::open(
                root.join("data"),
                root.join("output"),
                root.join("unused"),
                1,
            )
            .unwrap()
        };
        let queue = open_queue();
        let follow_root = root.join("following");
        let follows = FollowStore::open(&follow_root).unwrap();
        let existing = decode_pages(r#"[{"id":"local","url":"https://example.test/existing","title":"Local name","auto":true}]"#)
            .unwrap().pages.remove(0);
        follows.add(existing, &[]).unwrap();
        let settings_file = AtomicStore::new(&root, "settings").unwrap();
        let restore_file = AtomicStore::new(&root, "profile_restore").unwrap();
        let current: Settings = serde_json::from_value(json!({"site_key":"local-only"})).unwrap();
        settings_file.save(&current).unwrap();
        let profile = Profile::check(&json!({
            "app":"QuietDLP", "format":1, "settings":{"language":"es","max_parallel":5},
            "history":[
                {"id":"one","url":"https://example.test/record","title":"Saved elsewhere","kind":"VIDEO","state":"DONE","cover":true,"savedUris":["file:///private-foreign"]},
                {"id":"two","url":"quietdlp-convert:private-foreign","title":"Prior conversion","kind":"AUDIO","state":"DOWNLOADING"}
            ],
            "follows":[
                {"id":"foreign1","url":"https://example.test/existing","title":"Overwrite attempt","auto":false},
                {"id":"foreign2","url":"https://example.test/new","title":"New page","auto":true,"pending":[{"url":"https://example.test/private-pending","title":"Pending"}],"counter":2}
            ]
        }).to_string()).unwrap();
        let pending = PendingImports::default();
        let preview = pending.review(profile.clone(), &current).unwrap();
        pending
            .schedule_restore(&preview.token, &current, &restore_file)
            .unwrap();
        assert!(queue.items().is_empty());
        assert_eq!(follows.snapshot().unwrap().len(), 1);
        assert_eq!(load(&settings_file).values(), current.values());
        let repeated = pending.review(profile, &current).unwrap();
        assert_eq!(
            pending.schedule_restore(&repeated.token, &current, &restore_file),
            Err("profile_restore_already_pending")
        );
        assert!(
            !fs::read_to_string(root.join("profile_restore.json"))
                .unwrap()
                .contains("private-")
        );

        let obstruction = follow_root.join("follows.bak");
        fs::create_dir(&obstruction).unwrap();
        assert!(
            recover_restore(
                &restore_file,
                &settings_file,
                current.clone(),
                &queue,
                &follows
            )
            .is_err()
        );
        assert_eq!(queue.items().len(), 2);
        assert_eq!(follows.snapshot().unwrap().len(), 1);
        assert_eq!(load(&settings_file).values(), current.values());
        assert!(
            restore_file
                .load::<Option<Profile>>()
                .unwrap()
                .unwrap()
                .value
                .is_some()
        );
        fs::remove_dir(&obstruction).unwrap();
        drop((queue, follows));

        let queue = open_queue();
        let follows = FollowStore::open(&follow_root).unwrap();
        let next = recover_restore(
            &restore_file,
            &settings_file,
            load(&settings_file),
            &queue,
            &follows,
        )
        .unwrap();
        assert_eq!(next.values()["language"], "es");
        assert_eq!(next.values()["max_parallel"], 5);
        assert_eq!(next.values()["site_key"], "local-only");
        assert_eq!(load(&settings_file).values(), next.values());
        let rows = queue.items();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].state, State::Done);
        assert!(rows[0].output.is_none());
        assert!(rows[0].processing.cover);
        assert_eq!(rows[1].state, State::Failed);
        assert!(queue.resume(&rows[1].id).is_err());
        assert!(queue.cancel(&rows[1].id).await.is_err());
        assert_eq!(queue.profile_history().unwrap()[0].id, "one");
        assert_eq!(queue.profile_history().unwrap()[1].url, "quietdlp-convert:");
        let pages = follows.snapshot().unwrap();
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].page.title, "Local name");
        assert!(pages[0].page.auto);
        assert!(!pages[1].page.auto);
        assert!(pages[1].page.pending.is_empty());
        assert_eq!(pages[1].page.counter, 0);
        let now = 1_000_000_000;
        follows.discover(&pages[0].page.id, &[], now).unwrap();
        let follows = std::sync::Arc::new(follows);
        let probes = qdlp_engine::probe::ProbeService::open(
            root.join("unused.exe"),
            root.join("probe-work"),
        )
        .unwrap();
        let scheduler = qdlp_engine::follow_scheduler::FollowScheduler::new(
            follows.clone(),
            probes.clone(),
            queue.clone(),
        );
        let pass = scheduler
            .tick(now, &next, qdlp_core::connectivity::NetworkState::Unmetered)
            .await
            .unwrap();
        assert_eq!(pass.checked, 0);
        let imported_id = &pages[1].page.id;
        assert!(follows.get(imported_id).unwrap().needs_baseline);
        assert!(
            follows
                .check_with_probe(imported_id, now, &probes, None)
                .await
                .is_err()
        );
        assert!(follows.get(imported_id).unwrap().needs_baseline);
        let entry = |suffix: &str| qdlp_core::selection::PlaylistEntry {
            url: format!("https://example.test/{suffix}"),
            title: suffix.into(),
            thumbnail: None,
        };
        let baseline = follows
            .discover(imported_id, &[entry("existing-episode")], now + 1)
            .unwrap();
        assert!(!baseline.needs_baseline);
        assert_eq!(baseline.seen_count, 1);
        assert!(baseline.page.pending.is_empty());
        let later = follows
            .discover(
                imported_id,
                &[entry("existing-episode"), entry("new-episode")],
                now + 2,
            )
            .unwrap();
        assert_eq!(later.page.pending, [entry("new-episode")]);
        assert!(
            restore_file
                .load::<Option<Profile>>()
                .unwrap()
                .unwrap()
                .value
                .is_none()
        );
        recover_restore(&restore_file, &settings_file, next, &queue, &follows).unwrap();
        assert_eq!(queue.items().len(), 2);
        assert_eq!(follows.snapshot().unwrap().len(), 2);
    }

    #[test]
    fn exporting_selected_profile_records_enables_each_collection_independently() {
        use qdlp_core::{follow::decode_pages, selection::PlaylistEntry};
        use qdlp_engine::{following::FollowStore, queue::Queue};
        let root = directory().canonicalize().unwrap();
        let queue_root = root.join("queue-state");
        let queue_data = AtomicStore::new(&queue_root, "queue").unwrap();
        queue_data.save(&json!([
            {"id":"finished","url":"https://example.test/finished","title":"Finished","quality":{"kind":"video"},
             "state":"done","progress":100.0,"message":null,"output":null},
            {"id":"paused","url":"https://example.test/paused","title":"Paused","quality":{"kind":"video"},
             "state":"paused","progress":20.0,"message":null,"output":null}
        ])).unwrap();
        let queue = Queue::open(queue_root, root.join("output"), root.join("unused"), 1).unwrap();
        let follows = FollowStore::open(&root.join("follow-state")).unwrap();
        let mut pages = decode_pages(
            r#"[{"id":"one","url":"https://example.test/channel","title":"Channel","auto":false}]"#,
        )
        .unwrap()
        .pages;
        let mut page = pages.remove(0);
        page.pending.push(PlaylistEntry {
            url: "https://example.test/private-pending".into(),
            title: "Pending".into(),
            thumbnail: None,
        });
        follows
            .add(page, &["https://example.test/private-seen".into()])
            .unwrap();
        let settings = Settings::default()
            .updated(&json!({"language":"es"}))
            .unwrap();

        for (include_history, include_follows) in
            [(false, false), (true, false), (false, true), (true, true)]
        {
            let target = root.join(format!("profile-{include_history}-{include_follows}.json"));
            let summary = export_selected(
                &target,
                &settings,
                include_history.then_some(&queue),
                include_follows.then_some(&follows),
            )
            .unwrap();
            assert_eq!(summary.follow_items_omitted, usize::from(include_follows));
            let exported = fs::read_to_string(&target).unwrap();
            let preview = read_selected(&target).unwrap();
            assert_eq!(preview.settings["language"], "es");
            assert_eq!(preview.history.len(), usize::from(include_history));
            assert_eq!(preview.follows.len(), usize::from(include_follows));
            if let Some(item) = preview.history.first() {
                assert_eq!(item["id"], "finished");
                assert_eq!(item["savedUris"], json!([]));
            }
            if let Some(page) = preview.follows.first() {
                assert_eq!(page["id"], "one");
                assert_eq!(page["auto"], false);
            }
            assert!(!exported.contains("private-"));
            assert!(!exported.contains("https://example.test/paused"));
            assert_eq!(
                export_selected(&target, &settings, None, None)
                    .unwrap_err()
                    .kind(),
                std::io::ErrorKind::AlreadyExists
            );
            assert_eq!(fs::read_to_string(&target).unwrap(), exported);
        }
        assert_eq!(queue.items().len(), 2);
        assert_eq!(follows.snapshot().unwrap()[0].page.pending.len(), 1);
    }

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
        let profile = Profile::check(
            r#"{"app":"QuietDLP","format":1,"settings":{},"historyOmitted":3,
            "follows":[{"id":"photos","url":"https://example.test/photos",
            "engine":"GALLERY","kind":"PHOTO","pending":[{"u":"https://example.test/item.jpg"}]}]}"#,
        )
        .unwrap();
        let pending = PendingImports::default();
        let first = pending.review(profile.clone(), &original).unwrap();
        assert!(first.groups.is_empty());
        assert_eq!(first.history_omitted, 3);
        assert_eq!(first.follow_items_omitted, 1);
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
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-fixtures/settings-profiles");
        fs::create_dir_all(&root).unwrap();
        loop {
            let next = NEXT.fetch_add(1, Ordering::Relaxed);
            let directory = root.join(format!("{}-{next}", std::process::id()));
            match fs::create_dir(&directory) {
                Ok(()) => return directory,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("creating {}: {error}", directory.display()),
            }
        }
    }
}
