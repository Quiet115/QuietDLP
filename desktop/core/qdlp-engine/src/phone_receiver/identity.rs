use super::{PhoneTls, certificate_pin};
use crate::{secrets, storage::AtomicStore};
use rcgen::{
    CertificateParams, DistinguishedName, DnType, ExtendedKeyUsagePurpose, IsCa, KeyUsagePurpose,
    PublicKeyData, SanType, SerialNumber, SignatureAlgorithm, SigningKey, date_time_ymd,
};
use ring::{
    rand::{SecureRandom, SystemRandom},
    signature::{ECDSA_P256_SHA256_ASN1_SIGNING, EcdsaKeyPair, KeyPair},
};
use serde::{Deserialize, Serialize};
use std::{
    io,
    net::IpAddr,
    path::Path,
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

static IDENTITY_STORE_LOCK: Mutex<()> = Mutex::new(());
const ONE_DAY: Duration = Duration::from_secs(86_400);
const CERTIFICATE_LIFETIME: Duration = Duration::from_secs(20 * 365 * 86_400);

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct IdentityData {
    address: IpAddr,
    certificate: Vec<u8>,
    key: Vec<u8>,
}

pub struct PhoneIdentity(IdentityData);

impl PhoneIdentity {
    pub fn generate(address: IpAddr) -> io::Result<Self> {
        if address.is_unspecified() || address.is_multicast() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?;
        if now.as_secs() > date_time_ymd(4000, 1, 1).unix_timestamp() as u64 {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let epoch = date_time_ymd(1970, 1, 1);
        let random = SystemRandom::new();
        let algorithm = &ECDSA_P256_SHA256_ASN1_SIGNING;
        let key_error = || io::Error::other("phone certificate key generation failed");
        let key = EcdsaKeyPair::generate_pkcs8(algorithm, &random).map_err(|_| key_error())?;
        let signing = RingPhoneKey(
            EcdsaKeyPair::from_pkcs8(algorithm, key.as_ref(), &random).map_err(|_| key_error())?,
        );
        let mut serial = [0; 16];
        random.fill(&mut serial).map_err(|_| key_error())?;
        // Keep the serial positive, nonzero, and independent of the key.
        serial[0] = serial[0] & 0x7f | 0x01;
        let mut params = CertificateParams::default();
        params.serial_number = Some(SerialNumber::from_slice(&serial));
        params.subject_alt_names = vec![SanType::IpAddress(address)];
        params.distinguished_name = DistinguishedName::new();
        params
            .distinguished_name
            .push(DnType::CommonName, "QuietDLP Phone Receiver");
        params.not_before = epoch + now.saturating_sub(ONE_DAY);
        params.not_after = epoch + now + CERTIFICATE_LIFETIME;
        params.is_ca = IsCa::ExplicitNoCa;
        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        let certificate = params.self_signed(&signing).map_err(io::Error::other)?;
        let identity = Self(IdentityData {
            address,
            certificate: certificate.der().to_vec(),
            key: key.as_ref().to_vec(),
        });
        identity.tls()?;
        Ok(identity)
    }

    pub fn open(root: &Path, address: IpAddr) -> io::Result<Self> {
        let _lock = IDENTITY_STORE_LOCK
            .lock()
            .map_err(|_| io::Error::other("phone identity store busy"))?;
        let store = AtomicStore::new(root, "phone_identity")?;
        if let Some(loaded) = store.load::<Vec<u8>>()? {
            if loaded.recovered {
                return Err(io::Error::other("phone identity needs review"));
            }
            let bytes = secrets::unprotect(&loaded.value)?;
            let identity: IdentityData =
                serde_json::from_slice(&bytes).map_err(io::Error::other)?;
            if identity.address != address {
                return Err(io::ErrorKind::AddrNotAvailable.into());
            }
            let identity = Self(identity);
            identity.tls()?;
            return Ok(identity);
        }
        let identity = Self::generate(address)?;
        let bytes = serde_json::to_vec(&identity.0).map_err(io::Error::other)?;
        let encrypted = secrets::protect(&bytes)?;
        store.save(&encrypted)?;
        Ok(identity)
    }

    pub fn certificate_der(&self) -> &[u8] {
        &self.0.certificate
    }

    pub fn pin(&self) -> String {
        certificate_pin(self.certificate_der())
    }

    pub fn tls(&self) -> io::Result<PhoneTls> {
        PhoneTls::new(&self.0.certificate, &self.0.key)
    }
}

struct RingPhoneKey(EcdsaKeyPair);

impl PublicKeyData for RingPhoneKey {
    fn der_bytes(&self) -> &[u8] {
        self.0.public_key().as_ref()
    }

    fn algorithm(&self) -> &'static SignatureAlgorithm {
        &rcgen::PKCS_ECDSA_P256_SHA256
    }
}

impl SigningKey for RingPhoneKey {
    fn sign(&self, message: &[u8]) -> Result<Vec<u8>, rcgen::Error> {
        self.0
            .sign(&SystemRandom::new(), message)
            .map(|signature| signature.as_ref().to_vec())
            .map_err(|_| rcgen::Error::RemoteKeyError)
    }
}
