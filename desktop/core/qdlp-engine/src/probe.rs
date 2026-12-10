use crate::{
    capture,
    engines::{DownloadExecutable, EngineManager},
    gallery::PhotoAsset,
};
use qdlp_core::{
    errors::{DiagnosticFilter, append_log, friendly_key, no_video},
    input::web_url,
    selection::{PLAYLIST_PREVIEW_LIMIT, Playlist, PlaylistEntry, playlist},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    io,
    path::Path,
    time::Duration,
};

const GALLERY_PREVIEW_LIMIT: usize = crate::queue::MAX_GROUP_ENTRIES;

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GalleryTarget {
    #[default]
    Gallery,
    ProfilePhoto,
    ProfileBanner,
}

#[derive(Debug, Serialize)]
pub struct GalleryPreview {
    pub count: usize,
    pub limited: bool,
    pub scanned_limit: usize,
    pub examples: Vec<String>,
    pub can_include_original_audio: bool,
}

pub struct GallerySelection {
    pub(crate) address: String,
    pub(crate) photos: Vec<PhotoAsset>,
    pub(crate) videos: Vec<PlaylistEntry>,
    pub(crate) photo_identities: BTreeMap<String, String>,
    pub(crate) proxy: Option<String>,
    pub(crate) can_include_original_audio: bool,
    pub(crate) limited: bool,
    pub(crate) discarded_rows: bool,
}

impl GallerySelection {
    fn require_photos(self) -> io::Result<Self> {
        if self.photos.is_empty() && !self.limited {
            return Err(io::Error::other("gallery_no_photos"));
        }
        Ok(self)
    }

    pub fn preview(&self) -> GalleryPreview {
        GalleryPreview {
            count: self.photos.len(),
            limited: self.limited,
            scanned_limit: GALLERY_PREVIEW_LIMIT,
            can_include_original_audio: self.can_include_original_audio,
            examples: self
                .photos
                .iter()
                .take(5)
                .map(|photo| photo.filename.clone())
                .collect(),
        }
    }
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
pub enum MediaInspection {
    Media(ProbeInfo),
    Gallery(GallerySelection),
}

#[derive(Debug)]
struct VideoUnavailable(&'static str);

impl std::fmt::Display for VideoUnavailable {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.0)
    }
}

impl std::error::Error for VideoUnavailable {}

struct ProbeInner {
    engine: std::path::PathBuf,
    managed_engine: Option<std::sync::Arc<EngineManager>>,
    managed_gallery: Option<std::sync::Arc<EngineManager>>,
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
            managed_gallery: None,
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
    pub fn with_managed_gallery(
        mut self,
        manager: std::sync::Arc<EngineManager>,
    ) -> io::Result<Self> {
        let inner = std::sync::Arc::get_mut(&mut self.0)
            .ok_or_else(|| io::Error::other("probe service already shared"))?;
        inner.managed_gallery = Some(manager);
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

    pub async fn trim_frames(
        &self,
        storyboard: &crate::storyboard::TrimStoryboard,
        start: &str,
        end: &str,
    ) -> io::Result<Vec<crate::storyboard::TrimFrame>> {
        let _permit = self
            .0
            .slots
            .try_acquire()
            .ok_or_else(|| io::Error::other("probe_busy"))?;
        storyboard
            .render(
                start,
                end,
                &self.0.engine.with_file_name("ffmpeg.exe"),
                &self.0.engine.with_file_name("ffprobe.exe"),
                &self.0.scratch,
            )
            .await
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
        self.inspect_with_sessions(address, mode, proxy, None).await
    }

    pub async fn inspect_with_sessions(
        &self,
        address: &str,
        mode: ProbeMode,
        proxy: Option<&str>,
        sessions: Option<&crate::sessions::SessionStore>,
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
            (proxy.as_deref(), sessions),
        )
        .await;
        work.finish()
            .map_err(|_| io::Error::other("probe_cleanup_failed"))?;
        result
    }

    pub async fn inspect_media_or_gallery(
        &self,
        address: &str,
        proxy: Option<&str>,
    ) -> io::Result<MediaInspection> {
        self.inspect_media_or_gallery_with_sessions(address, proxy, None)
            .await
    }

    pub async fn inspect_media_or_gallery_with_sessions(
        &self,
        address: &str,
        proxy: Option<&str>,
        sessions: Option<&crate::sessions::SessionStore>,
    ) -> io::Result<MediaInspection> {
        let error = match self
            .inspect_with_sessions(address, ProbeMode::Single, proxy, sessions)
            .await
        {
            Ok(media) => return Ok(MediaInspection::Media(media)),
            Err(error)
                if error
                    .get_ref()
                    .is_some_and(|cause| cause.is::<VideoUnavailable>()) =>
            {
                error
            }
            Err(error) => return Err(error),
        };
        let gallery = match sessions {
            Some(sessions) => {
                self.inspect_gallery_with_sessions(address, proxy, GalleryTarget::Gallery, sessions)
                    .await
            }
            None => self.inspect_gallery(address, proxy).await,
        };
        match gallery {
            Ok(gallery) if !gallery.photos.is_empty() => Ok(MediaInspection::Gallery(gallery)),
            Err(error) if error.to_string() == "probe_cleanup_failed" => Err(error),
            _ => Err(error),
        }
    }

