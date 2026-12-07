//! One controller for followed-page work, separate from UI and platform monitoring.
use crate::{following::FollowStore, probe::ProbeService, queue::Queue};
use qdlp_core::{connectivity::NetworkState, settings::Settings};
use std::{
    collections::BTreeMap,
    io,
    sync::{Arc, Mutex},
};
#[derive(Debug)]
pub struct FollowFailure {
    pub page_id: String,
    pub key: &'static str,
}
#[derive(Debug, Default)]
pub struct TickReport {
    pub checked: usize,
    pub accepted: usize,
    pub blocked: Option<&'static str>,
    pub failures: Vec<FollowFailure>,
}
pub struct FollowScheduler {
    store: Arc<FollowStore>,
    probes: ProbeService,
    queue: Queue,
    checking: qdlp_core::gate::Gate,
    reports: tokio::sync::watch::Sender<Arc<TickReport>>,
    blocked_deliveries: Mutex<BTreeMap<String, i64>>,
}
impl FollowScheduler {
    pub fn new(store: Arc<FollowStore>, probes: ProbeService, queue: Queue) -> Self {
        Self {
            store,
            probes,
            queue,
            checking: qdlp_core::gate::Gate::new(1),
            reports: tokio::sync::watch::channel(Arc::new(TickReport::default())).0,
            blocked_deliveries: Mutex::default(),
        }
    }
    pub fn subscribe_reports(&self) -> tokio::sync::watch::Receiver<Arc<TickReport>> {
        self.reports.subscribe()
    }
    pub async fn tick(
        &self,
        now: i64,
        settings: &Settings,
        network: NetworkState,
    ) -> io::Result<TickReport> {
        let _permit = self
            .checking
            .try_acquire()
            .ok_or_else(|| io::Error::other("follow_scheduler_busy"))?;
        if now < 0 {
            return Err(io::Error::other("follow_clock_invalid"));
        }
        let mut report = TickReport {
            blocked: network.waiting_key(settings.values()["win_metered"] == true),
            ..Default::default()
        };
        if report.blocked.is_some() {
            return Ok(report);
        }
        let mut pages = self.store.snapshot()?;
        {
            let automatic: BTreeMap<_, _> = pages
                .iter()
                .filter(|page| page.page.auto && !page.page.pending.is_empty())
                .map(|page| (page.page.id.as_str(), page.page.last_check))
                .collect();
            self.blocked_deliveries
                .lock()
                .map_err(|_| io::Error::other("follow_lock_failed"))?
                .retain(|id, checked| automatic.get(id.as_str()) == Some(checked));
        }
        pages.sort_by_key(|p| p.page.last_check);
        let proxy = settings.proxy();
        for page in pages {
            if page.needs_baseline {
                continue;
            }
            let id = &page.page.id;
            if let Err(error) = self.store.get(id) {
                if missing_page(&error) {
                    continue;
                }
                return Err(error);
            }
            if page.page.is_due(now) {
                report.checked += 1;
                if let Err(error) = self
                    .store
                    .check_with_probe(id, now, &self.probes, proxy.as_deref())
                    .await
                {
                    if missing_page(&error) {
                        continue;
                    }
                    report.failures.push(FollowFailure {
                        page_id: id.clone(),
                        key: crate::following::probe_failure_key(&error),
                    });
                }
            }
            let current = match self.store.get(id) {
                Ok(current) => current,
                Err(error) if missing_page(&error) => continue,
                Err(error) => return Err(error),
            };
            if current.page.auto && !current.page.pending.is_empty() {
                if self.delivery_waits_for_check(id, current.page.last_check)? {
                    continue;
                }
                let selection = match self.store.automatic_urls(id) {
                    Ok(selection) if selection.is_empty() => continue,
                    Ok(selection) => selection,
                    Err(error) if missing_page(&error) => continue,
                    Err(error) => return Err(error),
                };
                match self
                    .store
                    .deliver_with_probe(
                        id,
                        Some(&selection),
                        &self.queue,
                        settings,
                        false,
                        &self.probes,
                    )
                    .await
                {
                    Ok(delivery) => {
                        report.accepted += delivery.accepted_count;
                        if delivery.acknowledgment_pending {
                            report.failures.push(FollowFailure {
                                page_id: id.clone(),
                                key: "follow_ack_pending",
                            });
                        }
                        if let Some(key) = delivery.queue_warning {
                            report.failures.push(FollowFailure {
                                page_id: id.clone(),
                                key,
                            });
                        }
                        if let Some(key) = delivery.deferred_photo_warning {
                            self.defer_delivery(id, current.page.last_check)?;
                            report.failures.push(FollowFailure {
                                page_id: id.clone(),
                                key,
                            });
                        }
                    }
                    Err(error) if missing_page(&error) => {}
                    Err(error) => {
                        self.defer_delivery(id, current.page.last_check)?;
                        report.failures.push(FollowFailure {
                            page_id: id.clone(),
                            key: crate::following::probe_failure_key(&error),
                        });
                    }
                }
            }
        }
        Ok(report)
    }

