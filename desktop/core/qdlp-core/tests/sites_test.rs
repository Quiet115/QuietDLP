use qdlp_core::sites::*;
use serde_json::Value;
#[test]
fn kotlin_profile_routes_reservations_and_host_boundaries() {
    let v: Value = serde_json::from_str(include_str!("../../../spec/vectors/sites.json")).unwrap();
    for row in v["profiles"].as_array().unwrap() {
        let profile = profile_photo(row[0].as_str().unwrap()).unwrap();
        assert_eq!(profile.network, row[1]);
        assert_eq!(profile.user, row[2]);
        assert_eq!(profile.avatar_url, row[3]);
        assert_eq!(profile.banner_url.as_deref(), row[4].as_str());
    }
    for input in v["notProfiles"].as_array().unwrap() {
        assert!(profile_photo(input.as_str().unwrap()).is_none(), "{input}");
    }
    assert!(profile_photo("https://instagram.com/user").is_some());
}
#[test]
fn kotlin_profile_titles_are_specific() {
    for (title, expected) in [
        ("nasa (profile)", true),
        ("nasa (banner)", true),
        ("nasa (posts)", false),
        ("My video", false),
    ] {
        assert_eq!(is_profile_title(title), expected);
    }
}
#[test]
fn kotlin_site_key_parser_cleanup_and_validation() {
    let key = "0123456789abcdef0123456789abcdef0123456789abcdef";
    for (input, user) in [
        (
            format!(
                "Your API Access Credentials: &api_key={key}&user_id=1234567 Generate a new key"
            ),
            "1234567",
        ),
        (format!("User ID: 4242\nAPI key: {key}"), "4242"),
    ] {
        let c = parse_site_keys(&input).unwrap();
        assert_eq!(c.user, user);
        assert_eq!(c.key, key);
    }
    for input in [
        "&user_id=123".to_owned(),
        format!("&api_key={key}"),
        "&api_key=short&user_id=123".into(),
        "nothing here".into(),
    ] {
        assert!(parse_site_keys(&input).is_none());
    }
    assert_eq!(clean_site_user(" 12 34\n"), "1234");
    assert_eq!(clean_site_key(&format!("  {key} \n")), key);
    assert!(valid_site_keys("1234", key));
    for (u, k) in [("", key), ("12ab", key), ("1234", "tooshort")] {
        assert!(!valid_site_keys(u, k));
    }
    assert!(parse_site_keys(&format!("&api_key={key}&user_id=1234567890123")).is_none());
}
#[test]
fn kotlin_site_key_arguments_are_quoted_validated_and_never_portable() {
    let key = "0123456789abcdef0123456789abcdef0123456789abcdef";
    assert_eq!(
        site_key_arguments("https://www.photos.example/x", "1234", key),
        [
            "-o",
            "extractor.photos.user-id=\"1234\"",
            "-o",
            &format!("extractor.photos.api-key=\"{key}\"")
        ]
    );
    for (site, user, k) in [
        ("photos.example", "", key),
        ("photos.example", "1234", "x"),
        ("", "1234", key),
    ] {
        assert!(site_key_arguments(site, user, k).is_empty());
    }
    assert_eq!(site_category("photos.example").as_deref(), Some("photos"));
    assert_eq!(
        site_category("https://www.photos.example/index?x=1").as_deref(),
        Some("photos")
    );
    assert!(site_category("nonsense").is_none());
    let schema: Value = serde_json::from_str(
        include_str!("../../../spec/vectors/profile-keys.json").trim_start_matches('\u{feff}'),
    )
    .unwrap();
    assert!(
        schema
            .as_object()
            .unwrap()
            .keys()
            .all(|key| !key.contains("key") && !key.contains("user"))
    );
}
