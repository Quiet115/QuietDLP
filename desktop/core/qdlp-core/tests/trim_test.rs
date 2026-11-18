use qdlp_core::media::TrimRange;
#[test]
fn all_seven_android_trim_cases_match_shared_vectors() {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/vectors/trim.json")).unwrap();
    for row in cases["parse"].as_array().unwrap() {
        assert_eq!(
            TrimRange::parse_time(row[0].as_str().unwrap()),
            Some(row[1].as_i64().unwrap() as i32)
        );
    }
    for text in cases["invalid"].as_array().unwrap() {
        assert_eq!(TrimRange::parse_time(text.as_str().unwrap()), None);
    }
    for row in cases["labels"].as_array().unwrap() {
        let range = TrimRange {
            start: row[0].as_i64().unwrap() as i32,
            end: row[1].as_i64().unwrap() as i32,
        };
        assert_eq!(range.file_label(), row[2]);
        assert_eq!(TrimRange::decode(&range.encode()), Some(range));
    }
    for row in cases["format"].as_array().unwrap() {
        assert_eq!(
            TrimRange::format_time(row[0].as_i64().unwrap() as i32),
            row[1]
        );
    }
    for row in cases["choose"].as_array().unwrap() {
        assert_eq!(
            TrimRange::choose(
                row[0].as_i64().unwrap() as i32,
                row[1].as_i64().unwrap() as i32,
                row[2].as_i64().unwrap() as i32
            )
            .is_some(),
            row[3].as_bool().unwrap()
        );
    }
    for text in cases["invalidStorage"].as_array().unwrap() {
        assert_eq!(TrimRange::decode(text.as_str().unwrap()), None);
    }
}
#[test]
fn typed_trim_rejects_invalid_times_and_whole_media_is_an_explicit_no_op() {
    for (start, end, duration) in [
        ("-1", "20", 200),
        ("1:60", "90", 200),
        ("30", "20", 200),
        ("10", "300", 200),
        ("10", "20", 0),
        ("10", "20", -1),
    ] {
        assert_eq!(
            TrimRange::from_times(start, end, duration),
            Err("invalid_trim_range".into())
        );
    }
    assert_eq!(TrimRange::from_times("0", "3:20", 200).unwrap(), None);
    assert_eq!(
        TrimRange::from_times(" 00:30 ", "40", 200).unwrap(),
        Some(TrimRange { start: 30, end: 40 })
    );
    assert_eq!(TrimRange::parse_time("596523:14:07"), Some(i32::MAX));
    assert_eq!(TrimRange::parse_time("596523:14:08"), None);
}
#[test]
fn trim_arguments_and_names_are_fixed_and_invalid_structs_cannot_be_executed() {
    let trim = TrimRange { start: 30, end: 40 };
    assert_eq!(trim.length(), Some(10));
    assert_eq!(
        trim.arguments().unwrap(),
        ["--download-sections", "*30-40", "--force-keyframes-at-cuts"]
    );
    assert_eq!(trim.file_label(), " (0m30s-0m40s)");
    for range in [
        TrimRange { start: -1, end: 20 },
        TrimRange { start: 40, end: 30 },
        TrimRange { start: 20, end: 20 },
    ] {
        assert_eq!(range.length(), None);
        assert!(range.arguments().is_err());
    }
}