    fn delivery_waits_for_check(&self, id: &str, last_check: i64) -> io::Result<bool> {
        Ok(self
            .blocked_deliveries
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?
            .get(id)
            == Some(&last_check))
    }

    fn defer_delivery(&self, id: &str, last_check: i64) -> io::Result<()> {
        self.blocked_deliveries
            .lock()
            .map_err(|_| io::Error::other("follow_lock_failed"))?
            .insert(id.to_owned(), last_check);
        Ok(())
    }
}

impl FollowScheduler {
    /// One idle timer for the controller. Policy/setting/store changes wake it immediately.
    pub async fn run(
        self,
        mut settings_rx: tokio::sync::watch::Receiver<Settings>,
        mut network_rx: tokio::sync::watch::Receiver<NetworkState>,
        mut stop_rx: tokio::sync::watch::Receiver<bool>,
    ) -> io::Result<()> {
        let mut changes = self.store.subscribe_changes();
        loop {
            if *stop_rx.borrow() {
                return Ok(());
            }
            let settings = settings_rx.borrow_and_update().clone();
            let network = *network_rx.borrow_and_update();
            let now = now_ms()?;
            tokio::select! {
                biased;
                _=stopped(&mut stop_rx)=>return Ok(()),
                changed=network_rx.changed()=>{changed.map_err(|_|io::Error::other("follow_network_unavailable"))?;continue;},
                changed=settings_rx.changed()=>{changed.map_err(|_|io::Error::other("follow_settings_unavailable"))?;continue;},
                result=self.tick(now,&settings,network)=>{self.reports.send_replace(Arc::new(result?));},
            }
            let delay = self.idle_delay(now_ms()?, &settings, network)?;
            let idle = async {
                if let Some(delay) = delay {
                    tokio::time::sleep(delay).await;
                } else {
                    std::future::pending::<()>().await;
                }
            };
            tokio::select! {
                _=stopped(&mut stop_rx)=>return Ok(()),
                changed=network_rx.changed()=>{changed.map_err(|_|io::Error::other("follow_network_unavailable"))?;},
                changed=settings_rx.changed()=>{changed.map_err(|_|io::Error::other("follow_settings_unavailable"))?;},
                changed=changes.changed()=>{changed.map_err(|_|io::Error::other("follow_store_unavailable"))?;},
                _=idle=>{},
            }
        }
    }
    fn idle_delay(
        &self,
        now: i64,
        settings: &Settings,
        network: NetworkState,
    ) -> io::Result<Option<std::time::Duration>> {
        if network
            .waiting_key(settings.values()["win_metered"] == true)
            .is_some()
        {
            return Ok(None);
        }
        let pages = self.store.snapshot()?;
        let mut delay = None;
        for page in pages.into_iter().filter(|page| !page.needs_baseline) {
            if page.page.auto
                && !page.page.pending.is_empty()
                && !self.delivery_waits_for_check(&page.page.id, page.page.last_check)?
                && self
                    .store
                    .automatic_urls(&page.page.id)
                    .is_ok_and(|urls| !urls.is_empty())
            {
                delay = Some(5_000);
                break;
            }
            let due = page
                .page
                .last_check
                .saturating_add(qdlp_core::follow::interval_ms(page.page.days));
            let next = due.saturating_sub(now).clamp(5_000, 60_000);
            delay = Some(delay.map_or(next, |previous: i64| previous.min(next)));
        }
        Ok(delay.map(|delay| std::time::Duration::from_millis(delay as u64)))
    }
}
fn missing_page(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound && error.to_string() == "follow_not_found"
}
fn now_ms() -> io::Result<i64> {
    i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| io::Error::other("follow_clock_invalid"))?
            .as_millis(),
    )
    .map_err(|_| io::Error::other("follow_clock_invalid"))
}
async fn stopped(receiver: &mut tokio::sync::watch::Receiver<bool>) {
    loop {
        let stop = *receiver.borrow_and_update();
        if stop || receiver.changed().await.is_err() {
            return;
        }
    }
}
