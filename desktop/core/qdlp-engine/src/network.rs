//! Read-only Windows connectivity, cost and local listening addresses.
use qdlp_core::connectivity::NetworkState;
use std::{
    io,
    sync::{Arc, mpsc},
    thread,
};

pub struct NetworkMonitor {
    stop: Option<mpsc::Sender<()>>,
    worker: Option<thread::JoinHandle<io::Result<()>>>,
}
impl NetworkMonitor {
    pub fn start(on_change: impl Fn(NetworkState) + Send + Sync + 'static) -> io::Result<Self> {
        let (stop, stopped) = mpsc::channel();
        let on_change = Arc::new(on_change);
        let worker = thread::Builder::new()
            .name("QuietDLP-network".into())
            .spawn(move || platform::monitor(on_change, stopped))?;
        Ok(Self {
            stop: Some(stop),
            worker: Some(worker),
        })
    }
    fn request_stop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
    /// Explicit joining is for tools/background teardown; Drop never blocks the UI thread.
    pub fn shutdown(mut self) -> io::Result<()> {
        self.request_stop();
        if let Some(worker) = self.worker.take() {
            worker
                .join()
                .map_err(|_| io::Error::other("network_monitor_failed"))??;
        }
        Ok(())
    }
}
impl Drop for NetworkMonitor {
    fn drop(&mut self) {
        self.request_stop();
    }
}
pub fn current_state() -> NetworkState {
    platform::current_state()
}

#[cfg(windows)]
pub struct PhoneInterface {
    pub address: std::net::IpAddr,
    pub windows_private: bool,
}

#[cfg(windows)]
pub fn phone_interfaces() -> io::Result<Vec<PhoneInterface>> {
    platform::phone_interfaces().map_err(io::Error::other)
}

#[cfg(windows)]
pub(crate) use platform::{phone_peer_range, private_range};

#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PublicRouteError {
    Empty,
    Private,
}

#[cfg(windows)]
impl std::fmt::Display for PublicRouteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Empty => "no resolved addresses",
            Self::Private => "non-public resolved address",
        })
    }
}

#[cfg(windows)]
impl std::error::Error for PublicRouteError {}

/// Preserve the exact checked sockets for the caller. A mixed DNS result is rejected.
#[cfg(windows)]
pub(crate) fn public_socket_addresses(
    addresses: impl IntoIterator<Item = std::net::SocketAddr>,
) -> Result<Vec<std::net::SocketAddr>, PublicRouteError> {
    let mut checked = Vec::new();
    for address in addresses {
        if requires_address_review(address.ip()) {
            return Err(PublicRouteError::Private);
        }
        checked.push(address);
    }
    if checked.is_empty() {
        return Err(PublicRouteError::Empty);
    }
    Ok(checked)
}

