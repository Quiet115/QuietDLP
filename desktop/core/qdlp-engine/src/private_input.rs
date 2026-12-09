use std::{io, os::windows::io::AsRawHandle};
use tokio::{
    io::AsyncWriteExt,
    net::windows::named_pipe::{NamedPipeServer, ServerOptions},
};
use windows::Win32::{Foundation::HANDLE, System::Pipes::GetNamedPipeClientProcessId};

const REOPENED_PIPE_INSTANCES: usize = 4;

/// Delivers a configuration once to a member of the engine's job. Only the
/// address of this temporary pipe is part of the engine's command line.
pub(crate) struct PrivateInput {
    address: String,
    server: NamedPipeServer,
    additional: Vec<NamedPipeServer>,
    payload: Vec<u8>,
}

impl PrivateInput {
    pub(crate) fn open(payload: Vec<u8>) -> io::Result<Self> {
        Self::open_mode(payload, false)
    }

    pub(crate) fn open_repeated(payload: Vec<u8>) -> io::Result<Self> {
        Self::open_mode(payload, true)
    }

    fn open_mode(payload: Vec<u8>, repeated: bool) -> io::Result<Self> {
        use base64::Engine as _;
        use ring::rand::{SecureRandom, SystemRandom};

        let mut nonce = [0; 24];
        SystemRandom::new()
            .fill(&mut nonce)
            .map_err(|_| unavailable())?;
        let nonce = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(nonce);
        let address = format!(r"\\.\pipe\quietdlp-input-{nonce}");
        let server = make_server(&address, true, repeated)?;
        let additional = if repeated {
            (1..REOPENED_PIPE_INSTANCES)
                .map(|_| make_server(&address, false, true))
                .collect::<io::Result<_>>()?
        } else {
            Vec::new()
        };
        Ok(Self {
            address,
            server,
            additional,
            payload,
        })
    }

    pub(crate) fn address(&self) -> &str {
        &self.address
    }

    pub(crate) async fn deliver(mut self, allowed: impl Fn(u32) -> bool) -> io::Result<()> {
        loop {
            self.server.connect().await.map_err(|_| unavailable())?;
            if client_allowed(&self.server, &allowed) {
                return self
                    .server
                    .write_all(&self.payload)
                    .await
                    .map_err(|_| unavailable());
            }
            self.server.disconnect().map_err(|_| unavailable())?;
        }
    }

    /// The pinned video engine reopens the same cookie path to check access,
    /// load cookies and save them. Simultaneous listeners let it reopen
    /// without waiting for the preceding connection to be noticed and closed.
    pub(crate) async fn deliver_repeated(
        self,
        allowed: impl Fn(u32) -> bool + Send + Sync + 'static,
    ) -> io::Result<()> {
        use std::sync::Arc;
        let allowed = Arc::new(allowed);
        let payload = Arc::new(self.payload);
        let mut clients = tokio::task::JoinSet::new();
        for mut server in std::iter::once(self.server).chain(self.additional) {
            let allowed = allowed.clone();
            let payload = payload.clone();
            clients.spawn(async move {
                loop {
                    server.connect().await.map_err(|_| unavailable())?;
                    if client_allowed(&server, |id| allowed(id)) {
                        // The access check and write-back connection may close before this write.
                        let _ = server.write_all(&payload).await;
                        return Ok::<(), io::Error>(());
                    }
                    server.disconnect().map_err(|_| unavailable())?;
                }
            });
        }
        while let Some(result) = clients.join_next().await {
            result.map_err(|_| unavailable())??;
        }
        Err(unavailable())
    }
}

fn client_allowed(server: &NamedPipeServer, allowed: impl Fn(u32) -> bool) -> bool {
    let mut id = 0;
    let handle = HANDLE(server.as_raw_handle());
    let queried = unsafe { GetNamedPipeClientProcessId(handle, &mut id) };
    queried.is_ok() && allowed(id)
}

fn make_server(address: &str, first: bool, repeated: bool) -> io::Result<NamedPipeServer> {
    ServerOptions::new()
        .first_pipe_instance(first)
        .max_instances(if repeated { REOPENED_PIPE_INSTANCES } else { 1 })
        .access_inbound(repeated)
        .out_buffer_size(512_000)
        .reject_remote_clients(true)
        .create(address)
        .map_err(|_| unavailable())
}

