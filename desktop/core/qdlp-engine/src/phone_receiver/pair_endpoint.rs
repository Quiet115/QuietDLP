use super::{
    AuthError, MAX_DEVICES, PairError, PhoneAuth, PhoneNotice, PhonePairing, PhoneResponse,
    pairing::CONFIRMATION_LIFETIME,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    net::IpAddr,
    sync::{Arc, Mutex},
    time::Instant,
};
use tokio::sync::{broadcast, oneshot};

#[derive(Clone, Serialize)]
pub struct PairReview {
    pub ticket: String,
    pub name: String,
    pub source: IpAddr,
}

struct Decision {
    approve: bool,
    ask_on_pc: bool,
}

struct Pending {
    review: PairReview,
    reply: oneshot::Sender<Decision>,
}

pub struct PhonePairEndpoint {
    auth: Arc<PhoneAuth>,
    gate: PhonePairing,
    pending: Mutex<Option<Pending>>,
    notices: Option<broadcast::Sender<PhoneNotice>>,
}

impl PhonePairEndpoint {
    pub fn new(auth: Arc<PhoneAuth>, notices: Option<broadcast::Sender<PhoneNotice>>) -> Self {
        Self {
            auth,
            gate: PhonePairing::default(),
            pending: Mutex::new(None),
            notices,
        }
    }

    pub fn issue(&self) -> Result<String, PairError> {
        self.gate.issue(Instant::now())
    }

    pub(super) fn has_offer(&self) -> bool {
        self.gate.has_offer(Instant::now())
    }

    pub fn pending(&self) -> Option<PairReview> {
        self.pending
            .lock()
            .ok()?
            .as_ref()
            .map(|pending| pending.review.clone())
    }

    pub fn decide(&self, ticket: &str, approve: bool, ask_on_pc: bool) -> bool {
        let Ok(mut pending) = self.pending.lock() else {
            return false;
        };
        if pending
            .as_ref()
            .is_some_and(|request| request.review.ticket == ticket)
        {
            return pending.take().is_some_and(|request| {
                request.reply.send(Decision { approve, ask_on_pc }).is_ok()
            });
        }
        false
    }

    pub(super) async fn request(&self, body: &[u8], peer: IpAddr) -> PhoneResponse {
        match self.handle(body, peer).await {
            Ok(response) => response,
            Err(error) => {
                let (status, code) = match error {
                    PairError::BadCode => (401, "bad_code"),
                    PairError::BadName => (400, "bad_request"),
                    PairError::TooMany => (429, "too_many"),
                    PairError::Denied => (403, "denied"),
                    PairError::Timeout => (408, "timeout"),
                    PairError::Busy => (503, "receiver_busy"),
                };
                PhoneResponse {
                    status,
                    body: json!({"error":code}),
                }
            }
        }
    }

    async fn handle(&self, body: &[u8], peer: IpAddr) -> Result<PhoneResponse, PairError> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Proposal {
            code: String,
            name: String,
        }
        let proposal: Proposal = serde_json::from_slice(body).map_err(|_| PairError::BadName)?;
        let phones = self.auth.paired_phones().map_err(|_| PairError::Busy)?;
        if phones.len() >= MAX_DEVICES {
            return Err(PairError::TooMany);
        }
        let candidate = self
            .gate
            .begin(&proposal.code, &proposal.name, Instant::now())?;
        let ticket = URL_SAFE_NO_PAD.encode(candidate.ticket());
        let (reply, decision) = oneshot::channel();
        *self.pending.lock().map_err(|_| PairError::Busy)? = Some(Pending {
            review: PairReview {
                ticket: ticket.clone(),
                name: candidate.name().into(),
                source: peer,
            },
            reply,
        });
        let _review = ReviewCleanup {
            endpoint: self,
            ticket,
        };
        self.notify();
        let decision = tokio::time::timeout(CONFIRMATION_LIFETIME, decision)
            .await
            .map_err(|_| PairError::Timeout)?
            .map_err(|_| PairError::Denied)?;
        let credentials = self
            .gate
            .finish(candidate, decision.approve, Instant::now())?;
        self.auth
            .pair_confirmed(&credentials, decision.ask_on_pc)
            .map_err(|error| {
                if error == AuthError::TooMany {
                    PairError::TooMany
                } else {
                    PairError::Busy
                }
            })?;
        Ok(PhoneResponse {
            status: 200,
            body: json!({
                "deviceId":credentials.device_id(),
                "key":URL_SAFE_NO_PAD.encode(credentials.key())
            }),
        })
    }

    fn notify(&self) {
        if let Some(sender) = &self.notices {
            let _ = sender.send(PhoneNotice::ReviewChanged);
        }
    }
}

struct ReviewCleanup<'a> {
    endpoint: &'a PhonePairEndpoint,
    ticket: String,
}

impl Drop for ReviewCleanup<'_> {
    fn drop(&mut self) {
        if let Ok(mut pending) = self.endpoint.pending.lock()
            && pending
                .as_ref()
                .is_some_and(|request| request.review.ticket == self.ticket)
        {
            pending.take();
        }
        self.endpoint.notify();
    }
}
