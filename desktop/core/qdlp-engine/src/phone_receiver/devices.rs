use super::{
    AuthError, Device, MAX_DEVICES, PairCredentials, PhoneAuth, pairing::stored_phone_name,
};
use crate::{secrets, storage::AtomicStore};
use qdlp_core::phone_link::{strip_phone_name_controls, valid_uuid};
use ring::hmac;
use serde::{Deserialize, Serialize};
use std::{
    borrow::Cow,
    collections::HashMap,
    io,
    path::Path,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairedPhone {
    pub id: String,
    pub name: String,
    pub ask_on_pc: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paired_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_sent_link: Option<bool>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct StoredPhone {
    description: PairedPhone,
    secret: [u8; 32],
}

impl Device {
    fn from_record(stored: StoredPhone) -> Self {
        let key = hmac::Key::new(hmac::HMAC_SHA256, &stored.secret);
        Self {
            stored,
            key,
            requests: Default::default(),
            nonces: Default::default(),
        }
    }
}

impl PhoneAuth {
    pub fn open(root: &Path) -> io::Result<Self> {
        let store = AtomicStore::new(root, "phone_devices")?;
        let unavailable = || io::Error::other("phone devices need review");
        let mut devices = HashMap::new();
        if let Some(loaded) = store.load::<Vec<u8>>()? {
            // An older backup can describe a phone that has since been revoked.
            if loaded.recovered {
                return Err(unavailable());
            }
            let plain = secrets::unprotect(&loaded.value)?;
            let records: Vec<StoredPhone> =
                serde_json::from_slice(&plain).map_err(|_| unavailable())?;
            if records.len() > MAX_DEVICES {
                return Err(unavailable());
            }
            for record in records {
                let id = &record.description.id;
                if !valid_uuid(id)
                    || id.bytes().any(|byte| byte.is_ascii_uppercase())
                    || stored_phone_name(&record.description.name)
                        != Some(record.description.name.as_str())
                    || devices
                        .insert(id.clone(), Device::from_record(record))
                        .is_some()
                {
                    return Err(unavailable());
                }
            }
        }
        Ok(Self {
            devices: Mutex::new(devices),
            store: Some(store),
            first_timestamp: Default::default(),
        })
    }

    pub fn paired_phones(&self) -> Result<Vec<PairedPhone>, AuthError> {
        let devices = self.devices.lock().map_err(|_| AuthError::ReceiverBusy)?;
        let mut phones = devices
            .values()
            .map(|device| {
                let mut phone = device.stored.description.clone();
                if let Cow::Owned(cleaned) = strip_phone_name_controls(&phone.name) {
                    let cleaned = cleaned.trim();
                    phone.name = if cleaned.is_empty() {
                        phone.id.clone()
                    } else {
                        cleaned.to_owned()
                    };
                }
                phone
            })
            .collect::<Vec<_>>();
        phones.sort_unstable_by(|first, second| first.id.cmp(&second.id));
        Ok(phones)
    }

    pub fn ask_on_pc(&self, id: &str) -> Result<bool, AuthError> {
        let devices = self.devices.lock().map_err(|_| AuthError::ReceiverBusy)?;
        devices
            .get(id)
            .map(|device| device.stored.description.ask_on_pc)
            .ok_or(AuthError::DeviceRevoked)
    }

    pub fn pair_confirmed(
        &self,
        credentials: &PairCredentials,
        ask_on_pc: bool,
    ) -> Result<(), AuthError> {
        self.pair_record(StoredPhone {
            description: PairedPhone {
                id: credentials.device_id().into(),
                name: credentials.name().into(),
                ask_on_pc,
                paired_at: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .ok()
                    .map(|elapsed| elapsed.as_secs()),
                has_sent_link: Some(false),
            },
            secret: *credentials.key(),
        })
    }

    /// Register a key in the in-memory receiver used by isolated tests.
    #[cfg(test)]
    pub(super) fn pair(&self, id: &str, key: &[u8; 32]) -> Result<(), AuthError> {
        if self.store.is_some() {
            return Err(AuthError::BadSignature);
        }
        self.pair_record(StoredPhone {
            description: PairedPhone {
                id: id.to_ascii_lowercase(),
                name: "Test phone".into(),
                ask_on_pc: false,
                paired_at: None,
                has_sent_link: None,
            },
            secret: *key,
        })
    }

    fn pair_record(&self, record: StoredPhone) -> Result<(), AuthError> {
        let id = &record.description.id;
        if !valid_uuid(id) {
            return Err(AuthError::BadSignature);
        }
        let mut devices = self.devices.lock().map_err(|_| AuthError::ReceiverBusy)?;
        if devices.contains_key(id) {
            return Err(AuthError::DeviceAlreadyPaired);
        }
        if devices.len() >= MAX_DEVICES {
            return Err(AuthError::TooMany);
        }
        self.persist(
            devices
                .values()
                .map(|device| &device.stored)
                .chain([&record]),
        )?;
        devices.insert(id.clone(), Device::from_record(record));
        Ok(())
    }

    pub fn set_ask_on_pc(&self, id: &str, ask_on_pc: bool) -> Result<(), AuthError> {
        let id = id.to_ascii_lowercase();
        let mut devices = self.devices.lock().map_err(|_| AuthError::ReceiverBusy)?;
        let current = devices.get(&id).ok_or(AuthError::DeviceRevoked)?;
        if current.stored.description.ask_on_pc == ask_on_pc {
            return Ok(());
        }
        let mut next = current.stored.clone();
        next.description.ask_on_pc = ask_on_pc;
        self.persist(other_phones(&devices, &id).chain([&next]))?;
        devices.get_mut(&id).ok_or(AuthError::DeviceRevoked)?.stored = next;
        Ok(())
    }

    pub fn revoke(&self, id: &str) -> Result<(), AuthError> {
        let id = id.to_ascii_lowercase();
        let mut devices = self.devices.lock().map_err(|_| AuthError::ReceiverBusy)?;
        if devices.contains_key(&id) {
            self.persist(other_phones(&devices, &id))?;
            devices.remove(&id);
        }
        Ok(())
    }

    pub(super) fn record_first_link(&self, id: &str) -> Result<(), AuthError> {
        let id = id.to_ascii_lowercase();
        let mut devices = self.devices.lock().map_err(|_| AuthError::ReceiverBusy)?;
        let current = devices.get(&id).ok_or(AuthError::DeviceRevoked)?;
        if current.stored.description.has_sent_link == Some(true) {
            return Ok(());
        }
        let mut next = current.stored.clone();
        next.description.has_sent_link = Some(true);
        self.persist(other_phones(&devices, &id).chain([&next]))?;
        devices.get_mut(&id).ok_or(AuthError::DeviceRevoked)?.stored = next;
        Ok(())
    }

    fn persist<'a>(&self, records: impl Iterator<Item = &'a StoredPhone>) -> Result<(), AuthError> {
        let Some(store) = &self.store else {
            return Ok(());
        };
        let plain = serde_json::to_vec(&records.collect::<Vec<_>>())
            .map_err(|_| AuthError::ReceiverBusy)?;
        let encrypted = secrets::protect(&plain).map_err(|_| AuthError::ReceiverBusy)?;
        store.save(&encrypted).map_err(|_| AuthError::ReceiverBusy)
    }
}

fn other_phones<'a>(
    devices: &'a HashMap<String, Device>,
    excluded: &'a str,
) -> impl Iterator<Item = &'a StoredPhone> {
    devices
        .iter()
        .filter(move |(id, _)| id.as_str() != excluded)
        .map(|(_, device)| &device.stored)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEGACY: &str = "f397d649-c0fe-4419-839a-b43454777107";

    #[test]
    fn older_pairing_keeps_unknown_activity_until_the_first_link_is_recorded() {
        let value = serde_json::json!({
            "description":{"id":LEGACY,"name":"Legacy","ask_on_pc":false},
            "secret": vec![0_u8; 32]
        });
        let record: StoredPhone = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(record.description.paired_at, None);
        assert_eq!(record.description.has_sent_link, None);
        assert_eq!(serde_json::to_value(&record).unwrap(), value);
        let auth = PhoneAuth::default();
        auth.pair_record(record).unwrap();
        auth.record_first_link(LEGACY).unwrap();
        assert_eq!(auth.paired_phones().unwrap()[0].has_sent_link, Some(true));
        assert_eq!(auth.paired_phones().unwrap()[0].paired_at, None);
    }

    #[test]
    fn first_link_update_uses_current_mode_and_does_not_recreate_a_revoked_phone() {
        let auth = PhoneAuth::default();
        auth.pair(LEGACY, &[7; 32]).unwrap();
        let phone = auth.paired_phones().unwrap().pop().unwrap();
        auth.set_ask_on_pc(&phone.id, true).unwrap();
        auth.record_first_link(&phone.id).unwrap();
        assert!(auth.paired_phones().unwrap()[0].ask_on_pc);
        auth.revoke(&phone.id).unwrap();
        assert_eq!(
            auth.record_first_link(&phone.id),
            Err(AuthError::DeviceRevoked)
        );
        assert!(auth.paired_phones().unwrap().is_empty());
    }
}
