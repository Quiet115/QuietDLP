use qdlp_engine::instance::fixture_identifier;
mod common;
#[test]
fn fixture_namespaces_never_equal_production_and_use_the_canonical_data_directory() {
    let root = common::directory("instance-id");
    let production = "app.quietdlp.desktop";
    let first = fixture_identifier(production, &root).unwrap();
    assert_ne!(first, production);
    assert!(first.starts_with("app.quietdlp.desktop.fixture."));
    assert_eq!(
        fixture_identifier(production, &root.join(".")).unwrap(),
        first
    );
    let second = common::directory("instance-id");
    assert_ne!(fixture_identifier(production, &second).unwrap(), first);
    assert!(fixture_identifier(production, &root.join("missing")).is_err());
}
