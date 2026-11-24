use qdlp_core::phone_link::{DownloadKind, LinkRequest, RequestError, signed_message};

const ID: &str = "7d2b00ab-7cb6-4b8e-9cc0-5c0afee93233";

#[test]
fn omitting_optional_phone_fields_uses_the_computers_default() {
    let body = format!(r#"{{"v":1,"id":"{ID}","url":"https://example.test/"}}"#);
    let link = LinkRequest::parse(body.as_bytes()).unwrap();
    assert_eq!(link.kind, DownloadKind::Auto);
    assert!(link.title.is_none());
}

#[test]
fn a_phone_can_request_video_audio_or_the_computers_default() {
    for (kind, expected) in [
        ("auto", DownloadKind::Auto),
        ("video", DownloadKind::Video),
        ("audio", DownloadKind::Audio),
    ] {
        let body = format!(
            r#"{{"v":1,"id":"{ID}","url":"https://example.test/niño","title":"Vídeo de prueba","kind":"{kind}"}}"#
        );
        let request = LinkRequest::parse(body.as_bytes()).unwrap();
        assert_eq!(request.id, ID);
        assert_eq!(request.url, "https://example.test/ni%C3%B1o");
        assert_eq!(request.kind, expected);
        assert_eq!(request.title.as_deref(), Some("Vídeo de prueba"));
        assert!(!request.requires_local_confirmation());
    }
}

#[test]
fn phone_input_rejects_bad_versions_addresses_and_oversized_requests() {
    for (version, id, url, kind) in [
        (2, ID, "https://example.test/", "video"),
        (1, "bad-id", "https://example.test/", "video"),
        (1, ID, "file:///somewhere", "video"),
        (1, ID, "https://user:pass@example.test/", "video"),
        (1, ID, "https://example.test:0/", "video"),
        (1, ID, "http://127.0.0.1:0/", "video"),
        (1, ID, "https://example.test/", "photo"),
    ] {
        let body = format!(r#"{{"v":{version},"id":"{id}","url":"{url}","kind":"{kind}"}}"#);
        assert_eq!(
            LinkRequest::parse(body.as_bytes()).err(),
            Some(RequestError::BadRequest)
        );
    }
    let url = format!("https://example.test/{}", "x".repeat(2048));
    let body = format!(r#"{{"v":1,"id":"{ID}","url":"{url}","kind":"auto"}}"#);
    assert_eq!(
        LinkRequest::parse(body.as_bytes()).err(),
        Some(RequestError::BadRequest)
    );
    assert_eq!(
        LinkRequest::parse(&[b' '; 8193]).err(),
        Some(RequestError::TooLarge)
    );
}

#[test]
fn a_local_link_is_admitted_for_review_without_granting_download_permission() {
    for address in [
        "http://127.0.0.1/a",
        "http://10.0.0.1/a",
        "https://media.local/a",
    ] {
        let body = format!(r#"{{"v":1,"id":"{ID}","url":"{address}","kind":"auto"}}"#);
        assert!(
            LinkRequest::parse(body.as_bytes())
                .unwrap()
                .requires_local_confirmation()
        );
    }
}

#[test]
fn the_shared_vectors_sign_exact_body_bytes_and_empty_get() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!(
        "../../../spec/vectors/phone-link/requests.json"
    ))
    .unwrap();
    for record in fixtures["cases"].as_array().unwrap() {
        let field = |key: &str| record[key].as_str().unwrap();
        let signed = signed_message(
            field("method"),
            field("path"),
            field("timestamp"),
            field("nonce"),
            field("body").as_bytes(),
        );
        assert_eq!(signed, field("signedMessage"));
    }
}
