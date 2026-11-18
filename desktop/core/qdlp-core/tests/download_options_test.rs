use qdlp_core::{
    media::{Kind, Quality, TrimRange},
    options::DownloadOptions,
};
#[test]
fn metadata_and_cover_are_typed_options_with_safe_defaults_and_fixed_arguments() {
    let none = DownloadOptions::default();
    assert!(none.arguments(&Quality::default()).unwrap().is_empty());
    assert_eq!(serde_json::from_str::<DownloadOptions>("{}").unwrap(), none);
    for text in [r#"{"cover":"yes"}"#, r#"{"cover":true,"exec":"anything"}"#] {
        assert!(serde_json::from_str::<DownloadOptions>(text).is_err());
    }
    let options = DownloadOptions {
        cover: true,
        music_tags: true,
        ..Default::default()
    };
    let quality = Quality {
        kind: Kind::Audio,
        audio_format: "mp3".into(),
        audio_bitrate: 192,
        ..Default::default()
    };
    let args = options.arguments(&quality).unwrap();
    for flag in [
        "--parse-metadata",
        "--replace-in-metadata",
        "--embed-thumbnail",
        "--convert-thumbnails",
    ] {
        assert!(args.iter().any(|arg| arg == flag));
    }
    assert!(options.arguments(&Quality::default()).is_err());
    let wav = Quality {
        audio_format: "wav".into(),
        ..quality
    };
    assert!(
        DownloadOptions {
            cover: true,
            ..none
        }
        .arguments(&wav)
        .unwrap()
        .is_empty()
    );
}
#[test]
fn music_filenames_and_normal_filenames_preserve_a_validated_trim_label() {
    let trim = TrimRange { start: 2, end: 5 };
    let options = DownloadOptions {
        music_tags: true,
        ..Default::default()
    };
    assert_eq!(
        options.filename_template(Some(trim)).unwrap(),
        "%(meta_artist).60B - %(meta_title).100B (0m02s-0m05s)%(playlist_index& - {}|)s.%(ext)s"
    );
    assert_eq!(
        DownloadOptions::default().filename_template(None).unwrap(),
        "%(title).100B [%(id)s].%(ext)s"
    );
    assert!(
        options
            .filename_template(Some(TrimRange { start: -1, end: 5 }))
            .is_err()
    );
}
#[test]
fn audio_cover_conversion_cannot_be_skipped_when_the_source_already_is_jpeg() {
    let quality = Quality {
        kind: Kind::Audio,
        ..Default::default()
    };
    let args = DownloadOptions {
        cover: true,
        ..Default::default()
    }
    .arguments(&quality)
    .unwrap();
    let processors = args
        .windows(2)
        .filter(|pair| pair[0] == "--use-postprocessor")
        .map(|pair| pair[1].as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        processors,
        [
            "FFmpegThumbnailsConvertor:format=png;when=before_dl",
            "FFmpegThumbnailsConvertor:format=jpg;when=before_dl"
        ]
    );
    assert_eq!(
        args.windows(2)
            .rfind(|pair| pair[0] == "--convert-thumbnails")
            .map(|pair| pair[1].as_str()),
        Some("none")
    );
}
#[test]
fn custom_filenames_are_sanitized_and_override_music_naming_without_losing_trim() {
    let options = DownloadOptions {
        music_tags: true,
        filename: Some("{channel} - {title}".into()),
        ..Default::default()
    };
    let clean = options.cleaned().unwrap();
    assert_eq!(clean.filename.as_deref(), Some("{channel} - {title}"));
    assert_eq!(
        clean
            .filename_template(Some(TrimRange { start: 2, end: 5 }))
            .unwrap(),
        "%(uploader).60B - %(title).100B (0m02s-0m05s).%(ext)s"
    );
    let unsafe_input = DownloadOptions {
        filename: Some("../x\\y%(id)s{title}".into()),
        ..Default::default()
    };
    let clean = unsafe_input.cleaned().unwrap();
    assert_eq!(clean.filename.as_deref(), Some("..xy(id)s{title}"));
    assert_eq!(
        clean.filename_template(None).unwrap(),
        "..xy(id)s%(title).100B.%(ext)s"
    );
    assert!(
        DownloadOptions {
            filename: Some("x".repeat(513)),
            ..Default::default()
        }
        .cleaned()
        .is_err()
    );
}
