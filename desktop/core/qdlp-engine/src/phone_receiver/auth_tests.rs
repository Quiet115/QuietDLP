use super::{
    AuthError, PhoneAuth, PhoneIdentity, PhoneListener, PhonePairEndpoint, PhoneResponse,
    PhoneRoute, PhoneTls, SignedHeaders, certificate_pin,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::hmac;
use std::time::{Duration, Instant};

const DEVICE: &str = "f397d649-c0fe-4419-839a-b43454777107";
const KEY: [u8; 32] = [51; 32];
const NOW: u64 = 1_800_000_000;
const URI: &str = "/v1/links";
const BODY: &[u8] = br#"{"example":"synthetic"}"#;

struct PhoneRequest {
    timestamp: String,
    nonce: String,
    signature: String,
}

impl PhoneRequest {
    fn signed(timestamp: u64, nonce_byte: u8, body: &[u8]) -> Self {
        let timestamp = timestamp.to_string();
        let nonce = URL_SAFE_NO_PAD.encode([nonce_byte; 16]);
        let message = qdlp_core::phone_link::signed_message("POST", URI, &timestamp, &nonce, body);
        let signature = hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, &KEY), message.as_bytes());
        Self {
            timestamp,
            nonce,
            signature: URL_SAFE_NO_PAD.encode(signature.as_ref()),
        }
    }

    fn submit(&self, auth: &PhoneAuth, now: u64, elapsed: Instant) -> Result<(), AuthError> {
        auth.verify(
            SignedHeaders {
                device_id: DEVICE,
                timestamp: &self.timestamp,
                nonce: &self.nonce,
                signature: &self.signature,
            },
            "POST",
            URI,
            BODY,
            now,
            elapsed,
        )
    }
}

#[test]
fn signed_requests_reject_tampering_stale_time_repetition_and_revocation() {
    let auth = PhoneAuth::default();
    auth.pair(DEVICE, &KEY).unwrap();
    let time = Instant::now();
    let wrong = PhoneRequest::signed(NOW, 1, b"other bytes");
    assert_eq!(wrong.submit(&auth, NOW, time), Err(AuthError::BadSignature));
    let stale = PhoneRequest::signed(NOW - 121, 1, BODY);
    assert_eq!(stale.submit(&auth, NOW, time), Err(AuthError::BadSignature));
    let valid = PhoneRequest::signed(NOW, 1, BODY);
    assert_eq!(valid.submit(&auth, NOW, time), Ok(()));
    assert_eq!(valid.submit(&auth, NOW, time), Err(AuthError::Replay));
    auth.revoke(DEVICE).unwrap();
    let extra = PhoneRequest::signed(NOW, 2, BODY);
    assert_eq!(
        extra.submit(&auth, NOW, time),
        Err(AuthError::DeviceRevoked)
    );
}

#[test]
fn each_device_is_bounded_to_thirty_requests_in_a_rolling_minute() {
    let auth = PhoneAuth::default();
    auth.pair(DEVICE, &KEY).unwrap();
    let time = Instant::now();
    for index in 0..30 {
        assert_eq!(
            PhoneRequest::signed(NOW, index, BODY).submit(&auth, NOW, time),
            Ok(())
        );
    }
    let next = PhoneRequest::signed(NOW + 59, 40, BODY);
    assert_eq!(
        next.submit(&auth, NOW + 59, time + Duration::from_secs(59)),
        Err(AuthError::TooMany)
    );
    assert_eq!(
        next.submit(&auth, NOW + 60, time + Duration::from_secs(60)),
        Ok(())
    );
}

#[test]
fn the_nonce_window_expands_beyond_the_rate_window_and_the_device_limit_is_enforced() {
    let auth = PhoneAuth::default();
    let mut paired = Vec::new();
    for number in 0..5 {
        let id = format!("f397d649-c0fe-4419-839a-b4345477710{number}");
        auth.pair(&id, &KEY).unwrap();
        paired.push(id);
    }
    assert_eq!(auth.pair(DEVICE, &KEY), Err(AuthError::TooMany));
    assert_eq!(
        auth.pair(&paired[0], &KEY),
        Err(AuthError::DeviceAlreadyPaired)
    );
    auth.revoke(&paired[0]).unwrap();
    auth.pair(DEVICE, &KEY).unwrap();
    let time = Instant::now();
    assert_eq!(
        PhoneRequest::signed(NOW, 1, BODY).submit(&auth, NOW, time),
        Ok(())
    );
    let after_a_minute = PhoneRequest::signed(NOW + 60, 1, BODY);
    assert_eq!(
        after_a_minute.submit(&auth, NOW + 60, time + Duration::from_secs(60)),
        Err(AuthError::Replay)
    );
    let after_ten_minutes = PhoneRequest::signed(NOW + 600, 1, BODY);
    assert_eq!(
        after_ten_minutes.submit(&auth, NOW + 600, time + Duration::from_secs(600)),
        Ok(())
    );
}

