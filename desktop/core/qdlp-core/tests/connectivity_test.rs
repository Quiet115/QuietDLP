use qdlp_core::connectivity::NetworkState;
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
