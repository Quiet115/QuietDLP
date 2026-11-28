#![cfg(windows)]

use qdlp_core::{
    connectivity::NetworkState, media::Kind, phone_link::LinkRequest, settings::Settings,
};
use qdlp_engine::{
    phone_receiver::{
        PhoneAuth, PhoneDelivery, PhoneNotice, PhonePairing, PhoneResponse, PhoneRoute,
        ReviewReason, VerifiedPhoneRequest, cancel_phone_jobs_for_reset,
    },
    queue::{Queue, State},
    storage::AtomicStore,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const FIRST: &str = "f397d649-c0fe-4419-839a-b43454777107";
const OTHER: &str = "f397d649-c0fe-4419-839a-b43454777108";

fn request_id(index: u32) -> String {
    format!("07907bb4-ff20-4417-9e6b-{index:012}")
}

fn open_delivery(
    state: &Path,
    queue: Queue,
    notices: Option<tokio::sync::broadcast::Sender<PhoneNotice>>,
) -> std::io::Result<PhoneDelivery> {
    PhoneDelivery::open(state, queue, Arc::new(PhoneAuth::open(state)?), notices)
}

#[tokio::test]
#[ignore = "uses user DPAPI with a new synthetic pairing"]
async fn only_persisted_links_mark_activity_and_a_failed_mark_retries() {
    let (root, queue) = fixture();
    let state = root.join("state");
    let auth = Arc::new(PhoneAuth::open(&state).unwrap());
    let pairing = PhonePairing::default();
    let now = Instant::now();
    let code = pairing.issue(now).unwrap();
    let candidate = pairing.begin(&code, "Fixture", now).unwrap();
    let credentials = pairing.finish(candidate, true, now).unwrap();
    let device = credentials.device_id();
    auth.pair_confirmed(&credentials, true).unwrap();
    let paired_at = auth.paired_phones().unwrap()[0].paired_at.unwrap();
    let delivery = PhoneDelivery::open(&state, queue.clone(), auth.clone(), None).unwrap();
    let submit = |index, url| {
        delivery.handle(
            submission(device, index, url),
            &Settings::default(),
            Some(ReviewReason::AskOnPc),
        )
    };
    let has_sent = || auth.paired_phones().unwrap()[0].has_sent_link;

    let receipt_path = state.join("phone_links.json");
    fs::create_dir(&receipt_path).unwrap();
    assert_eq!(submit(1, "https://example.test/unsaved").status, 503);
    assert_eq!(has_sent(), Some(false));
    assert!(delivery.pending().unwrap().is_empty());
    fs::remove_dir(&receipt_path).unwrap();

    let devices_path = state.join("phone_devices.json");
    let parked = state.join("phone_devices-fixture-parked.json");
    fs::rename(&devices_path, &parked).unwrap();
    fs::create_dir(&devices_path).unwrap();
    assert_eq!(
        submit(1, "https://example.test/accepted").body["state"],
        "needs_confirmation"
    );
    assert_eq!(has_sent(), Some(false));
    assert_eq!(delivery.pending().unwrap().len(), 1);
    fs::remove_dir(&devices_path).unwrap();
    fs::rename(&parked, &devices_path).unwrap();

    assert_eq!(
        submit(2, "https://example.test/retry").body["state"],
        "needs_confirmation"
    );
    assert_eq!(has_sent(), Some(true));
    let reopened = PhoneAuth::open(&state).unwrap().paired_phones().unwrap();
    assert_eq!(reopened[0].paired_at, Some(paired_at));
    assert_eq!(reopened[0].has_sent_link, Some(true));
    let stored_after_mark = fs::read(&devices_path).unwrap();
    assert_eq!(
        submit(3, "https://example.test/later").body["state"],
        "needs_confirmation"
    );
    assert_eq!(fs::read(&devices_path).unwrap(), stored_after_mark);
    queue.shutdown().await;
}

#[tokio::test]
async fn resetting_a_damaged_phone_store_cancels_only_pending_phone_jobs() {
    let (root, queue) = fixture();
    let state = root.join("state");
    let delivery = open_delivery(&state, queue.clone(), None).unwrap();
    for (device, address) in [
        (FIRST, "https://example.test/one"),
        (OTHER, "https://example.test/two"),
    ] {
        let accepted = delivery.handle(submission(device, 1, address), &Settings::default(), None);
        assert_eq!(accepted.body["state"], "queued");
    }
    let manual = queue
        .enqueue("https://example.test/manual", Default::default())
        .unwrap();
    drop(delivery);
    fs::write(state.join("phone_links.json"), b"damaged receipt fixture").unwrap();

    cancel_phone_jobs_for_reset(&queue).await.unwrap();
    let rows = queue.items();
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows.iter()
            .filter(|row| row.state == State::Canceled)
            .count(),
        2
    );
    assert_eq!(
        rows.iter().find(|row| row.id == manual).unwrap().state,
        State::Queued
    );
    assert_eq!(
        fs::read(state.join("phone_links.json")).unwrap(),
        b"damaged receipt fixture"
    );
    queue.shutdown().await;
}