/// Extra address ranges that need local approval before a remote download.
#[cfg(windows)]
pub(crate) fn requires_address_review(address: std::net::IpAddr) -> bool {
    use std::net::{IpAddr, Ipv4Addr};

    let address = address.to_canonical();
    if private_range(address)
        || address.is_multicast()
        || address.is_unspecified()
        || address.is_loopback()
    {
        return true;
    }
    match address {
        IpAddr::V4(address) => {
            address.is_link_local()
                || matches!(
                    address.octets(),
                    [0, ..]
                        | [192, 0, 0 | 2, _]
                        | [198, 18 | 19, _, _]
                        | [198, 51, 100, _]
                        | [203, 0, 113, _]
                        | [240..=255, _, _, _]
                )
        }
        IpAddr::V6(address) => {
            let [first, second, third, fourth, fifth, sixth, ..] = address.segments();
            if address.is_unicast_link_local()
                || (first & 0xffc0) == 0xfec0
                || (first, second, third) == (0x0064, 0xff9b, 1)
                // Benchmarking and documentation address blocks in the IANA registry.
                || [first, second, third] == [0x2001, 2, 0]
                || [first, second] == [0x2001, 0x0db8]
                || (first == 0x3fff && second < 0x1000)
                // IANA discard-only and dummy IPv6 prefixes (RFC 6666 and RFC 9780).
                || matches!([first, second, third, fourth], [0x0100, 0, 0, 0 | 1])
            {
                return true;
            }
            let bytes = address.octets();
            let translated = match [first, second, third, fourth, fifth, sixth] {
                [0x2002, ..] => Some(Ipv4Addr::new(bytes[2], bytes[3], bytes[4], bytes[5])),
                [0x0064, 0xff9b, 0, 0, 0, 0] => {
                    Some(Ipv4Addr::new(bytes[12], bytes[13], bytes[14], bytes[15]))
                }
                _ => address.to_ipv4(),
            };
            translated.is_some_and(|ip| requires_address_review(ip.into()))
        }
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::{
        collections::{BTreeMap, HashMap},
        net::IpAddr,
    };
    use windows::{
        Networking::Connectivity::{
            NetworkConnectivityLevel, NetworkCostType, NetworkInformation,
            NetworkStatusChangedEventHandler,
        },
        Win32::{
            Foundation::{E_POINTER, RPC_E_CHANGED_MODE},
            Networking::NetworkListManager::{
                INetworkListManager, NLM_NETWORK_CATEGORY_PRIVATE, NetworkListManager,
            },
            System::Com::{CLSCTX_ALL, CoCreateInstance},
            System::WinRT::{
                RO_INIT_MULTITHREADED, RO_INIT_SINGLETHREADED, RoInitialize, RoUninitialize,
            },
        },
    };
    struct Apartment;
    impl Apartment {
        fn new() -> windows::core::Result<Self> {
            // This guard balances only successful initialization on this same thread.
            match unsafe { RoInitialize(RO_INIT_MULTITHREADED) } {
                Ok(()) => Ok(Self),
                Err(error) if error.code() == RPC_E_CHANGED_MODE => {
                    unsafe { RoInitialize(RO_INIT_SINGLETHREADED) }?;
                    Ok(Self)
                }
                Err(error) => Err(error),
            }
        }
    }
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { RoUninitialize() };
        }
    }

    fn adapter_categories() -> windows::core::Result<HashMap<windows::core::GUID, bool>> {
        let manager: INetworkListManager =
            unsafe { CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL)? };
        let connections = unsafe { manager.GetNetworkConnections()? };
        let mut categories = HashMap::new();
        loop {
            let mut entry = [None];
            unsafe { connections.Next(&mut entry, None)? };
            let [Some(connection)] = entry else { break };
            if !unsafe { connection.IsConnected() }.is_ok_and(|status| status.as_bool()) {
                continue;
            }
            let Ok(adapter) = (unsafe { connection.GetAdapterId() }) else {
                continue;
            };
            let private = unsafe { connection.GetNetwork().and_then(|net| net.GetCategory()) }
                .is_ok_and(|category| category == NLM_NETWORK_CATEGORY_PRIVATE);
            categories
                .entry(adapter)
                .and_modify(|all: &mut bool| *all &= private)
                .or_insert(private);
        }
        Ok(categories)
    }

    pub fn phone_interfaces() -> windows::core::Result<Vec<PhoneInterface>> {
        let _apartment = Apartment::new()?;
        // The address must belong to an adapter even when its Windows category is unavailable.
        let categories = adapter_categories().unwrap_or_default();
        let mut addresses = BTreeMap::new();
        for host in NetworkInformation::GetHostNames()? {
            let Ok(name) = host.CanonicalName() else {
                continue;
            };
            let Ok(ip) = name.to_string().parse::<IpAddr>() else {
                continue;
            };
            if !private_range(ip) {
                continue;
            }
            let Ok(adapter) = host
                .IPInformation()
                .and_then(|ip| ip.NetworkAdapter())
                .and_then(|interface| interface.NetworkAdapterId())
            else {
                continue;
            };
            let private = categories.get(&adapter).copied().unwrap_or(false);
            addresses
                .entry(ip)
                .and_modify(|all: &mut bool| *all &= private)
                .or_insert(private);
        }
        Ok(addresses
            .into_iter()
            .map(|(address, windows_private)| PhoneInterface {
                address,
                windows_private,
            })
            .collect())
    }

    pub(crate) fn private_range(address: IpAddr) -> bool {
        match address {
            IpAddr::V4(address) => {
                let [first, second, _, _] = address.octets();
                address.is_private() || (first == 100 && (64..=127).contains(&second))
            }
            IpAddr::V6(address) => address.is_unique_local(),
        }
    }

    pub(crate) fn phone_peer_range(address: IpAddr) -> bool {
        let address = address.to_canonical();
        private_range(address)
            || match address {
                IpAddr::V4(address) => address.is_link_local(),
                IpAddr::V6(address) => address.is_unicast_link_local(),
            }
    }
    pub fn current_state() -> NetworkState {
        let Ok(_apartment) = Apartment::new() else {
            return NetworkState::Unknown;
        };
        read_state()
    }
    fn read_state() -> NetworkState {
        let profile = match NetworkInformation::GetInternetConnectionProfile() {
            Ok(profile) => profile,
            Err(error) if error.code() == E_POINTER => return NetworkState::Offline,
            Err(_) => return NetworkState::Unknown,
        };
        match profile.GetNetworkConnectivityLevel() {
            Ok(level) if level == NetworkConnectivityLevel::InternetAccess => {}
            Ok(_) => return NetworkState::Offline,
            Err(_) => return NetworkState::Unknown,
        }
        let cost = (|| -> windows::core::Result<NetworkState> {
            let cost = profile.GetConnectionCost()?;
            let kind = cost.NetworkCostType()?;
            Ok(cost_state(
                kind,
                [
                    cost.Roaming()?,
                    cost.OverDataLimit()?,
                    cost.ApproachingDataLimit()?,
                    cost.BackgroundDataUsageRestricted()?,
                ],
            ))
        })();
        cost.unwrap_or(NetworkState::CostUnknown)
    }
    fn cost_state(kind: NetworkCostType, restrictions: [bool; 4]) -> NetworkState {
        if restrictions.into_iter().any(|value| value)
            || kind == NetworkCostType::Fixed
            || kind == NetworkCostType::Variable
        {
            NetworkState::Metered
        } else if kind == NetworkCostType::Unrestricted {
            NetworkState::Unmetered
        } else {
            NetworkState::CostUnknown
        }
    }
    pub fn monitor(
        on_change: Arc<impl Fn(NetworkState) + Send + Sync + 'static>,
        stopped: mpsc::Receiver<()>,
    ) -> io::Result<()> {
        let Ok(_apartment) = Apartment::new() else {
            on_change(NetworkState::Unknown);
            return Err(io::Error::other("network_status_unknown"));
        };
        // Clear the observer before unregistering, even if Windows refuses cleanup.
        // A retained system delegate must not retain the application or keep querying it.
        let observer = Arc::new(std::sync::Mutex::new(Some(on_change.clone())));
        let callback_observer = observer.clone();
        let query_lock = Arc::new(std::sync::Mutex::new(()));
        let callback_lock = query_lock.clone();
        let handler = NetworkStatusChangedEventHandler::new(move |_| {
            let _query = callback_lock
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            if let Some(callback) = callback_observer
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .as_ref()
            {
                callback(current_state());
            }
            Ok(())
        });
        let Ok(token) = NetworkInformation::NetworkStatusChanged(&handler) else {
            on_change(NetworkState::Unknown);
            return Err(io::Error::other("network_monitor_failed"));
        };
        {
            let _query = query_lock
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            on_change(read_state());
        }
        let _ = stopped.recv();
        {
            let _query = query_lock
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            observer
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .take();
        }
        NetworkInformation::RemoveNetworkStatusChanged(token)
            .map_err(|_| io::Error::other("network_monitor_failed"))
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn link_local_is_allowed_for_a_peer_only() {
            for value in ["169.254.24.5", "fe80::1234", "::ffff:169.254.24.5"] {
                let address = value.parse().unwrap();
                assert!(
                    !private_range(address),
                    "{value} is not a listening address"
                );
                assert!(phone_peer_range(address), "{value} is a local peer");
            }
            for value in ["192.168.2.3", "100.64.0.5", "fd93::4"] {
                let address = value.parse().unwrap();
                assert!(private_range(address));
                assert!(phone_peer_range(address));
            }
            for value in ["0.0.0.0", "::", "203.0.113.7", "2001:db8::1"] {
                let address = value.parse().unwrap();
                assert!(!private_range(address));
                assert!(!phone_peer_range(address));
            }
        }

        #[test]
        fn known_metered_types_and_each_data_restriction_override_unrestricted_cost() {
            assert_eq!(
                cost_state(NetworkCostType::Unrestricted, [false; 4]),
                NetworkState::Unmetered
            );
            assert_eq!(
                cost_state(NetworkCostType::Unknown, [false; 4]),
                NetworkState::CostUnknown
            );
            for kind in [NetworkCostType::Fixed, NetworkCostType::Variable] {
                assert_eq!(cost_state(kind, [false; 4]), NetworkState::Metered);
            }
            for index in 0..4 {
                let mut flags = [false; 4];
                flags[index] = true;
                assert_eq!(
                    cost_state(NetworkCostType::Unrestricted, flags),
                    NetworkState::Metered
                );
            }
        }
    }
}
#[cfg(not(windows))]
mod platform {
    use super::*;
    pub fn current_state() -> NetworkState {
        NetworkState::Unknown
    }
    pub fn monitor(
        on_change: Arc<impl Fn(NetworkState) + Send + Sync + 'static>,
        stopped: mpsc::Receiver<()>,
    ) -> io::Result<()> {
        on_change(NetworkState::Unknown);
        let _ = stopped.recv();
        Ok(())
    }
}
