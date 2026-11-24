use super::{
    PhoneAuth, PhonePairEndpoint, PhoneResponse, PhoneTls, VerifiedPhoneRequest,
    http::serve_phone_connection,
};
use std::{
    collections::HashMap,
    future::Future,
    io,
    net::{IpAddr, SocketAddr},
    sync::{Arc, Weak},
    time::Duration,
};
use tokio::{
    net::TcpListener,
    sync::{OwnedSemaphorePermit, Semaphore, oneshot},
    task::{JoinHandle, JoinSet},
};

const CONNECTION_LIMIT: usize = 8;
const CONNECTION_LIMIT_PER_PEER: usize = 2;
const INTERFACE_CHECK: Duration = Duration::from_secs(10);
const ACCEPT_RETRY_DELAY: Duration = Duration::from_millis(50);
const WSAEMFILE: i32 = 10024;
const WSAENOBUFS: i32 = 10055;

fn pairing_only_slot(active_connections: usize, code_active: bool) -> Option<bool> {
    if active_connections < CONNECTION_LIMIT - 1 {
        Some(false)
    } else {
        (active_connections == CONNECTION_LIMIT - 1 && code_active).then_some(true)
    }
}

#[derive(Default)]
struct PeerConnections(HashMap<IpAddr, Weak<Semaphore>>);

impl PeerConnections {
    fn admit(&mut self, address: IpAddr) -> Option<OwnedSemaphorePermit> {
        self.0.retain(|_, slots| slots.strong_count() > 0);
        let entry = self.0.entry(address.to_canonical()).or_default();
        let slots = entry.upgrade().unwrap_or_else(|| {
            let slots = Arc::new(Semaphore::new(CONNECTION_LIMIT_PER_PEER));
            *entry = Arc::downgrade(&slots);
            slots
        });
        slots.try_acquire_owned().ok()
    }
}

/// Owns the receiver and its connections for as long as it is enabled.
pub struct PhoneListener {
    address: SocketAddr,
    stop: Option<oneshot::Sender<()>>,
    task: JoinHandle<io::Result<()>>,
}

impl PhoneListener {
    pub async fn listen<F, Fut>(
        address: SocketAddr,
        tls: PhoneTls,
        auth: Arc<PhoneAuth>,
        pairing: Option<Arc<PhonePairEndpoint>>,
        handler: F,
    ) -> io::Result<Self>
    where
        F: Fn(VerifiedPhoneRequest) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = PhoneResponse> + Send + 'static,
    {
        Self::validate_address(address.ip()).await?;
        let socket = TcpListener::bind(address).await?;
        let address = socket.local_addr()?;
        auth.mark_receiver_started()?;
        let (stop, shutdown) = oneshot::channel();
        let task = tokio::spawn(receive(
            socket,
            Arc::new(tls),
            auth,
            pairing,
            Arc::new(handler),
            shutdown,
        ));
        Ok(Self {
            address,
            stop: Some(stop),
            task,
        })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }

    pub fn is_running(&self) -> bool {
        !self.task.is_finished()
    }

    pub async fn validate_address(address: IpAddr) -> io::Result<()> {
        if address.is_loopback() {
            return Ok(());
        }
        if crate::network::private_range(address)
            && tokio::task::spawn_blocking(crate::network::phone_interfaces)
                .await
                .map_err(io::Error::other)??
                .iter()
                .any(|interface| interface.address == address)
        {
            return Ok(());
        }
        Err(io::ErrorKind::AddrNotAvailable.into())
    }

    pub async fn stop(mut self) -> io::Result<()> {
        drop(self.stop.take());
        (&mut self.task).await.map_err(io::Error::other)?
    }
}

impl Drop for PhoneListener {
    fn drop(&mut self) {
        drop(self.stop.take());
    }
}