fn submission(device: &str, index: u32, url: &str) -> VerifiedPhoneRequest {
    let body =
        serde_json::json!({"v":1,"id":request_id(index),"url":url,"title":"Synthetic media"});
    VerifiedPhoneRequest {
        device_id: device.into(),
        route: PhoneRoute::Submit(LinkRequest::parse(&serde_json::to_vec(&body).unwrap()).unwrap()),
    }
}

fn status(
    delivery: &PhoneDelivery,
    settings: &Settings,
    device: &str,
    index: u32,
) -> PhoneResponse {
    delivery.handle(
        VerifiedPhoneRequest {
            device_id: device.into(),
            route: PhoneRoute::Status {
                id: request_id(index),
            },
        },
        settings,
        None,
    )
}

fn fixture() -> (PathBuf, Queue) {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let tag = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-data")
        .join(format!(
            "phone-delivery-{}-{tag}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("engine.txt"), b"offline queue fixture").unwrap();
    let queue = Queue::open(
        root.join("state"),
        root.join("result"),
        root.join("engine.txt"),
        1,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Offline);
    (root, queue)
}

#[tokio::test]
async fn identical_requests_use_one_queue_row_across_restart_and_detect_other_content() {
    let (root, queue) = fixture();
    let settings = Settings::default()
        .with_site_rule("example.test", "audio_mp3_192")
        .unwrap();
    let (notices, mut changes) = tokio::sync::broadcast::channel(8);
    let delivery =
        open_delivery(&root.join("state"), queue.clone(), Some(notices.clone())).unwrap();
    let sent = || submission(FIRST, 1, "https://example.test/sample");
    let accepted = delivery.handle(sent(), &settings, None);
    assert_eq!(accepted.status, 202);
    assert_eq!(accepted.body["state"], "queued");
    assert_eq!(queue.items()[0].quality.kind, Kind::Audio);
    assert_eq!(queue.items()[0].quality.audio_bitrate, 192);
    assert!(matches!(changes.try_recv(), Ok(PhoneNotice::Queued)));
    assert_eq!(
        delivery
            .handle(
                submission(FIRST, 1, "https://example.test/another"),
                &settings,
                None
            )
            .body["error"],
        "id_conflict"
    );
    assert_eq!(status(&delivery, &settings, OTHER, 1).status, 404);
    assert!(changes.try_recv().is_err());
    queue.shutdown().await;
    drop(delivery);
    drop(queue);

    let reopened_queue = Queue::open(
        root.join("state"),
        root.join("result"),
        root.join("engine.txt"),
        1,
    )
    .unwrap();
    let delivery =
        open_delivery(&root.join("state"), reopened_queue.clone(), Some(notices)).unwrap();
    assert_eq!(
        delivery.handle(sent(), &Settings::default(), None).body,
        accepted.body
    );
    assert_eq!(reopened_queue.items().len(), 1);
    assert!(changes.try_recv().is_err());
    assert_eq!(
        status(&delivery, &settings, FIRST, 1).body["state"],
        "queued"
    );
    let duplicate = delivery.handle(
        submission(OTHER, 1, "https://example.test/sample"),
        &settings,
        None,
    );
    assert_eq!(duplicate.body["reason"], "duplicate");
    assert!(duplicate.body["jobId"].is_null());
    assert!(matches!(changes.try_recv(), Ok(PhoneNotice::ReviewChanged)));
}

#[tokio::test]
async fn private_links_wait_for_confirmation_and_consumed_slots_are_released_on_denial() {
    let (root, queue) = fixture();
    let delivery = open_delivery(&root.join("state"), queue.clone(), None).unwrap();
    let settings = Settings::default();
    for index in 1..=20 {
        let response = delivery.handle(
            submission(FIRST, index, "http://127.0.0.1/sample"),
            &settings,
            None,
        );
        assert_eq!(response.status, 202);
        assert_eq!(response.body["reason"], "private_host");
        assert!(response.body["jobId"].is_null());
    }
    assert!(queue.items().is_empty());
    assert_eq!(
        delivery
            .handle(
                submission(FIRST, 21, "http://127.0.0.1/new"),
                &settings,
                None
            )
            .status,
        429
    );
    assert_eq!(
        status(&delivery, &settings, FIRST, 1).body["state"],
        "needs_confirmation"
    );
    let rejected = delivery.confirm(FIRST, &request_id(1), false, &settings);
    assert_eq!(
        rejected.body,
        serde_json::json!({"state":"cancelled","jobId":null,"reason":null})
    );
    assert_eq!(
        delivery
            .handle(
                submission(FIRST, 1, "http://127.0.0.1/sample"),
                &settings,
                None
            )
            .body,
        rejected.body
    );
    assert_eq!(
        status(&delivery, &settings, FIRST, 1).body["state"],
        "cancelled"
    );
    assert_eq!(
        delivery
            .handle(
                submission(FIRST, 21, "http://127.0.0.1/new"),
                &settings,
                None
            )
            .status,
        202
    );
    assert_eq!(
        delivery
            .handle(
                submission(OTHER, 1, "https://example.test/sample"),
                &settings,
                Some(ReviewReason::AskOnPc)
            )
            .body["reason"],
        "ask_on_pc"
    );
    let approved = delivery.confirm(OTHER, &request_id(1), true, &settings);
    assert_eq!(queue.items().len(), 1);
    assert_eq!(
        approved.body,
        serde_json::json!({"state":"queued","jobId":queue.items()[0].id,"reason":null})
    );
    assert_eq!(
        delivery
            .handle(
                submission(OTHER, 1, "https://example.test/sample"),
                &settings,
                Some(ReviewReason::AskOnPc),
            )
            .body,
        approved.body
    );
    assert_eq!(queue.items().len(), 1);
    assert_eq!(
        status(&delivery, &settings, OTHER, 1).body["state"],
        "queued"
    );
    queue.shutdown().await;
}

#[tokio::test]
async fn one_phone_cannot_add_a_two_hundred_and_first_receipt() {
    let (root, queue) = fixture();
    let state = root.join("state");
    let retained: Vec<_> = (1..=200)
        .map(|index| {
            let PhoneRoute::Submit(link) = submission(FIRST, index, "http://127.0.0.1/sample").route else {
                unreachable!("submission fixture must submit a link");
            };
            serde_json::json!({"device": FIRST, "link": link, "delivery": {"Canceled":"private_host"}})
        })
        .collect();
    AtomicStore::new(&state, "phone_links")
        .unwrap()
        .save(&retained)
        .unwrap();
    let delivery = open_delivery(&state, queue.clone(), None).unwrap();
    let settings = Settings::default();
    let result = delivery.handle(
        submission(FIRST, 201, "http://127.0.0.1/sample"),
        &settings,
        None,
    );
    assert_eq!(result.status, 429);
    assert_eq!(result.body["error"], "too_many");
    assert_eq!(status(&delivery, &settings, FIRST, 201).status, 404);
    assert_eq!(
        status(&delivery, &settings, FIRST, 1).body["state"],
        "cancelled"
    );
    assert_eq!(
        delivery
            .handle(
                submission(OTHER, 1, "http://127.0.0.1/sample"),
                &settings,
                None
            )
            .status,
        202
    );
    queue.shutdown().await;
}

#[tokio::test]
async fn only_finished_receipts_older_than_seven_days_expire_on_reopen() {
    let (root, queue) = fixture();
    let state = root.join("state");
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let expired = now - 7 * 24 * 60 * 60 - 1;
    let retained: Vec<_> = [
        (1, serde_json::json!({"Canceled":"private_host"}), Some(expired)),
        (2, serde_json::json!({"Canceled":"private_host"}), Some(now)),
        (3, serde_json::json!({"Review":"private_host"}), Some(expired)),
        (4, serde_json::json!({"Canceled":"private_host"}), None),
    ]
    .into_iter()
    .map(|(index, delivery, finished_at)| {
        let PhoneRoute::Submit(link) = submission(FIRST, index, "http://127.0.0.1/sample").route else {
            unreachable!("submission fixture must submit a link");
        };
        serde_json::json!({"device": FIRST, "link": link, "delivery": delivery, "finished_at": finished_at})
    })
    .collect();
    AtomicStore::new(&state, "phone_links")
        .unwrap()
        .save(&retained)
        .unwrap();
    let delivery = open_delivery(&state, queue.clone(), None).unwrap();
    let settings = Settings::default();
    assert_eq!(status(&delivery, &settings, FIRST, 1).status, 404);
    assert_eq!(
        status(&delivery, &settings, FIRST, 2).body["state"],
        "cancelled"
    );
    assert_eq!(
        status(&delivery, &settings, FIRST, 3).body["state"],
        "needs_confirmation"
    );
    assert_eq!(
        status(&delivery, &settings, FIRST, 4).body["state"],
        "cancelled"
    );
    queue.shutdown().await;
}

#[tokio::test]
async fn a_finished_queue_job_expires_its_receipt_but_keeps_the_history_row() {
    let (root, queue) = fixture();
    let state = root.join("state");
    let delivery = open_delivery(&state, queue.clone(), None).unwrap();
    let settings = Settings::default();
    let submitted = delivery.handle(
        submission(FIRST, 1, "https://example.test/sample"),
        &settings,
        None,
    );
    let id = submitted.body["jobId"].as_str().unwrap();
    queue.pause(id).await.unwrap();
    queue.cancel(id).await.unwrap();
    queue.shutdown().await;
    drop(delivery);
    drop(queue);

    let store = AtomicStore::new(&state, "queue").unwrap();
    let mut queue_rows = store
        .load::<Vec<serde_json::Value>>()
        .unwrap()
        .unwrap()
        .value;
    let completed = queue_rows[0]["phone_finished_at"].as_u64().unwrap();
    queue_rows[0]["phone_finished_at"] = (completed - 7 * 24 * 60 * 60 - 1).into();
    store.save(&queue_rows).unwrap();
    let queue = Queue::open(
        state.clone(),
        root.join("result"),
        root.join("engine.txt"),
        1,
    )
    .unwrap();
    let delivery = open_delivery(&state, queue.clone(), None).unwrap();
    assert_eq!(status(&delivery, &settings, FIRST, 1).status, 404);
    assert_eq!(queue.items()[0].id, id);
    assert_eq!(queue.items()[0].state, qdlp_engine::queue::State::Canceled);
    queue.shutdown().await;
}

#[tokio::test]
async fn removing_a_phone_retires_its_queued_jobs_and_keeps_the_other_phone() {
    let (root, queue) = fixture();
    let state = root.join("state");
    let delivery = open_delivery(&state, queue.clone(), None).unwrap();
    let settings = Settings::default();
    let removed = delivery.handle(
        submission(FIRST, 1, "https://example.test/removed"),
        &settings,
        None,
    );
    let unaffected = delivery.handle(
        submission(OTHER, 1, "https://example.test/unaffected"),
        &settings,
        None,
    );
    assert_eq!(removed.status, 202);
    assert_eq!(unaffected.status, 202);

    delivery.revoke_device(FIRST).await.unwrap();
    assert_eq!(status(&delivery, &settings, FIRST, 1).status, 404);
    let backup = fs::read_to_string(state.join("phone_links.bak")).unwrap();
    assert!(!backup.contains(FIRST));
    assert!(backup.contains(OTHER));
    assert_eq!(
        status(&delivery, &settings, OTHER, 1).body["state"],
        "queued"
    );
    assert_eq!(
        queue
            .items()
            .iter()
            .find(|row| Some(row.id.as_str()) == removed.body["jobId"].as_str())
            .unwrap()
            .state,
        qdlp_engine::queue::State::Canceled
    );
    drop(delivery);
    let delivery = open_delivery(&state, queue.clone(), None).unwrap();
    assert_eq!(status(&delivery, &settings, FIRST, 1).status, 404);
    assert_eq!(
        status(&delivery, &settings, OTHER, 1).body["state"],
        "queued"
    );
    queue.shutdown().await;
}

#[tokio::test]
async fn removing_a_phone_stops_an_active_download_and_preserves_its_completed_output() {
    use qdlp_engine::queue::State;
    let (root, offline) = fixture();
    offline.shutdown().await;
    drop(offline);
    let state = root.join("state");
    let queue = Queue::open(
        state.clone(),
        root.join("result"),
        env!("CARGO_BIN_EXE_fake-engine").into(),
        1,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Unmetered);
    let settings = Settings::default();
    let delivery = open_delivery(&state, queue.clone(), None).unwrap();
    let mut changes = queue.subscribe();
    let completed = delivery.handle(
        submission(FIRST, 1, "https://93.184.216.34/trim"),
        &settings,
        None,
    );
    let complete_id = completed.body["jobId"].as_str().unwrap();
    let first_output = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if let Some(media) = queue
                .items()
                .into_iter()
                .find(|row| row.id == complete_id)
                .and_then(|row| row.output)
            {
                return media;
            }
            changes.recv().await.unwrap();
        }
    })
    .await
    .unwrap();
    let active = delivery.handle(
        submission(FIRST, 2, "https://93.184.216.34/policy-active"),
        &settings,
        None,
    );
    let active_id = active.body["jobId"].as_str().unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while queue
            .items()
            .iter()
            .all(|row| row.id != active_id || row.state != State::Downloading)
        {
            changes.recv().await.unwrap();
        }
    })
    .await
    .unwrap();

    delivery.revoke_device(FIRST).await.unwrap();
    assert_eq!(status(&delivery, &settings, FIRST, 1).status, 404);
    assert_eq!(status(&delivery, &settings, FIRST, 2).status, 404);
    assert!(
        queue
            .items()
            .iter()
            .any(|row| row.id == active_id && row.state == State::Canceled)
    );
    assert!(
        queue
            .items()
            .iter()
            .any(|row| row.id == complete_id && row.state == State::Done)
    );
    assert!(first_output.matches().unwrap());
    queue.shutdown().await;
}