    /// List photos without fetching the image URLs or exposing them to the UI.
    pub async fn inspect_gallery(
        &self,
        address: &str,
        proxy: Option<&str>,
    ) -> io::Result<GallerySelection> {
        self.inspect_gallery_target(address, proxy, GalleryTarget::Gallery)
            .await
    }

    pub async fn inspect_gallery_target(
        &self,
        address: &str,
        proxy: Option<&str>,
        target: GalleryTarget,
    ) -> io::Result<GallerySelection> {
        self.inspect_gallery_listing(address, proxy, target, None)
            .await?
            .require_photos()
    }

    pub async fn inspect_gallery_with_sessions(
        &self,
        address: &str,
        proxy: Option<&str>,
        target: GalleryTarget,
        sessions: &crate::sessions::SessionStore,
    ) -> io::Result<GallerySelection> {
        let credentials = matches!(target, GalleryTarget::Gallery).then_some(sessions);
        self.inspect_gallery_listing(address, proxy, target, credentials)
            .await?
            .require_photos()
    }

    pub(crate) async fn inspect_follow_gallery(
        &self,
        address: &str,
        proxy: Option<&str>,
    ) -> io::Result<GallerySelection> {
        self.inspect_gallery_listing(address, proxy, GalleryTarget::Gallery, None)
            .await
    }

    async fn inspect_gallery_listing(
        &self,
        address: &str,
        proxy: Option<&str>,
        target: GalleryTarget,
        sessions: Option<&crate::sessions::SessionStore>,
    ) -> io::Result<GallerySelection> {
        let address = web_url(address).ok_or_else(|| io::Error::other("invalid_url"))?;
        let (extractor_url, single_image) = match target {
            GalleryTarget::Gallery => (address.clone(), false),
            GalleryTarget::ProfilePhoto | GalleryTarget::ProfileBanner => {
                let profile = qdlp_core::sites::profile_photo(&address)
                    .ok_or_else(|| io::Error::other("profile_link_required"))?;
                let url = match target {
                    GalleryTarget::ProfileBanner => profile
                        .banner_url
                        .ok_or_else(|| io::Error::other("profile_banner_unavailable"))?,
                    _ => profile.avatar_url,
                };
                (url, true)
            }
        };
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
        let bundled = self.0.engine.with_file_name("gallery-dl.exe");
        let engine = DownloadExecutable::open(&bundled, self.0.managed_gallery.as_ref()).await?;
        if !engine.path().is_file() {
            return Err(io::Error::other("engine_missing"));
        }
        let work = self.0.scratch.create()?;
        // Only emit the fields the preview needs, without following child extractors.
        let mut args = [
            "--config-ignore",
            "--cache-file",
            ":memory:",
            "--no-input",
            "--no-colors",
            "--no-download",
            "--child-filter",
            "False",
            "--print",
            "prepare:[{_url!j},{filename!j},{extension!j},{category!j},{sha1!j}]",
            "--http-timeout",
            "10",
            "--retries",
            "0",
            "--range",
        ]
        .map(str::to_owned)
        .to_vec();
        args.push(if single_image {
            "1-1".into()
        } else {
            format!("1-{}", GALLERY_PREVIEW_LIMIT + 1)
        });
        let captured = capture_gallery(
            engine.path(),
            args,
            &extractor_url,
            proxy.as_deref(),
            work.path(),
            sessions,
        )
        .await;
        work.finish()
            .map_err(|_| io::Error::other("probe_cleanup_failed"))?;
        let (status, json, browser_session) = captured.map_err(|error| {
            if error.kind() == io::ErrorKind::TimedOut {
                io::Error::other("probe_timeout")
            } else {
                error
            }
        })?;
        if !status.success() {
            return Err(io::Error::other("gallery_probe_failed"));
        }
        let mut selection = parse_gallery_selection(&json, address, proxy)?;
        if browser_session {
            for photo in &mut selection.photos {
                photo.use_site_session = true;
            }
        }
        if single_image {
            selection.photos.truncate(1);
            selection.limited = false;
            selection.can_include_original_audio = false;
        }
        Ok(selection)
    }
}

async fn capture_gallery(
    engine: &Path,
    mut args: Vec<String>,
    address: &str,
    proxy: Option<&str>,
    work: &Path,
    sessions: Option<&crate::sessions::SessionStore>,
) -> io::Result<(std::process::ExitStatus, String, bool)> {
    #[cfg(not(windows))]
    let _ = sessions;
    #[cfg(windows)]
    if let (Some(sessions), Some(site)) = (sessions, crate::sessions::session_site(address))
        && let Some(GalleryCredentials {
            config,
            cookies,
            key,
        }) = gallery_credentials(sessions, &site)?
    {
        if proxy.is_some() {
            return Err(io::Error::other("session_proxy_conflict"));
        }
        let input = crate::private_input::PrivateInput::open(serde_json::to_vec(&config)?)?;
        let gate = crate::phone_gate::PhoneGate::start_for_site(&site)
            .await
            .map_err(|_| io::Error::other("session_transport_unavailable"))?;
        args.extend([
            "--config-strict".into(),
            "--config-json".into(),
            input.address().into(),
            "--proxy".into(),
            gate.proxy_url().into(),
            "--".into(),
            address.into(),
        ]);
        let browser_session = cookies.is_some();
        let captured = capture::private_metadata(
            engine,
            &args,
            work,
            Duration::from_secs(45),
            (input, cookies),
            |_| {},
        )
        .await;
        if gate.refused() {
            return Err(io::Error::other("session_site_changed"));
        }
        let (status, output) = captured?;
        if key.is_some_and(|key| output.contains(&key)) {
            return Err(io::Error::other("gallery_probe_failed"));
        }
        return Ok((status, gate.redact(&output), browser_session));
    }
    if let Some(proxy) = proxy {
        args.extend(["--proxy".into(), proxy.into()]);
    }
    args.extend(["--".into(), address.into()]);
    let (status, output) =
        capture::metadata(engine, &args, work, Duration::from_secs(45), |_| {}).await?;
    Ok((status, output, false))
}