async fn receive<F, Fut>(
    listener: TcpListener,
    tls: Arc<PhoneTls>,
    auth: Arc<PhoneAuth>,
    pairing: Option<Arc<PhonePairEndpoint>>,
    handler: Arc<F>,
    mut shutdown: oneshot::Receiver<()>,
) -> io::Result<()>
where
    F: Fn(VerifiedPhoneRequest) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = PhoneResponse> + Send + 'static,
{
    let mut connections = JoinSet::new();
    let mut peers = PeerConnections::default();
    let address = listener.local_addr()?.ip();
    let monitor = !address.is_loopback();
    let mut recheck = tokio::time::interval_at(
        tokio::time::Instant::now() + INTERFACE_CHECK,
        INTERFACE_CHECK,
    );
    let result = loop {
        tokio::select! {
            _ = &mut shutdown => break Ok(()),
            _ = recheck.tick(), if monitor => {
                if let Err(error) = PhoneListener::validate_address(address).await {
                    break Err(error);
                }
            }
            Some(_) = connections.join_next(), if !connections.is_empty() => {}
            accepted = accept_connection(|| listener.accept()), if connections.len() < CONNECTION_LIMIT => {
                let (socket, peer) = match accepted {
                    Ok(connection) => connection,
                    Err(error) => break Err(error),
                };
                if monitor && !crate::network::phone_peer_range(peer.ip()) {
                    continue;
                }
                let Some(pairing_only) = pairing_only_slot(connections.len(), connections.len() == CONNECTION_LIMIT - 1
                    && pairing.as_ref().is_some_and(|endpoint| endpoint.has_offer())) else {
                    continue;
                };
                let Some(peer_slot) = peers.admit(peer.ip()) else {
                    continue;
                };
                let tls = Arc::clone(&tls);
                let auth = Arc::clone(&auth);
                let pairing = pairing.clone();
                let handler = Arc::clone(&handler);
                connections.spawn(async move {
                    let _peer_slot = peer_slot;
                    let _ = serve_phone_connection(&tls, socket, peer.ip().to_canonical(), &auth, pairing.as_deref(), pairing_only, |request| handler(request)).await;
                });
            }
        }
    };
    drop(listener);
    connections.shutdown().await;
    result
}

async fn accept_connection<T, F>(mut accept: impl FnMut() -> F) -> io::Result<T>
where
    F: Future<Output = io::Result<T>>,
{
    loop {
        match accept().await {
            Err(error) if transient_accept_error(&error) => {
                tokio::time::sleep(ACCEPT_RETRY_DELAY).await;
            }
            other => return other,
        }
    }
}

fn transient_accept_error(error: &io::Error) -> bool {
    matches!(error.raw_os_error(), Some(WSAEMFILE | WSAENOBUFS))
        || matches!(
            error.kind(),
            io::ErrorKind::ConnectionReset
                | io::ErrorKind::ConnectionAborted
                | io::ErrorKind::Interrupted
                | io::ErrorKind::WouldBlock
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::ready;

    #[test]
    fn two_connections_per_peer_include_mapped_addresses_and_release_on_close() {
        let mut peers = PeerConnections::default();
        let address = "192.168.2.2".parse().unwrap();
        let mapped = "::ffff:192.168.2.2".parse().unwrap();
        let other = "192.168.2.3".parse().unwrap();
        let first = peers.admit(address).unwrap();
        let _second = peers.admit(mapped).unwrap();
        assert!(peers.admit(address).is_none());
        assert!(peers.admit(other).is_some());
        drop(first);
        assert!(peers.admit(mapped).is_some());
    }

    #[test]
    fn the_last_slot_is_reserved_for_pairing_while_the_code_is_active() {
        assert_eq!(pairing_only_slot(0, false), Some(false));
        assert_eq!(pairing_only_slot(6, true), Some(false));
        assert_eq!(pairing_only_slot(7, false), None);
        assert_eq!(pairing_only_slot(7, true), Some(true));
        assert_eq!(pairing_only_slot(8, true), None);
    }

    #[tokio::test]
    async fn transient_accept_errors_do_not_close_the_receiver() {
        let mut events = [
            Err(io::Error::from_raw_os_error(10054)),
            Err(io::Error::from_raw_os_error(10024)),
            Err(io::Error::from_raw_os_error(10055)),
            Ok(1234),
        ]
        .into_iter();
        let port = tokio::time::timeout(
            Duration::from_secs(2),
            accept_connection(|| ready(events.next().unwrap())),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(port, 1234);
    }

    #[tokio::test]
    async fn fatal_accept_error_is_reported_without_retrying() {
        let mut events = [Err(io::Error::from(io::ErrorKind::PermissionDenied)), Ok(0)].into_iter();
        let error = accept_connection(|| ready(events.next().unwrap()))
            .await
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert!(matches!(events.next(), Some(Ok(0))));
    }
}
