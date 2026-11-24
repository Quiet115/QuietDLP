use qdlp_core::{
    media::{Kind, Quality},
    rules::{RuleError, checked_rules},
    settings::Settings,
};
use serde_json::json;
#[test]
fn rules_override_last_and_global_quality_and_most_specific_domain_wins() {
    let base=Settings::default().updated(&json!({"mode":"audio_opus_128","remember_last":true,"last_kind":"VIDEO","last_height":1080})).unwrap();
    assert_eq!(
        base.quality_for_link("https://other.example/a").height,
        1080
    );
    let rules = base
        .with_site_rule("https://www.media.example/path?not=saved", "video_720")
        .unwrap()
        .with_site_rule("sub.media.example", "music_mp3")
        .unwrap();
    assert_eq!(rules.site_rules().len(), 2);
    assert_eq!(rules.site_rules()[0].host, "media.example");
    assert_eq!(
        rules.quality_for_link("https://media.example/a").height,
        720
    );
    let audio = rules.quality_for_link("https://deep.sub.media.example/a");
    assert_eq!(audio.kind, Kind::Audio);
    assert_eq!(audio.audio_format, "mp3");
    assert_eq!(audio.audio_bitrate, 128);
    assert_eq!(
        rules
            .quality_for_link("https://media.example.evil.test/a")
            .height,
        1080
    );
    let updated = rules.with_site_rule("MEDIA.EXAMPLE", "best_video").unwrap();
    assert_eq!(updated.site_rules().len(), 2);
    assert_eq!(
        updated
            .without_site_rule("sub.media.example")
            .unwrap()
            .site_rules()
            .len(),
        1
    );
    assert_eq!(base.site_rules().len(), 0);
    assert!(base.with_site_rule("media.example", "ask").is_err());
}
#[test]
fn rule_limit_and_invalid_inputs_preserve_the_previous_settings() {
    let mut settings = Settings::default();
    for n in 0..50 {
        settings = settings
            .with_site_rule(&format!("site{n}.example"), "best_video")
            .unwrap();
    }
    assert_eq!(
        settings.with_site_rule("extra.example", "video_720").err(),
        Some(RuleError::Limit)
    );
    assert_eq!(
        settings
            .with_site_rule("site0.example", "video_720")
            .unwrap()
            .site_rules()
            .len(),
        50
    );
    assert_eq!(settings.site_rules()[0].quality, Quality::default());
    let empty = Settings::default();
    for host in [
        "",
        "localhost",
        "user:secret@media.example",
        "https://music.example:secret@media.example/path",
        "music.example:secret@media.example",
        "ftp://media.example/path",
        "a..example",
        "-bad.example",
    ] {
        assert_eq!(
            empty.with_site_rule(host, "best_video").err(),
            Some(RuleError::Invalid),
            "accepted invalid rule: {host}",
        );
    }
    for text in [
        "not JSON",
        "{}",
        "[{}]",
        r#"[{"host":"media.example","kind":"PHOTO"}]"#,
        r#"[{"host":"media.example","kind":"VIDEO","height":-1}]"#,
    ] {
        assert!(settings.updated(&json!({"site_rules":text})).is_err());
    }
    assert_eq!(settings.site_rules().len(), 50);
}

#[test]
fn windows_rules_accept_bare_domains_and_web_urls_with_ports() {
    for input in [
        "media.example:8443",
        "HTTPS://media.example:8443/path?test=1",
        "media.example/path?return=https://other.example",
    ] {
        assert_eq!(
            qdlp_core::rules::canonical_host(input).unwrap(),
            "media.example"
        );
    }
}
#[test]
fn international_hosts_are_canonical_and_legacy_rows_do_not_silently_disappear() {
    assert_eq!(
        qdlp_core::rules::canonical_host("m.www.media.example").unwrap(),
        "media.example"
    );
    let settings = Settings::default()
        .with_site_rule("bücher.example", "music_best")
        .unwrap();
    assert_eq!(settings.site_rules()[0].host, "xn--bcher-kva.example");
    assert_eq!(
        settings.quality_for_link("https://bücher.example/a").kind,
        Kind::Audio
    );
    let legacy = r#"[{"host":"www.media.example","kind":"AUDIO","fmt":"mp3","br":192,"height":0}]"#;
    assert_eq!(checked_rules(legacy).unwrap()[0].quality.audio_bitrate, 192);
    assert!(checked_rules(&" ".repeat(65537)).is_err());
    assert!(checked_rules(r#"[{"host":"media.example","kind":"VIDEO"},{"host":"www.media.example","kind":"VIDEO"}]"#).is_err());
}
