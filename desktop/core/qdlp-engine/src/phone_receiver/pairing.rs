use qdlp_core::phone_link::strip_phone_name_controls;
use ring::{
    hmac,
    rand::{SecureRandom, SystemRandom},
};
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

const CODE_LIFETIME: Duration = Duration::from_secs(300);
pub(super) const CONFIRMATION_LIFETIME: Duration = Duration::from_secs(60);
const MAX_ATTEMPTS: u8 = 5;
const MAX_NAME_CHARACTERS: usize = 60;
const CODE_SPACE: u32 = 1_000_000;

#[derive(Debug, PartialEq, Eq)]
pub enum PairError {
    BadCode,
    BadName,
    TooMany,
    Denied,
    Timeout,
    Busy,
}

#[derive(Default)]
pub struct PhonePairing {
    stage: Mutex<Stage>,
}

#[derive(Default)]
enum Stage {
    #[default]
    Idle,
    Offered {
        key: [u8; 32],
        tag: hmac::Tag,
        deadline: Instant,
        attempts_left: u8,
    },
    Pending {
        ticket: [u8; 16],
        deadline: Instant,
    },
}

pub struct PairCandidate {
    ticket: [u8; 16],
    name: String,
}

impl PairCandidate {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub(super) fn ticket(&self) -> [u8; 16] {
        self.ticket
    }
}

pub struct PairCredentials {
    device_id: String,
    key: [u8; 32],
    name: String,
}

impl PairCredentials {
    pub fn device_id(&self) -> &str {
        &self.device_id
    }

    pub fn key(&self) -> &[u8; 32] {
        &self.key
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl PhonePairing {
    pub(super) fn has_offer(&self, now: Instant) -> bool {
        self.stage.lock().is_ok_and(|stage| {
            matches!(&*stage, Stage::Offered { deadline, attempts_left, .. } if now < *deadline && *attempts_left > 0)
        })
    }

    pub fn issue(&self, now: Instant) -> Result<String, PairError> {
        let mut stage = self.stage.lock().map_err(|_| PairError::Busy)?;
        if matches!(&*stage, Stage::Pending { deadline, .. } if now < *deadline) {
            return Err(PairError::Busy);
        }
        let code = loop {
            let draw = u32::from_le_bytes(random_bytes()?);
            // Drop the uneven tail so that every six-digit code is equally likely.
            if draw < u32::MAX - u32::MAX % CODE_SPACE {
                break format!("{:06}", draw % CODE_SPACE);
            }
        };
        let key = random_bytes()?;
        let tag = hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, &key), code.as_bytes());
        *stage = Stage::Offered {
            key,
            tag,
            deadline: now + CODE_LIFETIME,
            attempts_left: MAX_ATTEMPTS,
        };
        Ok(code)
    }

    /// Reserve the code before asking the user on the PC.
    pub fn begin(&self, code: &str, name: &str, now: Instant) -> Result<PairCandidate, PairError> {
        let mut stage = self.stage.lock().map_err(|_| PairError::Busy)?;
        let Stage::Offered {
            key,
            tag,
            deadline,
            attempts_left,
        } = &mut *stage
        else {
            return Err(PairError::BadCode);
        };
        if now >= *deadline {
            *stage = Stage::Idle;
            return Err(PairError::BadCode);
        }
        if *attempts_left == 0 {
            return Err(PairError::TooMany);
        }
        let key = hmac::Key::new(hmac::HMAC_SHA256, key);
        if code.len() != 6 || hmac::verify(&key, code.as_bytes(), tag.as_ref()).is_err() {
            *attempts_left -= 1;
            return Err(if *attempts_left == 0 {
                PairError::TooMany
            } else {
                PairError::BadCode
            });
        }
        let name = pair_name(name).ok_or(PairError::BadName)?;
        let ticket = random_bytes()?;
        *stage = Stage::Pending {
            ticket,
            deadline: now + CONFIRMATION_LIFETIME,
        };
        Ok(PairCandidate {
            ticket,
            name: name.into(),
        })
    }

    pub fn finish(
        &self,
        candidate: PairCandidate,
        approved: bool,
        now: Instant,
    ) -> Result<PairCredentials, PairError> {
        let mut stage = self.stage.lock().map_err(|_| PairError::Busy)?;
        let Stage::Pending { ticket, deadline } = &*stage else {
            return Err(PairError::Timeout);
        };
        if candidate.ticket != *ticket {
            return Err(PairError::Timeout);
        }
        let expired = now >= *deadline;
        *stage = Stage::Idle;
        if expired {
            return Err(PairError::Timeout);
        }
        if !approved {
            return Err(PairError::Denied);
        }
        Ok(PairCredentials {
            device_id: new_device_id()?,
            key: random_bytes()?,
            name: candidate.name,
        })
    }
}

fn pair_name(name: &str) -> Option<&str> {
    if strip_phone_name_controls(name) != name {
        return None;
    }
    stored_phone_name(name)
}

pub(super) fn stored_phone_name(name: &str) -> Option<&str> {
    let name = name.trim();
    (!name.is_empty()
        && name.chars().count() <= MAX_NAME_CHARACTERS
        && !name.chars().any(char::is_control))
    .then_some(name)
}

fn random_bytes<const N: usize>() -> Result<[u8; N], PairError> {
    let mut bytes = [0; N];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| PairError::Busy)?;
    Ok(bytes)
}

fn new_device_id() -> Result<String, PairError> {
    let mut bytes = random_bytes::<16>()?;
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let mut id = String::with_capacity(36);
    for (index, byte) in bytes.iter().enumerate() {
        use std::fmt::Write;
        if matches!(index, 4 | 6 | 8 | 10) {
            id.push('-');
        }
        write!(&mut id, "{byte:02x}").expect("writing to a String cannot fail");
    }
    Ok(id)
}
