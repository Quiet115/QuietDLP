use super::{
    AuthError, PhoneAuth, PhonePairEndpoint, PhoneTls, SignedHeaders,
    pairing::CONFIRMATION_LIFETIME,
};
use http_body_util::{BodyExt, Full};
use hyper::{
    HeaderMap, Method, Request, Response, StatusCode,
    body::{Body, Bytes, Incoming},
    header::{CACHE_CONTROL, CONTENT_TYPE},
    server::conn::http1,
    service::service_fn,
};
use hyper_util::rt::{TokioIo, TokioTimer};
use qdlp_core::phone_link::{LinkRequest, MAX_BODY_BYTES, RequestError, valid_uuid};
use std::{
    convert::Infallible,
    future::Future,
    io,
    net::IpAddr,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::net::TcpStream;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const HEADER_TIMEOUT: Duration = Duration::from_secs(5);
const RESERVED_SLOT_TIMEOUT: Duration = Duration::from_secs(2);

pub enum PhoneRoute {
    Submit(LinkRequest),
    Status { id: String },
}

pub struct VerifiedPhoneRequest {
    pub device_id: String,
    pub route: PhoneRoute,
}

pub struct PhoneResponse {
    pub status: u16,
    pub body: serde_json::Value,
}

pub(super) async fn serve_phone_connection<F, Fut>(
    tls: &PhoneTls,
    socket: TcpStream,
    peer: IpAddr,
    auth: &PhoneAuth,
    pairing: Option<&PhonePairEndpoint>,
    pairing_only: bool,
    handler: F,
) -> io::Result<()>
where
    F: Fn(VerifiedPhoneRequest) -> Fut,
    Fut: Future<Output = PhoneResponse>,
{
    let header_timeout = if pairing_only {
        RESERVED_SLOT_TIMEOUT
    } else {
        HEADER_TIMEOUT
    };
    let body_timeout = if pairing_only {
        RESERVED_SLOT_TIMEOUT
    } else {
        REQUEST_TIMEOUT
    };
    let stream = if pairing_only {
        tokio::time::timeout(RESERVED_SLOT_TIMEOUT, tls.accept(socket))
            .await
            .map_err(io::Error::other)??
    } else {
        tls.accept(socket).await?
    };
    let service = service_fn(|request| async {
        let response = if request.method() == Method::POST && request.uri().path() == "/v1/pair" {
            match pairing {
                Some(endpoint) => pair_request(request, endpoint, peer, body_timeout).await,
                None => Failure::NotFound.response(),
            }
        } else if pairing_only {
            Failure::Auth(AuthError::ReceiverBusy).response()
        } else {
            let route = async {
                match parse_request(request, auth).await {
                    Ok(request) => handler(request).await,
                    Err(failure) => failure.response(),
                }
            };
            tokio::time::timeout(REQUEST_TIMEOUT, route)
                .await
                .unwrap_or_else(|_| Failure::Auth(AuthError::ReceiverBusy).response())
        };
        Ok::<_, Infallible>(response.encoded())
    });
    let mut http = http1::Builder::new();
    http.keep_alive(false)
        .max_headers(20)
        .max_buf_size(16 * 1024)
        .timer(TokioTimer::new())
        .header_read_timeout(header_timeout);
    let connection = http.serve_connection(TokioIo::new(stream), service);
    let lifetime =
        body_timeout + header_timeout + pairing.map_or(Duration::ZERO, |_| CONFIRMATION_LIFETIME);
    tokio::time::timeout(lifetime, connection)
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "phone request timeout"))?
        .map_err(io::Error::other)
}

async fn pair_request(
    request: Request<Incoming>,
    endpoint: &PhonePairEndpoint,
    peer: IpAddr,
    body_timeout: Duration,
) -> PhoneResponse {
    let (parts, body) = request.into_parts();
    if !valid_target(&parts.uri) {
        return Failure::BadRequest.response();
    }
    if let Err(error) = json_body(&parts.headers) {
        return error.response();
    }
    match tokio::time::timeout(body_timeout, read_body(body)).await {
        Ok(Ok(body)) => endpoint.request(&body, peer).await,
        Ok(Err(error)) => error.response(),
        Err(_) => Failure::Auth(AuthError::ReceiverBusy).response(),
    }
}

fn valid_target(uri: &hyper::Uri) -> bool {
    uri.query().is_none() && uri.scheme().is_none() && uri.authority().is_none()
}

fn json_body(headers: &HeaderMap) -> Result<(), Failure> {
    let media = single_header(headers, "content-type")?;
    if media
        .split(';')
        .next()
        .is_some_and(|kind| kind.trim().eq_ignore_ascii_case("application/json"))
    {
        Ok(())
    } else {
        Err(Failure::BadRequest)
    }
}

