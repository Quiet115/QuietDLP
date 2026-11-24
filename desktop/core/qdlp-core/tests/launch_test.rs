use qdlp_core::launch::incoming_links;
#[test]
fn design_add_protocol_accepts_unicode_and_keeps_the_download_alias() {
    let address = "https://example.test/niño/🦀?a=1&b=2";
    for host in ["add", "download"] {
        let mut protocol = url::Url::parse(&format!("quietdlp://{host}")).unwrap();
        protocol.query_pairs_mut().append_pair("url", address);
        assert_eq!(
            incoming_links([protocol.as_str()]).unwrap(),
            ["https://example.test/ni%C3%B1o/%F0%9F%A6%80?a=1&b=2"]
        );
        for query in [
            "url=file%3A%2F%2F%2Fsynthetic",
            "url=https%3A%2F%2Fu%3Ap%40example.test",
            "url=https%3A%2F%2Fexample.test&url=https%3A%2F%2Fother.test",
            "url=https%3A%2F%2Fexample.test&exec=anything",
        ] {
            assert!(incoming_links([format!("quietdlp://{host}?{query}").as_str()]).is_err());
        }
    }
}
#[test]
fn native_arguments_and_encoded_protocols_only_supply_validated_web_links() {
    let links = incoming_links([
        "https://example.test/a?x=1&y=2",
        "quietdlp://download?url=https%3A%2F%2Fexample.test%2Fb%3Fx%3D1%26y%3D2",
        "https://example.test/a?x=1&y=2",
    ])
    .unwrap();
    assert_eq!(
        links,
        [
            "https://example.test/a?x=1&y=2",
            "https://example.test/b?x=1&y=2"
        ]
    );
    assert!(
        incoming_links([
            "--data-dir",
            "https://example.test/not-a-link",
            "--other-flag"
        ])
        .unwrap()
        .is_empty()
    );
}
#[test]
fn protocol_arguments_cannot_choose_local_files_credentials_commands_or_ambiguous_parameters() {
    for address in [
        "quietdlp://download?url=file%3A%2F%2F%2Fsynthetic",
        "quietdlp://download?url=https%3A%2F%2Fu%3Ap%40example.test",
        "quietdlp://download?url=https%3A%2F%2Fexample.test&url=https%3A%2F%2Fother.test",
        "quietdlp://wrong?url=https%3A%2F%2Fexample.test",
        "quietdlp://download?url=https%3A%2F%2Fexample.test&exec=anything",
        "quietdlp://download?url=https%3A%2F%2Fexample.test#fragment",
    ] {
        assert!(incoming_links([address]).is_err(), "{address}");
    }
    assert!(
        incoming_links(["file:///synthetic", "--exec"])
            .unwrap()
            .is_empty()
    );
}
#[test]
fn oversized_incoming_batches_are_explicit_instead_of_silently_dropping_links() {
    let links = (0..65)
        .map(|n| format!("https://example.test/{n}"))
        .collect::<Vec<_>>();
    assert_eq!(
        incoming_links(links.iter().map(String::as_str)).unwrap_err(),
        "incoming_links_limit"
    );
    assert_eq!(
        incoming_links([format!("https://example.test/{}", "x".repeat(8192)).as_str()])
            .unwrap_err(),
        "incoming_link_too_long"
    );
}
#[test]
fn inbox_preserves_accepted_links_and_reports_a_later_overflow_until_it_is_read() {
    use qdlp_core::launch::LaunchInbox;
    let mut inbox = LaunchInbox::default();
    assert!(inbox.offer(incoming_links(["https://example.test/a"])));
    assert!(!inbox.offer(incoming_links(["https://example.test/a"])));
    let more = (0..64)
        .map(|n| format!("https://example.test/{n}"))
        .collect::<Vec<_>>();
    assert!(inbox.offer(Ok(more)));
    let batch = inbox.take();
    assert_eq!(batch.urls, ["https://example.test/a"]);
    assert_eq!(batch.error, Some("incoming_links_limit"));
    assert!(inbox.take().urls.is_empty());
    assert!(inbox.take().error.is_none());
}
#[test]
fn displaying_an_incoming_snapshot_does_not_consume_links_before_explicit_acknowledgement() {
    let mut inbox = qdlp_core::launch::LaunchInbox::default();
    inbox.offer(incoming_links([
        "https://example.test/a",
        "https://example.test/b",
    ]));
    assert_eq!(inbox.snapshot().urls.len(), 2);
    assert_eq!(inbox.snapshot().urls.len(), 2);
    inbox.acknowledge(Some("https://example.test/a"));
    assert_eq!(inbox.snapshot().urls, ["https://example.test/b"]);
    inbox.acknowledge(Some("https://other.test/"));
    assert_eq!(inbox.snapshot().urls, ["https://example.test/b"]);
    inbox.offer(Err("incoming_link_too_long"));
    inbox.acknowledge(None);
    assert!(inbox.snapshot().error.is_none());
    assert_eq!(inbox.snapshot().urls.len(), 1);
}

#[test]
fn the_inbox_bounds_normalized_links_from_every_source_and_admits_batches_atomically() {
    use qdlp_core::launch::LaunchInbox;
    let mut inbox = LaunchInbox::default();
    let original = "https://example.test/accepted";
    inbox.offer(incoming_links([original]));
    let oversized = format!("https://example.test/{}", "é".repeat(1500));
    assert!(oversized.len() < 8192);
    assert_eq!(
        incoming_links([oversized.as_str()]).err(),
        Some("incoming_link_too_long")
    );
    assert!(inbox.offer(Ok(vec![
        "https://example.test/also-valid".into(),
        oversized,
    ])));
    assert_eq!(inbox.snapshot().urls, [original]);
    assert_eq!(inbox.snapshot().error, Some("incoming_link_too_long"));
    inbox.acknowledge(None);
    assert!(inbox.offer(Ok(vec!["https://example.test/a\nb".into()])));
    assert_eq!(inbox.snapshot().urls, [original]);
    assert_eq!(inbox.snapshot().error, Some("invalid_url"));
}