#[tokio::test]
async fn a_queued_phone_link_requires_a_valid_destination_before_the_engine_starts() {
    use qdlp_engine::queue::State;

    let (root, offline) = fixture();
    offline.shutdown().await;
    drop(offline);
    let state = root.join("state");
    let queue = Queue::open(
        state.clone(),
        root.join("result"),
        env!("CARGO_BIN_EXE_fake-engine").into(),
        1,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Offline);
    let delivery = open_delivery(&state, queue.clone(), None).unwrap();
    let settings = Settings::default();
    let mut changes = queue.subscribe();
    let accepted = delivery.handle(
        submission(FIRST, 1, "https://192.0.0.20/sample"),
        &settings,
        None,
    );
    assert_eq!(accepted.body["state"], "queued");
    let id = accepted.body["jobId"].as_str().unwrap();

    queue.configure_network(true, NetworkState::Unmetered);
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let change = changes.recv().await.unwrap();
            if change.item.id == id {
                assert_ne!(change.item.state, State::Downloading);
                if change.item.state == State::Failed {
                    break;
                }
            }
        }
    })
    .await
    .unwrap();
    let result = status(&delivery, &settings, FIRST, 1);
    assert_eq!(result.body["state"], "failed");
    assert_eq!(result.body["error"], "phone_destination_blocked");
    assert!(queue.items()[0].output.is_none());

    let local = delivery.handle(
        submission(FIRST, 2, "http://127.0.0.1:9/trim"),
        &settings,
        None,
    );
    assert_eq!(local.body["reason"], "private_host");
    let approved = delivery.confirm(FIRST, &request_id(2), true, &settings);
    let id = approved.body["jobId"].as_str().unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let change = changes.recv().await.unwrap();
            if change.item.id == id && change.item.state == State::Done {
                break;
            }
        }
    })
    .await
    .unwrap();
    assert_eq!(status(&delivery, &settings, FIRST, 2).body["state"], "done");
    queue.shutdown().await;
}

