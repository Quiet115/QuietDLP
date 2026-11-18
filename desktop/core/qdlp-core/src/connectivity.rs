use serde::Serialize;
pub const NETWORK_RETRY_WAIT_SECONDS: u64 = 30 * 60;
pub const NETWORK_RETRY_LIMIT: u32 = 6;
pub fn network_retry_delay(error: &str, already_retried: u32) -> Option<u64> {
    (already_retried < NETWORK_RETRY_LIMIT
        && !crate::errors::rate_limited(error)
        && crate::errors::friendly_key(error) == "errNetwork")
        .then(|| 5 * u64::from(already_retried + 1))
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkState {
    #[default]
    Unknown,
    Offline,
    Unmetered,
    Metered,
    CostUnknown,
}
impl NetworkState {
    pub fn waiting_key(self, avoid_metered: bool) -> Option<&'static str> {
        match self {
            Self::Unknown => Some("network_status_unknown"),
            Self::Offline => Some("waiting_connection"),
            Self::Metered if avoid_metered => Some("waiting_unmetered"),
            Self::CostUnknown if avoid_metered => Some("network_cost_unknown"),
            _ => None,
        }
    }
}
