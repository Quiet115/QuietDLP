use crate::process::ManagedProcess;
use qdlp_core::{
    errors::{append_log, friendly_key, sanitize_log},
    input::web_url,
    selection::{Playlist, playlist},
};
use serde::Serialize;
use std::{io, path::Path, time::Duration};
use tokio::sync::mpsc;
#[derive(Debug, Clone, Copy)]
pub enum ProbeMode {
    Single,
    Playlist,
}
#[derive(Debug, Serialize)]
pub struct ProbeInfo {
    pub media: Option<serde_json::Value>,
    pub playlist: Option<Playlist>,
    pub warnings: String,
}
struct ProbeInner {
    engine: std::path::PathBuf,
    scratch: crate::scratch::ScratchPool,
    slots: qdlp_core::gate::Gate,
}
#[derive(Clone)]
pub struct ProbeService(std::sync::Arc<ProbeInner>);
impl ProbeService {
    pub fn open(engine: std::path::PathBuf, work: std::path::PathBuf) -> io::Result<Self> {
        Ok(Self(std::sync::Arc::new(ProbeInner {
            engine,
            scratch: crate::scratch::ScratchPool::open(work)?,
            slots: qdlp_core::gate::Gate::new(1),
        })))
    }
    pub fn busy(&self) -> bool {
        self.0.slots.in_use() > 0
    }
    pub fn cleanup_pending(&self) -> bool {
        self.0.scratch.cleanup_pending()
    }
    pub async fn inspect(&self, address: &str, mode: ProbeMode) -> io::Result<ProbeInfo> {
        let _permit = self
            .0
            .slots
            .try_acquire()
            .ok_or_else(|| io::Error::other("probe_busy"))?;
        let work = self.0.scratch.create()?;
        let result = probe(
            &self.0.engine,
            address,
            work.path(),
            mode,
            Duration::from_secs(60),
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
    let address = web_url(address).ok_or_else(|| io::Error::other("invalid_url"))?;
    if !engine.is_file() {
        return Err(io::Error::other("engine_missing"));
    }
    std::fs::create_dir_all(work)?;
    let mut args = media_arguments(engine);
    args.extend([
        "--dump-single-json".into(),
        "--skip-download".into(),
        "--no-progress".into(),
    ]);
    match mode {
        ProbeMode::Single => args.push("--no-playlist".into()),
        ProbeMode::Playlist => args.extend([
            "--yes-playlist".into(),
            "--flat-playlist".into(),
            "--playlist-end".into(),
            "1001".into(),
        ]),
    }
    args.extend(["--".into(), address]);
    let (out, mut stdout) = mpsc::channel(8);
    let (err, mut stderr) = mpsc::channel(16);
    let mut child = ManagedProcess::spawn_metadata(engine, &args, work, out, err)?;
    let operation = async {
        let mut text = String::new();
        let mut warnings = String::new();
        let mut failure = "download_failed";
        let mut reading_out = true;
        let mut reading_err = true;
        let status = loop {
            tokio::select! {
             line=stdout.recv(),if reading_out=>if let Some(line)=line{text.push_str(&line);text.push('\n');}else{reading_out=false;},
             line=stderr.recv(),if reading_err=>if let Some(line)=line{diagnostic(&line,&mut warnings,&mut failure);}else{reading_err=false;},
             result=child.wait()=>break result?,
            }
        };
        while let Ok(line) = stdout.try_recv() {
            text.push_str(&line);
            text.push('\n');
        }
        while let Ok(line) = stderr.try_recv() {
            diagnostic(&line, &mut warnings, &mut failure);
        }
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
                (qdlp_core::media::media_probe(&text), None)
            }
            ProbeMode::Playlist => (None, playlist(&text, None)),
        };
        if media.is_none() && list.is_none() {
            return Err(io::Error::other("probe_invalid_data"));
        }
        Ok(ProbeInfo {
            media,
            playlist: list,
            warnings,
        })
    };
    match tokio::time::timeout(budget, operation).await {
        Ok(result) => result,
        Err(_) => {
            child.cancel().await?;
            Err(io::Error::other("probe_timeout"))
        }
    }
}
fn diagnostic(line: &str, warnings: &mut String, failure: &mut &'static str) {
    if line.starts_with("ERROR:") {
        *failure = friendly_key(line);
    }
    let clean = sanitize_log(line);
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