#[tokio::test]
async fn a_phone_download_cannot_inherit_the_pc_process_proxy_environment() {
    use qdlp_engine::queue::State;

    let (root, offline) = fixture();
    offline.shutdown().await;
    drop(offline);
    let state = root.join("state");
    let queue = Queue::open(
        state.clone(),
        root.join("result"),
        env!("CARGO_BIN_EXE_fake-engine").into(),
        1,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Unmetered);
    let settings = Settings::default();
    let delivery = open_delivery(&state, queue.clone(), None).unwrap();
    let mut changes = queue.subscribe();
    let accepted = delivery.handle(
        submission(FIRST, 1, "https://93.184.216.34/engine-network-settings"),
        &settings,
        None,
    );
    let id = accepted.body["jobId"].as_str().unwrap();
    let output = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let row = changes.recv().await.unwrap().item;
            if row.id == id && matches!(row.state, State::Done | State::Failed) {
                assert_eq!(row.state, State::Done);
                break row.output.unwrap();
            }
        }
    })
    .await
    .unwrap();
    let observed: serde_json::Value =
        serde_json::from_slice(&fs::read(output.path).unwrap()).unwrap();
    assert_eq!(observed["inherited_proxy_keys"], serde_json::json!([]));
    assert_eq!(
        observed["gated_proxy_keys"],
        serde_json::json!(["ALL_PROXY", "HTTPS_PROXY", "HTTP_PROXY"])
    );
    assert_eq!(observed["proxy_is_loopback_gate"], true);
    assert_eq!(observed["restricted_ffmpeg_input"], true);
    assert_eq!(observed["helpers_only_from_package_and_system"], true);
    assert_eq!(observed["http_only_format"], true);
    queue.shutdown().await;
}

