use qdlp_core::settings_search::{SearchEntry, normalize, search};
use serde_json::Value;
fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/settings-search.json")).unwrap()
}
fn entries(key: &str) -> Vec<SearchEntry> {
    serde_json::from_value(fixture()[key].clone()).unwrap()
}
#[test]
fn kotlin_case_accents_both_languages_synonyms_all_words_and_empty_queries() {
    let entries = entries("entries");
    for case in fixture()["queries"].as_array().unwrap() {
        let actual = search(case[0].as_str().unwrap(), &entries)
            .iter()
            .map(|entry| entry.id.as_str())
            .collect::<Vec<_>>();
        let expected: Vec<String> = serde_json::from_value(case[1].clone()).unwrap();
        assert_eq!(actual, expected);
    }
}
#[test]
fn kotlin_title_matches_rank_first_and_equal_tab_matches_keep_original_order() {
    assert_eq!(
        search("battery", &entries("ranking"))
            .iter()
            .map(|entry| entry.id.as_str())
            .collect::<Vec<_>>(),
        ["b", "a"]
    );
    assert_eq!(
        search("wi-fi", &entries("tabs"))
            .iter()
            .map(|entry| entry.id.as_str())
            .collect::<Vec<_>>(),
        ["queue-wifi", "follow-wifi"]
    );
}
#[test]
fn canonical_decomposition_removes_only_nonspacing_marks() {
    for case in fixture()["normalize"].as_array().unwrap() {
        assert_eq!(
            normalize(case[0].as_str().unwrap()),
            case[1].as_str().unwrap()
        );
    }
}
