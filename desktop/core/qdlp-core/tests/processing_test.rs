use qdlp_core::{media::slideshow_canvas, processing::*};
use serde_json::{Value, json};
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/processing.json")).unwrap()
}
#[test]
fn kotlin_slideshow_song_choices_duration_and_silent_fade_are_preserved() {
    assert_eq!(SLIDESHOW_MAX_IMAGES, 30);
    assert_eq!(
        SLIDESHOW_SONG_LENGTHS,
        &[(0, "Whole song"), (45, "45 s"), (30, "30 s"), (15, "15 s")]
    );
    assert_eq!(slideshow_total_ms(5, 6.0), Some(30_000));
    assert_eq!(slideshow_total_ms(1, 4.5678), Some(4_567));
    assert_eq!(slideshow_total_ms(0, 4.0), Some(0));
    assert_eq!(slideshow_total_ms(31, 3.0), None);
    for seconds in [f64::NAN, f64::INFINITY, -1.0, 90.001] {
        assert_eq!(slideshow_total_ms(1, seconds), None);
    }
    let args =
        slideshow_command(&["a.jpg".into()], "s.m4a", "o.mp4", 640, 800, 45.0, true).unwrap();
    assert_eq!(
        args[args.iter().position(|arg| arg == "-af").unwrap() + 1],
        "afade=t=out:st=43.000:d=2"
    );
    let args =
        slideshow_command(&["a.jpg".into()], "s.m4a", "o.mp4", 640, 800, 45.0, false).unwrap();
    assert!(!args.iter().any(|arg| arg == "-af"));
    assert_eq!(slideshow_canvas(1000, 6000), (320, 1920));
}
#[test]
fn kotlin_storyboard_grid_endpoints_and_safe_parser() {
    let sb = Storyboard {
        width: 320,
        height: 180,
        columns: 3,
        rows: 3,
        fragments: (0..12)
            .map(|n| Fragment {
                url: format!("https://i.example/{n}.jpg"),
                duration: 17.75,
            })
            .collect(),
    };
    assert!((sb.interval() - 17.75 / 9.0).abs() < 1e-9);
    for r in vectors()["frames"].as_array().unwrap() {
        assert_eq!(
            sb.locate(r[0].as_f64().unwrap(), 213),
            Some((
                r[1].as_u64().unwrap() as usize,
                r[2].as_u64().unwrap() as u32,
                r[3].as_u64().unwrap() as u32
            ))
        );
    }
    assert_eq!(sb.locate(213.0, 213).unwrap().0, 11);
    assert_eq!(sb.locate(213.0, 213), sb.locate(999.0, 213));
    assert_eq!(sb.locate(40.0, 40).unwrap().0, 2);
    assert!(sb.locate(5.0, 0).is_none());
    assert!(
        Storyboard {
            columns: 0,
            rows: 0,
            fragments: vec![],
            ..sb.clone()
        }
        .locate(1.0, 10)
        .is_none()
    );
    assert!(
        Storyboard {
            fragments: vec![Fragment {
                url: "https://x/a.jpg".into(),
                duration: 0.0
            }],
            ..sb.clone()
        }
        .locate(1.0, 10)
        .is_none()
    );
    let format = |id: &str, w: u32, url: &str| json!({"format_id":id,"width":w,"height":w*9/16,"columns":3,"rows":3,"fragments":[{"url":url,"duration":17.75}]});
    let root = json!({"formats":[format("sb1",160,"https://a/b.jpg"),format("sb0",320,"https://a/c.jpg")]});
    assert_eq!(Storyboard::parse(&root).unwrap().width, 320);
    assert!(Storyboard::parse(&json!({"formats":[format("sb0",320,"file:///synthetic"),format("sb1",0,"https://a/x")]})).is_none());
    assert!(Storyboard::parse(&json!({})).is_none());
    let mut largest = format("sb0", 320, "https://a/c0.jpg");
    largest["fragments"] = json!([{"url":"https://a/c0.jpg","duration":17.75},{"url":"https://a/c1.jpg","duration":17.75},{"url":"https://a/c2.jpg","duration":17.75}]);
    let root = json!({"title":"T","formats":[format("sb1",160,"https://a/b0.jpg"),largest]});
    let parsed = Storyboard::parse(&root).unwrap();
    assert_eq!(parsed.columns, 3);
    assert_eq!(parsed.fragments.len(), 3);
    let probe = qdlp_core::media::media_probe(&root.to_string()).unwrap();
    assert!(!probe["storyboard"].is_null());
    assert!(qdlp_core::media::media_probe(r#"{"title":"T"}"#).unwrap()["storyboard"].is_null());
    assert!(Storyboard::parse(&json!({"formats":[format("sb0",320,"http://insecure/a.jpg"),{"format_id":"sb1","fragments":[]}]})).is_none());
}
#[test]
fn kotlin_ffmpeg_duration_progress_and_error_lines() {
    for row in vectors()["duration"].as_array().unwrap() {
        assert_eq!(ffmpeg_duration(row[0].as_str().unwrap()), row[1].as_i64());
    }
    assert_eq!(ffmpeg_done("out_time_us=1234567"), Some(1234));
    assert_eq!(ffmpeg_done("out_time_us=N/A"), None);
    assert_eq!(ffmpeg_done("out_time=00:00:01.23"), None);
    for (done, total, want) in [
        (5000, 10000, 50),
        (10000, 10000, 99),
        (-5, 10000, 0),
        (5000, 0, -1),
        (i64::MAX, 1, 99),
    ] {
        assert_eq!(ffmpeg_percent(done, total), want);
    }
    assert_eq!(
        ffmpeg_error(&[
            "Stream mapping:",
            "Unknown encoder 'libfoo'",
            "frame=0",
            "fps=0.00",
            "progress=end",
            ""
        ]),
        "Unknown encoder 'libfoo'"
    );
    assert_eq!(ffmpeg_error(&["frame=0", "progress=end"]), "ffmpeg failed");
    assert_eq!(
        ffmpeg_error(&[
            r#"CANNOT LINK EXECUTABLE "/data/app/~~x==/com.quietdlp.app-y==/lib/arm64/libffmpeg.so": library "libc++_shared.so" not found: needed by /a/librubberband.so"#,
            " "
        ]),
        r#"Can't start ffmpeg: library "libc++_shared.so" not found: needed by /a/librubberband.so"#
    );
    assert_eq!(ffmpeg_error(&[&"x".repeat(500)]).len(), 200);
}
#[test]
fn kotlin_slideshow_duration_canvas_fade_arguments_and_names() {
    for row in vectors()["seconds"].as_array().unwrap() {
        assert!(
            (seconds_per_image(
                row[0].as_i64().unwrap(),
                row[1].as_u64().unwrap() as usize,
                row[2].as_u64().unwrap() as u32
            ) - row[3].as_f64().unwrap())
            .abs()
                < 0.001
        );
    }
    for r in vectors()["canvas"].as_array().unwrap() {
        assert_eq!(
            slideshow_canvas(r[0].as_u64().unwrap() as u32, r[1].as_u64().unwrap() as u32),
            (r[2].as_u64().unwrap() as u32, r[3].as_u64().unwrap() as u32)
        );
    }
    assert!(cuts_song(88900, 45000));
    assert!(!cuts_song(88900, 88900));
    assert!(!cuts_song(2000, 6000));
    let args = slideshow_command(
        &["a.jpg".into(), "b.png".into(), "c.webp".into()],
        "song.m4a",
        "out.mp4",
        1080,
        1350,
        4.5,
        true,
    )
    .unwrap();
    assert_eq!(args.iter().filter(|s| s.as_str() == "-loop").count(), 3);
    assert_eq!(args.iter().filter(|s| s.as_str() == "-i").count(), 4);
    assert!(args.contains(&"4.500".into()));
    assert!(args.contains(&"3:a:0".into()));
    let input = args.iter().rposition(|arg| arg == "-i").unwrap();
    assert_eq!(args[input + 1], "song.m4a");
    assert_eq!(args[input - 2], "-stream_loop");
    assert!(
        args[args
            .iter()
            .position(|arg| arg == "-filter_complex")
            .unwrap()
            + 1]
        .contains("concat=n=3")
    );
    assert!(args.contains(&"-shortest".into()) && args.contains(&"-progress".into()));
    assert!(args.contains(&"afade=t=out:st=11.500:d=2".into()));
    assert_eq!(args.last().unwrap(), "out.mp4");
    assert_eq!(slideshow_name("Drawing (+4 more)"), "Drawing (video).mp4");
    assert_eq!(slideshow_name("Drawing"), "Drawing (video).mp4");
    assert_eq!(slideshow_name("a/b"), "a b (video).mp4");
    assert!(slideshow_command(&[], "a", "o", 2, 2, 3.0, false).is_err());
}
#[test]
fn kotlin_convert_targets_are_unique_complete_and_ordered() {
    let all = convert_targets();
    let ids: std::collections::HashSet<_> = all.iter().map(|t| &t.id).collect();
    assert_eq!(ids.len(), all.len());
    assert_eq!(
        all.iter()
            .map(|t| (&t.label, &t.ext))
            .collect::<std::collections::HashSet<_>>()
            .len(),
        all.len()
    );
    assert_eq!(all.iter().filter(|t| t.id.starts_with("a-")).count(), 10);
    for target in &all {
        let a = target.command("in", "out");
        assert!(a.contains(&"-nostdin".into()));
        assert!(a.contains(&"-y".into()));
        assert_eq!(a[a.iter().position(|arg| arg == "in").unwrap() - 1], "-i");
        assert!(a.contains(&"-progress".into()));
        assert_eq!(a.last().unwrap(), "out");
        if target.id.starts_with("a-") {
            assert!(!target.slow);
            assert!(a.contains(&"-vn".into()));
            assert!(a.contains(&"-map_metadata".into()));
        } else if ["v-mkv", "v-mp4-copy"].contains(&target.id.as_str()) {
            assert!(!target.slow);
            assert!(a.contains(&"-c".into()) && a.contains(&"copy".into()));
        } else {
            assert!(target.slow);
        }
    }
    let flac = all.iter().find(|t| t.id == "a-flac").unwrap();
    assert_eq!(conversion_name("Song", flac), "Song (FLAC).flac");
    let mp3 = all
        .iter()
        .find(|t| t.id == "a-mp3-320")
        .unwrap()
        .command("in", "out");
    assert_eq!(
        mp3[mp3.iter().position(|arg| arg == "-b:a").unwrap() + 1],
        "320k"
    );
    assert_eq!(conversion_name("a/b:c*d", flac), "a b c d (FLAC).flac");
    assert_eq!(conversion_name(" ?? ", flac), "Converted (FLAC).flac");
    assert_eq!(all.iter().find(|t| t.id == "a-alac").unwrap().ext, "m4a");
    assert!(conversion_name(&"x".repeat(500), flac).len() < 120);
}
#[test]
fn kotlin_conversion_menu_source_types_and_warnings() {
    assert!(!can_convert(Some("image/png")));
    assert!(!can_convert(None));
    assert!(can_convert(Some("video/mp4")));
    assert!(can_convert(Some("audio/mp4")));
    assert!(conversion_sections(Some("image/jpeg")).is_empty());
    let audio = conversion_sections(Some("audio/mp4"));
    assert_eq!(
        audio.iter().map(|s| s.key.as_str()).collect::<Vec<_>>(),
        ["lossless", "high", "standard", "small"]
    );
    assert_eq!(
        audio[0]
            .targets
            .iter()
            .map(|t| t.label.as_str())
            .collect::<Vec<_>>(),
        ["FLAC", "ALAC", "WAV"]
    );
    let video = conversion_sections(Some("video/mp4"));
    assert_eq!(video[0].key, "keep_quality");
    assert_eq!(video.len(), 8);
    let all = convert_targets();
    let flac = all.iter().find(|t| t.id == "a-flac").unwrap();
    let mp3 = all.iter().find(|t| t.id == "a-mp3-320").unwrap();
    assert_eq!(
        conversion_warning(flac, Some("audio/mp4")),
        Some(ConversionWarning::BiggerWithoutImprovement)
    );
    assert_eq!(conversion_warning(flac, Some("audio/flac")), None);
    assert_eq!(
        conversion_warning(mp3, Some("audio/mpeg")),
        Some(ConversionWarning::LossyGeneration)
    );
    assert_eq!(conversion_warning(mp3, Some("audio/wav")), None);
    assert_eq!(
        conversion_warning(&all[2], Some("video/mp4")),
        Some(ConversionWarning::Slow)
    );
    assert_eq!(conversion_warning(&all[0], Some("video/mp4")), None);
    assert_eq!(
        all.iter().find(|t| t.id == "a-opus-192").unwrap().label,
        "Opus 192k"
    );
    assert_eq!(
        all.iter().find(|t| t.id == "v-gif").unwrap().quality.kind,
        qdlp_core::media::Kind::Photo
    );
    assert_eq!(
        all.iter().find(|t| t.id == "v-720").unwrap().quality.height,
        720
    );
}
