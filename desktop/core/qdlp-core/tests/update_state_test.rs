use qdlp_core::update_state::{UpdateNotice, UpdateOperationState};
use serde_json::Value;
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/update-state.json")).unwrap()
}
#[test]
fn android_notice_cases_keep_the_original_start_and_never_restart_after_rendering() {
    let notice = UpdateNotice::new(5000);
    for row in vectors()["timer"].as_array().unwrap() {
        let now = row[0].as_i64().unwrap();
        assert_eq!(notice.remaining_ms(now), row[1].as_u64().unwrap());
        assert!((notice.fraction(now) - row[2].as_f64().unwrap()).abs() < 0.000001);
        assert_eq!(notice.seconds_left(now), row[3].as_u64().unwrap());
        assert_eq!(notice.visible(now), row[4].as_bool().unwrap());
    }
    assert!(!UpdateNotice::default().visible(5000));
    let mut closed = notice.clone();
    closed.close();
    assert!(!closed.visible(6000));
    assert_eq!(UpdateNotice::new(5000).remaining_ms(12000), 13000);
    let values: std::collections::HashSet<_> = (0..=20000)
        .step_by(100)
        .map(|now| (UpdateNotice::new(0).stepped_fraction(now) * 20.0).round() as u32)
        .collect();
    assert_eq!(values.len(), 21);
    assert_eq!(notice.stepped_fraction(5000), 1.0);
    assert_eq!(notice.stepped_fraction(25000), 0.0);
    assert_eq!(UpdateNotice::new(i64::MIN).remaining_ms(i64::MAX), 0);
    assert_eq!(UpdateNotice::new(i64::MAX).remaining_ms(i64::MIN), 20000);
}
#[test]
fn android_operation_cases_remain_visible_independently_of_the_expired_notice() {
    assert!(!UpdateNotice::new(1000).visible(22000));
    for row in vectors()["operation"].as_array().unwrap() {
        let operation = UpdateOperationState::new(row[0].as_i64().unwrap() as i32, row[1].as_str());
        assert_eq!(operation.progress.map(u64::from), row[2].as_u64());
        assert_eq!(operation.message.as_deref(), row[3].as_str());
        assert_eq!(operation.visible(), row[4].as_bool().unwrap());
        assert_eq!(
            operation,
            UpdateOperationState::new(row[0].as_i64().unwrap() as i32, row[1].as_str())
        );
    }
}
