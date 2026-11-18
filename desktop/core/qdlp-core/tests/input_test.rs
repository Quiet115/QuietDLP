use qdlp_core::input::*;

#[test]
fn shared_text_extracts_the_first_link_but_still_requires_web_validation() {
    assert_eq!(
        extract_first("Mira este vídeo: https://example.test/a?x=1), después https://other.test/"),
        Some("https://example.test/a?x=1".into())
    );
    assert_eq!(
        extract_first("HTTPS://example.test/path."),
        Some("HTTPS://example.test/path".into())
    );
    assert_eq!(extract_first(""), None);
    assert_eq!(extract_first("sin enlaces"), None);
    let malformed = extract_first("texto https://[").unwrap();
    assert_eq!(malformed, "https://[");
    assert!(web_url(&malformed).is_none());
}
#[test]
fn single_video_routes_require_real_host_boundaries_and_a_video_identifier() {
    for text in [
        "https://youtu.be/AAA?si=synthetic",
        "https://www.youtube.com/watch?v=AAA&list=PL1",
        "https://m.youtube.com/watch?v=AAA",
    ] {
        assert!(single_video_link(text), "{text}");
    }
    for text in [
        "https://notyoutube.com/watch?v=AAA",
        "https://youtube.com.evil.test/watch?v=AAA",
        "https://youtube.com/playlist?list=PL1",
        "https://youtube.com/watch?v=",
        "https://youtu.be/",
        "file:///watch?v=AAA",
        "https://name:secret@youtube.com/watch?v=AAA",
    ] {
        assert!(!single_video_link(text), "{text}");
    }
}
#[test]
fn host_and_display_domain_hints_are_pure_and_do_not_define_cookie_permissions() {
    assert_eq!(
        host_of("https://WWW.Example.COM/path"),
        Some("www.example.com".into())
    );
    assert_eq!(host_of("file:///synthetic/source"), None);
    assert_eq!(host_of("https://user:secret@example.com/"), None);
    for (input, expected) in [
        ("vt.example.com", "example.com"),
        ("www.example.co.uk", "example.co.uk"),
        ("example.com", "example.com"),
        ("localhost", "localhost"),
        ("127.0.0.1", "127.0.0.1"),
        ("::1", "::1"),
    ] {
        assert_eq!(display_domain_hint(input), expected);
    }
}
#[test]
fn shortened_links_keep_the_display_budget_without_splitting_unicode() {
    assert_eq!(
        shortened_url("https://www.example.test/path", 48),
        "example.test/path"
    );
    assert_eq!(
        shortened_url("http://www.example.test/path", 10),
        "example.t…"
    );
    assert_eq!(shortened_url("short", 5), "short");
    assert_eq!(shortened_url("long", 0), "");
    assert_eq!(shortened_url("long", 1), "…");
    let short = shortened_url(&format!("https://example.test/{}", "🎵".repeat(100)), 48);
    assert!(short.encode_utf16().count() <= 48);
    assert!(short.ends_with('…'));
    assert!(!short.contains('\u{fffd}'));
}
