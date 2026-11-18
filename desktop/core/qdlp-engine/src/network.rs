//! Read-only Windows connectivity/cost, without network names, addresses or traffic probes.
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
mod platform {
    use super::*;
    use windows::{
        Networking::Connectivity::{
            NetworkConnectivityLevel, NetworkCostType, NetworkInformation,
            NetworkStatusChangedEventHandler,
        },
        Win32::{
            Foundation::{E_POINTER, RPC_E_CHANGED_MODE},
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