async fn parse_request(
    request: Request<Incoming>,
    auth: &PhoneAuth,
) -> Result<VerifiedPhoneRequest, Failure> {
    let (parts, body) = request.into_parts();
    let path = parts.uri.path();
    if !valid_target(&parts.uri) {
        return Err(Failure::BadRequest);
    }
    let status_id = match (&parts.method, path) {
        (&Method::POST, "/v1/links") => None,
        (&Method::GET, path) => Some(
            path.strip_prefix("/v1/links/")
                .filter(|id| valid_uuid(id))
                .ok_or(Failure::NotFound)?,
        ),
        _ => return Err(Failure::NotFound),
    };
    if status_id.is_none() {
        json_body(&parts.headers)?;
    }
    let header = |name| {
        single_header(&parts.headers, name).map_err(|_| Failure::Auth(AuthError::BadSignature))
    };
    let device_id = header("x-device")?;
    let headers = SignedHeaders {
        device_id,
        timestamp: header("x-timestamp")?,
        nonce: header("x-nonce")?,
        signature: header("x-signature")?,
    };
    let body = read_body(body).await?;
    if status_id.is_some() && !body.is_empty() {
        return Err(Failure::BadRequest);
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Failure::Auth(AuthError::ReceiverBusy))?;
    auth.verify(
        headers,
        parts.method.as_str(),
        path,
        &body,
        now.as_secs(),
        Instant::now(),
    )
    .map_err(Failure::Auth)?;
    let route = match status_id {
        Some(id) => PhoneRoute::Status {
            id: id.to_ascii_lowercase(),
        },
        None => PhoneRoute::Submit(LinkRequest::parse(&body).map_err(|error| match error {
            RequestError::BadRequest => Failure::BadRequest,
            RequestError::TooLarge => Failure::Auth(AuthError::TooLarge),
        })?),
    };
    Ok(VerifiedPhoneRequest {
        device_id: device_id.to_ascii_lowercase(),
        route,
    })
}

fn single_header<'a>(headers: &'a HeaderMap, name: &'static str) -> Result<&'a str, Failure> {
    let values = headers.get_all(name);
    let mut values = values.iter();
    let value = values.next().ok_or(Failure::BadRequest)?;
    if values.next().is_some() {
        return Err(Failure::BadRequest);
    }
    value.to_str().map_err(|_| Failure::BadRequest)
}

async fn read_body(mut input: Incoming) -> Result<Vec<u8>, Failure> {
    if input.size_hint().lower() > MAX_BODY_BYTES as u64 {
        return Err(Failure::Auth(AuthError::TooLarge));
    }
    let mut body = Vec::new();
    while let Some(frame) = input.frame().await {
        let chunk = frame
            .map_err(|_| Failure::BadRequest)?
            .into_data()
            .map_err(|_| Failure::BadRequest)?;
        if chunk.len() > MAX_BODY_BYTES - body.len() {
            return Err(Failure::Auth(AuthError::TooLarge));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

enum Failure {
    BadRequest,
    NotFound,
    Auth(AuthError),
}

impl Failure {
    fn response(self) -> PhoneResponse {
        let (status, code) = match self {
            Self::BadRequest => (400, "bad_request"),
            Self::NotFound => (404, "not_found"),
            Self::Auth(error) => match error {
                AuthError::BadSignature => (401, "bad_signature"),
                AuthError::DeviceRevoked => (401, "device_revoked"),
                AuthError::Replay => (409, "replay"),
                AuthError::TooLarge => (413, "too_large"),
                AuthError::TooMany => (429, "too_many"),
                AuthError::DeviceAlreadyPaired | AuthError::ReceiverBusy => (503, "receiver_busy"),
            },
        };
        PhoneResponse {
            status,
            body: serde_json::json!({ "error": code }),
        }
    }
}

impl PhoneResponse {
    fn encoded(self) -> Response<Full<Bytes>> {
        let (status, body) = match StatusCode::from_u16(self.status) {
            Ok(status) => (status, self.body),
            Err(_) => (
                StatusCode::SERVICE_UNAVAILABLE,
                serde_json::json!({"error":"receiver_busy"}),
            ),
        };
        let mut response = Response::new(Full::new(Bytes::from(body.to_string())));
        *response.status_mut() = status;
        response.headers_mut().insert(
            CONTENT_TYPE,
            hyper::header::HeaderValue::from_static("application/json"),
        );
        response.headers_mut().insert(
            CACHE_CONTROL,
            hyper::header::HeaderValue::from_static("no-store"),
        );
        response
    }
}
