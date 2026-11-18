use qdlp_core::{
    history::*,
    media::{Kind, Quality, TrimRange},
};
use serde_json::{Value, json};
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/history.json")).unwrap()
}
fn item(id: &str, group: Option<&str>, index: i32, state: HistoryState) -> HistoryItem {
    let mut i = HistoryItem::new(
        id,
        format!("https://example.test/{id}"),
        format!("T {id}"),
        Quality::default(),
        state,
    );
    i.details.group_id = group.map(str::to_owned);
    i.details.group_index = index;
    i
}
#[test]
fn kotlin_history_round_trip_preserves_all_fields_and_old_records() {
    let v = vectors();
    let rows = decode_history(&v["rich"].to_string()).unwrap().items;
    let a = &rows[0];
    assert_eq!(a.id, "a");
    assert_eq!(a.quality.kind, Kind::Audio);
    assert_eq!(a.quality.audio_bitrate, 128);
    assert_eq!(a.progress, 100);
    assert_eq!(a.saved_uris.len(), 2);
    assert_eq!(a.details.group_id.as_deref(), Some("G"));
    assert_eq!(a.details.group_index, 7);
    assert!(a.details.wifi_only);
    assert!(a.details.photo_video);
    assert_eq!(a.details.trim, Some(TrimRange { start: 30, end: 40 }));
    assert!(a.details.subs.as_ref().unwrap().include_auto);
    assert_eq!(a.details.chapters, "embed");
    assert_eq!(a.details.photo_limit, 0);
    assert!(a.details.fresh);
    assert_eq!(a.details.follow_id.as_deref(), Some("page-1"));
    assert_eq!(a.details.mime.as_deref(), Some("audio/mpeg"));
    assert!(a.details.cover);
    assert!(a.details.sponsor.is_some());
    assert_eq!(a.details.login_host.as_deref(), Some("example.test"));
    assert_eq!(
        decode_history(&encode_history(&rows).unwrap())
            .unwrap()
            .items,
        rows
    );
    let old = decode_history(&v["legacy"].to_string()).unwrap().items;
    assert_eq!(old[0].saved_uris, ["content://synthetic/9"]);
    assert_eq!(old[0].quality.audio_bitrate, 0);
    assert!(!old[0].details.photo_video);
    assert!(old[0].details.group_id.is_none());
    assert_eq!(old[0].details.group_index, 0);
    assert!(!old[0].details.wifi_only);
    assert!(old[0].details.follow_id.is_none());
    assert!(!old[0].details.fresh);
    assert!(old[0].details.trim.is_none());
    assert!(old[0].details.subs.is_none());
    let mut failed = a.clone();
    failed.id = "failed".into();
    failed.state = HistoryState::Failed;
    failed.progress = 0;
    failed.message = Some("Boom".into());
    let canceled = item("canceled", None, 0, HistoryState::Canceled);
    let decoded =
        decode_history(&encode_history(&[failed.clone(), canceled.clone()]).unwrap()).unwrap();
    assert_eq!(decoded.items, vec![failed, canceled]);
    assert_eq!(
        decoded.items[0].details.login_host.as_deref(),
        Some("example.test")
    );
    assert_eq!(
        decode_history(&v["oldClip"].to_string()).unwrap().items[0].id,
        "x"
    );
}
#[test]
fn kotlin_interruption_legacy_conversion_bad_rows_and_explicit_limit() {
    let rows = vec![
        item("a", None, 0, HistoryState::Done),
        item("b", None, 0, HistoryState::Failed),
        item("c", None, 0, HistoryState::Canceled),
        item("d", None, 0, HistoryState::Downloading),
    ];
    let mut v: Value = serde_json::from_str(&encode_history(&rows).unwrap()).unwrap();
    v.as_array_mut().unwrap().push(json!({"id":"bad"}));
    let back = decode_history(&v.to_string()).unwrap();
    assert_eq!(back.items.len(), 4);
    assert_eq!(back.omitted, 1);
    assert_eq!(back.items[3].state, HistoryState::Failed);
    assert_eq!(back.items[3].message.as_deref(), Some("Interrupted"));
    assert!(!back.items[3].is_active());
    let mut converted = rows[0].clone();
    converted.url = "quietdlp-convert:content://synthetic".into();
    assert!(converted.is_conversion());
    assert!(!rows[0].is_conversion());
    assert!(decode_history("not json").is_err());
    assert!(decode_history("").is_err());
    let many: Vec<_> = (0..1000)
        .map(|n| item(&format!("p{n}"), Some("G"), n, HistoryState::Done))
        .collect();
    assert_eq!(
        decode_history(&encode_history(&many).unwrap())
            .unwrap()
            .items
            .len(),
        1000
    );
    let many = vec![rows[0].clone(); 3050];
    assert!(encode_history(&many).is_err());
}
#[test]
fn kotlin_groups_preserve_first_position_member_order_cover_counts_and_keys() {
    let mut c = item("c", Some("g"), 2, HistoryState::Queued);
    c.details.group_title = Some("My list".into());
    let mut b = item("b", Some("g"), 1, HistoryState::Done);
    b.saved_uris = vec!["content://synthetic".into()];
    let rows = vec![
        item("solo1", None, 0, HistoryState::Done),
        c,
        item("a", Some("g"), 0, HistoryState::Failed),
        item("solo2", None, 0, HistoryState::Done),
        b,
    ];
    let groups = history_rows(&rows);
    assert_eq!(groups.len(), 3);
    assert!(!groups[0].group);
    assert!(groups[1].group);
    assert_eq!(groups[1].title, "My list");
    assert_eq!(
        groups[1]
            .items
            .iter()
            .map(|i| i.id.as_str())
            .collect::<Vec<_>>(),
        ["a", "b", "c"]
    );
    assert_eq!(groups[1].cover().unwrap().id, "b");
    assert_eq!(groups[1].done(), 1);
    assert_eq!(groups[1].failed(), 1);
    assert_eq!(groups[1].active(), 1);
    assert_eq!(groups[2].items[0].id, "solo2");
    let singles = vec![
        item("a", Some("g"), 0, HistoryState::Done),
        item("x", None, 0, HistoryState::Done),
    ];
    assert!(history_rows(&singles).iter().all(|r| !r.group));
    let collision = vec![
        item("g:group", None, 0, HistoryState::Done),
        item("a", Some("group"), 0, HistoryState::Done),
        item("b", Some("group"), 1, HistoryState::Done),
    ];
    let keys: std::collections::HashSet<_> = history_rows(&collision)
        .iter()
        .map(|r| r.key.clone())
        .collect();
    assert_eq!(keys.len(), 2);
    let mut completed = item("b", Some("g"), 1, HistoryState::Done);
    completed.saved_uris = vec!["content://synthetic".into()];
    let counted = vec![
        item("a", Some("g"), 0, HistoryState::Failed),
        completed,
        item("c", Some("g"), 2, HistoryState::Downloading),
        item("d", Some("g"), 3, HistoryState::Queued),
    ];
    let grouped = history_rows(&counted);
    assert_eq!(grouped[0].items.len(), 4);
    assert_eq!(
        (grouped[0].done(), grouped[0].failed(), grouped[0].active()),
        (1, 1, 2)
    );
    assert_eq!(grouped[0].cover().unwrap().id, "b");
}
#[test]
fn kotlin_group_waiting_ignores_unstarted_retries_and_other_groups() {
    let rows = vec![
        item("a", Some("g"), 0, HistoryState::Downloading),
        item("b", Some("g"), 1, HistoryState::Downloading),
        item("c", Some("g"), 2, HistoryState::Processing),
    ];
    assert!(!must_wait(&rows, &rows[0], |_| true));
    assert!(must_wait(&rows, &rows[1], |_| true));
    assert!(must_wait(&rows, &rows[2], |_| true));
    let mut rows = rows;
    rows[0].state = HistoryState::Done;
    rows[1].state = HistoryState::Failed;
    assert!(!must_wait(&rows, &rows[2], |_| true));
    assert!(!must_wait(
        &rows,
        &item("solo", None, 0, HistoryState::Done),
        |_| true
    ));
    rows[0].state = HistoryState::Queued;
    assert!(!must_wait(&rows, &rows[2], |id| id != "a"));
    assert!(must_wait(&rows, &rows[2], |_| true));
    rows[0].details.group_id = Some("other".into());
    assert!(!must_wait(&rows, &rows[2], |_| true));
}
#[test]
fn kotlin_history_search_and_duplicate_file_existence() {
    let mut audio = item("2", None, 0, HistoryState::Done);
    audio.title = "Lofi beats to study".into();
    audio.url = "https://soundcloud.com/x/lofi".into();
    audio.quality.kind = Kind::Audio;
    audio.saved_uris = vec![
        "content://synthetic/1".into(),
        "content://synthetic/2".into(),
    ];
    let mut zoo = item("1", None, 0, HistoryState::Done);
    zoo.title = "Me at the zoo".into();
    zoo.url = "https://www.youtube.com/watch?v=aaa".into();
    let rows = vec![zoo, audio];
    for (q, ids) in [
        ("", vec!["1", "2"]),
        ("   ", vec!["1", "2"]),
        ("ZOO", vec!["1"]),
        ("soundcloud", vec!["2"]),
        ("audio", vec!["2"]),
        ("lofi study", vec!["2"]),
        ("lofi zoo", vec![]),
    ] {
        assert_eq!(
            filter_history(&rows, q)
                .iter()
                .map(|i| i.id.as_str())
                .collect::<Vec<_>>(),
            ids
        );
    }
    assert!(
        find_duplicate(
            &rows,
            "https://soundcloud.com/x/lofi?si=x",
            Kind::Audio,
            |_| true
        )
        .is_some()
    );
    let mut all = rows.clone();
    let mut third = item("3", None, 0, HistoryState::Done);
    third.title = "Video by someone".into();
    third.url = "https://www.instagram.com/reel/abc/".into();
    all.push(third);
    assert_eq!(
        filter_history(&all, "instagram")
            .iter()
            .map(|i| i.id.as_str())
            .collect::<Vec<_>>(),
        ["3"]
    );
    assert!(
        find_duplicate(&rows, "https://soundcloud.com/x/lofi", Kind::Video, |_| {
            true
        })
        .is_none()
    );
    assert!(
        find_duplicate(&rows, "https://soundcloud.com/x/lofi", Kind::Audio, |p| !p
            .ends_with('2'))
        .is_none()
    );
    let mut active = rows[1].clone();
    active.state = HistoryState::Downloading;
    active.saved_uris.clear();
    assert!(find_duplicate(&[active.clone()], &active.url, Kind::Audio, |_| false).is_some());
    active.state = HistoryState::Failed;
    assert!(find_duplicate(&[active.clone()], &active.url, Kind::Audio, |_| true).is_none());
    let mut photo = item("photos", None, 0, HistoryState::Done);
    photo.url = "https://x.com/a".into();
    photo.quality.kind = Kind::Photo;
    photo.saved_uris = vec!["content://m/1".into(), "content://m/2".into()];
    assert!(find_duplicate(&[photo.clone()], &photo.url, Kind::Photo, |_| true).is_some());
    assert!(
        find_duplicate(&[photo.clone()], &photo.url, Kind::Photo, |file| file
            != "content://m/2")
        .is_none()
    );
}
