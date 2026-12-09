//! Local forward proxy for one download requested by a paired phone.
//!
//! The engine is told to use it. Every connection it asks for is resolved here, all the answers
//! are checked, and the checked address is the one dialled, so a redirect or a second DNS answer
//! cannot lead to the PC or its local network. This is not network confinement: a component that
//! ignored the proxy settings would not pass through here.
//!
//! Only two request shapes are served: `CONNECT host:port` and one plain `http://` request per
//! connection, whose connection is closed afterwards. Anything unclear is refused.

use base64::Engine as _;
use std::{
    future::Future,
    io,
    net::SocketAddr,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::Semaphore,
    task::{JoinHandle, JoinSet},
};

const MAX_REQUEST_HEAD: usize = 16 * 1024;
const MAX_RESPONSE_HEAD: usize = 64 * 1024;
const MAX_REQUEST_BODY: u64 = 8 * 1024 * 1024;
const MAX_CONNECTIONS: usize = 64;
const MAX_INTERIM_RESPONSES: usize = 4;
const HEAD_TIMEOUT: Duration = Duration::from_secs(15);
const RESOLVE_TIMEOUT: Duration = Duration::from_secs(5);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const USER: &str = "qdlp";
/// `httpproxy` is what FFmpeg itself uses to open a tunnel through this gate.
const FFMPEG_PROTOCOLS: &str = "http,https,tls,tcp,crypto,httpproxy";
/// FFmpeg needs `tcp` underneath HTTP, so a raw socket given as the media address is stopped here.
/// A format without a single address of its own (separate video and audio) passes.
const WEB_MEDIA_ONLY: &str = "url~=?^(?i:https?)://";

type Pending<'a, T> = Pin<Box<dyn Future<Output = io::Result<T>> + Send + 'a>>;

/// How names are resolved and addresses dialled. Tests replace it; the app uses the system.
trait Route: Send + Sync + 'static {
    fn resolve<'a>(&'a self, host: &'a str, port: u16) -> Pending<'a, Vec<SocketAddr>>;
    fn connect(&self, address: SocketAddr) -> Pending<'_, TcpStream>;
}

struct SystemRoute;

impl Route for SystemRoute {
    fn resolve<'a>(&'a self, host: &'a str, port: u16) -> Pending<'a, Vec<SocketAddr>> {
        Box::pin(async move { Ok(tokio::net::lookup_host((host, port)).await?.collect()) })
    }
    fn connect(&self, address: SocketAddr) -> Pending<'_, TcpStream> {
        Box::pin(TcpStream::connect(address))
    }
}

/// The one private destination the user approved on the PC for this download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ApprovedDestination {
    host: String,
    port: u16,
}

impl ApprovedDestination {
    pub(crate) fn from_url(address: &str) -> Option<Self> {
        let address = url::Url::parse(address).ok()?;
        let port = address.port_or_known_default().filter(|port| *port != 0)?;
        Some(Self {
            host: normal_host(address.host_str()?),
            port,
        })
    }

    /// The address the user saw says by itself that it is this PC.
    fn names_this_pc(&self) -> bool {
        self.host == "localhost"
            || self.host.ends_with(".localhost")
            || self
                .host
                .parse::<std::net::IpAddr>()
                .is_ok_and(|address| address.to_canonical().is_loopback())
    }
}

struct Shared {
    expected: String,
    approved: Option<ApprovedDestination>,
    site: Option<ApprovedDestination>,
    route: Box<dyn Route>,
    refused: AtomicBool,
}

pub(crate) struct PhoneGate {
    url: String,
    token: String,
    shared: Arc<Shared>,
    accept: JoinHandle<()>,
}

impl PhoneGate {
    pub(crate) async fn start(approved: Option<ApprovedDestination>) -> io::Result<Self> {
        Self::start_with(approved, Box::new(SystemRoute)).await
    }

    #[cfg(windows)]
    pub(crate) async fn start_for_site(site: &url::Url) -> io::Result<Self> {
        let site = ApprovedDestination::from_url(site.as_str())
            .ok_or_else(|| io::Error::other("invalid_url"))?;
        Self::bind(None, Some(site), Box::new(SystemRoute)).await
    }

