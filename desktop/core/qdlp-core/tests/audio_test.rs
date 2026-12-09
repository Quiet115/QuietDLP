use qdlp_core::{
    media::{Kind, Quality},
    selection::{audio_by_tier, audio_find, audio_options},
};
use serde_json::Value;

#[test]
fn saved_session_restricts_every_quality_fallback_to_direct_https() {
    for (kind, formats) in [(Kind::Video, 6), (Kind::Audio, 3)] {
        let quality = Quality {
            kind,
            ..Default::default()
        };
        let args = quality.direct_https_arguments().unwrap();
        let selector = &args[args.iter().position(|argument| argument == "-f").unwrap() + 1];
        let branches = selector.split(['/', '+']).collect::<Vec<_>>();
        assert_eq!(branches.len(), formats);
        assert!(
            branches
                .iter()
                .all(|part| part.ends_with("[protocol=https]"))
        );
    }
}

#[test]
fn kotlin_audio_groups_have_no_gaps_and_options_preserve_tier_and_bitrate_order() {
    let cases: Value =
        serde_json::from_str(include_str!("../../../spec/vectors/audio-options.json")).unwrap();
    let all = audio_options();
    assert_eq!(all.len(), cases.as_array().unwrap().len());
    for (option, row) in all.iter().zip(cases.as_array().unwrap()) {
        assert_eq!(option.format, row[0]);
        assert_eq!(option.bitrate, row[1].as_u64().unwrap() as u32);
        assert_eq!(option.tier, row[2]);
    }
    let groups = audio_by_tier();
    assert_eq!(
        groups.iter().map(|(tier, _)| *tier).collect::<Vec<_>>(),
        ["original", "lossless", "high", "standard", "small"]
    );
    assert_eq!(
        groups
            .into_iter()
            .flat_map(|(_, options)| options)
            .collect::<Vec<_>>(),
        all
    );
    let mut pairs = std::collections::HashSet::new();
    for option in &all {
        assert!(pairs.insert((option.format, option.bitrate)));
        let rates = all
            .iter()
            .filter(|o| o.format == option.format)
            .map(|o| o.bitrate)
            .collect::<Vec<_>>();
        assert!(rates.windows(2).all(|pair| pair[0] >= pair[1]));
        assert_eq!(audio_find(Some(option.format), option.bitrate), *option);
    }
}
#[test]
fn kotlin_audio_arguments_keep_m4a_when_available_and_preserve_explicit_rates() {
    for (format, bitrate, selection, rate) in [
        ("m4a", 0, "ba[ext=m4a]/ba/b", "0"),
        ("mp3", 192, "ba/b", "192K"),
        ("best", 0, "ba/b", "0"),
    ] {
        let q = Quality {
            kind: Kind::Audio,
            audio_format: format.into(),
            audio_bitrate: bitrate,
            ..Default::default()
        };
        let args = q.arguments().unwrap();
        for (flag, value) in [
            ("-f", selection),
            ("--audio-format", format),
            ("--audio-quality", rate),
        ] {
            assert_eq!(
                args[args.iter().position(|arg| arg == flag).unwrap() + 1],
                value
            );
        }
        assert!(args.iter().any(|arg| arg == "-x"));
    }
}
#[test]
fn alac_explicitly_sets_the_extract_audio_encoder_instead_of_the_container_default() {
    for option in audio_options() {
        let args = Quality {
            kind: Kind::Audio,
            audio_format: option.format.into(),
            audio_bitrate: option.bitrate,
            ..Default::default()
        }
        .arguments()
        .unwrap();
        let index = args.iter().position(|arg| arg == "--postprocessor-args");
        if option.format == "alac" {
            assert_eq!(
                index.map(|i| args[i + 1].as_str()),
                Some("ExtractAudio+ffmpeg_o:-c:a alac")
            );
        } else {
            assert!(index.is_none());
        }
    }
}
