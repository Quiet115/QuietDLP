//! Bounded HTTPS transport for update metadata and verified engine downloads.
//! No browser state, cookie store, global crypto provider or unverified TLS mode.
use std::{io, sync::Arc, time::Duration};

const MAX_RESPONSE: usize = 512 * 1024 * 1024;
fn error(key: &'static str) -> io::Error {
    io::Error::other(key)
}
fn checked_url(address: &str) -> io::Result<reqwest::Url> {
    if address.chars().any(char::is_control) || address.trim() != address {
        return Err(error("transport_invalid_url"));
    }
    let url = reqwest::Url::parse(address).map_err(|_| error("transport_invalid_url"))?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
    {
        return Err(error("transport_invalid_url"));
    }
    Ok(url)
}
fn redirect_allowed(url: &reqwest::Url, previous: usize) -> bool {
    previous <= 5 && checked_url(url.as_str()).is_ok()
}
fn host_allowed(url: &reqwest::Url, hosts: &[&str]) -> bool {
    hosts.is_empty()
        || (url.port_or_known_default() == Some(443)
            && url.host_str().is_some_and(|host| hosts.contains(&host)))
}
pub(crate) fn tls_config() -> io::Result<rustls::ClientConfig> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = rustls_platform_verifier::Verifier::new(provider.clone())
        .map_err(|_| error("transport_tls_unavailable"))?;
    Ok(rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|_| error("transport_tls_unavailable"))?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth())
}
#[derive(Clone)]
pub struct HttpsTransport {
    client: reqwest::Client,
    hosts: &'static [&'static str],
}
impl HttpsTransport {
    pub fn new() -> io::Result<Self> {
        Self::for_hosts(&[])
    }
    pub(crate) fn for_hosts(hosts: &'static [&'static str]) -> io::Result<Self> {
        let client = reqwest::Client::builder()
            .tls_backend_preconfigured(tls_config()?)
            .https_only(true)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(120))
            .redirect(reqwest::redirect::Policy::custom(move |attempt| {
                if redirect_allowed(attempt.url(), attempt.previous().len())
                    && host_allowed(attempt.url(), hosts)
                {
                    attempt.follow()
                } else {
                    attempt.error("transport_redirect_rejected")
                }
            }))
            .user_agent(concat!("QuietDLP/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| error("transport_unavailable"))?;
        Ok(Self { client, hosts })
    }
    pub async fn fetch(&self, address: &str, limit: usize) -> io::Result<Vec<u8>> {
        if limit == 0 || limit > MAX_RESPONSE {
            return Err(error("transport_invalid_limit"));
        }
        let url = checked_url(address)?;
        if !host_allowed(&url, self.hosts) {
            return Err(error("transport_origin_rejected"));
        }
        let mut response = self.client.get(url).send().await.map_err(request_error)?;
        if !response.status().is_success() {
            return Err(error("transport_http_failed"));
        }
        if response
            .content_length()
            .is_some_and(|size| size > limit as u64)
        {
            return Err(error("transport_response_too_large"));
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(request_error)? {
            if chunk.len() > limit.saturating_sub(bytes.len()) {
                return Err(error("transport_response_too_large"));
            }
            bytes
                .try_reserve(chunk.len())
                .map_err(|_| error("transport_response_too_large"))?;
            bytes.extend_from_slice(&chunk);
        }
        Ok(bytes)
    }
    /// Bytes may be staged/executed only after this independent SHA check succeeds.
    pub async fn fetch_verified(
        &self,
        address: &str,
        limit: usize,
        sha256: &str,
    ) -> io::Result<Vec<u8>> {
        if sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(error("transport_invalid_checksum"));
        }
        let bytes = self.fetch(address, limit).await?;
        crate::engines::verify_sha256(&bytes, sha256)
            .map_err(|_| error("transport_checksum_mismatch"))?;
        Ok(bytes)
    }
}
fn request_error(error_value: reqwest::Error) -> io::Error {
    if error_value.is_timeout() {
        error("transport_timeout")
    } else if error_value.is_redirect() {
        error("transport_redirect_rejected")
    } else {
        error("transport_request_failed")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
        time::Instant,
    };
    const CERT: &[u8] = include_bytes!("../../../spec/vectors/tls-synthetic-localhost.der");
    // Public fixture key, generated only for these tests; never an app signing key.
    const TEST_KEY: &[u8] = include_bytes!("../../../spec/vectors/tls-synthetic-test-only-key.pk8");
    fn fixture_client(timeout: Duration) -> HttpsTransport {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let verifier = rustls_platform_verifier::Verifier::new_with_extra_roots(
            [rustls::pki_types::CertificateDer::from(CERT)],
            provider.clone(),
        )
        .unwrap();
        let config = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(verifier))
            .with_no_client_auth();
        HttpsTransport {
            hosts: &[],
            client: reqwest::Client::builder()
                .tls_backend_preconfigured(config)
                .https_only(true)
                .no_proxy()
                .timeout(timeout)
                .redirect(reqwest::redirect::Policy::custom(|attempt| {
                    if redirect_allowed(attempt.url(), attempt.previous().len()) {
                        attempt.follow()
                    } else {
                        attempt.error("transport_redirect_rejected")
                    }
                }))
                .build()
                .unwrap(),
        }
    }
    fn server(responses: Vec<(String, Duration)>) -> (String, thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = format!(
            "https://localhost:{}",
            listener.local_addr().unwrap().port()
        );
        let handle = thread::spawn(move || {
            let config = rustls::ServerConfig::builder_with_provider(Arc::new(
                rustls::crypto::ring::default_provider(),
            ))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![rustls::pki_types::CertificateDer::from(CERT)],
                rustls::pki_types::PrivateKeyDer::Pkcs8(
                    rustls::pki_types::PrivatePkcs8KeyDer::from(TEST_KEY),
                ),
            )
            .unwrap();
            let config = Arc::new(config);
            let mut requests = Vec::new();
            for (reply, delay) in responses {
                let deadline = Instant::now() + Duration::from_secs(5);
                let tcp = loop {
                    match listener.accept() {
                        Ok((tcp, _)) => break tcp,
                        Err(error)
                            if error.kind() == io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            thread::sleep(Duration::from_millis(5))
                        }
                        Err(_) => return requests,
                    }
                };
                // Accepted sockets inherit nonblocking mode on Windows.
                tcp.set_nonblocking(false).unwrap();
                tcp.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                tcp.set_write_timeout(Some(Duration::from_secs(2))).unwrap();
                let mut stream = rustls::StreamOwned::new(
                    rustls::ServerConnection::new(config.clone()).unwrap(),
                    tcp,
                );
                let mut request = Vec::new();
                let mut buffer = [0; 1024];
                while !request.ends_with(b"\r\n\r\n") && request.len() < 8192 {
                    match stream.read(&mut buffer) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => request.extend_from_slice(&buffer[..n]),
                    }
                }
                if request.is_empty() {
                    continue;
                }
                requests.push(String::from_utf8(request).unwrap());
                thread::sleep(delay);
                let _ = stream.write_all(reply.as_bytes());
                stream.conn.send_close_notify();
                let _ = stream.flush();
                let _ = stream.sock.shutdown(std::net::Shutdown::Write);
                // Drain the client's TLS shutdown before dropping the Windows socket.
                // Closing with unread records can reset an otherwise complete response.
                let _ = stream.read(&mut buffer);
            }
            requests
        });
        (address, handle)
    }
    #[tokio::test]
    #[ignore = "requires authorized host loopback sockets; run explicitly with --ignored"]
    async fn tls_loopback_enforces_body_limits_cutoff_status_timeout_and_hash_without_cookies() {
        use sha2::{Digest, Sha256};
        let client = fixture_client(Duration::from_secs(2));
        for (response, limit, expected) in [
            (
                "HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\ntest",
                4,
                Ok(b"test".to_vec()),
            ),
            (
                "HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nlarge",
                4,
                Err("transport_response_too_large"),
            ),
            (
                "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n3\r\nabc\r\n3\r\ndef\r\n0\r\n\r\n",
                5,
                Err("transport_response_too_large"),
            ),
            (
                "HTTP/1.1 200 OK\r\nContent-Length: 8\r\nConnection: close\r\n\r\ncut",
                8,
                Err("transport_request_failed"),
            ),
            (
                "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                8,
                Err("transport_http_failed"),
            ),
        ] {
            let (url, worker) = server(vec![(response.into(), Duration::ZERO)]);
            let result = client
                .fetch(&(url + "/synthetic?secret=not-for-diagnostics"), limit)
                .await
                .map_err(|e| e.to_string());
            assert_eq!(result, expected.map_err(str::to_owned));
            let requests = worker.join().unwrap();
            assert_eq!(requests.len(), 1);
            assert!(!requests[0].to_ascii_lowercase().contains("cookie:"));
        }
        let body = "HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\ntest";
        let (url, worker) = server(vec![
            (body.into(), Duration::ZERO),
            (body.into(), Duration::ZERO),
        ]);
        let expected = format!("{:x}", Sha256::digest(b"test"));
        assert_eq!(
            client.fetch_verified(&url, 4, &expected).await.unwrap(),
            b"test"
        );
        assert_eq!(
            client
                .fetch_verified(&url, 4, &"0".repeat(64))
                .await
                .unwrap_err()
                .to_string(),
            "transport_checksum_mismatch"
        );
        assert_eq!(worker.join().unwrap().len(), 2);
        let (url, worker) = server(vec![(body.into(), Duration::from_millis(500))]);
        let timeout_client = fixture_client(Duration::from_millis(150));
        assert_eq!(
            timeout_client.fetch(&url, 4).await.unwrap_err().to_string(),
            "transport_timeout"
        );
        worker.join().unwrap();
    }
    #[tokio::test]
    #[ignore = "requires authorized host loopback sockets; run explicitly with --ignored"]
    async fn tls_loopback_rejects_untrusted_server_downgrade_sixth_redirect_and_cookie_storage() {
        let production = HttpsTransport::new().unwrap();
        let body = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";
        let (url, worker) = server(vec![(body.into(), Duration::ZERO)]);
        let err = production.fetch(&url, 2).await.unwrap_err().to_string();
        assert_eq!(err, "transport_request_failed");
        assert!(
            worker.join().unwrap().is_empty(),
            "HTTP request sent before certificate validation"
        );
        let client = fixture_client(Duration::from_secs(2));
        let response = "HTTP/1.1 302 Found\r\nContent-Length: 0\r\nLocation: http://127.0.0.1:9/forbidden\r\nConnection: close\r\n\r\n";
        let (url, worker) = server(vec![(response.into(), Duration::ZERO)]);
        assert_eq!(
            client.fetch(&url, 2).await.unwrap_err().to_string(),
            "transport_redirect_rejected"
        );
        assert_eq!(worker.join().unwrap().len(), 1);
        let redirect = "HTTP/1.1 302 Found\r\nContent-Length: 0\r\nLocation: /next\r\nSet-Cookie: synthetic=must-not-be-stored\r\nConnection: close\r\n\r\n";
        let mut replies = vec![(redirect.into(), Duration::ZERO); 5];
        replies.push((body.into(), Duration::ZERO));
        let (url, worker) = server(replies);
        assert_eq!(client.fetch(&url, 2).await.unwrap(), b"ok");
        let requests = worker.join().unwrap();
        assert_eq!(requests.len(), 6);
        assert!(
            requests
                .iter()
                .all(|request| !request.to_ascii_lowercase().contains("cookie:"))
        );
        let (url, worker) = server(vec![(redirect.into(), Duration::ZERO); 6]);
        assert_eq!(
            client.fetch(&url, 2).await.unwrap_err().to_string(),
            "transport_redirect_rejected"
        );
        let requests = worker.join().unwrap();
        assert_eq!(requests.len(), 6);
        assert!(
            requests
                .iter()
                .all(|request| !request.to_ascii_lowercase().contains("cookie:"))
        );
    }
    #[test]
    fn clients_use_ring_locally_without_installing_a_process_default_provider() {
        let before = rustls::crypto::CryptoProvider::get_default().cloned();
        let _first = HttpsTransport::new().unwrap();
        let _second = HttpsTransport::new().unwrap();
        let after = rustls::crypto::CryptoProvider::get_default().cloned();
        assert!(match (before, after) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(&a, &b),
            _ => false,
        });
    }
    #[test]
    fn redirects_reject_downgrade_credentials_and_the_sixth_hop() {
        let valid = reqwest::Url::parse("https://cdn.example.test/binary").unwrap();
        assert!(redirect_allowed(&valid, 5));
        assert!(!redirect_allowed(&valid, 6));
        for url in [
            "http://example.test/a",
            "https://name:synthetic@example.test/a",
            "https://example.test/a#fragment",
        ] {
            assert!(!redirect_allowed(&reqwest::Url::parse(url).unwrap(), 1));
        }
    }
    #[test]
    fn platform_verifier_rejects_invalid_certificate_and_wrong_hostname_with_no_store_changes() {
        use rustls::{
            client::danger::ServerCertVerifier,
            pki_types::{CertificateDer, ServerName, UnixTime},
        };
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let certificate = CertificateDer::from(
            include_bytes!("../../../spec/vectors/tls-synthetic-localhost.der").as_slice(),
        );
        let now = UnixTime::now();
        let localhost = ServerName::try_from("localhost").unwrap();
        let verifier = rustls_platform_verifier::Verifier::new(provider.clone()).unwrap();
        assert!(
            verifier
                .verify_server_cert(&certificate, &[], &localhost, &[], now)
                .is_err(),
            "untrusted fixture was accepted"
        );
        let malformed = CertificateDer::from(b"invalid synthetic certificate".as_slice());
        assert!(
            verifier
                .verify_server_cert(&malformed, &[], &localhost, &[], now)
                .is_err()
        );
        // Extra root is confined to this test's in-memory verifier, never the Windows store.
        let fixture_verifier = rustls_platform_verifier::Verifier::new_with_extra_roots(
            [certificate.clone()],
            provider,
        )
        .unwrap();
        fixture_verifier
            .verify_server_cert(&certificate, &[], &localhost, &[], now)
            .unwrap();
        let mismatch = fixture_verifier
            .verify_server_cert(
                &certificate,
                &[],
                &ServerName::try_from("other.example.test").unwrap(),
                &[],
                now,
            )
            .unwrap_err();
        assert!(
            matches!(
                mismatch,
                rustls::Error::InvalidCertificate(
                    rustls::CertificateError::NotValidForName
                        | rustls::CertificateError::NotValidForNameContext { .. }
                )
            ),
            "unexpected mismatch error: {mismatch}"
        );
    }
}
