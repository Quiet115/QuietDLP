use qdlp_core::connectivity::NetworkState;
#[test]
fn automatic_retries_are_bounded_and_only_for_actionable_connection_failures() {
    use qdlp_core::connectivity::{NETWORK_RETRY_WAIT_SECONDS, network_retry_delay};
    for (attempt, seconds) in [(0, 5), (1, 10), (2, 15), (3, 20), (4, 25), (5, 30)] {
        assert_eq!(
            network_retry_delay("ERROR: Connection reset by peer", attempt),
            Some(seconds)
        );
    }
    assert_eq!(network_retry_delay("ERROR: Connection reset", 6), None);
    assert_eq!(
        network_retry_delay("ERROR: Connection reset", u32::MAX),
        None
    );
    assert_eq!(NETWORK_RETRY_WAIT_SECONDS, 1800);
    for error in [
        "ERROR: HTTP Error 429: Too Many Requests",
        "ERROR: HTTP Error 429: connection reset",
        "ERROR: Sign in required: connection reset",
        "ERROR: HTTP Error 403",
        "ERROR: no space left",
        "history_save_failed",
        "engine_checksum_mismatch",
    ] {
        assert_eq!(network_retry_delay(error, 0), None);
    }
}
#[test]
fn connection_and_cost_unknown_are_explicit_and_metered_permission_never_means_online() {
    use NetworkState::*;
    for (state, restricted, expected) in [
        (Unmetered, true, None),
        (Unmetered, false, None),
        (Metered, true, Some("waiting_unmetered")),
        (Metered, false, None),
        (CostUnknown, true, Some("network_cost_unknown")),
        (CostUnknown, false, None),
        (Offline, true, Some("waiting_connection")),
        (Offline, false, Some("waiting_connection")),
        (Unknown, true, Some("network_status_unknown")),
        (Unknown, false, Some("network_status_unknown")),
    ] {
        assert_eq!(state.waiting_key(restricted), expected);
    }
}
