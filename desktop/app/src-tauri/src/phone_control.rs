use crate::{access::require_main, commands::Application, integrity::Bundle};
use qdlp_core::settings::Settings;
use qdlp_engine::{
    network::phone_interfaces,
    phone_receiver::{
        PhoneArchiveError, PhoneArchiveManifest, PhoneAuth, PhoneDelivery, PhoneIdentity,
        PhoneListener, PhoneNotice, PhonePairEndpoint, PhoneResponse, PhoneRoute, ReviewReason,
        archive_phone_state, cancel_phone_jobs_for_reset, phone_archive_manifest,
        review_phone_destination,
    },
    queue::Queue,
    storage::AtomicStore,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

mod reset;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Preference {
    enabled: bool,
    host: IpAddr,
    port: u16,
}

impl Default for Preference {
    fn default() -> Self {
        Self {
            enabled: false,
            host: Ipv4Addr::LOCALHOST.into(),
            port: 0,
        }
    }
}

struct Active {
    listener: PhoneListener,
    auth: Arc<PhoneAuth>,
    pairing: Arc<PhonePairEndpoint>,
    delivery: Arc<PhoneDelivery>,
    delivery_gate: Arc<tokio::sync::Mutex<()>>,
    pin: String,
}

#[derive(Clone)]
pub struct PhoneControl {
    root: PathBuf,
    queue: Queue,
    settings: Arc<Mutex<Settings>>,
    integrity: Arc<Bundle>,
    active: Arc<tokio::sync::Mutex<Option<Active>>>,
    notices: tokio::sync::broadcast::Sender<PhoneNotice>,
}

impl PhoneControl {
    pub fn new(
        root: PathBuf,
        queue: Queue,
        settings: Arc<Mutex<Settings>>,
        integrity: Arc<Bundle>,
    ) -> Self {
        Self {
            root,
            queue,
            settings,
            integrity,
            active: Default::default(),
            notices: tokio::sync::broadcast::channel(32).0,
        }
    }

    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<PhoneNotice> {
        self.notices.subscribe()
    }

    fn review_changed(&self) {
        let _ = self.notices.send(PhoneNotice::ReviewChanged);
    }

    fn preferences(&self) -> Result<(AtomicStore, Preference), &'static str> {
        let root = reset::active_root(&self.root)?;
        let store = AtomicStore::new(&root, "phone_receiver").map_err(|_| UNAVAILABLE)?;
        let preference = match store.load::<Preference>().map_err(|_| UNAVAILABLE)? {
            Some(loaded) if !loaded.recovered => loaded.value,
            Some(_) => return Err(UNAVAILABLE),
            None => Preference::default(),
        };
        Ok((store, preference))
    }

    pub async fn resume(&self) {
        let mut active = self.active.lock().await;
        let Ok((_, preference)) = self.preferences() else {
            return;
        };
        if !preference.enabled {
            return;
        }
        if active.is_none() {
            *active = self.start(preference).await.ok();
            self.review_changed();
        }
    }

    async fn start(&self, preference: Preference) -> Result<Active, &'static str> {
        PhoneListener::validate_address(preference.host)
            .await
            .map_err(|_| "phone_address_unavailable")?;
        let root = reset::active_root(&self.root)?;
        let queue = self.queue.clone();
        let notices = self.notices.clone();
        let (identity, auth, delivery) = tokio::task::spawn_blocking(move || {
            let identity_root = root
                .join("phone-identities")
                .join(preference.host.to_string().replace(':', "_"));
            let identity = PhoneIdentity::open(&identity_root, preference.host)?;
            let auth = Arc::new(PhoneAuth::open(&root)?);
            let delivery = Arc::new(PhoneDelivery::open(
                &root,
                queue,
                auth.clone(),
                Some(notices),
            )?);
            Ok::<_, std::io::Error>((identity, auth, delivery))
        })
        .await
        .map_err(|_| UNAVAILABLE)?
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::AddrNotAvailable => "phone_address_changed",
            _ => UNAVAILABLE,
        })?;
        let active_devices = auth
            .paired_phones()
            .map_err(|_| UNAVAILABLE)?
            .into_iter()
            .map(|phone| phone.id)
            .collect();
        delivery
            .remove_revoked_devices(&active_devices)
            .await
            .map_err(|_| UNAVAILABLE)?;
        let pairing = Arc::new(PhonePairEndpoint::new(
            auth.clone(),
            Some(self.notices.clone()),
        ));
        let pin = identity.pin();
        let input_auth = auth.clone();
        let input_delivery = delivery.clone();
        let delivery_gate = Arc::new(tokio::sync::Mutex::new(()));
        let input_gate = delivery_gate.clone();
        let settings = self.settings.clone();
        let integrity = self.integrity.clone();
        let listener = PhoneListener::listen(
            SocketAddr::new(preference.host, preference.port),
            identity.tls().map_err(|_| UNAVAILABLE)?,
            auth.clone(),
            Some(pairing.clone()),
            move |request| {
                let auth = input_auth.clone();
                let delivery = input_delivery.clone();
                let settings = settings.clone();
                let integrity = integrity.clone();
                let gate = input_gate.clone();
                async move {
                    if matches!(request.route, PhoneRoute::Submit(_))
                        && integrity.ensure().await.is_err()
                    {
                        return busy();
                    }
                    let Ok(settings) = settings.lock().map(|settings| settings.clone()) else {
                        return busy();
                    };
                    let route_is_automatic = settings.proxy().is_none()
                        && settings.values()["mode"] != "ask"
                        && matches!(auth.ask_on_pc(&request.device_id), Ok(false));
                    let destination = match &request.route {
                        PhoneRoute::Submit(link) => {
                            review_phone_destination(link, route_is_automatic).await
                        }
                        PhoneRoute::Status { .. } => None,
                    };
                    let guard = gate.lock_owned().await;
                    tokio::task::spawn_blocking(move || {
                        let _guard = guard;
                        let Ok(ask_on_pc) = auth.ask_on_pc(&request.device_id) else {
                            return revoked();
                        };
                        let review =
                            destination.or_else(|| ask_on_pc.then_some(ReviewReason::AskOnPc));
                        delivery.handle(request, &settings, review)
                    })
                    .await
                    .unwrap_or_else(|_| busy())
                }
            },
        )
        .await
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::AddrNotAvailable => "phone_address_unavailable",
            std::io::ErrorKind::AddrInUse => "phone_port_in_use",
            _ => UNAVAILABLE,
        })?;
        Ok(Active {
            listener,
            auth,
            pairing,
            delivery,
            delivery_gate,
            pin,
        })
    }

    async fn configure(
        &self,
        enabled: bool,
        host: IpAddr,
        port: Option<u16>,
    ) -> Result<(), &'static str> {
        let mut active = self.active.lock().await;
        let (store, previous) = self.preferences()?;
        let port = port.unwrap_or(previous.port);
        let mut preference = Preference {
            enabled,
            host,
            port,
        };
        if !enabled {
            store.save(&preference).map_err(|_| UNAVAILABLE)?;
            if let Some(active) = active.take() {
                let _ = active.listener.stop().await;
            }
            self.review_changed();
            return Ok(());
        }
        if active.as_ref().is_some_and(|running| {
            running.listener.is_running()
                && running.listener.address() == SocketAddr::new(host, port)
        }) {
            return Ok(());
        }
        let restart = active
            .as_ref()
            .filter(|running| running.listener.is_running())
            .map(|running| {
                let address = running.listener.address();
                Preference {
                    enabled: true,
                    host: address.ip(),
                    port: address.port(),
                }
            });
        if let Some(active) = active.take() {
            let _ = active.listener.stop().await;
        }
        let result = async {
            let next = self.start(preference).await?;
            preference.port = next.listener.address().port();
            if store.save(&preference).is_err() {
                let _ = next.listener.stop().await;
                return Err(UNAVAILABLE);
            }
            Ok(next)
        }
        .await;
        let outcome = match result {
            Ok(next) => {
                *active = Some(next);
                Ok(())
            }
            Err(error) => {
                if let Some(previous) = restart {
                    *active = self.start(previous).await.ok();
                }
                Err(error)
            }
        };
        self.review_changed();
        outcome
    }

    async fn status(&self, include_interfaces: bool) -> Result<Value, &'static str> {
        let active = self.active.lock().await;
        let (_, preference) = self.preferences()?;
        let running = active.as_ref().filter(|state| state.listener.is_running());
        let (phones, pairing, pending) = if let Some(running) = running {
            (
                running.auth.paired_phones().map_err(|_| UNAVAILABLE)?,
                running.pairing.pending(),
                running
                    .delivery
                    .pending()
                    .map_err(|_| UNAVAILABLE)?
                    .into_iter()
                    .filter(|link| running.auth.ask_on_pc(&link.device_id).is_ok())
                    .collect::<Vec<_>>(),
            )
        } else {
            (Vec::new(), None, Vec::new())
        };
        let is_running = running.is_some();
        drop(active);
        let (interfaces, interface_warnings) = if include_interfaces {
            let available = tokio::task::spawn_blocking(phone_interfaces)
                .await
                .ok()
                .and_then(Result::ok)
                .unwrap_or_default();
            let addresses = std::iter::once(IpAddr::V4(Ipv4Addr::LOCALHOST))
                .chain(available.iter().map(|interface| interface.address))
                .collect::<Vec<_>>();
            let warnings = available
                .into_iter()
                .filter(|interface| !interface.windows_private)
                .map(|interface| interface.address)
                .collect::<Vec<_>>();
            (Some(addresses), Some(warnings))
        } else {
            (None, None)
        };
        Ok(
            json!({ "preference":preference, "running": is_running, "phones":phones,
            "pairing":pairing, "pending":pending, "interfaces":interfaces,
            "interface_warnings":interface_warnings }),
        )
    }

    async fn reset_with(
        &self,
        archive: impl FnOnce(&Path, &PhoneArchiveManifest) -> Result<(), PhoneArchiveError>
        + Send
        + 'static,
    ) -> Result<(), &'static str> {
        let mut active = self.active.lock().await;
        let plan = match reset::begin(&self.root) {
            Ok(plan) => plan,
            Err(error) if error == reset::REVIEW => {
                if let Some(running) = active.take() {
                    let _ = running.listener.stop().await;
                }
                self.review_changed();
                return Err(error);
            }
            Err(error) => return Err(error),
        };
        if let Some(running) = active.take() {
            // Stop waits for the listener and connection tasks, even if the listener had failed.
            let _ = running.listener.stop().await;
        }
        self.review_changed();
        cancel_phone_jobs_for_reset(&self.queue)
            .await
            .map_err(|_| reset::PENDING)?;
        tokio::task::spawn_blocking(move || {
            let (manifest, record) = match plan.manifest {
                Some(manifest) => (manifest, false),
                None => (
                    phone_archive_manifest(&plan.old)
                        .map_err(|error| reset_error(&plan.store, error))?,
                    true,
                ),
            };
            if record {
                plan.store
                    .save(&reset::State::Pending {
                        generation: plan.generation.clone(),
                        previous: plan.previous,
                        manifest: Some(manifest.clone()),
                    })
                    .map_err(|_| reset::PENDING)?;
            }
            archive(&plan.old, &manifest).map_err(|error| reset_error(&plan.store, error))?;
            let new_identity = plan.fresh.join("phone-identities").join("127.0.0.1");
            PhoneIdentity::open(&new_identity, Ipv4Addr::LOCALHOST.into())
                .map_err(|_| reset::PENDING)?;
            plan.store
                .save(&reset::State::Active {
                    generation: plan.generation,
                })
                .map_err(|_| reset::PENDING)
        })
        .await
        .map_err(|_| reset::PENDING)?
    }

    async fn change(&self, operation: PhoneOperation) -> Result<Value, &'static str> {
        match operation {
            PhoneOperation::Status { interfaces } => return self.status(interfaces).await,
            PhoneOperation::Reset => {
                self.reset_with(archive_phone_state).await?;
                return self.status(true).await;
            }
            PhoneOperation::ReviewPending => {
                let active = self.active.lock().await;
                let Some(running) = active.as_ref().filter(|state| state.listener.is_running())
                else {
                    return Ok(json!(false));
                };
                let has_link = running
                    .delivery
                    .pending()
                    .map_err(|_| UNAVAILABLE)?
                    .iter()
                    .any(|link| running.auth.ask_on_pc(&link.device_id).is_ok());
                return Ok(json!(has_link || running.pairing.pending().is_some()));
            }
            PhoneOperation::Configure {
                enabled,
                host,
                port,
            } => {
                self.configure(enabled, host, port).await?;
                return self.status(true).await;
            }
            _ => {}
        }
        let active = self.active.lock().await;
        let active = active
            .as_ref()
            .filter(|state| state.listener.is_running())
            .ok_or(UNAVAILABLE)?;
        match operation {
            PhoneOperation::Pair => {
                let code = active.pairing.issue().map_err(|_| UNAVAILABLE)?;
                let address = active.listener.address();
                let host = address.ip();
                let port = address.port();
                let pin = &active.pin;
                let link = format!("quietdlp://pair?v=1&h={host}&p={port}&fp={pin}&c={code}");
                let qr = pairing_qr(&link)?;
                Ok(json!({"code":code,"link":link,"qr":qr}))
            }
            PhoneOperation::PairDecision {
                ticket,
                approve,
                ask_on_pc,
            } => {
                if !active.pairing.decide(&ticket, approve, ask_on_pc) {
                    return Err("phone_confirmation_expired");
                }
                Ok(json!({}))
            }
            PhoneOperation::Revoke { device_id } => {
                let _gate = active.delivery_gate.lock().await;
                active.auth.revoke(&device_id).map_err(|_| UNAVAILABLE)?;
                self.review_changed();
                active
                    .delivery
                    .revoke_device(&device_id)
                    .await
                    .map_err(|_| UNAVAILABLE)?;
                Ok(json!({}))
            }
            PhoneOperation::Mode {
                device_id,
                ask_on_pc,
            } => {
                active
                    .auth
                    .set_ask_on_pc(&device_id, ask_on_pc)
                    .map_err(|_| UNAVAILABLE)?;
                Ok(json!({}))
            }
            PhoneOperation::LinkDecision {
                device_id,
                id,
                approve,
            } => {
                active.auth.ask_on_pc(&device_id).map_err(|_| UNAVAILABLE)?;
                if approve {
                    self.integrity.ensure().await.map_err(|_| UNAVAILABLE)?;
                }
                let settings = self.settings.lock().map_err(|_| UNAVAILABLE)?.clone();
                let result = active.delivery.confirm(&device_id, &id, approve, &settings);
                (result.status == 202)
                    .then_some(result.body)
                    .ok_or(UNAVAILABLE)
            }
            PhoneOperation::Status { .. }
            | PhoneOperation::Configure { .. }
            | PhoneOperation::Reset
            | PhoneOperation::ReviewPending => Err(UNAVAILABLE),
        }
    }
}

