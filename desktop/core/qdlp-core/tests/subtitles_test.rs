use qdlp_core::options::{
    SubtitleChoice, SubtitleTrack, language_of, subtitle_arguments, subtitle_container,
    subtitle_preselect, subtitle_tracks,
};
use serde_json::{Value, json};
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/subtitles.json")).unwrap()
}

#[test]
fn kotlin_tracks_exclude_chat_empty_and_translated_automatic_captions() {
    let data = vectors();
    let tracks = subtitle_tracks(&data["probe"]);
    assert_eq!(
        tracks.iter().map(|t| t.code.as_str()).collect::<Vec<_>>(),
        ["en", "es", "en-orig"]
    );
    assert_eq!(
        tracks.iter().map(|t| t.auto).collect::<Vec<_>>(),
        [false, false, true]
    );
    assert_eq!(tracks[2].label(), "English (auto)");
    assert_eq!(tracks[0].label(), "English");
    assert_eq!(
        subtitle_tracks(&data["automatic"])
            .iter()
            .map(|t| t.code.as_str())
            .collect::<Vec<_>>(),
        ["pt", "es"]
    );
    for root in [json!({}), json!({"subtitles":{},"automatic_captions":{}})] {
        assert!(subtitle_tracks(&root).is_empty());
    }
    let regional = subtitle_tracks(&data["regional"]);
    assert!(
        regional
            .iter()
            .find(|t| t.code == "es-419")
            .unwrap()
            .name
            .starts_with("Spanish")
    );
    assert!(
        regional
            .iter()
            .find(|t| t.code == "zh-Hans")
            .unwrap()
            .name
            .starts_with("Chinese")
    );
    let unknown = subtitle_tracks(&data["unknown"]);
    assert!(
        !unknown
            .iter()
            .find(|t| t.code == "xx-weird")
            .unwrap()
            .name
            .is_empty()
    );
    assert_eq!(
        unknown.iter().find(|t| t.code == "qq-orig").unwrap().name,
        "qq"
    );
}

#[test]
fn kotlin_preselection_remembers_available_codes_then_prefers_manual_language() {
    let data = vectors();
    let tracks = subtitle_tracks(&data["probe"]);
    for row in data["preselect"].as_array().unwrap() {
        let remembered: Vec<String> = serde_json::from_value(row[0].clone()).unwrap();
        assert_eq!(
            serde_json::to_value(subtitle_preselect(
                &tracks,
                &remembered,
                row[1].as_str().unwrap()
            ))
            .unwrap(),
            row[2]
        );
    }
    let tracks = [
        SubtitleTrack {
            code: "en-orig".into(),
            name: "English".into(),
            auto: true,
        },
        SubtitleTrack {
            code: "en".into(),
            name: "English".into(),
            auto: false,
        },
    ];
    assert_eq!(subtitle_preselect(&tracks, &[], "en"), ["en"]);
    assert!(subtitle_preselect(&[], &[], "es").is_empty());
    let german = [SubtitleTrack {
        code: "de".into(),
        name: "German".into(),
        auto: false,
    }];
    assert!(subtitle_preselect(&german, &[], "es").is_empty());
    assert_eq!(
        subtitle_preselect(&subtitle_tracks(&data["regional"]), &[], "es"),
        ["es-419"]
    );
    for row in data["language"].as_array().unwrap() {
        assert_eq!(
            language_of(row[0].as_str().unwrap()),
            row[1].as_str().unwrap()
        );
    }
}

#[test]
fn kotlin_subtitle_choice_storage_options_and_absence_match() {
    let data = vectors();
    for row in data["choices"].as_array().unwrap() {
        let choice = SubtitleChoice {
            codes: vec!["en".into(), "es-419".into()],
            mode: row[0].as_str().unwrap().into(),
            include_auto: row[3].as_bool().unwrap(),
        };
        assert_eq!(
            SubtitleChoice::decode(&choice.encode()),
            Some(choice.clone())
        );
        assert_eq!(subtitle_container(Some(&choice)), row[1].as_str().unwrap());
        let args = subtitle_arguments(Some(&choice)).unwrap();
        assert!(args.contains(&row[2].as_str().unwrap().to_owned()));
        assert_eq!(args.contains(&"--write-subs".into()), choice.mode == "file");
        assert_eq!(args.contains(&"--embed-subs".into()), choice.mode != "file");
        assert_eq!(
            args.contains(&"--write-auto-subs".into()),
            choice.include_auto
        );
        assert!(args.windows(2).any(|v| v == ["--sub-langs", "en,es-419"]));
        assert!(args.windows(2).any(|v| v == ["--convert-subs", "srt"]));
    }
    for text in data["invalidChoices"].as_array().unwrap() {
        assert!(SubtitleChoice::decode(text.as_str().unwrap()).is_none());
    }
    assert_eq!(
        SubtitleChoice::decode("unknown|en|0").unwrap().mode,
        "inside"
    );
    assert!(subtitle_arguments(None).unwrap().is_empty());
    assert_eq!(subtitle_container(None), "mp4");
    let empty = SubtitleChoice {
        codes: vec![],
        mode: "mkv".into(),
        include_auto: true,
    };
    assert!(subtitle_arguments(Some(&empty)).unwrap().is_empty());
    assert_eq!(subtitle_container(Some(&empty)), "mp4");
}
