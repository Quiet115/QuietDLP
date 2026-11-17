use qdlp_core::options::{
    CATEGORIES, DEFAULT_CATEGORIES, SponsorChoice, chapter_arguments, chapter_mode,
    clean_categories, is_chapter_file, sponsor_mode,
};
use serde_json::Value;
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/sponsor.json")).unwrap()
}

#[test]
fn kotlin_sponsor_defaults_codes_storage_and_mode_fallbacks() {
    let data = vectors();
    assert_eq!(
        serde_json::to_value(DEFAULT_CATEGORIES).unwrap(),
        data["default"]
    );
    assert!(
        DEFAULT_CATEGORIES
            .iter()
            .all(|category| CATEGORIES.contains(category))
    );
    assert_eq!(
        clean_categories(&[
            "outro".into(),
            "nonsense".into(),
            "sponsor".into(),
            "outro".into()
        ]),
        ["sponsor", "outro"]
    );
    assert!(clean_categories(&[]).is_empty());
    let choice = SponsorChoice::decode("mark|sponsor,intro").unwrap();
    assert_eq!(SponsorChoice::decode(&choice.encode()), Some(choice));
    for text in data["invalid"].as_array().unwrap() {
        assert!(SponsorChoice::decode(text.as_str().unwrap()).is_none());
    }
    assert_eq!(sponsor_mode(None), None);
    assert_eq!(sponsor_mode(Some("explode")), None);
    for id in ["remove", "mark"] {
        assert_eq!(sponsor_mode(Some(id)), Some(id));
    }
    assert_eq!(chapter_mode(None), "off");
    assert_eq!(chapter_mode(Some("what")), "off");
    for id in ["off", "embed", "split"] {
        assert_eq!(chapter_mode(Some(id)), id);
    }
}

#[test]
fn kotlin_chapter_arguments_keep_exact_flags_and_embed_only_once() {
    let data = vectors();
    for row in data["arguments"].as_array().unwrap() {
        let choice = row[0].as_str().and_then(SponsorChoice::decode);
        assert_eq!(
            serde_json::to_value(chapter_arguments(
                choice.as_ref(),
                row[1].as_str().unwrap(),
                "/d"
            ))
            .unwrap(),
            row[2]
        );
    }
    let split = chapter_arguments(None, "split", "/data/dl/1");
    assert_eq!(
        split,
        [
            "--split-chapters",
            "-o",
            "chapter:/data/dl/1/%(title).50B - %(section_number)02d %(section_title).60B.%(ext)s"
        ]
    );
    let empty = SponsorChoice {
        mode: "remove".into(),
        categories: vec![],
    };
    assert!(chapter_arguments(Some(&empty), "off", "/d").is_empty());
    for row in data["chapterFiles"].as_array().unwrap() {
        assert_eq!(
            is_chapter_file(row[0].as_str().unwrap()),
            row[1].as_bool().unwrap()
        );
    }
}
