//! Authentication for the opt-in phone receiver. Socket and queue setup are separate.

#[cfg(test)]
mod auth_tests;
mod delivery;
mod devices;
mod http;
mod identity;
mod listener;
mod pair_endpoint;
mod pairing;
mod reset;
pub(crate) use delivery::review_phone_url;
pub use delivery::{
    PendingPhoneLink, PhoneDelivery, ReviewReason, cancel_phone_jobs_for_reset,
    review_phone_destination,
};
pub use devices::PairedPhone;
pub use http::{PhoneResponse, PhoneRoute, VerifiedPhoneRequest};
pub use identity::PhoneIdentity;
pub use listener::PhoneListener;
pub use pair_endpoint::{PairReview, PhonePairEndpoint};
pub use pairing::{PairCandidate, PairCredentials, PairError, PhonePairing};
pub use reset::{
    PhoneArchiveError, PhoneArchiveManifest, archive_phone_state, phone_archive_manifest,
};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use qdlp_core::phone_link::{MAX_BODY_BYTES, signed_message, valid_uuid};
use ring::hmac;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, VecDeque},
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::net::TcpStream;
use tokio_rustls::{TlsAcceptor, server::TlsStream};

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PhoneNotice {
    ReviewChanged,
    Queued,
    Failed,
}

const MAX_DEVICES: usize = 5;
const MAX_REQUESTS_PER_MINUTE: usize = 30;
const MAX_CLOCK_SKEW_SECONDS: u64 = 120;
const RATE_WINDOW: Duration = Duration::from_secs(60);
const NONCE_LIFETIME: Duration = Duration::from_secs(600);
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);

pub fn certificate_pin(leaf_der: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(leaf_der))
}

/// Build the TLS adapter for an already selected socket and machine identity.
pub struct PhoneTls(TlsAcceptor);

impl PhoneTls {
    pub fn new(leaf_der: &[u8], key_pkcs8: &[u8]) -> io::Result<Self> {
        let config = rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .map_err(io::Error::other)?
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(leaf_der.to_vec())],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pkcs8.to_vec())),
        )
        .map_err(io::Error::other)?;
        Ok(Self(TlsAcceptor::from(Arc::new(config))))
    }

    pub async fn accept(&self, socket: TcpStream) -> io::Result<TlsStream<TcpStream>> {
        tokio::time::timeout(HANDSHAKE_TIMEOUT, self.0.accept(socket))
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "phone TLS handshake"))?
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum AuthError {
    BadSignature,
    DeviceRevoked,
    Replay,
    TooLarge,
    TooMany,
    DeviceAlreadyPaired,
    ReceiverBusy,
}

pub struct SignedHeaders<'a> {
    pub device_id: &'a str,
    pub timestamp: &'a str,
    pub nonce: &'a str,
    pub signature: &'a str,
}

struct Device {
    stored: devices::StoredPhone,
    key: hmac::Key,
    requests: VecDeque<Instant>,
    nonces: HashMap<[u8; 16], Instant>,
}

#[cfg_attr(test, derive(Default))]
pub struct PhoneAuth {
    devices: Mutex<HashMap<String, Device>>,
    store: Option<crate::storage::AtomicStore>,
    first_timestamp: AtomicU64,
}

impl PhoneAuth {
    fn mark_receiver_started(&self) -> io::Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?;
        self.first_timestamp.store(now.as_secs(), Ordering::Relaxed);
        Ok(())
    }

    pub fn verify(
        &self,
        headers: SignedHeaders<'_>,
        method: &str,
        path: &str,
        body: &[u8],
        unix_seconds: u64,
        received_at: Instant,
    ) -> Result<(), AuthError> {
        if body.len() > MAX_BODY_BYTES {
            return Err(AuthError::TooLarge);
        }
        if !valid_uuid(headers.device_id) {
            return Err(AuthError::BadSignature);
        }
        let timestamp = if headers.timestamp.len() <= 20
            && headers.timestamp.bytes().all(|byte| byte.is_ascii_digit())
        {
            headers.timestamp.parse::<u64>().ok()
        } else {
            None
        }
        .ok_or(AuthError::BadSignature)?;
        if timestamp < self.first_timestamp.load(Ordering::Relaxed)
            || timestamp.abs_diff(unix_seconds) > MAX_CLOCK_SKEW_SECONDS
        {
            return Err(AuthError::BadSignature);
        }
        let nonce = decode_field::<16>(headers.nonce, 22)?;
        let signature = decode_field::<32>(headers.signature, 43)?;
        let message = signed_message(method, path, headers.timestamp, headers.nonce, body);
        let mut devices = self.devices.lock().map_err(|_| AuthError::ReceiverBusy)?;
        let device = devices
            .get_mut(&headers.device_id.to_ascii_lowercase())
            .ok_or(AuthError::DeviceRevoked)?;
        hmac::verify(&device.key, message.as_bytes(), &signature)
            .map_err(|_| AuthError::BadSignature)?;
        device.admit(nonce, received_at)
    }
}

impl Device {
    fn admit(&mut self, nonce: [u8; 16], now: Instant) -> Result<(), AuthError> {
        self.nonces
            .retain(|_, seen| now.saturating_duration_since(*seen) < NONCE_LIFETIME);
        if self.nonces.contains_key(&nonce) {
            return Err(AuthError::Replay);
        }
        self.requests
            .retain(|request| now.saturating_duration_since(*request) < RATE_WINDOW);
        if self.requests.len() >= MAX_REQUESTS_PER_MINUTE {
            return Err(AuthError::TooMany);
        }
        self.requests.push_back(now);
        self.nonces.insert(nonce, now);
        Ok(())
    }
}

fn decode_field<const N: usize>(value: &str, encoded_length: usize) -> Result<[u8; N], AuthError> {
    if value.len() != encoded_length {
        return Err(AuthError::BadSignature);
    }
    let mut buffer = [0; N];
    match URL_SAFE_NO_PAD.decode_slice(value, &mut buffer) {
        Ok(length) if length == N => Ok(buffer),
        _ => Err(AuthError::BadSignature),
    }
}
