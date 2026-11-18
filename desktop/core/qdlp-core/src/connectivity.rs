use serde::Serialize;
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