#[tokio::test]
async fn a_phone_download_that_asks_for_a_local_destination_fails_even_if_the_engine_succeeds() {
    use qdlp_engine::queue::State;

    let (root, offline) = fixture();
    offline.shutdown().await;
    drop(offline);
    let state = root.join("state");
    let destination = root.join("result");
    let queue = Queue::open(
        state.clone(),
        destination.clone(),
        env!("CARGO_BIN_EXE_fake-engine").into(),
        1,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Unmetered);
    let settings = Settings::default();
    let delivery = open_delivery(&state, queue.clone(), None).unwrap();
    let mut changes = queue.subscribe();
    for (number, outcome) in [(1, "success"), (2, "failure")] {
        let accepted = delivery.handle(
            submission(
                FIRST,
                number,
                &format!("https://93.184.216.34/gate-refusal/{outcome}"),
            ),
            &settings,
            None,
        );
        let id = accepted.body["jobId"].as_str().unwrap();
        let row = tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                let row = changes.recv().await.unwrap().item;
                if row.id == id && matches!(row.state, State::Done | State::Failed) {
                    break row;
                }
            }
        })
        .await
        .unwrap();
        assert_eq!(row.state, State::Failed, "{outcome}");
        assert!(row.output.is_none(), "{outcome}");
        // The engine message carried the credential of the gate; none of it is kept.
        assert_eq!(row.message.as_deref(), Some("phone_destination_blocked"));
        assert_eq!(
            status(&delivery, &settings, FIRST, number).body["error"],
            "phone_destination_blocked"
        );
    }
    assert!(
        !destination.exists() || fs::read_dir(&destination).unwrap().next().is_none(),
        "nothing may be published"
    );
    queue.shutdown().await;
}