    async fn start_with(
        approved: Option<ApprovedDestination>,
        route: Box<dyn Route>,
    ) -> io::Result<Self> {
        Self::bind(approved, None, route).await
    }

    async fn bind(
        approved: Option<ApprovedDestination>,
        site: Option<ApprovedDestination>,
        route: Box<dyn Route>,
    ) -> io::Result<Self> {
        let mut secret = [0_u8; 24];
        ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut secret)
            .map_err(|_| io::Error::other("phone_gate_unavailable"))?;
        let token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(secret);
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).await?;
        let url = format!("http://{USER}:{token}@{}", listener.local_addr()?);
        let shared = Arc::new(Shared {
            expected: base64::engine::general_purpose::STANDARD.encode(format!("{USER}:{token}")),
            approved,
            site,
            route,
            refused: AtomicBool::new(false),
        });
        let accept = tokio::spawn(accept(listener, shared.clone()));
        Ok(Self {
            url,
            token,
            shared,
            accept,
        })
    }

    /// Proxy address with the credential of this download.
    pub(crate) fn proxy_url(&self) -> &str {
        &self.url
    }

    /// Sends the engine through this gate, refuses media addresses that are not web addresses, and
    /// limits what FFmpeg may open when it reads from the network itself: no files, UDP or
    /// streaming protocols that would not use the proxy.
    pub(crate) fn engine_arguments(&self) -> [String; 6] {
        [
            "--proxy".into(),
            self.url.clone(),
            "--match-filters".into(),
            WEB_MEDIA_ONLY.into(),
            "--downloader-args".into(),
            format!("ffmpeg_i:-protocol_whitelist {FFMPEG_PROTOCOLS}"),
        ]
    }

    /// True once the engine asked for a destination that is not allowed. The download must fail.
    pub(crate) fn refused(&self) -> bool {
        self.shared.refused.load(Ordering::SeqCst)
    }

    /// Removes the credential from engine output before it is kept or shown.
    pub(crate) fn redact(&self, text: &str) -> String {
        text.replace(&self.token, "***")
    }
}

impl Drop for PhoneGate {
    fn drop(&mut self) {
        // The accept task owns every connection task; aborting it closes them all.
        self.accept.abort();
    }
}

async fn accept(listener: TcpListener, shared: Arc<Shared>) {
    let slots = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    let mut connections = JoinSet::new();
    loop {
        tokio::select! {
            incoming = listener.accept() => match incoming {
                Ok((client, peer)) => {
                    if peer.ip().is_loopback()
                        && let Ok(slot) = slots.clone().try_acquire_owned()
                    {
                        let shared = shared.clone();
                        connections.spawn(async move {
                            let _slot = slot;
                            // A failed connection is the engine's error to report.
                            let _ = serve(client, &shared).await;
                        });
                    }
                }
                Err(_) => tokio::time::sleep(Duration::from_millis(50)).await,
            },
            Some(_) = connections.join_next(), if !connections.is_empty() => {}
        }
    }
}

#[derive(Debug)]
struct Head {
    method: String,
    target: String,
    version: String,
    headers: Vec<(String, Vec<u8>)>,
}

impl Head {
    fn values<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a [u8]> {
        self.headers
            .iter()
            .filter(move |(header, _)| header.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_slice())
    }
}

/// Reads up to the empty line. Returns the head without it and the bytes already read after it.
async fn read_head(
    stream: &mut (impl AsyncRead + Unpin),
    mut buffer: Vec<u8>,
    limit: usize,
) -> io::Result<(Vec<u8>, Vec<u8>)> {
    let mut chunk = [0_u8; 4096];
    loop {
        if let Some(end) = buffer.windows(4).position(|bytes| bytes == b"\r\n\r\n") {
            if end > limit {
                break;
            }
            let rest = buffer.split_off(end + 4);
            buffer.truncate(end);
            return Ok((buffer, rest));
        }
        if buffer.len() > limit {
            break;
        }
        let read = stream.read(&mut chunk).await?;
        if read == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        buffer.extend_from_slice(&chunk[..read]);
    }
    Err(io::Error::other("phone_gate_head_too_large"))
}

