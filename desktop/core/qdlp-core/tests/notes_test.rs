use qdlp_core::notes::{NoteBlock, NoteStyle, parse_notes};
use serde_json::Value;
#[test]
fn kotlin_release_notes_golden_cases() {
    let v: Value =
        serde_json::from_str(include_str!("../../../spec/vectors/release-notes.json")).unwrap();
    for row in v["cases"].as_array().unwrap() {
        let expected: Vec<NoteBlock> = serde_json::from_value(row["expected"].clone()).unwrap();
        assert_eq!(
            parse_notes(row["input"].as_str().unwrap()).unwrap(),
            expected,
            "{}",
            row["name"]
        );
    }
}
#[test]
fn kotlin_two_and_four_space_nesting() {
    for input in ["- a\n  - b\n    - c\n- d", "- a\n    - b\n        - c\n- d"] {
        let depths: Vec<_> = parse_notes(input)
            .unwrap()
            .into_iter()
            .filter_map(|b| {
                if let NoteBlock::Item { depth, .. } = b {
                    Some(depth)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(depths, [0, 1, 2, 0]);
    }
}
#[test]
fn kotlin_markdown_debris_is_not_shown_as_plain_text() {
    for input in [
        "**Feedback** tab\n\n## What's new in 1.4.1\n\n- **About tab**: the last tab\n- *Version* in `Updates`\n  - nested **deep**",
        "5 * 3 = 15 and **unclosed bold",
        "an `unclosed tick and ***triple",
        "####### seven hashes\n##\n#",
        "~~struck~~ and ~~half",
        "* * \n- \n**\n__\n``",
        "Full Changelog: https://github.com/example/project/compare/v1...v2",
    ] {
        for block in parse_notes(input).unwrap() {
            let spans = match block {
                NoteBlock::Heading { spans, .. }
                | NoteBlock::Paragraph { spans }
                | NoteBlock::Item { spans, .. } => spans,
                _ => vec![],
            };
            let shown: String = spans
                .iter()
                .filter(|s| s.style != NoteStyle::Code)
                .map(|s| s.text.as_str())
                .collect();
            assert!(!shown.contains(['*', '`']));
            assert!(!shown.starts_with('#'));
            assert!(!shown.contains("~~"));
        }
    }
}
#[test]
fn kotlin_real_note_and_explicit_size_limit() {
    let notes = "## What's new in 1.4.1\n\n- **About tab**: the last tab in Settings shows the app version.\n- **Version in Updates**: the tab now ends with the installed version.\n";
    let blocks = parse_notes(notes).unwrap();
    assert_eq!(blocks.len(), 3);
    if let NoteBlock::Item { spans, .. } = &blocks[1] {
        assert_eq!(spans[0].text, "About tab");
        assert_eq!(spans[0].style, NoteStyle::Bold);
        assert!(spans[1].text.starts_with(": the last tab"));
    } else {
        panic!("expected list item")
    };
    assert!(parse_notes("").unwrap().is_empty());
    assert!(parse_notes(&"雪".repeat(200000)).is_err());
}