#[tokio::test]
async fn revocation_keeps_the_receipt_until_queue_cancellation_survives_a_save_failure() {
    use qdlp_engine::queue::State;

    let (root, offline) = fixture();
    offline.shutdown().await;
    drop(offline);
    let state = root.join("state");
    let queue = Queue::open(
        state.clone(),
        root.join("result"),
        env!("CARGO_BIN_EXE_fake-engine").into(),
        1,
    )
    .unwrap();
    queue.configure_network(true, NetworkState::Unmetered);
    let settings = Settings::default();
    let delivery = open_delivery(&state, queue.clone(), None).unwrap();
    let mut changes = queue.subscribe();
    let accepted = delivery.handle(
        submission(FIRST, 1, "https://93.184.216.34/policy-active"),
        &settings,
        None,
    );
    let id = accepted.body["jobId"].as_str().unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let item = changes.recv().await.unwrap().item;
            if item.id == id && item.state == State::Downloading {
                break;
            }
        }
    })
    .await
    .unwrap();

    let backup = state.join("queue.bak");
    let saved_backup = state.join("test-held-backup");
    fs::rename(&backup, &saved_backup).unwrap();
    fs::create_dir(&backup).unwrap();
    assert!(delivery.revoke_device(FIRST).await.is_err());
    assert_eq!(status(&delivery, &settings, FIRST, 1).status, 200);
    fs::remove_dir(&backup).unwrap();
    fs::rename(&saved_backup, &backup).unwrap();

    delivery.revoke_device(FIRST).await.unwrap();
    assert_eq!(status(&delivery, &settings, FIRST, 1).status, 404);
    queue.shutdown().await;
    drop(delivery);
    drop(queue);
    let reopened = Queue::open(
        state,
        root.join("result"),
        env!("CARGO_BIN_EXE_fake-engine").into(),
        1,
    )
    .unwrap();
    assert_eq!(reopened.items()[0].state, State::Canceled);
    reopened.shutdown().await;
}