#[cfg(windows)]
struct GalleryCredentials {
    config: serde_json::Value,
    cookies: Option<crate::private_input::PrivateInput>,
    key: Option<String>,
}

#[cfg(windows)]
fn gallery_credentials(
    sessions: &crate::sessions::SessionStore,
    site: &url::Url,
) -> io::Result<Option<GalleryCredentials>> {
    let key = sessions.site_key_for(site.as_str())?;
    let saved_cookies = sessions.browser_cookies_for_site(site)?;
    if key.is_none() && saved_cookies.is_empty() {
        return Ok(None);
    }
    let mut options = serde_json::Map::new();
    let mut key_to_filter = None;
    if let Some(key) = key {
        let category = qdlp_core::sites::site_category(site.as_str())
            .ok_or_else(|| io::Error::other("invalid_url"))?;
        options.insert(
            category,
            serde_json::json!({"user-id": key.user, "api-key": key.key}),
        );
        key_to_filter = Some(key.key);
    }
    let cookies = if saved_cookies.is_empty() {
        None
    } else {
        let pipe = crate::private_input::PrivateInput::open(cookie_jar(&saved_cookies)?)?;
        options.insert("cookies".into(), serde_json::json!(pipe.address()));
        Some(pipe)
    };
    options.insert("proxy-env".into(), false.into());
    options.insert("cookies-update".into(), false.into());
    Ok(Some(GalleryCredentials {
        config: serde_json::json!({"extractor": options}),
        cookies,
        key: key_to_filter,
    }))
}

#[cfg(windows)]
pub(crate) fn cookie_jar(cookies: &[crate::secrets::Cookie]) -> io::Result<Vec<u8>> {
    use std::fmt::Write as _;

    let mut text = "# Netscape HTTP Cookie File\n".to_owned();
    for cookie in cookies {
        writeln!(
            text,
            "{}\tFALSE\t{}\tTRUE\t{}\t{}\t{}",
            cookie.domain, cookie.path, cookie.expires, cookie.name, cookie.value,
        )
        .map_err(io::Error::other)?;
    }
    Ok(text.into_bytes())
}

