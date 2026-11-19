//! One update loop. Policy changes cancel requests; a started commit is joined on exit.
use crate::{
    engine_update::{PreparedEngine, prepare_download_engine},
    engines::EngineManager,
};
use qdlp_core::connectivity::NetworkState;
use serde::Serialize;
use std::{future::Future, io, sync::Arc, time::Duration};
use tokio::{
    sync::watch,
    time::{Instant, sleep_until},
};

const DAILY: Duration = Duration::from_secs(24 * 60 * 60);
const DEFERRED: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UpdatePolicy {
    pub enabled: bool,
    pub network: NetworkState,
    pub avoid_metered: bool,
}
impl UpdatePolicy {
    fn permitted(self) -> bool {
        self.enabled && self.network.waiting_key(self.avoid_metered).is_none()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "phase", content = "detail", rename_all = "snake_case")]
pub enum UpdateStatus {
    Disabled,
    WaitingForNetwork(&'static str),
    Waiting,
    Checking,
    UpToDate,
    WaitingForEngine,
    Installing,
    Updated(String),
    Failed,
}

pub async fn run_download_engine_updates(
    manager: Arc<EngineManager>,
    bundled_version: String,
    policy: watch::Receiver<UpdatePolicy>,
    stop: watch::Receiver<bool>,
    status: watch::Sender<UpdateStatus>,
) {
    let selection = manager.clone();
    run(
        policy,
        stop,
        status,
        DAILY,
        DEFERRED,
        move || {
            let manager = selection.clone();
            let bundled_version = bundled_version.clone();
            async move {
                let current = tokio::task::spawn_blocking(move || manager.pointer())
                    .await
                    .map_err(io::Error::other)??;
                let selected = current.as_ref().map(|pointer| pointer.current.as_str());
                let current = selected
                    .filter(|version| qdlp_core::releases::newer(version, &bundled_version))
                    .unwrap_or(&bundled_version);
                prepare_download_engine(current)
                    .await
                    .map(|prepared| prepared.map(Arc::new))
            }
        },
        move |candidate: Arc<PreparedEngine>| {
            let manager = manager.clone();
            async move { candidate.install_shared(manager).await }
        },
    )
    .await;
}

// Keep the clock and remote operations injectable while using the same controller in production.
async fn run<C, Fetch, Install>(
    mut policy: watch::Receiver<UpdatePolicy>,
    mut stop: watch::Receiver<bool>,
    status: watch::Sender<UpdateStatus>,
    interval: Duration,
    deferred: Duration,
    mut fetch: impl FnMut() -> Fetch,
    mut install: impl FnMut(C) -> Install,
) where
    C: Clone + CandidateVersion,
    Fetch: Future<Output = io::Result<Option<C>>>,
    Install: Future<Output = io::Result<()>>,
{
    let mut due = Instant::now();
    let mut candidate: Option<C> = None;
    let mut was_enabled = policy.borrow().enabled;
    let mut settled = UpdateStatus::Waiting;
    loop {
        if *stop.borrow_and_update() {
            return;
        }
        let current = *policy.borrow_and_update();
        if current.enabled && !was_enabled {
            due = Instant::now()
        }
        was_enabled = current.enabled;
        if !current.enabled {
            candidate = None;
            status.send_replace(UpdateStatus::Disabled);
        } else if let Some(reason) = current.network.waiting_key(current.avoid_metered) {
            status.send_replace(UpdateStatus::WaitingForNetwork(reason));
        } else if Instant::now() >= due {
            if let Some(next) = candidate.take() {
                status.send_replace(UpdateStatus::Installing);
                match install(next.clone()).await {
                    Ok(()) => {
                        settled = UpdateStatus::Updated(next.version().to_owned());
                        due = Instant::now() + interval;
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                        candidate = Some(next);
                        settled = UpdateStatus::WaitingForEngine;
                        due = Instant::now() + deferred;
                    }
                    Err(_) => {
                        settled = UpdateStatus::Failed;
                        due = Instant::now() + interval;
                    }
                }
            } else {
                status.send_replace(UpdateStatus::Checking);
                let result = tokio::select! { biased;
                    _ = stopping(&mut stop) => return,
                    changed = incompatible_policy(&mut policy) => {
                        if !changed { return }
                        continue;
                    }
                    checked = fetch() => checked,
                };
                match result {
                    Ok(Some(next)) => {
                        candidate = Some(next);
                        continue;
                    }
                    Ok(None) => settled = UpdateStatus::UpToDate,
                    Err(_) => settled = UpdateStatus::Failed,
                }
                due = Instant::now() + interval;
            }
            continue;
        } else {
            status.send_replace(settled.clone());
        }
        tokio::select! { biased;
            _ = stopping(&mut stop) => return,
            changed = policy.changed() => if changed.is_err() { return },
            _ = sleep_until(due), if current.permitted() => {},
        }
    }
}

trait CandidateVersion {
    fn version(&self) -> &str;
}
impl CandidateVersion for Arc<PreparedEngine> {
    fn version(&self) -> &str {
        PreparedEngine::version(self)
    }
}

async fn stopping(stop: &mut watch::Receiver<bool>) {
    let _ = stop.wait_for(|stopped| *stopped).await;
}

async fn incompatible_policy(policy: &mut watch::Receiver<UpdatePolicy>) -> bool {
    policy.wait_for(|policy| !policy.permitted()).await.is_ok()
}

#[cfg(test)]
mod tests;
