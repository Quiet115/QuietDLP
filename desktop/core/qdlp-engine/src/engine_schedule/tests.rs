use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::Notify;

impl CandidateVersion for &'static str {
    fn version(&self) -> &str {
        self
    }
}

fn policy(network: NetworkState) -> UpdatePolicy {
    UpdatePolicy {
        enabled: true,
        network,
        avoid_metered: true,
    }
}

async fn wait_status(
    status: &mut watch::Receiver<UpdateStatus>,
    predicate: impl Fn(&UpdateStatus) -> bool,
) {
    tokio::time::timeout(Duration::from_secs(5), status.wait_for(predicate))
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn unknown_and_metered_connections_wait_and_a_disabled_check_cancels_the_request() {
    let (policy_tx, policy_rx) = watch::channel(policy(NetworkState::Unknown));
    let (stop, stop_rx) = watch::channel(false);
    let (status_tx, mut status) = watch::channel(UpdateStatus::Waiting);
    let attempts = Arc::new(AtomicUsize::new(0));
    let worker = tokio::spawn(run(
        policy_rx,
        stop_rx,
        status_tx,
        DAILY,
        DEFERRED,
        {
            let attempts = attempts.clone();
            move || {
                attempts.fetch_add(1, Ordering::Relaxed);
                std::future::pending::<io::Result<Option<&'static str>>>()
            }
        },
        |_| async { panic!("nothing was downloaded") },
    ));
    wait_status(&mut status, |s| {
        *s == UpdateStatus::WaitingForNetwork("network_status_unknown")
    })
    .await;
    policy_tx.send_replace(policy(NetworkState::Metered));
    wait_status(&mut status, |s| {
        *s == UpdateStatus::WaitingForNetwork("waiting_unmetered")
    })
    .await;
    assert_eq!(attempts.load(Ordering::Relaxed), 0);
    policy_tx.send_replace(UpdatePolicy {
        avoid_metered: false,
        ..policy(NetworkState::Metered)
    });
    wait_status(&mut status, |s| *s == UpdateStatus::Checking).await;
    assert_eq!(attempts.load(Ordering::Relaxed), 1);
    policy_tx.send_replace(UpdatePolicy {
        enabled: false,
        ..policy(NetworkState::Unmetered)
    });
    wait_status(&mut status, |s| *s == UpdateStatus::Disabled).await;
    stop.send_replace(true);
    worker.await.unwrap();
}

#[tokio::test]
async fn a_busy_engine_retries_the_same_candidate_and_waits_a_full_interval_between_checks() {
    let (_policy, policy_rx) = watch::channel(policy(NetworkState::Unmetered));
    let (stop, stop_rx) = watch::channel(false);
    let (status_tx, mut status) = watch::channel(UpdateStatus::Waiting);
    let fetched = Arc::new(AtomicUsize::new(0));
    let installed = Arc::new(AtomicUsize::new(0));
    let worker = tokio::spawn(run(
        policy_rx,
        stop_rx,
        status_tx,
        DAILY,
        Duration::from_millis(20),
        {
            let fetched = fetched.clone();
            move || {
                fetched.fetch_add(1, Ordering::Relaxed);
                async { Ok(Some("2026.10.26")) }
            }
        },
        {
            let installed = installed.clone();
            move |version| {
                let attempt = installed.fetch_add(1, Ordering::Relaxed);
                async move {
                    assert_eq!(version, "2026.10.26");
                    if attempt == 0 {
                        Err(io::ErrorKind::WouldBlock.into())
                    } else {
                        Ok(())
                    }
                }
            }
        },
    ));
    wait_status(
        &mut status,
        |s| matches!(s, UpdateStatus::Updated(version) if version == "2026.10.26"),
    )
    .await;
    assert_eq!(fetched.load(Ordering::Relaxed), 1);
    assert_eq!(installed.load(Ordering::Relaxed), 2);
    stop.send_replace(true);
    worker.await.unwrap();
}

#[tokio::test]
async fn shutdown_waits_for_an_activation_already_in_progress() {
    let (_policy, policy_rx) = watch::channel(policy(NetworkState::Unmetered));
    let (stop, stop_rx) = watch::channel(false);
    let (status_tx, mut status) = watch::channel(UpdateStatus::Waiting);
    let release = Arc::new(Notify::new());
    let worker = tokio::spawn(run(
        policy_rx,
        stop_rx,
        status_tx,
        DAILY,
        DEFERRED,
        || async { Ok(Some("2026.10.26")) },
        {
            let release = release.clone();
            move |_| {
                let release = release.clone();
                async move {
                    release.notified().await;
                    Ok(())
                }
            }
        },
    ));
    wait_status(&mut status, |s| *s == UpdateStatus::Installing).await;
    stop.send_replace(true);
    tokio::task::yield_now().await;
    assert!(!worker.is_finished());
    release.notify_one();
    tokio::time::timeout(Duration::from_secs(5), worker)
        .await
        .unwrap()
        .unwrap();
}
