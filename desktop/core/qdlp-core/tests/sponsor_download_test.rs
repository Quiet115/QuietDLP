use qdlp_core::{
    media::{Kind, Quality, TrimRange},
    options::{DownloadOptions, SponsorChoice},
    settings::Settings,
};
use serde_json::json;
const SUPPORTED: &str = "https://www.youtube.com/watch?v=synthetic";
fn choice(mode: &str) -> SponsorChoice {
    SponsorChoice {
        mode: mode.into(),
        categories: vec!["sponsor".into(), "intro".into()],
    }
}

#[test]
fn sponsor_options_are_typed_literal_and_reject_unknown_modes_or_categories() {
    let video = Quality::default();
    let remove = DownloadOptions {
        sponsor: Some(choice("remove")),
        ..Default::default()
    };
    assert_eq!(
        remove.arguments(&video).unwrap(),
        ["--sponsorblock-remove", "sponsor,intro"]
    );
    assert!(
        remove
            .arguments(&Quality {
                kind: Kind::Audio,
                ..Default::default()
            })
            .is_ok()
    );
    let mark = DownloadOptions {
        sponsor: Some(choice("mark")),
        embed_chapters: true,
        ..Default::default()
    };
    let args = mark.arguments(&video).unwrap();
    assert_eq!(
        args,
        ["--sponsorblock-mark", "sponsor,intro", "--embed-chapters"]
    );
    assert_eq!(
        args.iter()
            .filter(|s| s.as_str() == "--embed-chapters")
            .count(),
        1
    );
    assert!(
        mark.arguments(&Quality {
            kind: Kind::Audio,
            ..Default::default()
        })
        .is_err()
    );
    assert!(
        remove
            .arguments(&Quality {
                kind: Kind::Photo,
                ..Default::default()
            })
            .is_err()
    );
    for sponsor in [
        choice("--exec"),
        SponsorChoice {
            categories: vec![],
            ..choice("remove")
        },
        SponsorChoice {
            categories: vec!["all".into()],
            ..choice("remove")
        },
        SponsorChoice {
            categories: vec!["sponsor".into(), "sponsor".into()],
            ..choice("remove")
        },
        SponsorChoice {
            categories: vec!["sponsor,--exec=anything".into()],
            ..choice("remove")
        },
    ] {
        assert!(
            DownloadOptions {
                sponsor: Some(sponsor),
                ..Default::default()
            }
            .arguments(&video)
            .is_err()
        );
    }
    assert!(serde_json::from_value::<DownloadOptions>(json!({"sponsor":{"mode":"mark","categories":["sponsor"],"api":"http://untrusted.test"}})).is_err());
    let old: DownloadOptions = serde_json::from_value(json!({"cover":false})).unwrap();
    assert!(old.sponsor.is_none());
}
#[test]
fn sponsor_requests_require_eligible_urls_and_cannot_mix_with_a_trim() {
    for mode in ["mark", "remove"] {
        let options = DownloadOptions {
            sponsor: Some(choice(mode)),
            ..Default::default()
        };
        assert!(options.validate_source(SUPPORTED).is_ok());
        for url in [
            "https://notyoutube.com/watch?v=synthetic",
            "https://youtube.com.evil.test/watch?v=synthetic",
            "file:///input",
            "https://user:secret@youtube.com/watch?v=synthetic",
        ] {
            assert!(options.validate_source(url).is_err());
        }
        assert!(
            options
                .validate_timing(Some(TrimRange { start: 2, end: 4 }))
                .is_err()
        );
    }
    assert!(
        DownloadOptions::default()
            .validate_source("https://example.test/video")
            .is_ok()
    );
}
#[test]
fn saved_sponsor_defaults_are_explicit_advanced_and_captured_only_for_supported_links() {
    let original = Settings::default();
    let video = Quality::default();
    assert_eq!(original.values()["sponsor_mode"], "off");
    assert_eq!(
        original.values()["sponsor_cats"],
        "sponsor,selfpromo,interaction"
    );
    let saved = original
        .updated(&json!({"sponsor_mode":"remove","sponsor_cats":"sponsor,intro"}))
        .unwrap();
    assert!(
        saved
            .processing_for_link(&video, None, SUPPORTED)
            .sponsor
            .is_none()
    );
    let advanced = saved.updated(&json!({"advanced":true})).unwrap();
    let captured = advanced.processing_for_link(&video, Some(Default::default()), SUPPORTED);
    assert_eq!(captured.sponsor, Some(choice("remove")));
    assert!(
        advanced
            .processing_for_link(&video, None, "https://example.test/video")
            .sponsor
            .is_none()
    );
    let mark = advanced.updated(&json!({"sponsor_mode":"mark"})).unwrap();
    assert_eq!(captured.sponsor, Some(choice("remove")));
    assert!(
        mark.processing_for_link(
            &Quality {
                kind: Kind::Audio,
                ..Default::default()
            },
            None,
            SUPPORTED
        )
        .sponsor
        .is_none()
    );
    let explicit = mark.processing_for_link(
        &video,
        Some(DownloadOptions {
            sponsor: Some(choice("remove")),
            ..Default::default()
        }),
        SUPPORTED,
    );
    assert_eq!(explicit.sponsor, Some(choice("remove")));
    for changes in [
        json!({"sponsor_mode":"anything"}),
        json!({"sponsor_cats":""}),
        json!({"sponsor_cats":"all"}),
        json!({"sponsor_cats":"sponsor,sponsor"}),
        json!({"sponsor_cats":"sponsor,--exec"}),
    ] {
        assert!(original.updated(&changes).is_err());
    }
}
