use qdlp_engine::gate::Gate;
use std::{
    future::Future,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Wake, Waker},
    time::Duration,
};
struct Wakes(AtomicUsize);
impl Wake for Wakes {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}
#[tokio::test]
async fn waiting_work_has_no_timer_wakeups_and_releases_on_permit_drop() {
    let gate = Gate::new(1);
    let held = gate.try_acquire().unwrap();
    let wakes = Arc::new(Wakes(AtomicUsize::new(0)));
    let waker = Waker::from(wakes.clone());
    let mut context = Context::from_waker(&waker);
    let mut waiting = Box::pin(gate.acquire());
    assert!(waiting.as_mut().poll(&mut context).is_pending());
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(wakes.0.load(Ordering::Relaxed), 0);
    drop(held);
    assert_eq!(wakes.0.load(Ordering::Relaxed), 1);
    let permit = match waiting.as_mut().poll(&mut context) {
        std::task::Poll::Ready(permit) => permit,
        _ => panic!("freed slot did not wake the worker"),
    };
    assert_eq!(gate.in_use(), 1);
    drop(permit);
    assert_eq!(gate.in_use(), 0);
}
#[tokio::test]
async fn cancelling_a_notified_waiter_passes_the_wakeup_to_another_worker() {
    let gate = Gate::new(1);
    let held = gate.try_acquire().unwrap();
    let mut context = Context::from_waker(Waker::noop());
    let mut first = Box::pin(gate.acquire());
    let mut second = Box::pin(gate.acquire());
    assert!(first.as_mut().poll(&mut context).is_pending());
    assert!(second.as_mut().poll(&mut context).is_pending());
    drop(held);
    drop(first);
    let permit = match second.as_mut().poll(&mut context) {
        std::task::Poll::Ready(permit) => permit,
        _ => panic!("cancelled waiter swallowed the released slot"),
    };
    drop(permit);
    assert_eq!(gate.in_use(), 0);
}
#[tokio::test]
async fn raising_a_limit_wakes_work_and_lowering_it_never_cancels_active_work() {
    let gate = Gate::new(1);
    let first = gate.try_acquire().unwrap();
    let mut context = Context::from_waker(Waker::noop());
    let mut waiting = Box::pin(gate.acquire());
    assert!(waiting.as_mut().poll(&mut context).is_pending());
    gate.set_limit(2);
    let second = match waiting.as_mut().poll(&mut context) {
        std::task::Poll::Ready(permit) => permit,
        _ => panic!("raising the limit did not release the waiting worker"),
    };
    gate.set_limit(1);
    assert_eq!(gate.in_use(), 2);
    let mut waiting = Box::pin(gate.acquire());
    assert!(waiting.as_mut().poll(&mut context).is_pending());
    drop(first);
    assert!(waiting.as_mut().poll(&mut context).is_pending());
    drop(second);
    assert!(waiting.as_mut().poll(&mut context).is_ready());
    assert_eq!(gate.in_use(), 0);
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn one_thousand_waiting_workers_complete_without_exceeding_the_limit() {
    let gate = Gate::new(3);
    let active = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let mut workers = tokio::task::JoinSet::new();
    for _ in 0..1000 {
        let gate = gate.clone();
        let active = active.clone();
        let peak = peak.clone();
        workers.spawn(async move {
            let _permit = gate.acquire().await;
            let count = active.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(count, Ordering::SeqCst);
            assert!(count <= 3);
            tokio::task::yield_now().await;
            active.fetch_sub(1, Ordering::SeqCst);
        });
    }
    tokio::time::timeout(Duration::from_secs(10), async {
        while let Some(result) = workers.join_next().await {
            result.unwrap();
        }
    })
    .await
    .unwrap();
    assert!((1..=3).contains(&peak.load(Ordering::SeqCst)));
    assert_eq!(active.load(Ordering::SeqCst), 0);
    assert_eq!(gate.in_use(), 0);
}