#[test]
fn a_large_body_and_malformed_headers_are_rejected_before_consuming_a_nonce() {
    let auth = PhoneAuth::default();
    auth.pair(DEVICE, &KEY).unwrap();
    let time = Instant::now();
    let mut request = PhoneRequest::signed(NOW, 1, BODY);
    assert_eq!(
        auth.verify(
            SignedHeaders {
                device_id: DEVICE,
                timestamp: &request.timestamp,
                nonce: &request.nonce,
                signature: &request.signature,
            },
            "POST",
            URI,
            &[b' '; 8193],
            NOW,
            time,
        ),
        Err(AuthError::TooLarge)
    );
    request.signature.push('=');
    assert_eq!(
        request.submit(&auth, NOW, time),
        Err(AuthError::BadSignature)
    );
    assert_eq!(
        PhoneRequest::signed(NOW, 1, BODY).submit(&auth, NOW, time),
        Ok(())
    );
}

#[tokio::test]
#[ignore = "uses an isolated loopback listener with synthetic requests"]
async fn http_delivers_only_signed_links_and_returns_a_structured_rejection() {
    use rustls::pki_types::ServerName;
    use std::sync::Arc;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpStream,
        time::timeout,
    };

    let receiver = PhoneTls::new(FIXTURE_CERT, PUBLIC_FIXTURE_KEY).unwrap();
    let auth = Arc::new(PhoneAuth::default());
    auth.pair(DEVICE, &KEY).unwrap();
    let server = PhoneListener::listen(
        "127.0.0.1:0".parse().unwrap(),
        receiver,
        auth,
        None,
        |request| async move {
            assert_eq!(request.device_id, DEVICE);
            match request.route {
                PhoneRoute::Submit(link) => {
                    assert!(link.requires_local_confirmation());
                    PhoneResponse {
                        status: 202,
                        body: serde_json::json!({
                            "state":"needs_confirmation","reason":"private_host","jobId":null
                        }),
                    }
                }
                PhoneRoute::Status { .. } => panic!("unexpected route"),
            }
        },
    )
    .await
    .unwrap();
    let address = server.address();
    assert!(address.ip().is_loopback());
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let body =
        br#"{"v":1,"id":"07907bb4-ff20-4417-9e6b-11049e837a46","url":"http://127.0.0.1/photo"}"#;
    let connector = pinned_client(certificate_pin(FIXTURE_CERT));
    let cases = [
        (
            PhoneRequest::signed(timestamp - 30, 4, body),
            body.to_vec(),
            401,
            "bad_signature",
        ),
        (
            PhoneRequest::signed(timestamp, 1, BODY),
            body.to_vec(),
            401,
            "bad_signature",
        ),
        (
            PhoneRequest::signed(timestamp, 2, body),
            body.to_vec(),
            202,
            "private_host",
        ),
        (
            PhoneRequest::signed(timestamp, 3, BODY),
            vec![b' '; 8193],
            413,
            "too_large",
        ),
    ];
    for (request, bytes, status, code) in cases {
        let socket = TcpStream::connect(address).await.unwrap();
        let mut stream = connector
            .connect(ServerName::try_from("localhost").unwrap(), socket)
            .await
            .unwrap();
        let lines = format!(
            "POST /v1/links HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-Device: {DEVICE}\r\nX-Timestamp: {}\r\nX-Nonce: {}\r\nX-Signature: {}\r\n\r\n",
            bytes.len(),
            request.timestamp,
            request.nonce,
            request.signature
        );
        let mut message = lines.into_bytes();
        message.extend_from_slice(&bytes);
        stream.write_all(&message).await.unwrap();
        let mut result = Vec::new();
        timeout(Duration::from_secs(5), stream.read_to_end(&mut result))
            .await
            .unwrap()
            .unwrap();
        let result = String::from_utf8(result).unwrap();
        assert!(
            result.starts_with(&format!("HTTP/1.1 {status} ")),
            "{result}"
        );
        assert!(result.contains(code), "{result}");
        assert!(!result.contains("127.0.0.1"), "{result}");
    }
    timeout(Duration::from_secs(5), server.stop())
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
#[ignore = "uses an isolated loopback listener with synthetic connections"]
async fn stopping_the_receiver_closes_active_sessions_and_frees_its_port() {
    use rustls::pki_types::ServerName;
    use std::sync::Arc;
    use tokio::{
        io::AsyncReadExt,
        net::{TcpListener, TcpStream},
        time::timeout,
    };

    let tls = PhoneTls::new(FIXTURE_CERT, PUBLIC_FIXTURE_KEY).unwrap();
    let server = PhoneListener::listen(
        "127.0.0.1:0".parse().unwrap(),
        tls,
        Arc::new(PhoneAuth::default()),
        None,
        |_| async { panic!("an idle connection cannot call the handler") },
    )
    .await
    .unwrap();
    let address = server.address();
    let connector = pinned_client(certificate_pin(FIXTURE_CERT));
    let socket = TcpStream::connect(address).await.unwrap();
    let mut client = connector
        .connect(ServerName::try_from("localhost").unwrap(), socket)
        .await
        .unwrap();
    timeout(Duration::from_secs(2), server.stop())
        .await
        .unwrap()
        .unwrap();
    let result = timeout(Duration::from_secs(2), client.read(&mut [0]))
        .await
        .unwrap();
    assert!(matches!(result, Ok(0) | Err(_)));
    let rebound = TcpListener::bind(address).await.unwrap();
    assert_eq!(rebound.local_addr().unwrap(), address);
}