fn lines(head: &[u8]) -> Option<Vec<&[u8]>> {
    let mut lines = Vec::new();
    let mut rest = head;
    loop {
        let end = rest.windows(2).position(|bytes| bytes == b"\r\n");
        let line = &rest[..end.unwrap_or(rest.len())];
        // A bare CR, LF or NUL would let two readers split the request differently.
        if line.iter().any(|byte| matches!(byte, b'\r' | b'\n' | 0)) {
            return None;
        }
        lines.push(line);
        match end {
            Some(end) => rest = &rest[end + 2..],
            None => return Some(lines),
        }
    }
}

fn header(line: &[u8]) -> Option<(String, Vec<u8>)> {
    let colon = line.iter().position(|byte| *byte == b':')?;
    let name = &line[..colon];
    if name.is_empty()
        || !name
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(byte))
    {
        return None;
    }
    Some((
        String::from_utf8(name.to_vec()).ok()?,
        line[colon + 1..].trim_ascii().to_vec(),
    ))
}

fn parse_request(head: &[u8]) -> Option<Head> {
    let lines = lines(head)?;
    let first = std::str::from_utf8(lines.first()?).ok()?;
    if !first
        .bytes()
        .all(|byte| byte == b' ' || byte.is_ascii_graphic())
    {
        return None;
    }
    let mut parts = first.split(' ');
    let (method, target, version) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some()
        || method.is_empty()
        || !method.bytes().all(|byte| byte.is_ascii_uppercase())
        || target.is_empty()
        || !matches!(version, "HTTP/1.1" | "HTTP/1.0")
    {
        return None;
    }
    Some(Head {
        method: method.into(),
        target: target.into(),
        version: version.into(),
        headers: lines[1..]
            .iter()
            .map(|line| header(line))
            .collect::<Option<_>>()?,
    })
}

fn authorized(head: &Head, expected: &str) -> bool {
    let mut values = head.values("proxy-authorization");
    let (Some(value), None) = (values.next(), values.next()) else {
        return false;
    };
    let Some((scheme, credential)) = value.split_at_checked(6) else {
        return false;
    };
    scheme.eq_ignore_ascii_case(b"basic ")
        && same_secret(credential.trim_ascii(), expected.as_bytes())
}

fn same_secret(given: &[u8], expected: &[u8]) -> bool {
    given.len() == expected.len()
        && given
            .iter()
            .zip(expected)
            .fold(0_u8, |difference, (a, b)| difference | (a ^ b))
            == 0
}

fn normal_host(host: &str) -> String {
    host.trim_start_matches('[')
        .trim_end_matches(']')
        .trim_end_matches('.')
        .to_ascii_lowercase()
}

/// `host:port` or `[v6]:port`, nothing else.
fn authority(target: &str) -> Option<(String, u16)> {
    if target.contains(['/', '?', '#', '@', '\\', '%']) {
        return None;
    }
    let (host, port) = target.rsplit_once(':')?;
    if port.is_empty() || !port.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let port = port.parse().ok().filter(|port| *port != 0)?;
    let host = match host.strip_prefix('[') {
        Some(inner) => inner
            .strip_suffix(']')?
            .parse::<std::net::Ipv6Addr>()
            .ok()?
            .to_string(),
        None if host.contains([':', '[', ']']) => return None,
        None => normal_host(host),
    };
    (!host.is_empty()).then_some((host, port))
}

async fn answer(client: &mut TcpStream, status: &str) -> io::Result<()> {
    let challenge = if status.starts_with("407") {
        "Proxy-Authenticate: Basic realm=\"QuietDLP\"\r\n"
    } else {
        ""
    };
    let response =
        format!("HTTP/1.1 {status}\r\n{challenge}Content-Length: 0\r\nConnection: close\r\n\r\n");
    client.write_all(response.as_bytes()).await?;
    client.shutdown().await
}

