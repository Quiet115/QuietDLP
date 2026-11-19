use crate::{
    capture,
    engines::{DownloadExecutable, EngineManager},
};
use qdlp_core::{
    errors::{DiagnosticFilter, append_log, friendly_key},
    input::web_url,
    selection::{Playlist, playlist},
};
use serde::Serialize;
use std::{io, path::Path, time::Duration};
#[derive(Debug, Clone, Copy)]
pub enum ProbeMode {
    Single,
    Playlist,
    Follow,
}
#[derive(Debug, Serialize)]
pub struct ProbeInfo {
    pub media: Option<serde_json::Value>,
    pub playlist: Option<Playlist>,
    pub warnings: String,
}
struct ProbeInner {
    engine: std::path::PathBuf,
    managed_engine: Option<std::sync::Arc<EngineManager>>,
    scratch: crate::scratch::ScratchPool,
    slots: qdlp_core::gate::Gate,
}
#[derive(Clone)]
pub struct ProbeService(std::sync::Arc<ProbeInner>);
impl ProbeService {
    pub fn open(engine: std::path::PathBuf, work: std::path::PathBuf) -> io::Result<Self> {
        Ok(Self(std::sync::Arc::new(ProbeInner {
            engine,
            managed_engine: None,
            scratch: crate::scratch::ScratchPool::open(work)?,
            slots: qdlp_core::gate::Gate::new(1),
        })))
    }
    pub fn with_managed_engine(
        mut self,
        manager: std::sync::Arc<EngineManager>,
    ) -> io::Result<Self> {
        let inner = std::sync::Arc::get_mut(&mut self.0)
            .ok_or_else(|| io::Error::other("probe service already shared"))?;
        inner.managed_engine = Some(manager);
        Ok(self)
    }
    pub fn busy(&self) -> bool {
        self.0.slots.in_use() > 0
    }
    pub fn cleanup_pending(&self) -> bool {
        self.0.scratch.cleanup_pending()
    }
    pub fn quarantined_scratch(&self) -> bool {
        self.0.scratch.quarantined()
    }
    pub async fn inspect(&self, address: &str, mode: ProbeMode) -> io::Result<ProbeInfo> {
        self.inspect_with_proxy(address, mode, None).await
    }
    pub async fn inspect_with_proxy(
        &self,
        address: &str,
        mode: ProbeMode,
        proxy: Option<&str>,
    ) -> io::Result<ProbeInfo> {
        let proxy = proxy
            .map(|text| {
                qdlp_core::input::proxy_url(text).ok_or_else(|| io::Error::other("invalid_proxy"))
            })
            .transpose()?;
        let _permit = self
            .0
            .slots
            .try_acquire()
            .ok_or_else(|| io::Error::other("probe_busy"))?;
        let executable =
            DownloadExecutable::open(&self.0.engine, self.0.managed_engine.as_ref()).await?;
        let work = self.0.scratch.create()?;
        let result = probe_with_resources(
            executable.path(),
            &self.0.engine,
            address,
            work.path(),
            mode,
            Duration::from_secs(60),
            proxy.as_deref(),
        )
        .await;
        work.finish()
            .map_err(|_| io::Error::other("probe_cleanup_failed"))?;
        result
    }
}
/// The application chooses the work directory and binaries; web input cannot choose paths or options.
pub async fn probe(
    engine: &Path,
    address: &str,
    work: &Path,
    mode: ProbeMode,
    budget: Duration,
) -> io::Result<ProbeInfo> {
    probe_with_proxy(engine, address, work, mode, budget, None).await
}
pub async fn probe_with_proxy(
    engine: &Path,
    address: &str,
    work: &Path,
    mode: ProbeMode,
    budget: Duration,
    proxy: Option<&str>,
) -> io::Result<ProbeInfo> {
    probe_with_resources(engine, engine, address, work, mode, budget, proxy).await
}
async fn probe_with_resources(
    engine: &Path,
    bundled_companions: &Path,
    address: &str,
    work: &Path,
    mode: ProbeMode,
    budget: Duration,
    proxy: Option<&str>,
) -> io::Result<ProbeInfo> {
    let proxy = proxy
        .map(|text| {
            qdlp_core::input::proxy_url(text).ok_or_else(|| io::Error::other("invalid_proxy"))
        })
        .transpose()?;
    let address = web_url(address).ok_or_else(|| io::Error::other("invalid_url"))?;
    if !engine.is_file() {
        return Err(io::Error::other("engine_missing"));
    }
    std::fs::create_dir_all(work)?;
    let mut args = media_arguments(bundled_companions);
    if let Some(proxy) = proxy {
        args.extend(["--proxy".into(), proxy]);
    }
    args.extend([
        "--dump-single-json".into(),
        "--skip-download".into(),
        "--no-progress".into(),
    ]);
    match mode {
        ProbeMode::Single => args.push("--no-playlist".into()),
        ProbeMode::Playlist | ProbeMode::Follow => args.extend([
            "--yes-playlist".into(),
            "--flat-playlist".into(),
            "--playlist-end".into(),
            "1001".into(),
        ]),
    }
    args.extend(["--".into(), address.clone()]);
    let mut warnings = String::new();
    let mut failure = "download_failed";
    let mut filter = DiagnosticFilter::default();
    let captured = capture::metadata(engine, &args, work, budget, |line| {
        diagnostic(line, &mut warnings, &mut failure, &mut filter);
    })
    .await;
    let (status, text) = captured.map_err(|error| {
        if error.kind() == io::ErrorKind::TimedOut {
            io::Error::other("probe_timeout")
        } else {
            error
        }
    })?;
    if !status.success() {
        return Err(io::Error::other(failure));
    }
    let root: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| io::Error::other("probe_invalid_data"))?;
    let (media, list) = match mode {
        ProbeMode::Single => {
            if !root["title"].is_string() && !root["id"].is_string() {
                return Err(io::Error::other("probe_invalid_data"));
            }
            (
                qdlp_core::media::media_probe_with_names(&text, crate::languages::english_name),
                None,
            )
        }
        ProbeMode::Playlist => (None, playlist(&text, Some(&address))),
        ProbeMode::Follow => (None, playlist(&text, None)),
    };
    if media.is_none() && list.is_none() {
        return Err(io::Error::other("probe_invalid_data"));
    }
    Ok(ProbeInfo {
        media,
        playlist: list,
        warnings,
    })
}
fn diagnostic(
    line: &str,
    warnings: &mut String,
    failure: &mut &'static str,
    filter: &mut DiagnosticFilter,
) {
    if line.starts_with("ERROR:") {
        *failure = friendly_key(line);
    }
    let clean = filter.sanitize(line);
    if !clean.is_empty() {
        *warnings = append_log(warnings, &clean);
    }
}
pub(crate) fn media_arguments(engine: &Path) -> Vec<String> {
    let mut args = [
        "--ignore-config",
        "--no-cache-dir",
        "--no-js-runtimes",
        "--no-remote-components",
        "--no-plugin-dirs",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    if let Some(dir) = engine.parent() {
        if dir.join("ffmpeg.exe").is_file() {
            args.extend([
                "--ffmpeg-location".into(),
                dir.to_string_lossy().into_owned(),
            ]);
        }
        if dir.join("qjs.exe").is_file() {
            args.extend([
                "--js-runtimes".into(),
                format!("quickjs:{}", dir.join("qjs.exe").display()),
            ]);
        }
    }
    args
}
