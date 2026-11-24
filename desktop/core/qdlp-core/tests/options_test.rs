use qdlp_core::{media::Kind, options::*};
use serde_json::json;
#[test]
fn chapter_splitting_is_an_explicit_video_option_with_compatible_timing() {
    use qdlp_core::media::{Quality, TrimRange};
    let options: DownloadOptions = serde_json::from_value(json!({"split_chapters":true})).unwrap();
    assert!(
        options
            .arguments(&Quality::default())
            .unwrap()
            .iter()
            .any(|arg| arg == "--split-chapters")
    );
    let audio = Quality {
        kind: Kind::Audio,
        ..Quality::default()
    };
    assert_eq!(
        options.arguments(&audio).unwrap_err(),
        "invalid_video_options"
    );
    assert_eq!(
        options
            .validate_timing(Some(TrimRange { start: 1, end: 2 }))
            .unwrap_err(),
        "video_options_with_trim"
    );
    let mixed: DownloadOptions = serde_json::from_value(
        json!({"split_chapters":true,"subtitles":{"codes":["en"],"mode":"file","include_auto":false}}),
    )
    .unwrap();
    assert_eq!(
        mixed.arguments(&Quality::default()).unwrap_err(),
        "chapter_split_conflict"
    );
}

#[test]
fn subtitle_catalog_names_preserve_original_tracks_and_fallbacks() {
    let root = json!({"title":"Example", "subtitles":{
        "nl":[{"name":"Site Dutch"}], "tr":[{}],
        "unknown":[{"name":"Site language"}], "es-419":[{}]
    }, "automatic_captions":{"uk-orig":[{}], "en":[{}]}});
    let names = |code: &str| match code {
        "nl" => Some("Dutch".to_owned()),
        "tr" => Some("Turkish".to_owned()),
        "uk" => Some("Ukrainian".to_owned()),
        _ => None,
    };
    let probe = qdlp_core::media::media_probe_with_names(&root.to_string(), names).unwrap();
    let tracks: Vec<SubtitleTrack> = serde_json::from_value(probe["subtitles"].clone()).unwrap();
    assert_eq!(
        tracks.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
        [
            "Dutch",
            "Site language",
            "Spanish (Latin America)",
            "Turkish",
            "Ukrainian"
        ]
    );
    assert!(tracks[..4].iter().all(|t| !t.auto));
    assert_eq!(tracks[4].code, "uk-orig");
    assert!(tracks[4].auto);
    for invalid in [
        "".to_owned(),
        "  ".to_owned(),
        "x".repeat(513),
        "bad\nname".to_owned(),
    ] {
        let tracks = subtitle_tracks_with_names(&root, |_| Some(invalid.clone()));
        assert_eq!(
            tracks.iter().find(|t| t.code == "unknown").unwrap().name,
            "Site language"
        );
    }
}
#[test]
fn embedded_video_options_are_bounded_and_do_not_enable_multifile_outputs() {
    use qdlp_core::media::Quality;
    let value = json!({"subtitles":{"codes":["es-419","en"],"mode":"mkv","include_auto":true},"embed_chapters":true});
    let options: DownloadOptions = serde_json::from_value(value.clone()).unwrap();
    let args = options.arguments(&Quality::default()).unwrap();
    for flag in [
        "--embed-subs",
        "--write-auto-subs",
        "--embed-chapters",
        "--remux-video",
    ] {
        assert!(args.contains(&flag.to_owned()));
    }
    assert!(
        args.windows(2)
            .any(|pair| pair == ["--sub-langs", "es-419,en"])
    );
    assert!(
        args.windows(2)
            .any(|pair| pair == ["--merge-output-format", "mkv"])
    );
    assert!(args.windows(2).any(|pair| pair == ["--remux-video", "mkv"]));
    assert!(!args.contains(&"--write-subs".to_owned()));
    assert!(!args.contains(&"--split-chapters".to_owned()));
    let mut invalid = value.clone();
    for codes in [
        json!([]),
        json!(["es.*"]),
        json!(["all"]),
        json!(["live_chat"]),
        json!(["en", "en"]),
        json!(["--exec"]),
        json!(vec!["en"; 9]),
    ] {
        invalid["subtitles"]["codes"] = codes;
        let options: DownloadOptions = serde_json::from_value(invalid.clone()).unwrap();
        assert_eq!(
            options.arguments(&Quality::default()).unwrap_err(),
            "invalid_subtitle_choice"
        );
    }
    invalid = value.clone();
    invalid["subtitles"]["mode"] = json!("archive");
    assert!(
        serde_json::from_value::<DownloadOptions>(invalid)
            .unwrap()
            .arguments(&Quality::default())
            .is_err()
    );
    let mut separate = value.clone();
    separate["subtitles"]["mode"] = json!("file");
    let args = serde_json::from_value::<DownloadOptions>(separate)
        .unwrap()
        .arguments(&Quality::default())
        .unwrap();
    assert!(args.iter().any(|argument| argument == "--write-subs"));
    assert!(
        args.windows(2)
            .any(|pair| pair == ["--convert-subs", "srt"])
    );
    assert!(!args.iter().any(|argument| argument == "--remux-video"));
    let audio = Quality {
        kind: Kind::Audio,
        ..Default::default()
    };
    assert!(options.arguments(&audio).is_err());
    let old: DownloadOptions =
        serde_json::from_value(json!({"cover":false,"music_tags":false})).unwrap();
    assert!(old.arguments(&Quality::default()).unwrap().is_empty());
}
#[test]
fn kotlin_music_noise_arguments_and_template() {
    let v = contract_vectors();
    for row in v["music"]["titles"].as_array().unwrap() {
        assert_eq!(
            clean_music_title(row[0].as_str().unwrap()),
            row[1].as_str().unwrap()
        );
    }
    for row in v["music"]["artists"].as_array().unwrap() {
        assert_eq!(
            clean_music_artist(row[0].as_str().unwrap()),
            row[1].as_str().unwrap()
        );
    }
    assert_eq!(music_template(""), v["music"]["template"].as_str().unwrap());
    let args = music_arguments();
    let mut i = 0;
    let mut parse = 0;
    let mut replace = 0;
    while i < args.len() {
        assert!(args[i].is_ascii());
        match args[i].as_str() {
            "--parse-metadata" => {
                parse += 1;
                i += 2
            }
            "--replace-in-metadata" => {
                replace += 1;
                i += 4
            }
            _ => panic!("unexpected metadata argument"),
        }
    }
    assert_eq!((parse, replace), (3, 3));
    let split = args.iter().position(|s| s.starts_with("title:")).unwrap();
    assert!(
        split
            < args
                .iter()
                .position(|s| s == "%(artist,nameA,uploader)s:%(meta_artist)s")
                .unwrap()
    );
    assert!(
        args.iter()
            .position(|s| s == "%(track,nameT,title)s:%(meta_title)s")
            .unwrap()
            < args
                .iter()
                .position(|s| s == "--replace-in-metadata")
                .unwrap()
    );
    assert!(args.iter().all(|s| s.is_ascii()));
    assert_eq!(
        music_template(""),
        "%(meta_artist).60B - %(meta_title).100B%(playlist_index& - {}|)s.%(ext)s"
    );
    assert!(music_template(" (0m30s-0m40s)").contains("100B (0m30s-0m40s)%(playlist_index"));
}
#[test]
fn kotlin_cover_format_and_square_options() {
    for fmt in ["best", "m4a", "mp3", "opus", "alac", "flac", "wav"] {
        assert_eq!(!cover_arguments(Kind::Audio, fmt).is_empty(), fmt != "wav");
    }
    assert!(cover_arguments(Kind::Photo, "m4a").is_empty());
    let video = cover_arguments(Kind::Video, "m4a");
    assert!(video.contains(&"--embed-thumbnail".into()));
    assert!(video.contains(&"jpg".into()));
    assert!(!video.contains(&"--ppa".into()));
    assert!(
        cover_arguments(Kind::Audio, "mp3")
            .last()
            .unwrap()
            .contains("min(iw,ih)")
    );
    let args = cover_arguments(Kind::Audio, "mp3");
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--embed-thumbnail" {
            i += 1;
        } else {
            assert!(["--convert-thumbnails", "--ppa"].contains(&args[i].as_str()));
            assert!(
                args.get(i + 1)
                    .is_some_and(|value| !value.is_empty() && !value.starts_with("--"))
            );
            i += 2;
        }
    }
}
#[test]
fn kotlin_subtitle_probe_preselection_and_modes() {
    let root = json!({"subtitles":{"es":[{"name":"Spanish"}],"en":[{"name":"English"}],"live_chat":[{}],"fr":[]},"automatic_captions":{"en-orig":[{"name":"English (Original)"}],"en":[{}],"de":[{}],"fr":[{}]}});
    let tracks = subtitle_tracks(&root);
    assert_eq!(
        tracks.iter().map(|t| t.code.as_str()).collect::<Vec<_>>(),
        ["en", "es", "en-orig"]
    );
    assert_eq!(
        tracks.iter().map(|t| t.auto).collect::<Vec<_>>(),
        [false, false, true]
    );
    assert_eq!(
        subtitle_preselect(&tracks, &["es".into(), "ja".into()], "en"),
        ["es"]
    );
    assert_eq!(subtitle_preselect(&tracks, &[], "es"), ["es"]);
    assert_eq!(subtitle_preselect(&tracks, &[], "ja"), ["en"]);
    assert!(subtitle_preselect(&[], &[], "es").is_empty());
    let regional = subtitle_tracks(&json!({"subtitles":{"es-419":[{}],"zh-Hans":[{}]}}));
    assert!(regional[0].name.starts_with("Chinese"));
    assert_eq!(subtitle_preselect(&regional, &[], "es"), ["es-419"]);
    assert_eq!(
        subtitle_tracks(&json!({"automatic_captions":{"es":[{}],"pt":[{}]}}))
            .iter()
            .map(|t| t.code.as_str())
            .collect::<Vec<_>>(),
        ["pt", "es"]
    );
    for (mode, container, flag) in [
        ("inside", "mp4", "--embed-subs"),
        ("mkv", "mkv", "--embed-subs"),
        ("file", "mp4", "--write-subs"),
    ] {
        let c = SubtitleChoice {
            codes: vec!["en".into(), "es-419".into()],
            mode: mode.into(),
            include_auto: true,
        };
        assert_eq!(SubtitleChoice::decode(&c.encode()), Some(c.clone()));
        assert_eq!(c.container(), container);
        let args = c.arguments().unwrap();
        assert!(args.contains(&flag.into()));
        assert!(args.contains(&"--write-auto-subs".into()));
        assert_eq!(
            args.iter().filter(|s| s.as_str() == "--write-subs").count(),
            usize::from(mode == "file")
        );
    }
    for s in ["", "inside||0", "garbage"] {
        assert!(SubtitleChoice::decode(s).is_none());
    }
    assert!(
        SubtitleChoice {
            codes: vec!["--exec".into()],
            mode: "inside".into(),
            include_auto: false
        }
        .arguments()
        .is_err()
    );
}
#[test]
fn kotlin_sponsor_categories_modes_chapters_and_host_boundaries() {
    assert_eq!(
        clean_categories(&["outro".into(), "nonsense".into(), "sponsor".into()]),
        ["sponsor", "outro"]
    );
    for s in [
        "",
        "remove|",
        "explode|sponsor",
        "remove|nonsense",
        "remove",
    ] {
        assert!(SponsorChoice::decode(s).is_none());
    }
    let mark = SponsorChoice::decode("mark|sponsor,intro").unwrap();
    assert_eq!(SponsorChoice::decode(&mark.encode()), Some(mark.clone()));
    for u in [
        "https://www.youtube.com/watch?v=a",
        "https://youtu.be/a",
        "https://music.youtube.com/a",
        "https://m.youtube.com/shorts/a",
    ] {
        assert!(sponsor_supports(u));
    }
    for u in [
        "https://vimeo.com/123",
        "https://notyoutube.com/a",
        "https://youtube.com.evil.example/a",
    ] {
        assert!(!sponsor_supports(u));
    }
    assert_eq!(
        chapter_arguments(
            Some(&SponsorChoice::decode("remove|sponsor,selfpromo").unwrap()),
            "off",
            "/d"
        ),
        ["--sponsorblock-remove", "sponsor,selfpromo"]
    );
    assert_eq!(
        chapter_arguments(Some(&mark), "off", "/d"),
        ["--sponsorblock-mark", "sponsor,intro", "--embed-chapters"]
    );
    assert_eq!(
        chapter_arguments(Some(&mark), "embed", "/d")
            .iter()
            .filter(|s| s.as_str() == "--embed-chapters")
            .count(),
        1
    );
    let split = chapter_arguments(None, "split", "/data/dl/1");
    assert_eq!(split[0], "--split-chapters");
    assert!(split[2].starts_with("chapter:/data/dl/1/"));
    assert!(!split.contains(&"--embed-chapters".into()));
    assert!(chapter_arguments(None, "off", "/d").is_empty());
    for (name, expected) in [
        ("My video - 03 The middle part.mp4", true),
        ("My video - 12 Outro.m4a", true),
        ("My video.mp4", false),
        ("Artist - Title.m4a", false),
    ] {
        assert_eq!(is_chapter_file(name), expected);
    }
}

fn contract_vectors() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../spec/vectors/module-contracts.json")).unwrap()
}
