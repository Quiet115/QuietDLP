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
use std::{collections::HashSet, io, path::Path, time::Duration};

const GALLERY_PREVIEW_LIMIT: usize = 100;

#[derive(Debug, Serialize)]
pub struct GalleryPreview {
    pub count: usize,
    pub limited: bool,
    pub examples: Vec<String>,
}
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

    /// List photos without fetching the image URLs or exposing them to the UI.
    pub async fn inspect_gallery(
        &self,
        address: &str,
        proxy: Option<&str>,
    ) -> io::Result<GalleryPreview> {
        let address = web_url(address).ok_or_else(|| io::Error::other("invalid_url"))?;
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
        let engine = self.0.engine.with_file_name("gallery-dl.exe");
        if !engine.is_file() {
            return Err(io::Error::other("engine_missing"));
        }
        let work = self.0.scratch.create()?;
        let mut args = [
            "--config-ignore",
            "--no-input",
            "--no-colors",
            "--no-postprocessors",
            "--dump-json",
            "--http-timeout",
            "10",
            "--retries",
            "0",
            "--range",
        ]
        .map(str::to_owned)
        .to_vec();
        args.push(format!("1-{}", GALLERY_PREVIEW_LIMIT + 1));
        if let Some(proxy) = proxy {
            args.extend(["--proxy".into(), proxy]);
        }
        args.extend(["--".into(), address]);

        let captured =
            capture::metadata(&engine, &args, work.path(), Duration::from_secs(45), |_| {}).await;
        work.finish()
            .map_err(|_| io::Error::other("probe_cleanup_failed"))?;
        let (status, json) = captured.map_err(|error| {
            if error.kind() == io::ErrorKind::TimedOut {
                io::Error::other("probe_timeout")
            } else {
                error
            }
        })?;
        if !status.success() {
            return Err(io::Error::other("gallery_probe_failed"));
        }
        parse_gallery_preview(&json)
    }
}

fn parse_gallery_preview(json: &str) -> io::Result<GalleryPreview> {
    use serde_json::Value;

    let rows: Vec<Value> =
        serde_json::from_str(json).map_err(|_| io::Error::other("probe_invalid_data"))?;
    let mut candidate_count = 0;
    let mut urls = HashSet::new();
    let mut examples = Vec::new();
    for row in rows.into_iter().filter(|row| row[0].as_u64() == Some(3)) {
        candidate_count += 1;
        if candidate_count > GALLERY_PREVIEW_LIMIT {
            break;
        }
        let Some(extension) = row[2]["extension"].as_str().map(str::to_ascii_lowercase) else {
            continue;
        };
        if !matches!(
            extension.as_str(),
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "avif" | "heic" | "bmp"
        ) {
            continue;
        }
        let Some(url) = row[1].as_str().and_then(web_url) else {
            continue;
        };
        if !urls.insert(url) || examples.len() == 5 {
            continue;
        }
        let base = row[2]["filename"]
            .as_str()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or("photo");
        let base: String = base
            .chars()
            .filter(|c| !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
            .take(100)
            .collect();
        examples.push(qdlp_core::names::windows_name(&format!(
            "{base}.{extension}"
        )));
    }
    let limited = candidate_count > GALLERY_PREVIEW_LIMIT;
    if urls.is_empty() && !limited {
        return Err(io::Error::other("gallery_no_photos"));
    }
    Ok(GalleryPreview {
        count: urls.len(),
        limited,
        examples,
    })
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

#[cfg(test)]
mod gallery_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn gallery_preview_only_reports_unique_web_photos_and_safe_names() {
        let json = json!([
            [1, "https://example.test/post"],
            [2, {"title":"Synthetic gallery"}],
            [3, "https://example.test/red.png", {"filename":"../CON", "extension":"PNG"}],
            [3, "https://example.test/red.png", {"filename":"duplicate", "extension":"png"}],
            [3, "https://example.test/audio.m4a", {"filename":"audio", "extension":"m4a"}],
            [3, "file:///C:/test.jpg", {"filename":"test", "extension":"jpg"}],
            [3, "https://user:secret@example.test/photo.jpg", {"filename":"photo", "extension":"jpg"}],
            [3, "https://example.test/external?id=private", {"filename":"Second photo", "extension":"webp"}]
        ]);
        let result = parse_gallery_preview(&json.to_string()).unwrap();
        assert_eq!(result.count, 2);
        assert!(!result.limited);
        assert_eq!(result.examples[1], "Second photo.webp");
        assert!(!result.examples[0].contains(['/', '\\']));
        let public = serde_json::to_string(&result).unwrap();
        assert!(!public.contains("private"));
        assert!(!public.contains("https:"));
    }

    #[test]
    fn gallery_preview_rejects_malformed_data_and_marks_a_bounded_response() {
        assert!(parse_gallery_preview("{}").is_err());
        assert!(parse_gallery_preview("[]").is_err());
        let rows = (0..101).map(|index| json!([3,format!("https://example.test/{index}.jpg"),{"filename":index.to_string(),"extension":"jpg"}])).collect::<Vec<_>>();
        let result = parse_gallery_preview(&serde_json::to_string(&rows).unwrap()).unwrap();
        assert_eq!(result.count, 100);
        assert!(result.limited);
        assert_eq!(result.examples.len(), 5);
        assert_eq!(result.examples[0], "0.jpg");
        let rows = (0..101)
            .map(|index| json!([3,format!("https://example.test/{index}.m4a"),{"extension":"m4a"}]))
            .collect::<Vec<_>>();
        let limited = parse_gallery_preview(&serde_json::to_string(&rows).unwrap()).unwrap();
        assert_eq!(limited.count, 0);
        assert!(limited.limited);
    }

    #[tokio::test]
    #[ignore = "requires the packaged gallery engine and a loopback socket"]
    async fn gallery_probe_uses_the_pinned_engine_without_requesting_the_photo() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let engines = root.join("app/src-tauri/resources/engines");
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../spec/engines.json")).unwrap();
        let expected = manifest["gallery-dl.exe"]["sha256"].as_str().unwrap();
        let _verified =
            crate::engines::VerifiedBinary::open(&engines.join("gallery-dl.exe"), expected)
                .unwrap();
        let work = crate::storage::temporary(&root.join("test-data"), "gallery-probe-real");
        std::fs::create_dir(&work).unwrap();
        let service = ProbeService::open(engines.join("yt-dlp.exe"), work).unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = format!("http://{}/synthetic.png", listener.local_addr().unwrap());

        let preview = service.inspect_gallery(&address, None).await.unwrap();

        assert_eq!(preview.count, 1);
        assert_eq!(preview.examples, ["synthetic.png"]);
        assert!(!preview.limited);
        assert!(!service.cleanup_pending());
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
    }
}
