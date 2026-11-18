//! Portable update presentation; no wall clock, timers, download or UI access.
pub const NOTICE_DURATION_MS: u64 = 20_000;
pub const REDUCED_STEPS: u32 = 20;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateNotice {
    started_at: Option<i64>,
    closed: bool,
}
impl UpdateNotice {
    pub fn new(started_at: i64) -> Self {
        Self {
            started_at: Some(started_at),
            closed: false,
        }
    }
    pub fn close(&mut self) {
        self.closed = true;
    }
    pub fn remaining_ms(&self, now: i64) -> u64 {
        self.started_at.map_or(0, |start| {
            (i128::from(NOTICE_DURATION_MS) - (i128::from(now) - i128::from(start)))
                .clamp(0, i128::from(NOTICE_DURATION_MS)) as u64
        })
    }
    pub fn visible(&self, now: i64) -> bool {
        !self.closed && self.remaining_ms(now) > 0
    }
    pub fn fraction(&self, now: i64) -> f64 {
        self.remaining_ms(now) as f64 / NOTICE_DURATION_MS as f64
    }
    pub fn stepped_fraction(&self, now: i64) -> f64 {
        let steps = f64::from(REDUCED_STEPS);
        (self.fraction(now) * steps).ceil() / steps
    }
    pub fn seconds_left(&self, now: i64) -> u64 {
        self.remaining_ms(now).div_ceil(1000)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateOperationState {
    pub progress: Option<u32>,
    pub message: Option<String>,
}
impl UpdateOperationState {
    pub fn new(progress: i32, message: Option<&str>) -> Self {
        Self {
            progress: (progress >= 0).then_some(progress.clamp(0, 100) as u32),
            message: message
                .filter(|value| !value.trim().is_empty())
                .map(str::to_owned),
        }
    }
    pub fn visible(&self) -> bool {
        self.progress.is_some() || self.message.is_some()
    }
}