fn unavailable() -> io::Error {
    io::Error::other("session_transport_unavailable")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{path::Path, time::Duration};

    #[tokio::test]
    async fn private_input_rejects_an_unrelated_process() {
        let input = PrivateInput::open(b"synthetic".to_vec()).unwrap();
        let outsider = std::fs::File::open(input.address()).unwrap();
        let (checked, result) = tokio::sync::oneshot::channel();
        let checked = std::cell::RefCell::new(Some(checked));
        let operation = input.deliver(|id| {
            if let Some(checked) = checked.borrow_mut().take() {
                let _ = checked.send(id);
            }
            false
        });
        let read = tokio::task::spawn_blocking(move || {
            use std::io::Read;
            let mut bytes = Vec::new();
            let _ = (&outsider).read_to_end(&mut bytes);
            bytes
        });
        tokio::select! {
            biased;
            result = operation => panic!("unexpected transfer: {result:?}"),
            assertion = async {
                assert_eq!(result.await.unwrap(), std::process::id());
                assert!(read.await.unwrap().is_empty());
            } => assertion,
            _ = tokio::time::sleep(Duration::from_secs(5)) => panic!("pipe test timed out")
        }
    }

    #[tokio::test]
    #[ignore = "requires the pinned gallery-dl Windows executable"]
    async fn private_input_delivers_to_the_managed_process() {
        let home = std::env::temp_dir().join("quietdlp-test-private-input");
        std::fs::create_dir_all(&home).unwrap();
        let pool = crate::scratch::ScratchPool::open(home).unwrap();
        let work = pool.create().unwrap();
        let engine = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../app/src-tauri/resources/engines/gallery-dl.exe")
            .canonicalize()
            .unwrap();
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../spec/engines.json")).unwrap();
        let expected = manifest["gallery-dl.exe"]["sha256"].as_str().unwrap();
        let _verified = crate::engines::VerifiedBinary::open(&engine, expected).unwrap();
        let cookies = PrivateInput::open(
            b"# Netscape HTTP Cookie File\nexample.invalid\tFALSE\t/\tTRUE\t0\tfixture\tsynthetic\n"
                .to_vec(),
        ).unwrap();
        let config = serde_json::json!({
            "extractor": {"proxy-env": false, "cookies-update": false, "cookies": cookies.address()},
        });
        let input = PrivateInput::open(serde_json::to_vec(&config).unwrap()).unwrap();
        let args = [
            "--config-ignore".into(),
            "--config-strict".into(),
            "--config-json".into(),
            input.address().into(),
            "--no-download".into(),
            "--print".into(),
            "prepare:{filename}".into(),
            "--".into(),
            "https://example.invalid/synthetic.png".into(),
        ];
        let result = crate::capture::private_metadata(
            &engine,
            &args,
            work.path(),
            Duration::from_secs(20),
            (input, Some(cookies)),
            |_| {},
        )
        .await;
        work.finish().unwrap();
        let (status, output) = result.unwrap();
        assert!(status.success());
        assert_eq!(output, "synthetic\n");
    }

    #[tokio::test]
    #[ignore = "uses the pinned video engine and a local synthetic HTTP listener"]
    async fn video_engine_can_read_a_cookie_from_a_reopened_private_pipe() {
        use tokio::io::AsyncReadExt;

        let engine = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../app/src-tauri/resources/engines/yt-dlp.exe")
            .canonicalize()
            .unwrap();
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../spec/engines.json")).unwrap();
        let expected = manifest["yt-dlp.exe"]["sha256"].as_str().unwrap();
        let _verified = crate::engines::VerifiedBinary::open(&engine, expected).unwrap();
        let pool = crate::scratch::ScratchPool::open(
            std::env::temp_dir().join("quietdlp-test-video-cookie"),
        )
        .unwrap();
        let work = pool.create().unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}/fixture.mp4", listener.local_addr().unwrap());
        let requests = std::cell::Cell::new(0);
        let site = async {
            loop {
                let (mut connection, _) = listener.accept().await.unwrap();
                let mut head = Vec::new();
                while !head.ends_with(b"\r\n\r\n") {
                    assert!(head.len() < 16_384);
                    head.push(connection.read_u8().await.unwrap());
                }
                let head = String::from_utf8_lossy(&head);
                assert!(
                    head.lines()
                        .any(|line| line.eq_ignore_ascii_case("cookie: fixture=synthetic"))
                );
                requests.set(requests.get() + 1);
                let header = b"HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: 4\r\nConnection: close\r\n\r\n";
                connection.write_all(header).await.unwrap();
                if !head.starts_with("HEAD ") {
                    connection.write_all(b"test").await.unwrap();
                }
            }
        };
        let input = PrivateInput::open_repeated(
            b"# Netscape HTTP Cookie File\n127.0.0.1\tFALSE\t/\tFALSE\t0\tfixture\tsynthetic\n"
                .to_vec(),
        )
        .unwrap();
        let mut args = crate::probe::media_arguments(&engine);
        args.extend([
            "--cookies".into(),
            input.address().into(),
            "--proxy".into(),
            "".into(),
            "--no-simulate".into(),
            "--print".into(),
            "after_move:id".into(),
            "--output".into(),
            "verified.%(ext)s".into(),
            "--".into(),
            address,
        ]);
        let engine_run = crate::capture::video_metadata(
            &engine,
            &args,
            work.path(),
            Duration::from_secs(15),
            input,
            |line| eprintln!("engine: {line}"),
        );
        let (status, stdout) = tokio::select! {
            result = engine_run => result.unwrap(),
            _ = site => panic!("the fixture should stay available throughout the transfer"),
        };
        assert!(requests.get() >= 1);
        assert!(status.success(), "{status}");
        assert_eq!(stdout.trim(), "fixture");
        assert_eq!(
            std::fs::read(work.path().join("verified.mp4")).unwrap(),
            b"test"
        );
        work.finish().unwrap();
    }
}