/// Resolves, checks every answer and dials one of the checked addresses.
/// The error is the status line to send back.
async fn dial(shared: &Shared, host: &str, port: u16) -> Result<TcpStream, &'static str> {
    const UNREACHABLE: &str = "502 Bad Gateway";
    let mut addresses = tokio::time::timeout(RESOLVE_TIMEOUT, shared.route.resolve(host, port))
        .await
        .map_err(|_| UNREACHABLE)?
        .map_err(|_| UNREACHABLE)?;
    // Name filters answer a blocked domain with the unspecified address. It is never dialled, so
    // the engine only sees an unreachable host and can carry on without that optional request.
    addresses.retain(|address| !address.ip().to_canonical().is_unspecified());
    let approved = shared
        .approved
        .as_ref()
        .filter(|approved| approved.port == port && approved.host == host);
    let allowed = match approved {
        // Approval opens the local network, not this PC through a name that merely resolves here.
        Some(approved) => addresses.iter().all(|address| {
            let address = address.ip().to_canonical();
            !address.is_multicast() && (!address.is_loopback() || approved.names_this_pc())
        }),
        None => !matches!(
            crate::network::public_socket_addresses(addresses.iter().copied()),
            Err(crate::network::PublicRouteError::Private)
        ),
    };
    if !allowed {
        shared.refused.store(true, Ordering::SeqCst);
        return Err("403 Forbidden");
    }
    if addresses.is_empty() {
        return Err(UNREACHABLE);
    }
    let attempt = async {
        for address in addresses {
            if let Ok(stream) = shared.route.connect(address).await {
                return Some(stream);
            }
        }
        None
    };
    tokio::time::timeout(CONNECT_TIMEOUT, attempt)
        .await
        .ok()
        .flatten()
        .ok_or(UNREACHABLE)
}

async fn serve(mut client: TcpStream, shared: &Shared) -> io::Result<()> {
    let (head, early) = tokio::time::timeout(
        HEAD_TIMEOUT,
        read_head(&mut client, Vec::new(), MAX_REQUEST_HEAD),
    )
    .await
    .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))??;
    let Some(head) = parse_request(&head) else {
        return answer(&mut client, "400 Bad Request").await;
    };
    if !authorized(&head, &shared.expected) {
        return answer(&mut client, "407 Proxy Authentication Required").await;
    }
    if head.method == "CONNECT" {
        tunnel(client, shared, &head, &early).await
    } else if shared.site.is_some() {
        shared.refused.store(true, Ordering::SeqCst);
        answer(&mut client, "403 Forbidden").await
    } else {
        forward(client, shared, &head, early).await
    }
}

async fn tunnel(
    mut client: TcpStream,
    shared: &Shared,
    head: &Head,
    early: &[u8],
) -> io::Result<()> {
    let Some((host, port)) = authority(&head.target) else {
        return answer(&mut client, "400 Bad Request").await;
    };
    if shared
        .site
        .as_ref()
        .is_some_and(|site| site.host != host || site.port != port)
    {
        shared.refused.store(true, Ordering::SeqCst);
        return answer(&mut client, "403 Forbidden").await;
    }
    let mut server = match dial(shared, &host, port).await {
        Ok(server) => server,
        Err(status) => return answer(&mut client, status).await,
    };
    client
        .write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
        .await?;
    server.write_all(early).await?;
    tokio::io::copy_bidirectional(&mut client, &mut server).await?;
    Ok(())
}

/// Headers that describe one hop, plus the ones this proxy writes itself.
fn hop_header(name: &str, listed: &[String]) -> bool {
    let name = name.to_ascii_lowercase();
    name.starts_with("proxy-")
        || matches!(
            name.as_str(),
            "connection" | "keep-alive" | "te" | "trailer" | "upgrade"
        )
        || listed.contains(&name)
}

fn connection_options<'a>(values: impl Iterator<Item = &'a [u8]>) -> Vec<String> {
    values
        .flat_map(|value| value.split(|byte| *byte == b','))
        .map(|option| String::from_utf8_lossy(option.trim_ascii()).to_ascii_lowercase())
        .collect()
}

/// The declared body length. Chunked or ambiguous framing is not forwarded.
fn body_length(head: &Head) -> Option<u64> {
    if head.values("transfer-encoding").next().is_some() {
        return None;
    }
    let mut values = head.values("content-length");
    let length = match values.next() {
        None => 0,
        Some(value) if !value.is_empty() && value.iter().all(u8::is_ascii_digit) => {
            std::str::from_utf8(value).ok()?.parse().ok()?
        }
        Some(_) => return None,
    };
    (values.next().is_none() && length <= MAX_REQUEST_BODY).then_some(length)
}

