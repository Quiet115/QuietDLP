use super::{PhoneAuth, PhoneNotice, PhoneResponse, PhoneRoute, VerifiedPhoneRequest};
use crate::{
    network::{PublicRouteError, public_socket_addresses},
    queue::{PhoneJob, Queue, State},
    storage::AtomicStore,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use qdlp_core::{
    media::{Kind, Quality},
    options::DownloadOptions,
    phone_link::{DownloadKind, LinkRequest, valid_uuid},
    settings::Settings,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    io,
    net::SocketAddr,
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::sync::broadcast;

const MAX_PENDING: usize = 20;
const MAX_RECEIPTS_PER_PHONE: usize = 200;
const RECEIPT_RETENTION: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const RECEIPT_SWEEP_INTERVAL: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewReason {
    PrivateHost,
    Duplicate,
    AskOnPc,
}

#[derive(Serialize)]
pub struct PendingPhoneLink {
    pub device_id: String,
    pub id: String,
    pub url: String,
    pub reason: ReviewReason,
}

#[derive(Clone, Deserialize, Serialize)]
enum Delivery {
    Review(ReviewReason),
    Accepted {
        plan: Box<DownloadPlan>,
        initial_review: Option<ReviewReason>,
    },
    Canceled(ReviewReason),
}

#[derive(Clone, Deserialize, Serialize)]
struct DownloadPlan {
    quality: Quality,
    processing: DownloadOptions,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    device: String,
    link: LinkRequest,
    delivery: Delivery,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    finished_at: Option<u64>,
}

impl Receipt {
    fn job_id(&self) -> String {
        let mut digest = Sha256::new();
        digest.update(self.device.as_bytes());
        digest.update(self.link.id.as_bytes());
        format!("phone-{}", URL_SAFE_NO_PAD.encode(digest.finalize()))
    }

    fn belongs_to(&self, device: &str, id: &str) -> bool {
        self.device == device && self.link.id == id
    }
}

pub struct PhoneDelivery {
    receipts: Mutex<ReceiptBook>,
    store: AtomicStore,
    queue: Queue,
    auth: Arc<PhoneAuth>,
    notices: Option<broadcast::Sender<PhoneNotice>>,
}

struct ReceiptBook {
    entries: Vec<Receipt>,
    last_sweep: Instant,
}

impl PhoneDelivery {
    pub fn open(
        root: &Path,
        queue: Queue,
        auth: Arc<PhoneAuth>,
        notices: Option<broadcast::Sender<PhoneNotice>>,
    ) -> io::Result<Self> {
        let store = AtomicStore::new(root, "phone_links")?;
        let mut receipts = Vec::<Receipt>::new();
        if let Some(loaded) = store.load::<Vec<Receipt>>()? {
            if loaded.recovered {
                return Err(io::Error::other("phone receipts need review"));
            }
            receipts = loaded.value;
            let mut ids = HashSet::new();
            if receipts.iter().any(|receipt| {
                !valid_uuid(&receipt.device)
                    || !valid_uuid(&receipt.link.id)
                    || !ids.insert((&receipt.device, &receipt.link.id))
            }) {
                return Err(io::Error::other("invalid phone receipts"));
            }
        }
        sweep_finished(&mut receipts, &store, &queue, receipt_time())?;
        Ok(Self {
            receipts: Mutex::new(ReceiptBook {
                entries: receipts,
                last_sweep: Instant::now(),
            }),
            store,
            queue,
            auth,
            notices,
        })
    }

    fn sweep_if_due(&self, book: &mut ReceiptBook) -> io::Result<()> {
        if book.last_sweep.elapsed() >= RECEIPT_SWEEP_INTERVAL {
            sweep_finished(&mut book.entries, &self.store, &self.queue, receipt_time())?;
            book.last_sweep = Instant::now();
        }
        Ok(())
    }

    pub fn handle(
        &self,
        request: VerifiedPhoneRequest,
        settings: &Settings,
        review: Option<ReviewReason>,
    ) -> PhoneResponse {
        let result = match request.route {
            PhoneRoute::Submit(link) => self.submit(&request.device_id, link, settings, review),
            PhoneRoute::Status { id } => self.status(&request.device_id, &id),
        };
        result.unwrap_or_else(|error| error.response())
    }

    pub fn pending(&self) -> io::Result<Vec<PendingPhoneLink>> {
        let receipts = self
            .receipts
            .lock()
            .map_err(|_| io::Error::other("phone receipts unavailable"))?;
        Ok(receipts
            .entries
            .iter()
            .filter_map(|receipt| {
                let Delivery::Review(reason) = receipt.delivery else {
                    return None;
                };
                Some(PendingPhoneLink {
                    device_id: receipt.device.clone(),
                    id: receipt.link.id.clone(),
                    url: receipt.link.url.clone(),
                    reason,
                })
            })
            .collect())
    }

    pub async fn revoke_device(&self, device: &str) -> io::Result<()> {
        let jobs: Vec<_> = self
            .receipts
            .lock()
            .map_err(|_| io::Error::other("phone receipts unavailable"))?
            .entries
            .iter()
            .filter(|receipt| {
                receipt.device == device && matches!(receipt.delivery, Delivery::Accepted { .. })
            })
            .map(Receipt::job_id)
            .collect();
        for job in &jobs {
            cancel_active_job(&self.queue, job).await?;
        }
        let mut book = self
            .receipts
            .lock()
            .map_err(|_| io::Error::other("phone receipts unavailable"))?;
        let mut retained = book.entries.clone();
        retained.retain(|receipt| receipt.device != device);
        if retained.len() != book.entries.len() {
            self.store.save_without_stale_backup(&retained)?;
            book.entries = retained;
            self.notice(PhoneNotice::ReviewChanged);
        }
        Ok(())
    }

    pub async fn remove_revoked_devices(&self, active: &HashSet<String>) -> io::Result<()> {
        let revoked: HashSet<_> = self
            .receipts
            .lock()
            .map_err(|_| io::Error::other("phone receipts unavailable"))?
            .entries
            .iter()
            .filter(|receipt| !active.contains(&receipt.device))
            .map(|receipt| receipt.device.clone())
            .collect();
        for device in revoked {
            self.revoke_device(&device).await?;
        }
        Ok(())
    }

    pub fn confirm(
        &self,
        device: &str,
        id: &str,
        approved: bool,
        settings: &Settings,
    ) -> PhoneResponse {
        let result = self.revise(device, id, approved, settings);
        if result.is_ok() {
            self.notice(PhoneNotice::ReviewChanged);
        } else if approved {
            self.notice(PhoneNotice::Failed);
        }
        result.unwrap_or_else(|error| error.response())
    }

    fn revise(
        &self,
        device: &str,
        id: &str,
        approved: bool,
        settings: &Settings,
    ) -> Result<PhoneResponse, Failure> {
        let mut book = self.receipts.lock().map_err(|_| Failure::Unavailable)?;
        self.sweep_if_due(&mut book)?;
        let receipts = &mut book.entries;
        let index = receipts
            .iter()
            .position(|r| r.belongs_to(device, id))
            .ok_or(Failure::NotFound)?;
        let mut next = receipts.clone();
        let receipt = &mut next[index];
        if let Delivery::Review(reason) = receipt.delivery {
            receipt.delivery = if approved {
                Delivery::Accepted {
                    initial_review: Some(reason),
                    plan: Box::new(download_plan(settings, &receipt.link)),
                }
            } else {
                receipt.finished_at = Some(receipt_time());
                Delivery::Canceled(reason)
            };
            self.store.save(&next)?;
            *receipts = next;
        }
        self.submission_response(&receipts[index])
    }

    fn submit(
        &self,
        device: &str,
        link: LinkRequest,
        settings: &Settings,
        review: Option<ReviewReason>,
    ) -> Result<PhoneResponse, Failure> {
        let mut book = self.receipts.lock().map_err(|_| Failure::Unavailable)?;
        self.sweep_if_due(&mut book)?;
        let receipts = &mut book.entries;
        let existing = receipts.iter().find(|r| r.belongs_to(device, &link.id));
        if let Some(receipt) = existing {
            if !receipt.link.same_body(&link) {
                return Err(Failure::Conflict);
            }
            return self.submission_response(receipt);
        }
        let phone_receipts = receipts.iter().filter(|receipt| receipt.device == device);
        if phone_receipts.clone().take(MAX_RECEIPTS_PER_PHONE).count() == MAX_RECEIPTS_PER_PHONE {
            return Err(Failure::TooMany);
        }
        let mut pending = 0;
        for receipt in phone_receipts {
            match receipt.delivery {
                Delivery::Review(_) => pending += 1,
                Delivery::Accepted { .. } => {
                    let job = self.queue.phone_job(&receipt.job_id())?;
                    if !job.is_some_and(|job| {
                        matches!(job.state, State::Done | State::Canceled | State::Failed)
                    }) {
                        pending += 1;
                    }
                }
                Delivery::Canceled(_) => {}
            }
            if pending >= MAX_PENDING {
                return Err(Failure::TooMany);
            }
        }
        let plan = download_plan(settings, &link);
        let reason = if link.requires_local_confirmation()
            || review == Some(ReviewReason::PrivateHost)
        {
            Some(ReviewReason::PrivateHost)
        } else if self
            .queue
            .phone_link_duplicate(&link.url, plan.quality.kind)?
        {
            Some(ReviewReason::Duplicate)
        } else {
            review.or_else(|| (settings.values()["mode"] == "ask").then_some(ReviewReason::AskOnPc))
        };
        let receipt = Receipt {
            device: device.into(),
            link,
            finished_at: None,
            delivery: reason.map_or_else(
                || Delivery::Accepted {
                    plan: Box::new(plan),
                    initial_review: None,
                },
                Delivery::Review,
            ),
        };
        let mut next = receipts.clone();
        next.push(receipt);
        self.store.save(&next)?;
        *receipts = next;
        // Keep an accepted receipt usable when the optional device update fails.
        let _ = self.auth.record_first_link(device);
        let result = self.submission_response(receipts.last().ok_or(Failure::Unavailable)?);
        self.notice(match (&result, reason) {
            (Ok(_), Some(_)) => PhoneNotice::ReviewChanged,
            (Ok(_), None) => PhoneNotice::Queued,
            (Err(_), _) => PhoneNotice::Failed,
        });
        result
    }

    fn notice(&self, event: PhoneNotice) {
        if let Some(sender) = &self.notices {
            let _ = sender.send(event);
        }
    }

    fn submission_response(&self, receipt: &Receipt) -> Result<PhoneResponse, Failure> {
        let response = match &receipt.delivery {
            Delivery::Review(reason) => json!({
                "state":"needs_confirmation","jobId":null,"reason":reason
            }),
            Delivery::Canceled(_) => json!({"state":"cancelled","jobId":null,"reason":null}),
            Delivery::Accepted {
                plan,
                initial_review,
            } => {
                let id = receipt.job_id();
                if self.queue.phone_job(&id)?.is_none() {
                    self.queue.enqueue_phone_link(
                        &id,
                        &receipt.link.url,
                        plan.quality.clone(),
                        plan.processing.clone(),
                        *initial_review == Some(ReviewReason::PrivateHost),
                    )?;
                }
                json!({"state":"queued","jobId":id,"reason":null})
            }
        };
        Ok(PhoneResponse {
            status: 202,
            body: response,
        })
    }

    fn status(&self, device: &str, id: &str) -> Result<PhoneResponse, Failure> {
        let mut book = self.receipts.lock().map_err(|_| Failure::Unavailable)?;
        self.sweep_if_due(&mut book)?;
        let receipt = book
            .entries
            .iter()
            .find(|r| r.belongs_to(device, id))
            .ok_or(Failure::NotFound)?;
        let (state, progress, error, reason) = match receipt.delivery {
            Delivery::Review(reason) => ("needs_confirmation", None, None, Some(reason)),
            Delivery::Canceled(_) => ("cancelled", None, None, None),
            Delivery::Accepted { .. } => {
                let PhoneJob {
                    state,
                    progress,
                    error,
                } = self
                    .queue
                    .phone_job(&receipt.job_id())?
                    .unwrap_or(PhoneJob {
                        state: State::Queued,
                        progress: None,
                        error: None,
                    });
                let state = match state {
                    State::Queued | State::Paused => "queued",
                    State::Downloading | State::Processing => "running",
                    State::Canceled => "cancelled",
                    State::Done => "done",
                    State::Failed => "failed",
                };
                (state, progress, error, None)
            }
        };
        let title = receipt.link.title.as_deref().map(|title| {
            title
                .chars()
                .filter(|c| !c.is_control())
                .take(160)
                .collect::<String>()
        });
        Ok(PhoneResponse {
            status: 200,
            body: json!({"state":state,"progress":progress,"error":error,"reason":reason,"title":title}),
        })
    }
}

fn needs_cancellation(job: &PhoneJob) -> bool {
    matches!(
        job.state,
        State::Queued | State::Paused | State::Downloading | State::Processing
    ) || job.error == Some("history_save_failed")
}

pub async fn cancel_phone_jobs_for_reset(queue: &Queue) -> io::Result<()> {
    for id in queue.unsettled_phone_job_ids()? {
        cancel_active_job(queue, &id).await?;
    }
    Ok(())
}

async fn cancel_active_job(queue: &Queue, id: &str) -> io::Result<()> {
    let mut changes = queue.subscribe();
    if !queue
        .phone_job(id)?
        .as_ref()
        .is_some_and(needs_cancellation)
    {
        return Ok(());
    }
    if let Err(error) = queue.cancel(id).await
        && queue
            .phone_job(id)?
            .as_ref()
            .is_some_and(needs_cancellation)
    {
        return Err(error);
    }
    tokio::time::timeout(Duration::from_secs(5), async {
        while let Some(job) = queue.phone_job(id)?.filter(needs_cancellation) {
            if job.error == Some("history_save_failed") {
                return Err(io::Error::other("history_save_failed"));
            }
            if matches!(
                changes.recv().await,
                Err(broadcast::error::RecvError::Closed)
            ) {
                return Err(io::Error::other("queue unavailable"));
            }
        }
        Ok(())
    })
    .await
    .map_err(io::Error::other)?
}

fn sweep_finished(
    entries: &mut Vec<Receipt>,
    store: &AtomicStore,
    queue: &Queue,
    now: u64,
) -> io::Result<()> {
    if entries.is_empty() {
        return Ok(());
    }
    let finished_jobs = queue.finished_phone_jobs()?;
    let mut changed = false;
    let mut retained = entries.clone();
    retained.retain_mut(|receipt| {
        let expired = match receipt.delivery {
            Delivery::Review(_) => false,
            Delivery::Canceled(_) => {
                if receipt.finished_at.is_none() {
                    receipt.finished_at = Some(now);
                    changed = true;
                }
                now.saturating_sub(receipt.finished_at.unwrap_or(now))
                    >= RECEIPT_RETENTION.as_secs()
            }
            Delivery::Accepted { .. } => finished_jobs
                .get(&receipt.job_id())
                .is_some_and(|time| now.saturating_sub(*time) >= RECEIPT_RETENTION.as_secs()),
        };
        changed |= expired;
        !expired
    });
    if changed {
        store.save_without_stale_backup(&retained)?;
        *entries = retained;
    }
    Ok(())
}

fn receipt_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub async fn review_phone_destination(
    link: &LinkRequest,
    check_automatic_route: bool,
) -> Option<ReviewReason> {
    review_phone_url(&link.url, check_automatic_route).await
}

pub(crate) async fn review_phone_url(
    url: &str,
    check_automatic_route: bool,
) -> Option<ReviewReason> {
    if qdlp_core::input::is_local_web_url(url) {
        return Some(ReviewReason::PrivateHost);
    }
    let Ok(address) = url::Url::parse(url) else {
        return Some(ReviewReason::AskOnPc);
    };
    let Some(port) = address.port_or_known_default().filter(|port| *port != 0) else {
        return Some(ReviewReason::AskOnPc);
    };
    let result = match address.host() {
        Some(url::Host::Ipv4(ip)) => classify_addresses([SocketAddr::new(ip.into(), port)]),
        Some(url::Host::Ipv6(ip)) => classify_addresses([SocketAddr::new(ip.into(), port)]),
        Some(url::Host::Domain(host)) if check_automatic_route => {
            let lookup = tokio::net::lookup_host((host, port));
            match tokio::time::timeout(Duration::from_secs(2), lookup).await {
                Ok(Ok(addresses)) => classify_addresses(addresses),
                _ => Some(ReviewReason::AskOnPc),
            }
        }
        _ => Some(ReviewReason::AskOnPc),
    };
    result.or_else(|| (!check_automatic_route).then_some(ReviewReason::AskOnPc))
}

fn classify_addresses(addresses: impl IntoIterator<Item = SocketAddr>) -> Option<ReviewReason> {
    match public_socket_addresses(addresses) {
        Ok(_) => None,
        Err(PublicRouteError::Empty) => Some(ReviewReason::AskOnPc),
        Err(PublicRouteError::Private) => Some(ReviewReason::PrivateHost),
    }
}

fn download_plan(settings: &Settings, link: &LinkRequest) -> DownloadPlan {
    let mut quality = settings.quality_for_link(&link.url);
    quality.kind = match link.kind {
        DownloadKind::Auto if quality.kind != Kind::Photo => quality.kind,
        DownloadKind::Auto => Kind::Video,
        DownloadKind::Video => Kind::Video,
        DownloadKind::Audio => Kind::Audio,
    };
    let processing = settings.processing_for_link(&quality, None, &link.url);
    DownloadPlan {
        quality,
        processing,
    }
}

enum Failure {
    Conflict,
    NotFound,
    TooMany,
    Unavailable,
}

impl Failure {
    fn response(self) -> PhoneResponse {
        let (status, code) = match self {
            Self::Conflict => (409, "id_conflict"),
            Self::NotFound => (404, "not_found"),
            Self::TooMany => (429, "too_many"),
            Self::Unavailable => (503, "receiver_busy"),
        };
        PhoneResponse {
            status,
            body: json!({"error":code}),
        }
    }
}

impl From<io::Error> for Failure {
    fn from(_: io::Error) -> Self {
        Self::Unavailable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_resolved_address_must_be_public_for_automatic_delivery() {
        use std::net::IpAddr;
        let public = "93.184.216.34:443".parse().unwrap();
        assert!(classify_addresses([public]).is_none());
        for address in [
            "0.1.2.3",
            "100.64.1.2",
            "10.0.0.2",
            "255.255.255.255",
            "192.0.0.1",
            "192.0.2.9",
            "198.18.0.1",
            "198.51.100.9",
            "203.0.113.9",
            "240.0.0.1",
            "::ffff:127.0.0.1",
            "::ffff:100.64.1.2",
            "::127.0.0.1",
            "64:ff9b::7f00:1",
            "64:ff9b:1::100:0:0",
            "100::1",
            "100:0:0:1::1",
            "2001:2::1",
            "2001:db8::1",
            "2002:a00:1::1",
            "3fff:fff::1",
            "fd12::1",
            "fe80::1",
            "fec0::1",
        ] {
            assert!(
                matches!(
                    classify_addresses([
                        public,
                        SocketAddr::new(address.parse::<IpAddr>().unwrap(), 443)
                    ]),
                    Some(ReviewReason::PrivateHost)
                ),
                "address {address} requires review"
            );
        }
        assert!(matches!(
            classify_addresses([]),
            Some(ReviewReason::AskOnPc)
        ));
    }

    #[tokio::test]
    async fn explicit_review_covers_public_literals_without_resolving_names() {
        for (url, expected) in [
            ("https://93.184.216.34/test", ReviewReason::AskOnPc),
            ("https://example.invalid/test", ReviewReason::AskOnPc),
            ("https://100.64.1.2/test", ReviewReason::PrivateHost),
        ] {
            let body = json!({"v":1,"id":"07907bb4-ff20-4417-9e6b-000000000001","url":url});
            let link = LinkRequest::parse(&serde_json::to_vec(&body).unwrap()).unwrap();
            assert!(review_phone_destination(&link, false).await == Some(expected));
        }
    }
}
