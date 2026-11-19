#![cfg(windows)]
use qdlp_engine::transport::HttpsTransport;

#[tokio::test]
async fn production_transport_rejects_non_https_and_private_url_fields_before_network() {
    let client = HttpsTransport::new().unwrap();
    for url in [
        "http://127.0.0.1:9/local",
        "file:///synthetic",
        "ftp://example.test/a",
        "https://name:synthetic@example.test/a",
        "https://example.test/a#fragment",
        "https://example.test/a\n",
        "not a URL",
    ] {
        assert_eq!(
            client.fetch(url, 1024).await.unwrap_err().to_string(),
            "transport_invalid_url"
        );
    }
    assert_eq!(
        client
            .fetch("https://example.test/a", 0)
            .await
            .unwrap_err()
            .to_string(),
        "transport_invalid_limit"
    );
    assert_eq!(
        client
            .fetch("https://example.test/a", 512 * 1024 * 1024 + 1)
            .await
            .unwrap_err()
            .to_string(),
        "transport_invalid_limit"
    );
    for checksum in ["", "abcd", &"z".repeat(64)] {
        assert_eq!(
            client
                .fetch_verified("https://example.test/a", 1024, checksum)
                .await
                .unwrap_err()
                .to_string(),
            "transport_invalid_checksum"
        );
    }
}