async fn forward(
    mut client: TcpStream,
    shared: &Shared,
    head: &Head,
    early: Vec<u8>,
) -> io::Result<()> {
    let target = url::Url::parse(&head.target)
        .ok()
        .filter(|address| address.scheme() == "http")
        .filter(|address| address.username().is_empty() && address.password().is_none());
    let (Some(target), Some(length)) = (target, body_length(head)) else {
        return answer(&mut client, "400 Bad Request").await;
    };
    let (Some(host), Some(port)) = (
        target.host_str().map(str::to_owned),
        target.port_or_known_default().filter(|port| *port != 0),
    ) else {
        return answer(&mut client, "400 Bad Request").await;
    };
    let mut server = match dial(shared, &normal_host(&host), port).await {
        Ok(server) => server,
        Err(status) => return answer(&mut client, status).await,
    };

    // The request line and Host come from the same parsed address that was checked and dialled.
    let path = &target[url::Position::BeforePath..url::Position::AfterQuery];
    let host = match target.port() {
        Some(port) => format!("{host}:{port}"),
        None => host,
    };
    let mut request = format!(
        "{} {path} {}\r\nHost: {host}\r\n",
        head.method, head.version
    )
    .into_bytes();
    let listed = connection_options(head.values("connection"));
    for (name, value) in &head.headers {
        if hop_header(name, &listed)
            || ["host", "content-length", "expect"]
                .iter()
                .any(|own| name.eq_ignore_ascii_case(own))
        {
            continue;
        }
        request.extend_from_slice(name.as_bytes());
        request.extend_from_slice(b": ");
        request.extend_from_slice(value);
        request.extend_from_slice(b"\r\n");
    }
    if head.values("content-length").next().is_some() {
        request.extend_from_slice(format!("Content-Length: {length}\r\n").as_bytes());
    }
    request.extend_from_slice(b"Connection: close\r\n\r\n");
    server.write_all(&request).await?;

    // Exactly the declared body goes on; anything after it would be a second, unchecked request.
    let ready = early.len().min(length as usize);
    server.write_all(&early[..ready]).await?;
    let remaining = length - ready as u64;
    if tokio::io::copy(&mut (&mut client).take(remaining), &mut server).await? != remaining {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }

    let mut buffered = Vec::new();
    for _ in 0..=MAX_INTERIM_RESPONSES {
        let (head, rest) = read_head(&mut server, buffered, MAX_RESPONSE_HEAD).await?;
        let Some((response, interim)) = rewrite_response(&head) else {
            return answer(&mut client, "502 Bad Gateway").await;
        };
        client.write_all(&response).await?;
        buffered = rest;
        if !interim {
            client.write_all(&buffered).await?;
            tokio::io::copy(&mut server, &mut client).await?;
            return client.shutdown().await;
        }
    }
    Err(io::Error::other("phone_gate_too_many_interim_responses"))
}

/// Keeps the status and end-to-end headers and says the connection closes after this response.
fn rewrite_response(head: &[u8]) -> Option<(Vec<u8>, bool)> {
    let lines = lines(head)?;
    let status = *lines.first()?;
    let code = status
        .strip_prefix(b"HTTP/1.1 ")
        .or_else(|| status.strip_prefix(b"HTTP/1.0 "))?
        .get(..3)?;
    // No upgrade was forwarded, so a protocol switch is not something to relay.
    if !code.iter().all(u8::is_ascii_digit) || code == b"101" {
        return None;
    }
    let interim = code[0] == b'1';
    let headers: Vec<_> = lines[1..]
        .iter()
        .map(|line| header(line))
        .collect::<Option<_>>()?;
    let listed = connection_options(
        headers
            .iter()
            .filter(|(name, _)| name.eq_ignore_ascii_case("connection"))
            .map(|(_, value)| value.as_slice()),
    );
    let mut response = status.to_vec();
    response.extend_from_slice(b"\r\n");
    for (name, value) in &headers {
        if !hop_header(name, &listed) {
            response.extend_from_slice(name.as_bytes());
            response.extend_from_slice(b": ");
            response.extend_from_slice(value);
            response.extend_from_slice(b"\r\n");
        }
    }
    if !interim {
        response.extend_from_slice(b"Connection: close\r\n");
    }
    response.extend_from_slice(b"\r\n");
    Some((response, interim))
}

#[cfg(test)]
#[path = "phone_gate_tests.rs"]
mod tests;

#[cfg(all(test, windows))]
pub(crate) use tests::site_gate_to_fixture;
