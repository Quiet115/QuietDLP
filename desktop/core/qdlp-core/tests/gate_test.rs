use qdlp_core::gate::{Gate, Space, format_bytes, space_status};
#[test]
fn kotlin_space_message_keeps_the_remaining_size_and_clamps_negative_values() {
    for row in contract_vectors()["spaceMessages"].as_array().unwrap() {
        assert_eq!(
            qdlp_core::gate::space_message(row[0].as_i64().unwrap()),
            row[1].as_str().unwrap()
        );
    }
}
#[test]
fn kotlin_gate_limit_and_drop_while_running() {
    let vector = contract_vectors();
    let v = &vector["gate"];
    let g = Gate::new(v["initialLimit"].as_u64().unwrap() as usize);
    let a = g.try_acquire().unwrap();
    let b = g.try_acquire().unwrap();
    let c = g.try_acquire().unwrap();
    assert_eq!(g.in_use(), v["acquire"].as_u64().unwrap() as usize);
    g.set_limit(v["lowerLimit"].as_u64().unwrap() as usize);
    assert!(g.try_acquire().is_none());
    drop(a);
    drop(b);
    assert!(g.try_acquire().is_none());
    drop(c);
    assert!(g.try_acquire().is_some());
    assert_eq!(g.in_use(), 0);
    g.set_limit(0);
    assert_eq!(g.limit(), v["clampedZero"].as_u64().unwrap() as usize);
    assert_eq!(
        Gate::new(0).limit(),
        v["clampedZero"].as_u64().unwrap() as usize
    );
    assert_eq!(
        Gate::new(9).limit(),
        v["clampedHigh"].as_u64().unwrap() as usize
    );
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
    for row in contract_vectors()["spaceFormat"].as_array().unwrap() {
        assert_eq!(
            format_bytes(row[0].as_u64().unwrap()),
            row[1].as_str().unwrap()
        );
    }
}

fn contract_vectors() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../spec/vectors/module-contracts.json")).unwrap()
}