fn parse_gallery_selection(
    json: &str,
    address: String,
    proxy: Option<String>,
) -> io::Result<GallerySelection> {
    use serde_json::Value;

    #[derive(Deserialize)]
    struct GalleryRow(
        Value,
        Value,
        Value,
        #[serde(default)] Value,
        #[serde(default)] Value,
    );

    let mut limited = false;
    let mut discarded_rows = false;
    let mut urls = HashSet::new();
    let mut photos = Vec::new();
    let mut videos = Vec::new();
    let mut photo_identities = BTreeMap::new();
    for (index, line) in json
        .lines()
        .filter(|line| !line.trim().is_empty())
        .enumerate()
    {
        if index == GALLERY_PREVIEW_LIMIT {
            limited = true;
            break;
        }
        let GalleryRow(url, name, extension, category, sha1) =
            serde_json::from_str(line).map_err(|_| io::Error::other("probe_invalid_data"))?;
        let base = name
            .as_str()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or("photo");
        let media = url.as_str().zip(extension.as_str());
        if let Some(photo) =
            media.and_then(|(url, extension)| PhotoAsset::new(&address, url, base, extension))
        {
            if !urls.insert(photo.address.clone()) {
                discarded_rows = true;
                continue;
            }
            if let Some(identity) = category
                .as_str()
                .zip(sha1.as_str())
                .and_then(|(category, sha1)| crate::gallery::gallery_identity(category, sha1))
            {
                photo_identities.insert(photo.address.clone(), identity);
            }
            photos.push(photo);
        } else if let Some(video) = media.and_then(|(url, extension)| {
            crate::gallery::listed_video(&address, url, base, extension)
        }) {
            if urls.insert(video.url.clone()) {
                videos.push(video);
            }
        } else {
            discarded_rows = true;
        }
    }
    let can_include_original_audio = photos.iter().all(|photo| photo.address != address);
    Ok(GallerySelection {
        address,
        photos,
        videos,
        photo_identities,
        proxy,
        can_include_original_audio,
        limited,
        discarded_rows,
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
    probe_with_resources(engine, engine, address, work, mode, budget, (proxy, None)).await
}
async fn probe_with_resources(
    engine: &Path,
    bundled_companions: &Path,
    address: &str,
    work: &Path,
    mode: ProbeMode,
    budget: Duration,
    (proxy, sessions): (Option<&str>, Option<&crate::sessions::SessionStore>),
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
    if let Some(proxy) = &proxy {
        args.extend(["--proxy".into(), proxy.clone()]);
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
            (PLAYLIST_PREVIEW_LIMIT + 1).to_string(),
        ]),
    }
    args.extend(["--".into(), address.clone()]);
    let mut warnings = String::new();
    let mut failure = ("download_failed", false);
    let mut filter = DiagnosticFilter::default();
    #[cfg(not(windows))]
    let _ = sessions;
    #[cfg(windows)]
    let session = if let (Some(sessions), Some(site)) =
        (sessions, crate::sessions::session_site(&address))
        && matches!(mode, ProbeMode::Single)
    {
        let cookies = sessions.browser_cookies_for_site(&site)?;
        (!cookies.is_empty()).then_some((site, cookies))
    } else {
        None
    };
    #[cfg(not(windows))]
    let authenticated = false;
    #[cfg(windows)]
    let authenticated = session.is_some();
    #[cfg(windows)]
    let private_capture = if let Some((site, cookies)) = session {
        if proxy.is_some() {
            return Err(io::Error::other("session_proxy_conflict"));
        }
        let input = crate::private_input::PrivateInput::open_repeated(cookie_jar(&cookies)?)?;
        let gate = crate::phone_gate::PhoneGate::start_for_site(&site)
            .await
            .map_err(|_| io::Error::other("session_transport_unavailable"))?;
        args.splice(
            0..0,
            [
                "--proxy".into(),
                gate.proxy_url().into(),
                "--cookies".into(),
                input.address().into(),
            ],
        );
        let result = capture::video_metadata(engine, &args, work, budget, input, |line| {
            if line.starts_with("ERROR:") {
                let key = friendly_key(line);
                failure = (
                    key,
                    matches!(key, "errUnsupported" | "download_failed") && no_video(line),
                );
            }
        })
        .await;
        if gate.refused() {
            return Err(io::Error::other("session_site_changed"));
        }
        let result = result.and_then(|(status, output)| {
            if !status.success() {
                return Ok((status, String::new()));
            }
            let mut value: serde_json::Value = serde_json::from_str(&output)
                .map_err(|_| io::Error::other("probe_invalid_data"))?;
            remove_cookie_metadata(&mut value);
            let safe = value.to_string();
            if cookies
                .iter()
                .any(|cookie| cookie.value.len() >= 8 && safe.contains(&cookie.value))
            {
                return Err(io::Error::other("probe_invalid_data"));
            }
            Ok((status, safe))
        });
        Some(result)
    } else {
        None
    };
    #[cfg(not(windows))]
    let private_capture = None;
    let captured = match private_capture {
        Some(result) => result,
        None => {
            capture::metadata(engine, &args, work, budget, |line| {
                diagnostic(line, &mut warnings, &mut failure, &mut filter);
            })
            .await
        }
    };
    let (status, text) = captured.map_err(|error| {
        if error.kind() == io::ErrorKind::TimedOut {
            io::Error::other("probe_timeout")
        } else {
            error
        }
    })?;
    if !status.success() {
        return Err(if failure.1 {
            io::Error::other(VideoUnavailable(failure.0))
        } else {
            io::Error::other(failure.0)
        });
    }
    let root: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| io::Error::other("probe_invalid_data"))?;
    let (media, list) = match mode {
        ProbeMode::Single => {
            if !root["title"].is_string() && !root["id"].is_string() {
                return Err(io::Error::other("probe_invalid_data"));
            }
            let mut media =
                qdlp_core::media::media_probe_with_names(&text, crate::languages::english_name);
            if authenticated && let Some(serde_json::Value::Object(media)) = &mut media {
                media.remove("thumbnail");
                media.remove("storyboard");
            }
            (media, None)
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

#[cfg(windows)]
fn remove_cookie_metadata(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            map.remove("cookies");
            map.remove("http_headers");
            map.values_mut().for_each(remove_cookie_metadata);
        }
        serde_json::Value::Array(array) => array.iter_mut().for_each(remove_cookie_metadata),
        _ => {}
    }
}
fn diagnostic(
    line: &str,
    warnings: &mut String,
    failure: &mut (&'static str, bool),
    filter: &mut DiagnosticFilter,
) {
    if line.starts_with("ERROR:") {
        let key = friendly_key(line);
        *failure = (
            key,
            matches!(key, "errUnsupported" | "download_failed") && no_video(line),
        );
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
        "--encoding",
        "utf-8",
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

    fn gallery_lines(rows: impl IntoIterator<Item = serde_json::Value>) -> String {
        rows.into_iter()
            .map(|row| row.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn parse_gallery_preview(data: &str) -> io::Result<GalleryPreview> {
        parse_gallery_selection(data, "https://example.test/post".into(), None)
            .and_then(GallerySelection::require_photos)
            .map(|selection| selection.preview())
    }

    #[cfg(windows)]
    #[tokio::test]
    #[ignore = "uses the pinned gallery engine and a local synthetic HTTPS gallery"]
    async fn saved_site_key_authenticates_a_gallery_over_the_private_pipe() {
        use crate::{
            engines::VerifiedBinary, phone_gate::site_gate_to_fixture,
            phone_receiver::PhoneIdentity, private_input::PrivateInput, sessions::SessionStore,
        };
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let pool = crate::scratch::ScratchPool::open(
            std::env::temp_dir().join("quietdlp-test-gallery-key"),
        )
        .unwrap();
        let work = pool.create().unwrap();
        let host = "photos.example.test";
        let address = format!("https://{host}/index.php?page=post&s=view&id=1");
        let site = crate::sessions::session_site(&address).unwrap();
        let store = SessionStore::open(work.path()).unwrap();
        let secret = "syntheticGallerySecret20261208";
        store.save_site_key(&address, "12345", secret).unwrap();
        let mut credentials = gallery_credentials(&store, &site).unwrap().unwrap();
        // Register an extractor instance for the fixture only. The credential
        // options below that instance are produced by the app's real store.
        credentials.config["extractor"]["gelbooru_v02"] =
            json!({"photos":{"root":format!("https://{host}")}});
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let local = listener.local_addr().unwrap();
        let gate = site_gate_to_fixture(host, local).await;
        let tls = PhoneIdentity::generate(local.ip()).unwrap().tls().unwrap();
        let checked_key = std::cell::Cell::new(false);
        let denied = std::cell::Cell::new(false);
        let serve = async {
            loop {
                let (stream, _) = listener.accept().await.unwrap();
                let mut stream = tls.accept(stream).await.unwrap();
                let mut head = Vec::new();
                while !head.ends_with(b"\r\n\r\n") {
                    assert!(head.len() < 16_384);
                    head.push(stream.read_u8().await.unwrap());
                }
                let head = std::str::from_utf8(&head).unwrap();
                let target = head
                    .lines()
                    .next()
                    .unwrap()
                    .split_ascii_whitespace()
                    .nth(1)
                    .unwrap();
                let url = url::Url::parse(&format!("https://{host}{target}")).unwrap();
                let query = url.query_pairs().collect::<BTreeMap<_, _>>();
                assert_eq!(query.get("page").map(|v| v.as_ref()), Some("dapi"));
                let authorized = query.get("api_key").is_some_and(|value| value == secret)
                    && query.get("user_id").is_some_and(|value| value == "12345");
                let body = if authorized {
                    checked_key.set(true);
                    format!(
                        r#"<posts count="1"><post id="1" file_url="https://{host}/sample.png" title="sample" tags="synthetic" created_at="Tue Dec 08 20:00:00 +0000 2026" md5="00000000000000000000000000000001" /></posts>"#
                    )
                } else {
                    denied.set(true);
                    "<error>Missing authentication</error>".into()
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(response.as_bytes()).await.unwrap();
                stream.shutdown().await.unwrap();
            }
        };
        let engine = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../app/src-tauri/resources/engines/gallery-dl.exe")
            .canonicalize()
            .unwrap();
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../spec/engines.json")).unwrap();
        let _verified = VerifiedBinary::open(
            &engine,
            manifest["gallery-dl.exe"]["sha256"].as_str().unwrap(),
        )
        .unwrap();
        let preview = async |config: serde_json::Value, cookies| {
            let input = PrivateInput::open(serde_json::to_vec(&config).unwrap()).unwrap();
            let args = [
                "--config-ignore".into(),
                "--config-strict".into(),
                "--config-json".into(),
                input.address().into(),
                "--proxy".into(),
                gate.proxy_url().into(),
                // Only the synthetic origin has this ephemeral certificate.
                "--no-check-certificate".into(),
                "--no-download".into(),
                "--print".into(),
                "prepare:[{_url!j},{filename!j},{extension!j},{category!j},{sha1!j}]".into(),
                "--".into(),
                address.clone(),
            ];
            assert!(args.iter().all(|arg| !arg.contains(secret)));
            capture::private_metadata(
                &engine,
                &args,
                work.path(),
                Duration::from_secs(15),
                (input, cookies),
                |line| eprintln!("{}", gate.redact(line)),
            )
            .await
            .unwrap()
        };
        let task = async {
            let mut without_key = credentials.config.clone();
            without_key["extractor"]
                .as_object_mut()
                .unwrap()
                .remove("photos");
            let (status, output) = preview(without_key, None).await;
            assert!(!status.success());
            assert!(output.trim().is_empty());
            assert!(denied.get());
            assert!(!checked_key.get());

            preview(credentials.config, credentials.cookies).await
        };
        let (status, output) = tokio::select! {
            result = task => result,
            _ = serve => panic!("fixture stopped before the preview completed"),
        };
        assert!(status.success(), "{status}");
        assert!(checked_key.get());
        assert!(!gate.refused());
        assert!(!output.contains(secret));
        let gallery = parse_gallery_selection(&output, address, None).unwrap();
        assert_eq!(gallery.photos.len(), 1);
        assert_eq!(
            gallery.photos[0].address,
            format!("https://{host}/sample.png")
        );
        work.finish().unwrap();
    }

    #[test]
    fn gallery_preview_only_reports_unique_web_photos_and_safe_names() {
        let data = gallery_lines([
            json!(["https://example.test/red.png", "../CON", "PNG"]),
            json!(["https://example.test/red.png", "duplicate", "png"]),
            json!(["https://example.test/audio.m4a", "audio", "m4a"]),
            json!(["file:///C:/test.jpg", "test", "jpg"]),
            json!(["https://user:secret@example.test/photo.jpg", "photo", "jpg"]),
            json!([
                "https://example.test/external?id=private",
                "Second photo 雪",
                "webp"
            ]),
        ]);
        let result = parse_gallery_preview(&data).unwrap();
        assert_eq!(result.count, 2);
        assert!(!result.limited);
        assert_eq!(result.examples[1], "Second photo 雪.webp");
        assert!(!result.examples[0].contains(['/', '\\']));
        let public = serde_json::to_string(&result).unwrap();
        assert!(!public.contains("private"));
        assert!(!public.contains("https:"));
    }

    #[test]
    fn gallery_preview_rejects_malformed_data_and_marks_a_bounded_response() {
        assert!(parse_gallery_preview("{}").is_err());
        assert!(parse_gallery_preview("[]").is_err());
        let rows = (0..=GALLERY_PREVIEW_LIMIT).map(|index| {
            json!([
                format!("https://example.test/{index}.jpg"),
                index.to_string(),
                "jpg"
            ])
        });
        let result = parse_gallery_preview(&gallery_lines(rows)).unwrap();
        assert_eq!(result.count, 1_000);
        assert_eq!(result.scanned_limit, 1_000);
        assert!(result.limited);
        assert_eq!(result.examples.len(), 5);
        assert_eq!(result.examples[0], "0.jpg");
        let complete = gallery_lines((0..GALLERY_PREVIEW_LIMIT).map(|index| {
            json!([
                format!("https://example.test/{index}.jpg"),
                index.to_string(),
                "jpg"
            ])
        }));
        let truncated = parse_gallery_preview(&format!("{complete}\n[")).unwrap();
        assert_eq!(truncated.count, GALLERY_PREVIEW_LIMIT);
        assert!(truncated.limited);
        let rows = (0..=GALLERY_PREVIEW_LIMIT)
            .map(|index| json!([format!("https://example.test/{index}.m4a"), null, "m4a"]));
        let limited = parse_gallery_preview(&gallery_lines(rows)).unwrap();
        assert_eq!(limited.count, 0);
        assert!(limited.limited);
    }

    #[tokio::test]
    async fn large_gallery_is_saved_at_the_group_limit_without_starting_offline() {
        use crate::queue::Queue;
        use qdlp_core::connectivity::NetworkState;

        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data");
        let root = crate::storage::temporary(&base, "gallery-group-limit");
        std::fs::create_dir(&root).unwrap();
        let open = || {
            let queue = Queue::open(
                root.join("state"),
                root.join("output"),
                root.join("unused"),
                1,
            )
            .unwrap();
            queue.configure_network(true, NetworkState::Offline);
            queue
        };
        let rows = (0..=GALLERY_PREVIEW_LIMIT).map(|index| {
            json!([
                format!("https://example.test/{index}.png"),
                index.to_string(),
                "png"
            ])
        });
        let gallery = parse_gallery_selection(
            &gallery_lines(rows),
            "https://example.test/post".into(),
            None,
        )
        .unwrap();
        let queue = open();
        assert!(
            queue
                .enqueue_gallery_with_original_audio(&gallery, GALLERY_PREVIEW_LIMIT)
                .is_err()
        );
        assert!(
            queue
                .enqueue_gallery(&gallery, GALLERY_PREVIEW_LIMIT + 1)
                .is_err()
        );
        assert!(queue.items().is_empty());
        let group = queue
            .enqueue_gallery(&gallery, GALLERY_PREVIEW_LIMIT)
            .unwrap();
        assert_eq!(group.ids.len(), GALLERY_PREVIEW_LIMIT);
        queue.shutdown().await;
        drop(queue);

        let queue = open();
        let restored = queue.items();
        assert_eq!(restored.len(), GALLERY_PREVIEW_LIMIT);
        assert_eq!(restored[0].title, "0.png");
        assert_eq!(restored[GALLERY_PREVIEW_LIMIT - 1].title, "999.png");
        assert!(restored.iter().all(|item| item.output.is_none()));
        queue.shutdown().await;
    }

    #[tokio::test]
    async fn requested_original_audio_is_the_last_job_of_the_same_saved_gallery() {
        use crate::queue::{Job, Queue, State};
        use qdlp_core::{connectivity::NetworkState, media::Kind};

        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data");
        let root = crate::storage::temporary(&base, "gallery-original-audio");
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("unused"), b"offline test cannot launch a process").unwrap();
        let open = || {
            let queue = Queue::open(
                root.join("state"),
                root.join("output"),
                root.join("unused"),
                1,
            )
            .unwrap();
            queue.configure_network(true, NetworkState::Offline);
            queue
        };
        let address = "https://example.test/post";
        let mut gallery = parse_gallery_selection(
            &json!(["https://example.test/photo.png", "photo", "png"]).to_string(),
            address.into(),
            Some("http://proxy.example.test:8080/".into()),
        )
        .unwrap();
        let queue = open();
        gallery.can_include_original_audio = false;
        assert!(
            queue
                .enqueue_gallery_with_original_audio(&gallery, 1)
                .is_err()
        );
        assert!(queue.items().is_empty());
        gallery.can_include_original_audio = true;
        let accepted = queue
            .enqueue_gallery_with_original_audio(&gallery, 1)
            .unwrap();
        assert_eq!(accepted.ids.len(), 2);
        queue.shutdown_checked().await.unwrap();
        drop(queue);
        let reopened = open();
        let rows = reopened.items();
        assert_eq!(rows.len(), 2);
        assert!(matches!(rows[0].job, Job::Photo { .. }));
        assert!(matches!(rows[1].job, Job::Download));
        assert_eq!(rows[1].quality.kind, Kind::Audio);
        assert_eq!(rows[1].quality.audio_format, "best");
        assert_eq!(rows[1].state, State::Paused);
        assert_eq!(rows[1].url, address);
        assert_eq!(rows[1].group.as_ref().unwrap().index, 1);
        assert_eq!(
            rows[1].group.as_ref().unwrap().id,
            rows[0].group.as_ref().unwrap().id
        );
        assert_eq!(rows[1].processing.proxy, rows[0].processing.proxy);
        assert!(rows[1].processing.proxy.is_some());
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

        let preview = service
            .inspect_gallery(&address, None)
            .await
            .unwrap()
            .preview();

        assert_eq!(preview.count, 1);
        assert_eq!(preview.examples, ["synthetic.png"]);
        assert!(!preview.limited);
        assert!(!service.cleanup_pending());
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
    }

    #[cfg(windows)]
    #[tokio::test]
    #[ignore = "uses the verified audio and video engines and a loopback server"]
    async fn gallery_with_original_audio_downloads_and_uses_the_saved_song() {
        use crate::{
            engines::VerifiedBinary,
            queue::{Queue, State},
        };
        use std::{fs, process::Command, sync::Arc};
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

        let desktop = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let root = crate::storage::temporary(&desktop.join("test-data"), "gallery-with-audio");
        fs::create_dir(&root).unwrap();
        let engines = desktop.join("app/src-tauri/resources/engines");
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../spec/engines.json")).unwrap();
        let verified = |name: &str| {
            VerifiedBinary::open(
                &engines.join(name),
                manifest[name]["sha256"].as_str().unwrap(),
            )
            .unwrap()
        };
        let yt_dlp = verified("yt-dlp.exe");
        let ffmpeg = verified("ffmpeg.exe");
        let ffprobe = verified("ffprobe.exe");
        let _qjs = verified("qjs.exe");
        for (source, output) in [
            ("color=red:s=128x96:d=0.04", "photo.png"),
            ("sine=frequency=440:duration=1", "song.wav"),
        ] {
            let generated = Command::new(ffmpeg.path())
                .current_dir(&root)
                .args([
                    "-nostdin", "-v", "error", "-f", "lavfi", "-i", source, "-threads", "1", output,
                ])
                .output()
                .unwrap();
            assert!(
                generated.status.success(),
                "{}",
                String::from_utf8_lossy(&generated.stderr)
            );
        }
        let photo = fs::read(root.join("photo.png")).unwrap();
        let expected_photo = photo.clone();
        let song = fs::read(root.join("song.wav")).unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let html = b"<!doctype html><title>Fixture</title><img src='/photo.png'><audio controls src='/song.wav'></audio>";
        let photos_only = b"<!doctype html><title>Photos</title><img src='/photo.png'>";
        let server = tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let mut socket = BufReader::new(socket);
                let mut first = String::new();
                if socket.read_line(&mut first).await.is_err() {
                    continue;
                }
                let (content_type, body): (_, &[u8]) = match first.split_ascii_whitespace().nth(1) {
                    Some("/post.html") => ("text/html", html),
                    Some("/photos-only.html") => ("text/html", photos_only),
                    Some("/photo.png") => ("image/png", &photo),
                    Some("/song.wav") => ("audio/wav", &song),
                    _ => ("text/plain", b""),
                };
                let status = if body.is_empty() {
                    "404 Not Found"
                } else {
                    "200 OK"
                };
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = socket.write_all(head.as_bytes()).await;
                if !first.starts_with("HEAD ") {
                    let _ = socket.write_all(body).await;
                }
                let _ = socket.shutdown().await;
            }
        });
        let gallery = |page: &str| {
            parse_gallery_selection(
                &json!([format!("{origin}/photo.png"), "photo", "png"]).to_string(),
                format!("{origin}/{page}"),
                None,
            )
            .unwrap()
        };
        let open = || {
            Queue::open_with_conversion(
                root.join("state"),
                root.join("output"),
                yt_dlp.path().into(),
                ffmpeg.path().into(),
                ffprobe.path().into(),
                2,
            )
            .unwrap()
        };
        let wait = |queue: Queue, id: String| async move {
            tokio::time::timeout(Duration::from_secs(30), async {
                loop {
                    let row = queue
                        .items()
                        .into_iter()
                        .find(|item| item.id == id)
                        .unwrap();
                    if matches!(row.state, State::Done | State::Canceled | State::Failed) {
                        break row;
                    }
                    tokio::time::sleep(Duration::from_millis(30)).await;
                }
            })
            .await
            .unwrap()
        };
        let queue = open();
        let accepted = queue
            .enqueue_gallery_with_original_audio(&gallery("post.html"), 1)
            .unwrap();
        let photo = wait(queue.clone(), accepted.ids[0].clone()).await;
        assert_eq!(photo.state, State::Done, "{:?}", photo.message);
        assert_eq!(
            fs::read(photo.output.unwrap().path).unwrap(),
            expected_photo
        );
        let audio = wait(queue.clone(), accepted.ids[1].clone()).await;
        assert_eq!(audio.state, State::Done, "{:?}", audio.message);
        assert!(audio.output.unwrap().strong_matches().unwrap());

        let without_audio = queue
            .enqueue_gallery_with_original_audio(&gallery("photos-only.html"), 1)
            .unwrap();
        let photo_only = wait(queue.clone(), without_audio.ids[0].clone()).await;
        let missing_audio = wait(queue.clone(), without_audio.ids[1].clone()).await;
        assert_eq!(photo_only.state, State::Done, "{:?}", photo_only.message);
        assert_eq!(
            fs::read(photo_only.output.unwrap().path).unwrap(),
            expected_photo
        );
        assert_eq!(missing_audio.state, State::Failed);
        assert!(missing_audio.output.is_none());
        server.abort();
        let available = queue
            .gallery_slideshow_inputs(&without_audio.ids[0])
            .unwrap();
        assert_eq!(available.photos.len(), 1);
        assert!(available.original_audio.is_none());
        let selected = queue.gallery_slideshow_inputs(&accepted.ids[0]).unwrap();
        let id = queue
            .enqueue_slideshow(
                selected.photos,
                Arc::new(selected.original_audio.unwrap()),
                0,
            )
            .unwrap();
        let video = wait(queue.clone(), id.clone()).await;
        assert_eq!(video.state, State::Done, "{:?}", video.message);
        let video = video.output.unwrap();
        assert!(video.strong_matches().unwrap());
        assert_eq!(video.path.extension().unwrap(), "mp4");
        queue.shutdown_checked().await.unwrap();
        drop(queue);
        let reopened = open();
        assert_eq!(reopened.items().len(), 5);
        assert_eq!(reopened.verified_output_path(&id).unwrap(), video.path);
    }

    #[cfg(windows)]
    #[tokio::test]
    #[ignore = "explicit gallery download verification with a loopback socket"]
    async fn gallery_queue_publishes_the_selected_photos_and_isolates_a_failed_photo() {
        use crate::queue::{Queue, State};
        use std::{fs, sync::Arc};
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

        const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
        const GIF: &[u8] = b"GIF89aabcdef";
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data");
        let root = crate::storage::temporary(&root, "gallery-queue-real");
        fs::create_dir(&root).unwrap();
        let destination = root.join("output");
        let queue = Queue::open(
            root.join("state"),
            destination.clone(),
            root.join("unused"),
            3,
        )
        .unwrap();
        fs::write(destination.join("photo.png"), b"existing file").unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let server_address = format!("http://{}", listener.local_addr().unwrap());
        let paths = Arc::new(std::sync::Mutex::new(Vec::new()));
        let requests = paths.clone();
        let server = tokio::spawn(async move {
            for _ in 0..3 {
                let (socket, _) = listener.accept().await.unwrap();
                let mut socket = BufReader::new(socket);
                let mut line = String::new();
                socket.read_line(&mut line).await.unwrap();
                let path = line.split_ascii_whitespace().nth(1).unwrap().to_owned();
                let bytes = match path.as_str() {
                    "/png?token=synthetic" => PNG,
                    "/gif" => GIF,
                    "/invalid" => b"<html>not a photo</html>",
                    _ => panic!("another photo was not selected"),
                };
                requests.lock().unwrap().push(path);
                let mut response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    bytes.len()
                )
                .into_bytes();
                response.extend_from_slice(bytes);
                socket.write_all(&response).await.unwrap();
                socket.shutdown().await.unwrap();
            }
        });
        let metadata = gallery_lines([
            json!([
                format!("{server_address}/png?token=synthetic"),
                "photo",
                "png"
            ]),
            json!([format!("{server_address}/invalid"), "bad", "jpg"]),
            json!([format!("{server_address}/gif"), "photo", "gif"]),
            json!([format!("{server_address}/unselected"), "other", "png"]),
        ]);
        let selected =
            parse_gallery_selection(&metadata, format!("{server_address}/post"), None).unwrap();
        assert!(queue.enqueue_gallery(&selected, 5).is_err());
        assert!(queue.items().is_empty());
        let mut updates = queue.subscribe();
        let accepted = queue.enqueue_gallery(&selected, 3).unwrap();
        assert_eq!(accepted.ids.len(), 3);
        assert_eq!(accepted.warning, None);
        let snapshot = tokio::time::timeout(Duration::from_secs(25), async {
            loop {
                let snapshot = queue.snapshot_ui();
                if snapshot
                    .items
                    .iter()
                    .all(|item| matches!(item.state, State::Done | State::Failed))
                {
                    break snapshot;
                }
                let change =
                    serde_json::to_string(&updates.recv().await.unwrap().for_ui()).unwrap();
                assert!(!change.contains("token=synthetic"));
            }
        })
        .await
        .unwrap();
        server.await.unwrap();
        let members = snapshot.items;
        assert_eq!(
            members
                .iter()
                .map(|row| row.group.as_ref().unwrap().index)
                .collect::<Vec<_>>(),
            [0, 1, 2]
        );
        assert_eq!(members[0].state, State::Done);
        assert_eq!(members[1].state, State::Failed);
        assert_eq!(members[1].message.as_deref(), Some("invalid_gallery_photo"));
        assert!(members[1].output.is_none());
        assert_eq!(members[2].state, State::Done);
        assert_eq!(fs::read(destination.join("photo (2).png")).unwrap(), PNG);
        assert_eq!(fs::read(destination.join("photo.gif")).unwrap(), GIF);
        assert_eq!(
            fs::read(destination.join("photo.png")).unwrap(),
            b"existing file"
        );
        assert_eq!(fs::read_dir(&destination).unwrap().count(), 3);
        assert!(!queue.cleanup_pending());
        assert_eq!(paths.lock().unwrap().len(), 3);
        drop(queue);
        let queue = Queue::open(root.join("state"), destination, root.join("unused"), 1).unwrap();
        assert_eq!(queue.items().len(), 3);
        let stored = serde_json::to_string(&queue.items()).unwrap();
        assert!(!stored.contains("token=synthetic"));
        assert!(stored.contains("/invalid"));
        assert!(
            !serde_json::to_string(&queue.snapshot_ui())
                .unwrap()
                .contains("/invalid")
        );
    }
}
