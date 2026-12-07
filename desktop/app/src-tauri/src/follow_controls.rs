//! Compact views and validated native requests for followed pages.
use qdlp_core::{
    follow::{FollowEngine, FollowedPage},
    media::Quality,
};
use qdlp_engine::{
    following::{FollowSnapshot, FollowStore, photo_mark},
    queue::FollowNewEntries,
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::{AtomicU64, Ordering},
};
#[derive(Serialize)]
pub struct PageView {
    id: String,
    url: String,
    title: String,
    quality: Quality,
    media: &'static str,
    automatic: bool,
    days: f64,
    last_check: i64,
    last_error: Option<String>,
    needs_baseline: bool,
    counter: i32,
    pending_count: usize,
    pending_local_links: bool,
    pending_manual_photos: bool,
    new_downloads: usize,
    new_count: usize,
    overflow: bool,
}
impl From<FollowSnapshot> for PageView {
    fn from(snapshot: FollowSnapshot) -> Self {
        Self::with_new_downloads(
            &snapshot.page,
            snapshot.needs_baseline,
            snapshot.pending_manual_photos,
            &FollowNewEntries::new(),
            &BTreeMap::new(),
        )
    }
}
impl PageView {
    fn with_new_downloads(
        page: &FollowedPage,
        needs_baseline: bool,
        pending_manual_photos: bool,
        accepted: &FollowNewEntries,
        pending_photo_identities: &BTreeMap<String, String>,
    ) -> Self {
        // A stored page already has unique pending URLs.
        let pending_also_accepted = if accepted.is_empty() {
            0
        } else {
            let marks: BTreeSet<_> = accepted.values().flatten().collect();
            page.pending
                .iter()
                .filter(|entry| {
                    accepted.contains_key(&entry.url)
                        || pending_photo_identities.get(&entry.url).map_or_else(
                            || !marks.is_empty() && marks.contains(&photo_mark(&entry.url)),
                            |identity| accepted.contains_key(identity),
                        )
                })
                .count()
        };
        Self {
            id: page.id.clone(),
            media: match page.engine {
                FollowEngine::YtDlp => "videos",
                FollowEngine::Gallery => "photos",
                FollowEngine::Mixed => "both",
            },
            url: page.url.clone(),
            title: page.title.clone(),
            quality: page.quality.clone(),
            automatic: page.auto,
            days: page.days,
            last_check: page.last_check,
            last_error: page
                .last_error
                .as_deref()
                .map(|key| safe_error(std::io::Error::other(key))),
            needs_baseline,
            counter: page.counter,
            pending_count: page.pending.len(),
            pending_local_links: page
                .pending
                .iter()
                .any(|entry| qdlp_core::input::is_local_web_url(&entry.url)),
            pending_manual_photos,
            new_downloads: accepted.len(),
            new_count: page.pending.len() + accepted.len() - pending_also_accepted,
            overflow: page.pending_overflow(),
        }
    }
}
#[derive(Serialize)]
pub struct Overview {
    pub pages: Vec<PageView>,
    pub new_downloads: usize,
    pub pages_with_new: usize,
}
fn overview(
    store: &FollowStore,
    new: &BTreeMap<String, FollowNewEntries>,
) -> std::io::Result<Overview> {
    let empty = FollowNewEntries::new();
    let pages = store.project_pages(
        |page, needs_baseline, pending_manual_photos, pending_photo_identities| {
            let accepted = new.get(&page.id).unwrap_or(&empty);
            PageView::with_new_downloads(
                page,
                needs_baseline,
                pending_manual_photos,
                accepted,
                pending_photo_identities,
            )
        },
    )?;
    Ok(Overview {
        pages_with_new: pages.iter().filter(|page| page.new_count > 0).count(),
        new_downloads: new.values().map(|urls| urls.len()).sum(),
        pages,
    })
}
pub fn pages(store: &FollowStore, queue: &qdlp_engine::queue::Queue) -> Result<Overview, String> {
    let new = queue.follow_new_entries().map_err(safe_error)?;
    overview(store, &new).map_err(safe_error)
}
pub fn safe_error(error: impl std::fmt::Display) -> String {
    let key = error.to_string();
    if [
        "invalid_url",
        "invalid_follow_request",
        "invalid_follow_selection",
        "follow_selection_expired",
        "follow_local_address_select",
        "local_address_consent_required",
        "follow_already_exists",
        "follow_id_retired",
        "follow_source_limit",
        "follow_source_empty",
        "follow_photo_engine_required",
        "follow_photo_identity_unavailable",
        "follow_photos_unreadable",
        "follow_videos_unreadable",
        "gallery_no_photos",
        "gallery_probe_failed",
        "follow_not_found",
        "follow_ack_pending",
        "follow_counter_full",
        "follow_service_stopped",
        "follow_service_failed",
        "probe_busy",
        "probe_timeout",
        "probe_invalid_data",
        "probe_cleanup_failed",
        "engine_missing",
        "engine_checksum_mismatch",
        "engine_verification_failed",
        "engine_output_too_large",
        "engine_output_invalid_utf8",
        "errNetwork",
        "errLogin",
        "errRateLimit",
        "errUnavailable",
        "errUnsupported",
        "errBlocked",
        "errExtractor",
        "errPageMissing",
        "errSpace",
        "errCover",
        "space_unknown",
        "invalid_proxy",
        "network_status_unknown",
        "waiting_connection",
        "waiting_unmetered",
        "network_cost_unknown",
        "history_save_failed",
    ]
    .contains(&key.as_str())
    {
        key
    } else {
        "follow_action_failed".into()
    }
}
pub fn now() -> Result<i64, String> {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|value| i64::try_from(value.as_millis()).ok())
        .ok_or_else(|| "follow_action_failed".into())
}
/// What the user asked to receive; requests without a choice follow videos.
pub fn engine(media: Option<&str>) -> Result<FollowEngine, String> {
    match media {
        None | Some("videos") => Ok(FollowEngine::YtDlp),
        Some("photos") => Ok(FollowEngine::Gallery),
        Some("both") => Ok(FollowEngine::Mixed),
        _ => Err("invalid_follow_request".into()),
    }
}
pub fn draft(url: &str, mode: &str, days: f64) -> Result<FollowedPage, String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    if url.len() > 8192
        || url.chars().any(char::is_control)
        || !days.is_finite()
        || !(0.02..=3650.0).contains(&days)
    {
        return Err("invalid_follow_request".into());
    }
    let url = qdlp_core::input::web_url(url).ok_or("invalid_url")?;
    let url = qdlp_core::follow::normalize_url(&url);
    let quality = qdlp_core::selection::mode_quality(mode)
        .flatten()
        .ok_or("invalid_follow_request")?;
    if quality.kind == qdlp_core::media::Kind::Photo {
        return Err("follow_photo_engine_required".into());
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "follow_action_failed")?
        .as_nanos();
    Ok(FollowedPage {
        id: format!(
            "follow-{stamp:x}-{:x}-{:x}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ),
        url,
        title: String::new(),
        thumbnail: None,
        engine: FollowEngine::YtDlp,
        quality,
        auto: false,
        days: qdlp_core::follow::clamp_days(days),
        last_check: 0,
        last_error: None,
        counter: 0,
        pending: vec![],
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_requests_have_native_unique_ids_and_fixed_initial_state_and_reject_invalid_input() {
        let first = draft("https://example.invalid/list", "video_720", 0.026).unwrap();
        let second = draft("https://example.invalid/list", "video_720", 1.0).unwrap();
        assert_ne!(first.id, second.id);
        assert!(qdlp_core::follow::safe_id(&first.id));
        assert_eq!(first.quality.height, 720);
        assert!(!first.auto);
        assert_eq!(first.days, 0.03);
        assert!(first.pending.is_empty());
        assert_eq!(first.counter, 0);
        for (url, mode, days) in [
            ("file:///synthetic", "video_720", 1.0),
            ("https://example.invalid/\n", "video_720", 1.0),
            ("https://example.invalid", "ask", 1.0),
            ("https://example.invalid", "video_720", f64::NAN),
            ("https://example.invalid", "video_720", 0.001),
        ] {
            assert!(draft(url, mode, days).is_err());
        }
    }
    #[test]
    fn page_view_exposes_counts_and_quality_without_sending_the_pending_collection() {
        let page = qdlp_core::follow::FollowedPage {
            id: "synthetic-page".into(),
            url: "https://example.invalid/list".into(),
            title: "Synthetic".into(),
            thumbnail: None,
            engine: qdlp_core::follow::FollowEngine::YtDlp,
            quality: qdlp_core::media::Quality::default(),
            auto: false,
            days: 1.0,
            last_check: 0,
            last_error: None,
            counter: 7,
            pending: (0..501)
                .map(|n| qdlp_core::selection::PlaylistEntry {
                    url: if n == 500 {
                        "http://127.0.0.1/private/final".into()
                    } else {
                        format!("https://example.invalid/private/{n}")
                    },
                    title: format!("Private title {n}"),
                    thumbnail: None,
                })
                .collect(),
        };
        let all_new = BTreeMap::from([
            (
                page.id.clone(),
                FollowNewEntries::from([
                    ("https://example.invalid/private/0".into(), None),
                    ("https://example.invalid/already-queued".into(), None),
                ]),
            ),
            (
                "retired-page".into(),
                FollowNewEntries::from([("https://example.invalid/former".into(), None)]),
            ),
        ]);
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-fixtures")
            .join(format!(
                "follow-overview-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        std::fs::create_dir_all(&root).unwrap();
        let store = FollowStore::open(&root).unwrap();
        let no_pages = overview(&store, &all_new).unwrap();
        assert_eq!(no_pages.pages_with_new, 0);
        assert_eq!(no_pages.new_downloads, 3);
        store.add(page, &[]).unwrap();
        let counts = overview(&store, &all_new).unwrap();
        assert_eq!(counts.pages_with_new, 1);
        assert_eq!(counts.new_downloads, 3);
        let value = serde_json::to_value(&counts.pages[0]).unwrap();
        assert_eq!(value["pending_count"], 501);
        assert_eq!(value["counter"], 7);
        assert_eq!(value["overflow"], true);
        assert_eq!(value["quality"]["kind"], "video");
        assert_eq!(value["new_downloads"], 2);
        assert_eq!(value["new_count"], 502);
        assert_eq!(value["pending_local_links"], true);
        assert!(!value.to_string().contains("private"));
        let mut protected_new = all_new.clone();
        let accepted = protected_new.get_mut("synthetic-page").unwrap();
        assert!(
            accepted
                .remove("https://example.invalid/private/0")
                .is_some()
        );
        accepted.insert(
            "gallery:fixture:1111111111111111111111111111111111111111".into(),
            Some(photo_mark("https://example.invalid/private/0")),
        );
        let protected = overview(&store, &protected_new).unwrap();
        assert_eq!(serde_json::to_value(&protected.pages[0]).unwrap(), value);
        let snapshot = store.get("synthetic-page").unwrap();
        let reused_address = "https://example.invalid/private/0";
        let new_identity = "gallery:fixture:2222222222222222222222222222222222222222";
        let pending_identities = BTreeMap::from([(reused_address.into(), new_identity.into())]);
        let accepted = protected_new.get_mut("synthetic-page").unwrap();
        let page = PageView::with_new_downloads(
            &snapshot.page,
            snapshot.needs_baseline,
            snapshot.pending_manual_photos,
            accepted,
            &pending_identities,
        );
        assert_eq!(page.new_downloads, 2);
        assert_eq!(page.new_count, 503);
        accepted.insert(new_identity.into(), Some(photo_mark(reused_address)));
        let page = PageView::with_new_downloads(
            &snapshot.page,
            snapshot.needs_baseline,
            snapshot.pending_manual_photos,
            accepted,
            &pending_identities,
        );
        assert_eq!(page.new_downloads, 3);
        assert_eq!(page.new_count, 503);
        assert_eq!(
            store
                .pending_page("synthetic-page", 500, 100)
                .unwrap()
                .entries[0]
                .title,
            "Private title 500"
        );
        assert_eq!(value["last_error"], serde_json::Value::Null);
        assert_eq!(
            safe_error(std::io::Error::other("C:/synthetic secret")),
            "follow_action_failed"
        );
    }
}