const UNAVAILABLE: &str = "phone_receiver_unavailable";

fn reset_error(store: &AtomicStore, error: PhoneArchiveError) -> &'static str {
    match error {
        PhoneArchiveError::Retry => reset::PENDING,
        PhoneArchiveError::Review => {
            let _ = store.save(&reset::State::Review);
            reset::REVIEW
        }
    }
}

fn busy() -> PhoneResponse {
    PhoneResponse {
        status: 503,
        body: json!({"error":"receiver_busy"}),
    }
}

fn revoked() -> PhoneResponse {
    PhoneResponse {
        status: 401,
        body: json!({"error":"device_revoked"}),
    }
}

fn pairing_qr(link: &str) -> Result<Vec<String>, &'static str> {
    let code = qrcodegen::QrCode::encode_text(link, qrcodegen::QrCodeEcc::Medium)
        .map_err(|_| UNAVAILABLE)?;
    Ok((0..code.size())
        .map(|y| {
            (0..code.size())
                .map(|x| if code.get_module(x, y) { '1' } else { '0' })
                .collect()
        })
        .collect())
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum PhoneOperation {
    ReviewPending,
    Reset,
    Status {
        #[serde(default)]
        interfaces: bool,
    },
    Configure {
        enabled: bool,
        host: IpAddr,
        port: Option<u16>,
    },
    Pair,
    PairDecision {
        ticket: String,
        approve: bool,
        ask_on_pc: bool,
    },
    Revoke {
        device_id: String,
    },
    Mode {
        device_id: String,
        ask_on_pc: bool,
    },
    LinkDecision {
        device_id: String,
        id: String,
        approve: bool,
    },
}

