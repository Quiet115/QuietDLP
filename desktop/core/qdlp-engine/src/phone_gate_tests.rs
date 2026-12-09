//! Loopback-only tests: names and public addresses are invented, and every "public" dial lands on
//! a local fixture.
use super::*;
use std::{collections::HashMap, net::IpAddr, sync::Mutex};

const PUBLIC: &str = "93.184.216.34";

#[derive(Clone)]
struct FakeRoute {
    names: HashMap<&'static str, Vec<&'static str>>,
    origin: SocketAddr,
    dialled: Arc<Mutex<Vec<SocketAddr>>>,
}

impl Route for FakeRoute {
    fn resolve<'a>(&'a self, host: &'a str, port: u16) -> Pending<'a, Vec<SocketAddr>> {
        Box::pin(async move {
            let addresses: Vec<IpAddr> = match host.parse() {
                Ok(address) => vec![address],
                Err(_) => self
                    .names
                    .get(host)
                    .ok_or(io::ErrorKind::NotFound)?
                    .iter()
                    .map(|address| address.parse().unwrap())
                    .collect(),
            };
            Ok(addresses
                .into_iter()
                .map(|address| SocketAddr::new(address, port))
                .collect())
        })
    }
    fn connect(&self, address: SocketAddr) -> Pending<'_, TcpStream> {
        self.dialled.lock().unwrap().push(address);
        Box::pin(TcpStream::connect(self.origin))
    }
}

#[cfg(windows)]
pub(crate) async fn site_gate_to_fixture(host: &'static str, origin: SocketAddr) -> PhoneGate {
    let route = FakeRoute {
        names: [(host, vec![PUBLIC])].into(),
        origin,
        dialled: Arc::default(),
    };
    let site = ApprovedDestination::from_url(&format!("https://{host}/")).unwrap();
    PhoneGate::bind(None, Some(site), Box::new(route))
        .await
        .unwrap()
}

/// An origin that records every byte of each connection and answers once the head arrives.
async fn origin(response: &'static [u8]) -> (SocketAddr, Arc<Mutex<Vec<u8>>>, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let record = seen.clone();
    let server = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut chunk = [0; 4096];
            let mut answered = false;
            loop {
                let wait = Duration::from_millis(if answered { 150 } else { 5000 });
                let Ok(Ok(read)) = tokio::time::timeout(wait, socket.read(&mut chunk)).await else {
                    break;
                };
                if read == 0 {
                    break;
                }
                record.lock().unwrap().extend_from_slice(&chunk[..read]);
                let complete = record
                    .lock()
                    .unwrap()
                    .windows(4)
                    .any(|bytes| bytes == b"\r\n\r\n");
                if complete && !answered {
                    // Give a request body sent in another packet time to arrive.
                    while let Ok(Ok(more)) =
                        tokio::time::timeout(Duration::from_millis(150), socket.read(&mut chunk))
                            .await
                    {
                        if more == 0 {
                            break;
                        }
                        record.lock().unwrap().extend_from_slice(&chunk[..more]);
                    }
                    socket.write_all(response).await.unwrap();
                    answered = true;
                }
            }
        }
    });
    (address, seen, server)
}

async fn gate(
    approved: Option<&str>,
    names: &[(&'static str, &[&'static str])],
    origin: SocketAddr,
) -> (PhoneGate, Arc<Mutex<Vec<SocketAddr>>>) {
    let dialled = Arc::new(Mutex::new(Vec::new()));
    let route = FakeRoute {
        names: names
            .iter()
            .map(|(name, addresses)| (*name, addresses.to_vec()))
            .collect(),
        origin,
        dialled: dialled.clone(),
    };
    let approved = approved.map(|url| ApprovedDestination::from_url(url).unwrap());
    let gate = PhoneGate::start_with(approved, Box::new(route))
        .await
        .unwrap();
    (gate, dialled)
}

fn proxy(gate: &PhoneGate) -> (String, String) {
    let url = url::Url::parse(gate.proxy_url()).unwrap();
    let credential = base64::engine::general_purpose::STANDARD.encode(format!(
        "{}:{}",
        url.username(),
        url.password().unwrap()
    ));
    (
        format!("127.0.0.1:{}", url.port().unwrap()),
        format!("Proxy-Authorization: Basic {credential}\r\n"),
    )
}

