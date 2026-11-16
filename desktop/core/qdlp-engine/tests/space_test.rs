use qdlp_core::gate::{Space, space_status};
use qdlp_engine::space::available_bytes;
mod common;
#[test]
fn available_space_uses_the_destination_volume_and_failure_remains_unknown() {
    let root = common::directory("space");
    let available = available_bytes(&root);
    assert!(available.is_some());
    assert!(!matches!(space_status(available), Space::Unknown));
    assert_eq!(available_bytes(&root.join("nonexistent-volume/path")), None);
}