#[tauri::command]
pub async fn phone_receiver(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Application>,
    operation: PhoneOperation,
) -> Result<Value, String> {
    require_main(&window)?;
    state
        .phone_control()?
        .change(operation)
        .await
        .map_err(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "requires the offline Kotlin fixture and the packaged engines"]
    async fn kotlin_client_downloads_through_the_windows_receiver_without_a_webview() {
        use qdlp_core::connectivity::NetworkState;
        use qdlp_engine::queue::State;
        use std::time::{Duration, SystemTime, UNIX_EPOCH};

        let desktop = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = desktop
            .join("test-data")
            .join(format!("phone-kotlin-{}-{time}", std::process::id()));
        let engines = desktop
            .join("target/release/engines")
            .canonicalize()
            .unwrap();
        let queue = Queue::open(
            root.join("state"),
            root.join("output"),
            engines.join("yt-dlp.exe"),
            1,
        )
        .unwrap();
        queue.configure_network(false, NetworkState::Unmetered);
        let phone = PhoneControl::new(
            root.join("state"),
            queue.clone(),
            Arc::new(Mutex::new(Settings::default())),
            Arc::new(Bundle::new(engines)),
        );
        phone
            .configure(true, Ipv4Addr::LOCALHOST.into(), Some(0))
            .await
            .unwrap();
        let offer = phone.change(PhoneOperation::Pair).await.unwrap();
        let ready = root.join("video-source.txt");
        let mut client = tokio::process::Command::new("node")
            .arg(desktop.join("spikes/work/phone-jvm-windows-20261122.mjs"))
            .env("QDLP_JVM_OFFER", offer["link"].as_str().unwrap())
            .env("QDLP_JVM_READY", &ready)
            .creation_flags(0x08000000)
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let result = tokio::time::timeout(Duration::from_secs(240), async {
            let mut approved_pair = false;
            let mut approved_link = false;
            loop {
                if let Some(status) = client.try_wait().unwrap() {
                    return (status, approved_pair, approved_link);
                }
                let status = phone.status(false).await.unwrap();
                if let Some(ticket) = status["pairing"]["ticket"].as_str() {
                    assert!(!approved_pair);
                    assert_eq!(status["pairing"]["name"], "Live test phone");
                    assert_eq!(status["pairing"]["source"], "127.0.0.1");
                    phone
                        .change(PhoneOperation::PairDecision {
                            ticket: ticket.into(),
                            approve: true,
                            ask_on_pc: true,
                        })
                        .await
                        .unwrap();
                    approved_pair = true;
                }
                if let Some(pending) = status["pending"].as_array().and_then(|links| links.first())
                {
                    assert!(approved_pair && !approved_link);
                    assert_eq!(
                        pending["url"].as_str().unwrap(),
                        std::fs::read_to_string(&ready).unwrap()
                    );
                    assert_eq!(pending["reason"], "private_host");
                    phone
                        .change(PhoneOperation::LinkDecision {
                            device_id: pending["device_id"].as_str().unwrap().into(),
                            id: pending["id"].as_str().unwrap().into(),
                            approve: true,
                        })
                        .await
                        .unwrap();
                    approved_link = true;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        })
        .await;
        phone
            .configure(false, Ipv4Addr::LOCALHOST.into(), None)
            .await
            .unwrap();
        queue.shutdown_checked().await.unwrap();
        let (status, paired, approved) = result.expect("offline Kotlin test deadline");
        assert!(status.success() && paired && approved);
        let rows = queue.items();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].state, State::Done);
        let output = rows[0].output.as_ref().unwrap();
        assert!(output.strong_matches().unwrap());
        println!(
            "Windows stored one finished video with SHA-256 {}",
            output.sha256
        );
    }

    fn phone_control_fixture() -> (PhoneControl, PathBuf) {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let serial = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../test-data")
            .join(format!(
                "phone-settings-{}-{time}-{serial}",
                std::process::id()
            ));
        std::fs::create_dir(&root).unwrap();
        let queue = Queue::open(
            root.join("state"),
            root.join("output"),
            root.join("no-engine"),
            1,
        )
        .unwrap();
        let control = PhoneControl::new(
            root.join("state"),
            queue,
            Arc::new(Mutex::new(Settings::default())),
            Arc::new(Bundle::new(root.join("no-engines"))),
        );
        (control, root)
    }

    #[tokio::test]
    async fn receiver_starts_off_and_a_wildcard_request_creates_no_identity() {
        let (control, root) = phone_control_fixture();
        control.resume().await;
        let initial = control.status(false).await.unwrap();
        assert_eq!(initial["running"], false);
        assert_eq!(initial["preference"]["enabled"], false);
        assert_eq!(
            control
                .configure(true, Ipv4Addr::UNSPECIFIED.into(), Some(0))
                .await,
            Err("phone_address_unavailable")
        );
        assert!(!root.join("state/phone_receiver.json").exists());
        assert!(!root.join("state/phone-identities").exists());
        assert!(!root.join("state/phone_devices.json").exists());
    }

    #[tokio::test]
    async fn startup_respects_a_disable_committed_while_waiting_for_the_receiver() {
        use std::{future::poll_fn, task::Poll};

        let (control, root) = phone_control_fixture();
        let (store, off) = control.preferences().unwrap();
        store
            .save(&Preference {
                enabled: true,
                ..off
            })
            .unwrap();
        let reconfiguration = control.active.lock().await;
        let mut restoring = std::pin::pin!(control.resume());
        poll_fn(|cx| {
            assert!(restoring.as_mut().poll(cx).is_pending());
            Poll::Ready(())
        })
        .await;
        store.save(&off).unwrap();
        drop(reconfiguration);
        restoring.await;

        let status = control.status(false).await.unwrap();
        assert_eq!(status["preference"]["enabled"], false);
        assert_eq!(status["running"], false);
        assert!(!root.join("state/phone-identities").exists());
    }

    #[tokio::test]
    async fn an_occupied_port_keeps_the_previous_receiver_available() {
        let (control, _) = phone_control_fixture();
        let host = Ipv4Addr::LOCALHOST;
        control.configure(true, host.into(), Some(0)).await.unwrap();
        let initial = control.status(false).await.unwrap();
        assert_eq!(initial["running"], true);
        let occupied = tokio::net::TcpListener::bind((host, 0)).await.unwrap();
        let blocked_port = occupied.local_addr().unwrap().port();

        assert_eq!(
            control
                .configure(true, host.into(), Some(blocked_port))
                .await,
            Err("phone_port_in_use")
        );
        let status = control.status(false).await.unwrap();
        assert_eq!(status["preference"], initial["preference"]);
        assert_eq!(status["running"], true);
        let offer = control.change(PhoneOperation::Pair).await.unwrap();
        let previous_port = initial["preference"]["port"].as_u64().unwrap();
        assert!(
            offer["link"]
                .as_str()
                .unwrap()
                .contains(&format!("&p={previous_port}&"))
        );
        control.configure(false, host.into(), None).await.unwrap();
    }

    #[tokio::test]
    async fn failure_to_save_new_settings_restores_the_previous_receiver() {
        let (control, root) = phone_control_fixture();
        let host = Ipv4Addr::LOCALHOST;
        control.configure(true, host.into(), Some(0)).await.unwrap();
        let previous = control.status(false).await.unwrap();
        let backup = root.join("state/phone_receiver.bak");
        std::fs::create_dir(&backup).unwrap();

        assert_eq!(
            control.configure(true, host.into(), Some(0)).await,
            Err(UNAVAILABLE)
        );
        let current = control.status(false).await.unwrap();
        assert_eq!(current["running"], true);
        assert_eq!(current["preference"], previous["preference"]);
        std::fs::remove_dir(backup).unwrap();
        control.configure(false, host.into(), None).await.unwrap();
    }

    #[tokio::test]
    async fn an_interrupted_reset_never_reopens_the_previous_receiver() {
        let (control, root) = phone_control_fixture();
        let (preference, off) = control.preferences().unwrap();
        preference
            .save(&Preference {
                enabled: true,
                ..off
            })
            .unwrap();
        AtomicStore::new(&root.join("state"), "phone_reset")
            .unwrap()
            .save(&json!({"phase":"pending","generation":"phone-state-1-2-3","previous":null}))
            .unwrap();
        control.resume().await;

        assert_eq!(
            control.status(false).await.err(),
            Some("phone_reset_pending")
        );
        assert_eq!(
            control.configure(true, off.host, None).await,
            Err("phone_reset_pending")
        );
        assert!(!root.join("state/phone-identities").exists());
    }

    #[tokio::test]
    async fn retrying_a_reset_retires_the_previous_phone_state_even_if_it_is_restored() {
        let (control, root) = phone_control_fixture();
        let old = root.join("state/phone_receiver.json");
        std::fs::write(&old, b"unreadable fixture settings").unwrap();
        assert_eq!(control.status(false).await.err(), Some(UNAVAILABLE));
        assert_eq!(
            control
                .reset_with(|_, _| Err(PhoneArchiveError::Retry))
                .await,
            Err(reset::PENDING)
        );
        control.resume().await;
        assert_eq!(
            control
                .configure(true, Ipv4Addr::LOCALHOST.into(), Some(0))
                .await,
            Err(reset::PENDING)
        );
        let retired = root.join("retired-fixture.json");
        let archive_path = retired.clone();
        control
            .reset_with(move |old, _| {
                std::fs::rename(old.join("phone_receiver.json"), archive_path).unwrap();
                Ok(())
            })
            .await
            .unwrap();

        assert_eq!(
            std::fs::read(&retired).unwrap(),
            b"unreadable fixture settings"
        );
        let fresh = reset::active_root(&root.join("state")).unwrap();
        assert!(
            fresh
                .join("phone-identities/127.0.0.1/phone_identity.json")
                .is_file()
        );
        let restored = AtomicStore::new(&root.join("state"), "phone_receiver").unwrap();
        restored
            .save(&Preference {
                enabled: true,
                ..Default::default()
            })
            .unwrap();
        control.resume().await;
        let status = control.status(false).await.unwrap();
        assert_eq!(status["preference"]["enabled"], false);
        assert_eq!(status["running"], false);
        assert_eq!(status["phones"], json!([]));
    }

    #[test]
    fn pairing_qr_encodes_the_cross_platform_public_fixture() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../spec/vectors/phone-link/pairing.json"
        ))
        .unwrap();
        let link = fixture["link"].as_str().unwrap();
        let rows = pairing_qr(link).unwrap();
        assert!(rows.len() >= 21 && rows.len() <= 57);
        assert!(
            rows.iter().all(|row| row.len() == rows.len()
                && row.bytes().all(|byte| matches!(byte, b'0' | b'1')))
        );
        if std::env::var_os("QDLP_EMIT_PUBLIC_QR_VECTOR").is_some() {
            let file = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../spikes/evidence/phone-qr-vector-20261121.json");
            use std::io::Write;
            let mut output = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(file)
                .unwrap();
            let evidence = json!({"link":link,"matrix":rows});
            output.write_all(evidence.to_string().as_bytes()).unwrap();
        }
    }
}
