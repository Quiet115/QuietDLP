use std::sync::{Arc, Mutex};
struct Usage {
    limit: usize,
    used: usize,
}
#[derive(Clone)]
pub struct Gate(Arc<Mutex<Usage>>);
pub struct Permit(Arc<Mutex<Usage>>);
impl Drop for Permit {
    fn drop(&mut self) {
        let mut u = self.0.lock().unwrap_or_else(|e| e.into_inner());
        u.used = u.used.saturating_sub(1);
    }
}
impl Gate {
    pub fn new(limit: usize) -> Self {
        Self(Arc::new(Mutex::new(Usage {
            limit: limit.clamp(1, 8),
            used: 0,
        })))
    }
    pub fn set_limit(&self, limit: usize) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).limit = limit.clamp(1, 8);
    }
    pub fn limit(&self) -> usize {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).limit
    }
    pub fn in_use(&self) -> usize {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).used
    }
    pub fn try_acquire(&self) -> Option<Permit> {
        let mut u = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if u.used >= u.limit {
            None
        } else {
            u.used += 1;
            Some(Permit(self.0.clone()))
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Space {
    Unknown,
    Low,
    Enough,
}
pub const MIN_FREE_BYTES: u64 = 300 * 1024 * 1024;
/// Android model compatibility. The Windows production gate uses `space_status`
/// with an explicit unknown state and the fixed safety minimum.
pub fn is_low_space(bytes: i64, minimum: Option<i64>) -> bool {
    bytes < minimum.unwrap_or(MIN_FREE_BYTES as i64)
}
pub fn space_status(bytes: Option<u64>) -> Space {
    match bytes {
        None => Space::Unknown,
        Some(n) if n < MIN_FREE_BYTES => Space::Low,
        Some(_) => Space::Enough,
    }
}
pub fn format_bytes(bytes: u64) -> String {
    if bytes >= 1 << 30 {
        format!("{:.1} GB", bytes as f64 / (1u64 << 30) as f64)
    } else {
        format!("{} MB", bytes / (1 << 20))
    }
}
/// Portable diagnostic text from Android. Desktop controls use localized resources.
pub fn space_message(bytes: i64) -> String {
    format!(
        "Not enough free space ({} left). Free some up and retry.",
        format_bytes(bytes.max(0) as u64)
    )
}