/// Sends the bytes and reads until the proxy closes the connection.
async fn exchange(address: &str, request: &[u8]) -> String {
    let mut socket = TcpStream::connect(address).await.unwrap();
    socket.write_all(request).await.unwrap();
    let mut response = Vec::new();
    // A refusal closes with unread request bytes, which Windows may report as a reset.
    let _ = tokio::time::timeout(Duration::from_secs(10), socket.read_to_end(&mut response))
        .await
        .expect("the proxy must close the connection");
    String::from_utf8_lossy(&response).into_owned()
}

#[tokio::test]
async fn a_site_session_tunnels_only_the_selected_https_origin() {
    let (address, _, server) = origin(b"").await;
    let dialled = Arc::new(Mutex::new(Vec::new()));
    let route = FakeRoute {
        names: [
            ("photos.example", vec![PUBLIC]),
            ("other.example", vec![PUBLIC]),
        ]
        .into(),
        origin: address,
        dialled: dialled.clone(),
    };
    let allowed = ApprovedDestination::from_url("https://photos.example/album").unwrap();
    let gate = PhoneGate::bind(None, Some(allowed), Box::new(route))
        .await
        .unwrap();
    let (address, credential) = proxy(&gate);
    for (request, host) in [
        ("CONNECT other.example:443 HTTP/1.1", "other.example"),
        (
            "CONNECT photos.example:8443 HTTP/1.1",
            "photos.example:8443",
        ),
        ("GET http://photos.example/album HTTP/1.1", "photos.example"),
    ] {
        let request = format!("{request}\r\nHost: {host}\r\n{credential}\r\n");
        let reply = exchange(&address, request.as_bytes()).await;
        assert!(reply.starts_with("HTTP/1.1 403 Forbidden"));
        assert!(dialled.lock().unwrap().is_empty());
    }
    let mut socket = TcpStream::connect(&address).await.unwrap();
    let request =
        format!("CONNECT photos.example:443 HTTP/1.1\r\nHost: photos.example\r\n{credential}\r\n");
    socket.write_all(request.as_bytes()).await.unwrap();
    let (response, _) = tokio::time::timeout(
        Duration::from_secs(5),
        read_head(&mut socket, Vec::new(), MAX_RESPONSE_HEAD),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(response, b"HTTP/1.1 200 Connection established");
    assert_eq!(
        dialled.lock().unwrap().as_slice(),
        [format!("{PUBLIC}:443").parse::<SocketAddr>().unwrap()]
    );
    assert!(gate.refused());
    server.abort();
}

#[cfg(windows)]
#[tokio::test]
#[ignore = "uses the pinned video engine and a synthetic HTTPS server"]
async fn the_pinned_video_engine_downloads_direct_https_through_the_site_gate() {
    use crate::{capture, engines::VerifiedBinary, phone_receiver::PhoneIdentity};
    use std::{cell::Cell, path::Path};

    let engine = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../app/src-tauri/resources/engines/yt-dlp.exe")
        .canonicalize()
        .unwrap();
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/engines.json")).unwrap();
    let expected = manifest["yt-dlp.exe"]["sha256"].as_str().unwrap();
    let _verified = VerifiedBinary::open(&engine, expected).unwrap();
    let pool =
        crate::scratch::ScratchPool::open(std::env::temp_dir().join("quietdlp-test-https-session"))
            .unwrap();
    let work = pool.create().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = "https://media.example.test/private/fixture.mp4";
    let server = PhoneIdentity::generate(listener.local_addr().unwrap().ip())
        .unwrap()
        .tls()
        .unwrap();
    let requests = Cell::new(0);
    let serve = async {
        loop {
            let (connection, _) = listener.accept().await.unwrap();
            let mut connection = server.accept(connection).await.unwrap();
            let (data, _) = read_head(&mut connection, Vec::new(), MAX_REQUEST_HEAD)
                .await
                .unwrap();
            let head = parse_request(&data).unwrap();
            assert_eq!(head.target, "/private/fixture.mp4");
            assert_eq!(
                head.values("cookie").next(),
                Some(b"fixture=synthetic".as_slice())
            );
            requests.set(requests.get() + 1);
            let header = b"HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: 4\r\nConnection: close\r\n\r\n";
            connection.write_all(header).await.unwrap();
            if head.method != "HEAD" {
                connection.write_all(b"test").await.unwrap();
            }
            connection.shutdown().await.unwrap();
        }
    };
    let allowed = ApprovedDestination::from_url(address).unwrap();
    let route = FakeRoute {
        names: [("media.example.test", vec![PUBLIC])].into(),
        origin: listener.local_addr().unwrap(),
        dialled: Arc::default(),
    };
    let gate = PhoneGate::bind(None, Some(allowed), Box::new(route))
        .await
        .unwrap();
    let jar = crate::probe::cookie_jar(&[crate::secrets::Cookie {
        domain: "media.example.test".into(),
        subdomains: false,
        path: "/private".into(),
        secure: true,
        expires: 0,
        name: "fixture".into(),
        value: "synthetic".into(),
    }])
    .unwrap();
    let input = crate::private_input::PrivateInput::open_repeated(jar).unwrap();
    let mut args = crate::probe::media_arguments(&engine);
    args.extend(
        qdlp_core::media::Quality::default()
            .direct_https_arguments()
            .unwrap(),
    );
    args.extend([
        "--cookies".into(),
        input.address().into(),
        "--proxy".into(),
        gate.proxy_url().into(),
        // The test uses an ephemeral certificate. Production keeps normal validation.
        "--no-check-certificates".into(),
        "--downloader".into(),
        "native".into(),
        "--no-simulate".into(),
        "--print".into(),
        "after_move:id".into(),
        "-o".into(),
        "verified.%(ext)s".into(),
        "--".into(),
        address.into(),
    ]);
    let task = capture::video_metadata(
        &engine,
        &args,
        work.path(),
        Duration::from_secs(15),
        input,
        |line| {
            eprintln!("{}", gate.redact(line));
        },
    );
    let (status, output) = tokio::select! {
        result = task => result.unwrap(),
        _ = serve => panic!("synthetic origin stopped before the download completed"),
    };
    assert!(status.success(), "{status}");
    assert_eq!(output.trim(), "fixture");
    assert!(requests.get() >= 1);
    assert!(!gate.refused());
    assert_eq!(
        std::fs::read(work.path().join("verified.mp4")).unwrap(),
        b"test"
    );
    work.finish().unwrap();
}

#[tokio::test]
async fn a_request_without_the_credential_of_this_download_reaches_nothing() {
    let (address, _, server) = origin(b"").await;
    let (gate, dialled) = gate(None, &[("media.test", &[PUBLIC])], address).await;
    let (proxy_address, header) = proxy(&gate);
    for extra in [
        String::new(),
        "Proxy-Authorization: Basic cWRscDp3cm9uZw==\r\n".into(),
        format!("{header}{header}"),
        header.replace("Proxy-Authorization", "Authorization"),
    ] {
        let response = exchange(
            &proxy_address,
            format!("CONNECT media.test:443 HTTP/1.1\r\n{extra}\r\n").as_bytes(),
        )
        .await;
        assert!(response.starts_with("HTTP/1.1 407 "), "{response}");
        assert!(response.contains("Proxy-Authenticate: Basic "));
    }
    assert!(dialled.lock().unwrap().is_empty());
    assert!(!gate.refused());
    server.abort();
}

#[tokio::test]
async fn a_tunnel_dials_the_checked_address_and_carries_both_directions() {
    let (address, seen, server) = origin(b"from-origin").await;
    let (gate, dialled) = gate(None, &[("media.test", &[PUBLIC])], address).await;
    let (proxy_address, header) = proxy(&gate);
    let mut socket = TcpStream::connect(&proxy_address).await.unwrap();
    socket
        .write_all(format!("CONNECT Media.Test.:443 HTTP/1.1\r\n{header}\r\n").as_bytes())
        .await
        .unwrap();
    let (head, rest) = read_head(&mut socket, Vec::new(), 4096).await.unwrap();
    assert!(head.starts_with(b"HTTP/1.1 200 "));
    assert!(rest.is_empty());
    socket.write_all(b"from-engine\r\n\r\n").await.unwrap();
    let mut answer = [0; 11];
    socket.read_exact(&mut answer).await.unwrap();
    assert_eq!(&answer, b"from-origin");
    assert_eq!(seen.lock().unwrap().as_slice(), b"from-engine\r\n\r\n");
    assert_eq!(
        dialled.lock().unwrap().as_slice(),
        [format!("{PUBLIC}:443").parse().unwrap()]
    );
    assert!(!gate.refused());
    server.abort();
}

#[tokio::test]
async fn a_destination_with_any_non_public_address_is_refused_and_remembered() {
    let (address, _, server) = origin(b"").await;
    for target in [
        "127.0.0.1:80",
        "[::1]:80",
        "[::ffff:10.0.0.1]:80",
        "169.254.169.254:80",
        "router.test:443",
        "mixed.test:443",
    ] {
        let (gate, dialled) = gate(
            None,
            &[
                ("router.test", &["192.168.1.1"]),
                ("mixed.test", &[PUBLIC, "10.0.0.1"]),
            ],
            address,
        )
        .await;
        let (proxy_address, header) = proxy(&gate);
        let response = exchange(
            &proxy_address,
            format!("CONNECT {target} HTTP/1.1\r\n{header}\r\n").as_bytes(),
        )
        .await;
        assert!(
            response.starts_with("HTTP/1.1 403 "),
            "{target}: {response}"
        );
        assert!(gate.refused(), "{target}");
        assert!(dialled.lock().unwrap().is_empty(), "{target}");
    }
    server.abort();
}

#[tokio::test]
async fn the_system_resolver_path_refuses_loopback_however_it_is_written() {
    let gate = PhoneGate::start(None).await.unwrap();
    let (proxy_address, header) = proxy(&gate);
    for request in [
        "CONNECT localhost:80 HTTP/1.1",
        "CONNECT 127.0.0.1:80 HTTP/1.1",
        "GET http://2130706433/ HTTP/1.1",
        "GET http://0x7f.1/ HTTP/1.1",
    ] {
        let response = exchange(
            &proxy_address,
            format!("{request}\r\n{header}\r\n").as_bytes(),
        )
        .await;
        assert!(
            response.starts_with("HTTP/1.1 403 "),
            "{request}: {response}"
        );
    }
    assert!(gate.refused());
}

#[tokio::test]
async fn an_unknown_name_is_a_network_error_and_not_a_refusal() {
    let (address, _, server) = origin(b"").await;
    let (gate, _) = gate(None, &[("empty.test", &[])], address).await;
    let (proxy_address, header) = proxy(&gate);
    for target in ["missing.test:443", "empty.test:443"] {
        let response = exchange(
            &proxy_address,
            format!("CONNECT {target} HTTP/1.1\r\n{header}\r\n").as_bytes(),
        )
        .await;
        assert!(response.starts_with("HTTP/1.1 502 "), "{response}");
    }
    assert!(!gate.refused());
    server.abort();
}

#[tokio::test]
async fn only_the_approved_private_destination_and_port_are_allowed() {
    let (address, _, server) = origin(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok").await;
    let (gate, dialled) = gate(
        Some("http://NAS.test:8080/video"),
        &[
            ("nas.test", &["192.168.1.20"]),
            ("other.test", &["192.168.1.21"]),
        ],
        address,
    )
    .await;
    let (proxy_address, header) = proxy(&gate);
    let allowed = exchange(
        &proxy_address,
        format!("GET http://nas.test:8080/video HTTP/1.1\r\n{header}\r\n").as_bytes(),
    )
    .await;
    assert!(allowed.starts_with("HTTP/1.1 200 "), "{allowed}");
    assert!(!gate.refused());
    for target in ["nas.test:22", "other.test:8080", "192.168.1.20:8080"] {
        let response = exchange(
            &proxy_address,
            format!("CONNECT {target} HTTP/1.1\r\n{header}\r\n").as_bytes(),
        )
        .await;
        assert!(
            response.starts_with("HTTP/1.1 403 "),
            "{target}: {response}"
        );
    }
    assert!(gate.refused());
    assert_eq!(dialled.lock().unwrap().len(), 1);
    server.abort();
}

#[tokio::test]
async fn a_plain_request_is_rewritten_for_the_checked_host_and_only_one_is_sent() {
    let (address, seen, server) = origin(
        b"HTTP/1.1 200 OK\r\nConnection: keep-alive\r\nKeep-Alive: timeout=60\r\nContent-Length: 2\r\n\r\nok",
    )
    .await;
    let (gate, _) = gate(None, &[("media.test", &[PUBLIC])], address).await;
    let (proxy_address, header) = proxy(&gate);
    let response = exchange(
        &proxy_address,
        format!(
            "POST http://media.test/a/b?c=1#fragment HTTP/1.1\r\nHost: router.test\r\n{header}\
             Proxy-Connection: keep-alive\r\nConnection: X-Private\r\nX-Private: no\r\n\
             Content-Length: 4\r\nUser-Agent: engine\r\n\r\nbody\
             GET http://media.test/second HTTP/1.1\r\n{header}\r\n"
        )
        .as_bytes(),
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
    assert!(response.contains("Connection: close\r\n"));
    assert!(!response.contains("keep-alive") && !response.contains("Keep-Alive"));
    assert!(response.ends_with("\r\n\r\nok"));
    assert_eq!(
        String::from_utf8(seen.lock().unwrap().clone()).unwrap(),
        "POST /a/b?c=1 HTTP/1.1\r\nHost: media.test\r\nUser-Agent: engine\r\n\
         Content-Length: 4\r\nConnection: close\r\n\r\nbody"
    );
    server.abort();
}

#[tokio::test]
async fn a_redirect_to_the_local_network_is_refused_when_it_is_followed() {
    let (address, _, server) = origin(
        b"HTTP/1.1 302 Found\r\nLocation: http://192.168.1.1/admin\r\nContent-Length: 0\r\n\r\n",
    )
    .await;
    let (gate, dialled) = gate(None, &[("media.test", &[PUBLIC])], address).await;
    let (proxy_address, header) = proxy(&gate);
    let first = exchange(
        &proxy_address,
        format!("GET http://media.test/x HTTP/1.1\r\n{header}\r\n").as_bytes(),
    )
    .await;
    assert!(first.starts_with("HTTP/1.1 302 "), "{first}");
    assert!(!gate.refused());
    let followed = exchange(
        &proxy_address,
        format!("GET http://192.168.1.1/admin HTTP/1.1\r\n{header}\r\n").as_bytes(),
    )
    .await;
    assert!(followed.starts_with("HTTP/1.1 403 "), "{followed}");
    assert!(gate.refused());
    assert_eq!(dialled.lock().unwrap().len(), 1);
    server.abort();
}

#[tokio::test]
async fn ambiguous_or_unsupported_requests_are_refused_before_any_connection() {
    let (address, _, server) = origin(b"").await;
    let (gate, dialled) = gate(None, &[("media.test", &[PUBLIC])], address).await;
    let (proxy_address, header) = proxy(&gate);
    let target = "http://media.test/";
    for request in [
        format!("GET /relative HTTP/1.1\r\n{header}\r\n"),
        format!("GET https://media.test/ HTTP/1.1\r\n{header}\r\n"),
        format!("GET ftp://media.test/ HTTP/1.1\r\n{header}\r\n"),
        format!("GET http://user:word@media.test/ HTTP/1.1\r\n{header}\r\n"),
        format!("GET {target} HTTP/2.0\r\n{header}\r\n"),
        format!("GET {target} extra HTTP/1.1\r\n{header}\r\n"),
        format!("POST {target} HTTP/1.1\r\n{header}Transfer-Encoding: chunked\r\n\r\n0\r\n\r\n"),
        format!(
            "POST {target} HTTP/1.1\r\n{header}Content-Length: 1\r\nContent-Length: 2\r\n\r\nab"
        ),
        format!("POST {target} HTTP/1.1\r\n{header}Content-Length: +1\r\n\r\na"),
        format!("GET {target} HTTP/1.1\r\n{header}X-Folded: a\r\n b\r\n\r\n"),
        format!("GET {target} HTTP/1.1\r\n{header}X-Bare: a\nHost: router.test\r\n\r\n"),
        format!("GET {target} HTTP/1.1\r\n{header}Name : value\r\n\r\n"),
        format!("CONNECT media.test HTTP/1.1\r\n{header}\r\n"),
        format!("CONNECT media.test:0 HTTP/1.1\r\n{header}\r\n"),
        format!("CONNECT user@media.test:443 HTTP/1.1\r\n{header}\r\n"),
        format!("CONNECT ::1:443 HTTP/1.1\r\n{header}\r\n"),
        format!(
            "GET {target} HTTP/1.1\r\n{header}X-Long: {}\r\n\r\n",
            "a".repeat(20_000)
        ),
    ] {
        let response = exchange(&proxy_address, request.as_bytes()).await;
        assert!(
            response.is_empty() || response.starts_with("HTTP/1.1 400 "),
            "{request:.80}: {response}"
        );
    }
    assert!(dialled.lock().unwrap().is_empty());
    server.abort();
}

#[tokio::test]
async fn dropping_the_gate_closes_its_open_tunnels_and_hides_the_credential_in_text() {
    let (address, _, server) = origin(b"").await;
    let (gate, _) = gate(None, &[("media.test", &[PUBLIC])], address).await;
    let (proxy_address, header) = proxy(&gate);
    let token = url::Url::parse(gate.proxy_url())
        .unwrap()
        .password()
        .unwrap()
        .to_owned();
    let hidden = gate.redact(&format!("ERROR: proxy {} failed", gate.proxy_url()));
    assert!(!hidden.contains(&token), "{hidden}");
    let mut socket = TcpStream::connect(&proxy_address).await.unwrap();
    socket
        .write_all(format!("CONNECT media.test:443 HTTP/1.1\r\n{header}\r\n").as_bytes())
        .await
        .unwrap();
    read_head(&mut socket, Vec::new(), 4096).await.unwrap();
    drop(gate);
    let mut rest = Vec::new();
    let closed = tokio::time::timeout(Duration::from_secs(5), socket.read_to_end(&mut rest)).await;
    assert!(closed.is_ok(), "an open tunnel outlived its download");
    server.abort();
}

#[tokio::test]
async fn approving_a_local_name_never_opens_this_pc_unless_the_address_says_so() {
    let (address, _, server) = origin(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok").await;
    for (approved, resolves, allowed) in [
        ("http://mediabox:8080/x", "127.0.0.1", false),
        ("http://mediabox:8080/x", "::1", false),
        ("http://mediabox:8080/x", "::ffff:127.0.0.1", false),
        ("http://mediabox:8080/x", "224.0.0.1", false),
        ("http://mediabox:8080/x", "10.0.0.8", true),
        ("http://127.0.0.1:8080/x", "127.0.0.1", true),
        ("http://localhost:8080/x", "127.0.0.1", true),
        ("http://[::1]:8080/x", "::1", true),
    ] {
        let name = url::Url::parse(approved).unwrap();
        let name = normal_host(name.host_str().unwrap());
        let names: [(&'static str, &[&'static str]); 2] = [
            (
                "mediabox",
                std::slice::from_ref(Box::leak(Box::new(resolves))),
            ),
            ("localhost", &["127.0.0.1"]),
        ];
        let (gate, dialled) = gate(Some(approved), &names, address).await;
        let (proxy_address, header) = proxy(&gate);
        let target = if name.contains(':') {
            format!("[{name}]:8080")
        } else {
            format!("{name}:8080")
        };
        let response = exchange(
            &proxy_address,
            format!("GET http://{target}/x HTTP/1.1\r\n{header}\r\n").as_bytes(),
        )
        .await;
        let expected = if allowed {
            "HTTP/1.1 200 "
        } else {
            "HTTP/1.1 403 "
        };
        assert!(
            response.starts_with(expected),
            "{approved} {resolves}: {response}"
        );
        assert_eq!(gate.refused(), !allowed, "{approved} {resolves}");
        assert_eq!(dialled.lock().unwrap().len(), usize::from(allowed));
    }
    server.abort();
}

#[tokio::test]
async fn a_name_blocked_by_the_dns_filter_is_unreachable_and_does_not_fail_the_download() {
    let (address, _, server) = origin(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok").await;
    let (gate, dialled) = gate(
        None,
        &[
            ("blocked.test", &["0.0.0.0"]),
            ("blocked6.test", &["::", "::ffff:0.0.0.0"]),
            ("partly.test", &["::", PUBLIC]),
            ("hidden.test", &["0.0.0.0", "192.168.1.1"]),
        ],
        address,
    )
    .await;
    let (proxy_address, header) = proxy(&gate);
    for (host, status) in [
        ("blocked.test", "502"),
        ("blocked6.test", "502"),
        ("partly.test", "200"),
    ] {
        let response = exchange(
            &proxy_address,
            format!("GET http://{host}/ HTTP/1.1\r\n{header}\r\n").as_bytes(),
        )
        .await;
        assert!(
            response.starts_with(&format!("HTTP/1.1 {status} ")),
            "{host}: {response}"
        );
    }
    assert!(!gate.refused());
    assert_eq!(
        dialled.lock().unwrap().as_slice(),
        [format!("{PUBLIC}:80").parse().unwrap()]
    );
    let response = exchange(
        &proxy_address,
        format!("GET http://hidden.test/ HTTP/1.1\r\n{header}\r\n").as_bytes(),
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 403 "), "{response}");
    assert!(gate.refused());
    server.abort();
}

#[path = "phone_gate_engine_tests.rs"]
mod pinned_engines;
