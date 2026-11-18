use qdlp_core::gate::{Gate, Space, format_bytes, space_status};
#[test]
fn kotlin_space_message_keeps_the_remaining_size_and_clamps_negative_values() {
    assert_eq!(
        qdlp_core::gate::space_message(50 * 1024 * 1024),
        "Not enough free space (50 MB left). Free some up and retry."
    );
    assert_eq!(
        qdlp_core::gate::space_message(-5),
        "Not enough free space (0 MB left). Free some up and retry."
    );
}
#[test]
fn kotlin_gate_limit_and_drop_while_running() {
    let g = Gate::new(5);
    let a = g.try_acquire().unwrap();
    let b = g.try_acquire().unwrap();
    let c = g.try_acquire().unwrap();
    assert_eq!(g.in_use(), 3);
    g.set_limit(1);
    assert!(g.try_acquire().is_none());
    drop(a);
    drop(b);
    assert!(g.try_acquire().is_none());
    drop(c);
    assert!(g.try_acquire().is_some());
    assert_eq!(g.in_use(), 0);
    g.set_limit(0);
    assert_eq!(g.limit(), 1);
    assert_eq!(Gate::new(0).limit(), 1);
}
#[test]
fn kotlin_gate_only_allows_limit_and_drop_releases_exactly_once() {
    let g = Gate::new(2);
    let a = g.try_acquire().unwrap();
    let b = g.try_acquire().unwrap();
    assert!(g.try_acquire().is_none());
    drop(a);
    let c = g.try_acquire().unwrap();
    assert_eq!(g.in_use(), 2);
    drop((b, c));
    assert_eq!(g.in_use(), 0);
}
#[test]
fn space_unknown_is_distinct_from_zero_and_sizes_match_kotlin() {
    let mb = 1024 * 1024;
    assert_eq!(space_status(None), Space::Unknown);
    assert_eq!(space_status(Some(0)), Space::Low);
    assert_eq!(space_status(Some(299 * mb)), Space::Low);
    assert_eq!(space_status(Some(300 * mb)), Space::Enough);
    assert_eq!(format_bytes(120 * mb), "120 MB");
    assert_eq!(format_bytes(1536 * mb), "1.5 GB");
    assert_eq!(format_bytes(0), "0 MB");
}