#[tokio::test]
#[ignore = "uses an isolated loopback listener and synthetic pairing credentials"]
async fn pairing_http_waits_for_the_pc_and_only_then_creates_a_signed_client_key() {
    use std::{
        net::{Ipv4Addr, SocketAddr},
        sync::Arc,
    };
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpStream,
        time::timeout,
    };

    async fn pair(address: SocketAddr, pin: String, code: String) -> String {
        let tls = pinned_client(pin);
        let stream = TcpStream::connect(address).await.unwrap();
        let mut stream = tls
            .connect(
                rustls::pki_types::ServerName::IpAddress(address.ip().into()),
                stream,
            )
            .await
            .unwrap();
        let body = serde_json::json!({"code":code,"name":"Teléfono sintético"}).to_string();
        let request = format!(
            "POST /v1/pair HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).await.unwrap();
        String::from_utf8(response).unwrap()
    }

    let auth = Arc::new(PhoneAuth::default());
    let pairing = Arc::new(PhonePairEndpoint::new(auth.clone(), None));
    let identity = PhoneIdentity::generate(Ipv4Addr::LOCALHOST.into()).unwrap();
    let pin = identity.pin();
    let server = PhoneListener::listen(
        "127.0.0.1:0".parse().unwrap(),
        identity.tls().unwrap(),
        auth.clone(),
        Some(pairing.clone()),
        |_| async { panic!("pairing cannot reach the signed-link handler") },
    )
    .await
    .unwrap();
    let address = server.address();
    let code = pairing.issue().unwrap();
    let accepted = tokio::spawn(pair(address, pin.clone(), code.clone()));
    let review = timeout(Duration::from_secs(2), async {
        loop {
            if let Some(visible) = pairing.pending() {
                break visible;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(review.name, "Teléfono sintético");
    assert_eq!(
        serde_json::to_value(&review).unwrap()["source"],
        "127.0.0.1"
    );
    assert!(auth.paired_phones().unwrap().is_empty());
    assert!(!pairing.decide("a different prompt", true, false));
    let repeated = pair(address, pin.clone(), code.clone()).await;
    assert!(repeated.starts_with("HTTP/1.1 401 "));
    assert!(repeated.ends_with(r#"{"error":"bad_code"}"#));
    assert!(pairing.decide(&review.ticket, true, true));
    let result = timeout(Duration::from_secs(2), accepted)
        .await
        .unwrap()
        .unwrap();
    assert!(result.starts_with("HTTP/1.1 200 "));
    let body: serde_json::Value =
        serde_json::from_str(result.split_once("\r\n\r\n").unwrap().1).unwrap();
    let registered = auth.paired_phones().unwrap();
    assert_eq!(registered.len(), 1);
    assert_eq!(body["deviceId"].as_str(), Some(registered[0].id.as_str()));
    let received_key = URL_SAFE_NO_PAD
        .decode(body["key"].as_str().unwrap())
        .unwrap();
    assert_eq!(received_key.len(), 32);
    assert!(registered[0].ask_on_pc);
    assert!(pairing.pending().is_none());
    let repeated_after_approval = pair(address, pin, code).await;
    assert!(repeated_after_approval.starts_with("HTTP/1.1 401 "));
    assert!(repeated_after_approval.ends_with(r#"{"error":"bad_code"}"#));
    assert_eq!(auth.paired_phones().unwrap().len(), 1);
    server.stop().await.unwrap();
}

#[test]
fn the_pairing_pin_is_the_sha256_of_the_public_leaf_certificate() {
    let vector: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../spec/vectors/phone-link/pairing.json"
    ))
    .unwrap();
    let der = base64::engine::general_purpose::STANDARD
        .decode(vector["certificateDerBase64"].as_str().unwrap())
        .unwrap();
    assert_eq!(
        certificate_pin(&der),
        vector["sha256Base64Url"].as_str().unwrap()
    );
    assert!(
        vector["link"]
            .as_str()
            .unwrap()
            .contains(&certificate_pin(&der))
    );
    assert_ne!(certificate_pin(&der), certificate_pin(FIXTURE_CERT));
}

const FIXTURE_CERT: &[u8] = include_bytes!("../../../../spec/vectors/tls-synthetic-localhost.der");
const PUBLIC_FIXTURE_KEY: &[u8] =
    include_bytes!("../../../../spec/vectors/tls-synthetic-test-only-key.pk8");

#[derive(Debug)]
struct FixturePin {
    expected: String,
    algorithms: rustls::crypto::WebPkiSupportedAlgorithms,
}

impl rustls::client::danger::ServerCertVerifier for FixturePin {
    fn verify_server_cert(
        &self,
        leaf: &rustls::pki_types::CertificateDer<'_>,
        _intermediates: &[rustls::pki_types::CertificateDer<'_>],
        _name: &rustls::pki_types::ServerName<'_>,
        _ocsp: &[u8],
        _time: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        if certificate_pin(leaf.as_ref()) != self.expected {
            return Err(rustls::Error::InvalidCertificate(
                rustls::CertificateError::ApplicationVerificationFailure,
            ));
        }
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        data: &[u8],
        certificate: &rustls::pki_types::CertificateDer<'_>,
        signature: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(data, certificate, signature, &self.algorithms)
    }

    fn verify_tls13_signature(
        &self,
        data: &[u8],
        certificate: &rustls::pki_types::CertificateDer<'_>,
        signature: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(data, certificate, signature, &self.algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}

fn pinned_client(pin: String) -> tokio_rustls::TlsConnector {
    use std::sync::Arc;
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = Arc::new(FixturePin {
        expected: pin,
        algorithms: provider.signature_verification_algorithms,
    });
    let client = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_no_client_auth();
    tokio_rustls::TlsConnector::from(Arc::new(client))
}

#[tokio::test]
#[ignore = "requires the isolated loopback socket fixture"]
async fn only_the_pinned_generated_certificate_allows_sending_link_data() {
    use rustls::pki_types::ServerName;
    use std::net::Ipv4Addr;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::{TcpListener, TcpStream},
        time::timeout,
    };

    let identity = PhoneIdentity::generate(Ipv4Addr::LOCALHOST.into()).unwrap();
    let server = identity.tls().unwrap();
    assert!(PhoneTls::new(FIXTURE_CERT, b"bad key").is_err());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let requests = tokio::spawn(async move {
        let mut messages = Vec::new();
        for _ in 0..2 {
            let (socket, _) = listener.accept().await.unwrap();
            if let Ok(mut stream) = server.accept(socket).await {
                let mut data = Vec::new();
                stream.read_to_end(&mut data).await.unwrap();
                messages.push(data);
            }
        }
        messages
    });
    for (pin, accepted) in [
        (certificate_pin(b"different"), false),
        (identity.pin(), true),
    ] {
        let connector = pinned_client(pin);
        let socket = TcpStream::connect(address).await.unwrap();
        let connected = connector
            .connect(ServerName::IpAddress(address.ip().into()), socket)
            .await;
        if accepted {
            let mut stream = connected.unwrap();
            stream.write_all(BODY).await.unwrap();
            stream.shutdown().await.unwrap();
        } else {
            assert!(connected.is_err());
        }
    }
    let messages = timeout(Duration::from_secs(5), requests)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(messages, [BODY.to_vec()]);
}
