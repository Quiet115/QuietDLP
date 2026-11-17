//! Runtime adapter for the portable concurrency limit. No polling timer per job.
use std::sync::Arc;
use tokio::sync::Notify;

struct Inner {
    gate: qdlp_core::gate::Gate,
    changed: Notify,
}
#[derive(Clone)]
pub struct Gate(Arc<Inner>);
pub struct Permit {
    permit: Option<qdlp_core::gate::Permit>,
    inner: Arc<Inner>,
}
impl Drop for Permit {
    fn drop(&mut self) {
        // Release the portable permit before waking a worker. In particular,
        // a private-copy task may outlive its cancelled awaiting future.
        drop(self.permit.take());
        self.inner.changed.notify_one();
    }
}
impl Gate {
    pub fn new(limit: usize) -> Self {
        Self(Arc::new(Inner {
            gate: qdlp_core::gate::Gate::new(limit),
            changed: Notify::new(),
        }))
    }
    pub fn in_use(&self) -> usize {
        self.0.gate.in_use()
    }
    pub fn set_limit(&self, limit: usize) {
        self.0.gate.set_limit(limit);
        self.0.changed.notify_waiters();
    }
    pub fn try_acquire(&self) -> Option<Permit> {
        self.0.gate.try_acquire().map(|permit| Permit {
            permit: Some(permit),
            inner: self.0.clone(),
        })
    }
    pub async fn acquire(&self) -> Permit {
        let changed = self.0.changed.notified();
        tokio::pin!(changed);
        loop {
            // Register before looking at the limit, avoiding a lost release
            // between observing a full gate and sleeping. Drop is cancel safe.
            changed.as_mut().enable();
            if let Some(permit) = self.try_acquire() {
                return permit;
            }
            changed.as_mut().await;
            changed.set(self.0.changed.notified());
        }
    }
}
