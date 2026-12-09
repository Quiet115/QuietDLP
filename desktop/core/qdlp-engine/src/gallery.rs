//! Admission and byte validation for individual gallery photos.
use qdlp_core::{
    input::{is_local_web_url, web_url},
    names::windows_name,
};
use serde::{Deserialize, Serialize};
use std::{io, time::Duration};
use url::Url;

const PHOTO_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "avif", "heic", "bmp"];

pub(crate) fn is_photo_extension(extension: &str) -> bool {
    PHOTO_EXTENSIONS.contains(&extension)
}

pub(crate) fn gallery_identity(category: &str, sha1: &str) -> Option<String> {
    let identity = format!("gallery:{category}:{}", sha1.to_ascii_lowercase());
    valid_gallery_identity(&identity).then_some(identity)
}

pub(crate) fn valid_gallery_identity(identity: &str) -> bool {
    let Some((category, digest)) = identity
        .strip_prefix("gallery:")
        .and_then(|identity| identity.split_once(':'))
    else {
        return false;
    };
    (1..=64).contains(&category.len())
        && category.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
        && digest.len() == 40
        && digest
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotoAsset {
    pub(crate) address: String,
    pub(crate) filename: String,
    extension: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) use_site_session: bool,
}

impl PhotoAsset {
    pub(crate) fn new(gallery: &str, address: &str, name: &str, extension: &str) -> Option<Self> {
        if address.len() > 8192 || address.chars().any(char::is_control) {
            return None;
        }
        let address = web_url(address)?;
        let extension = extension.to_ascii_lowercase();
        if !is_photo_extension(&extension) {
            return None;
        }
        let name: String = name
            .chars()
            .filter(|c| {
                !c.is_control() && !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            })
            .take(100)
            .collect();
        let name = name.trim();
        let name = if name.is_empty() { "photo" } else { name };
        let photo = Self {
            address,
            filename: windows_name(&format!("{name}.{extension}")),
            extension,
            use_site_session: false,
        };
        photo.is_allowed_from(gallery).then_some(photo)
    }

    pub(crate) fn is_allowed_from(&self, gallery: &str) -> bool {
        let Some(address) = web_url(&self.address) else {
            return false;
        };
        if address != self.address
            || self.address.len() > 8192
            || self.address.chars().any(char::is_control)
            || self.filename != windows_name(&self.filename)
            || self.filename.contains(['/', '\\'])
            || std::path::Path::new(&self.filename)
                .extension()
                .and_then(|value| value.to_str())
                != Some(self.extension.as_str())
            || !is_photo_extension(&self.extension)
        {
            return false;
        }
        allowed_asset_address(gallery, &address)
    }
}

fn allowed_asset_address(gallery: &str, address: &str) -> bool {
    if is_local_web_url(gallery) {
        return Url::parse(gallery)
            .ok()
            .zip(Url::parse(address).ok())
            .is_some_and(|(gallery, asset)| gallery.origin() == asset.origin());
    }
    if is_local_web_url(address) {
        return false;
    }
    #[cfg(windows)]
    if Url::parse(address)
        .ok()
        .and_then(|url| match url.host()? {
            url::Host::Ipv4(address) => Some(address.into()),
            url::Host::Ipv6(address) => Some(address.into()),
            url::Host::Domain(_) => None,
        })
        .is_some_and(crate::network::requires_address_review)
    {
        return false;
    }
    true
}

/// Allow standalone, stable files for the download engine. A signed address,
/// manifest or arbitrary link is not a portable gallery video.
pub(crate) fn listed_video(
    source: &str,
    address: &str,
    name: &str,
    extension: &str,
) -> Option<qdlp_core::selection::PlaylistEntry> {
    if address.len() > 8192 || address.chars().any(char::is_control) {
        return None;
    }
    let clean = web_url(address)?;
    let mut url = Url::parse(&clean).ok()?;
    let file = url.path_segments()?.next_back()?;
    let format = file.rsplit_once('.')?.1.to_ascii_lowercase();
    if url.scheme() != "https"
        || !matches!(
            format.as_str(),
            "mp4" | "webm" | "mov" | "m4v" | "mkv" | "ogv"
        )
        || !format.eq_ignore_ascii_case(extension)
        || !allowed_asset_address(source, &clean)
        || url.query_pairs().any(|(key, _)| !key.starts_with("utm_"))
    {
        return None;
    }
    let title = windows_name(if name.trim().is_empty() { file } else { name });
    url.set_query(None);
    url.set_fragment(None);
    Some(qdlp_core::selection::PlaylistEntry {
        title,
        url: url.into(),
        thumbnail: None,
    })
}

pub(crate) fn matching_image(extension: &str, bytes: &[u8]) -> bool {
    if bytes.len() < 12 {
        return false;
    }
    match extension {
        "png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "jpg" | "jpeg" => bytes.starts_with(&[0xff, 0xd8, 0xff]),
        "webp" => bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP",
        "gif" => bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"),
        "bmp" => bytes.starts_with(b"BM") && bytes.len() >= 14,
        "avif" => &bytes[4..8] == b"ftyp" && matches!(&bytes[8..12], b"avif" | b"avis"),
        "heic" => {
            &bytes[4..8] == b"ftyp"
                && matches!(
                    &bytes[8..12],
                    b"heic" | b"heix" | b"hevc" | b"hevx" | b"mif1" | b"msf1"
                )
        }
        _ => false,
    }
}

pub(crate) async fn fetch_photo(
    gallery: &str,
    asset: &PhotoAsset,
    proxy: Option<&str>,
    sessions: Option<&crate::sessions::SessionStore>,
) -> io::Result<Vec<u8>> {
    let bytes = fetch_image_bytes_limited(
        gallery,
        asset,
        proxy,
        32 * 1024 * 1024,
        Duration::from_secs(60),
        sessions.filter(|_| asset.use_site_session),
    )
    .await?;
    if !matching_image(&asset.extension, &bytes) {
        return Err(io::Error::other("invalid_gallery_photo"));
    }
    Ok(bytes)
}

#[cfg(windows)]
pub(crate) async fn fetch_image_bytes_limited(
    gallery: &str,
    asset: &PhotoAsset,
    proxy: Option<&str>,
    max_bytes: usize,
    timeout: Duration,
    sessions: Option<&crate::sessions::SessionStore>,
) -> io::Result<Vec<u8>> {
    if !asset.is_allowed_from(gallery) {
        return Err(io::Error::other("invalid_gallery_photo"));
    }
    let image =
        Url::parse(&asset.address).map_err(|_| io::Error::other("invalid_gallery_photo"))?;
    let origin = image.origin();
    let (cookies, cookie_header) = match (sessions, crate::sessions::session_site(gallery)) {
        (Some(sessions), Some(site)) if site.origin() == origin && proxy.is_none() => {
            let cookies = sessions.browser_cookies_for_site(&site)?;
            let header = site_cookie_header(&image, &cookies);
            (cookies, header)
        }
        _ => (Vec::new(), None),
    };
    let redirect_cookie = cookie_header.clone();
    let mut builder = reqwest::Client::builder()
        .tls_backend_preconfigured(crate::transport::tls_config()?)
        .redirect(reqwest::redirect::Policy::custom(move |attempt| {
            let destination = attempt.url();
            if attempt.previous().len() <= 5
                && destination.origin() == origin
                && destination.username().is_empty()
                && destination.password().is_none()
                && destination.as_str().len() <= 8192
                && redirect_cookie.as_ref().is_none_or(|header| {
                    site_cookie_header(destination, &cookies).as_ref() == Some(header)
                })
            {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .referer(false)
        .no_proxy()
        .connect_timeout(Duration::from_secs(10))
        .timeout(timeout)
        .user_agent(concat!(
            "QuietDLP/",
            env!("CARGO_PKG_VERSION"),
            " (https://github.com/Quiet115/QuietDLP)"
        ));
    if let Some(proxy) = proxy {
        let proxy =
            qdlp_core::input::proxy_url(proxy).ok_or_else(|| io::Error::other("invalid_proxy"))?;
        builder = builder
            .proxy(reqwest::Proxy::all(proxy).map_err(|_| io::Error::other("invalid_proxy"))?);
    } else if !is_local_web_url(gallery) {
        builder = builder.dns_resolver(PublicPhotoDns);
    }
    let client = builder
        .build()
        .map_err(|_| io::Error::other("gallery_transfer_failed"))?;
    let mut request = client.get(image);
    if let Some(header) = cookie_header {
        request = request.header(reqwest::header::COOKIE, header);
    }
    let mut response = request.send().await.map_err(photo_request_error)?;
    if !response.status().is_success() {
        let message = match response.status().as_u16() {
            301 | 302 | 303 | 307 | 308 => "gallery_photo_redirected",
            401 | 403 => "gallery_photo_access_denied",
            404 | 410 => "gallery_photo_missing",
            429 => "errRateLimit",
            _ => "gallery_transfer_failed",
        };
        return Err(io::Error::other(message));
    }
    if response
        .content_length()
        .is_some_and(|length| length > max_bytes as u64)
    {
        return Err(io::Error::other("gallery_photo_too_large"));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(photo_request_error)? {
        if chunk.len() > max_bytes.saturating_sub(bytes.len()) {
            return Err(io::Error::other("gallery_photo_too_large"));
        }
        bytes
            .try_reserve(chunk.len())
            .map_err(|_| io::Error::other("gallery_photo_too_large"))?;
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

#[cfg(windows)]
fn site_cookie_header(
    url: &Url,
    cookies: &[crate::secrets::Cookie],
) -> Option<reqwest::header::HeaderValue> {
    let site = crate::sessions::session_site(url.as_str())?;
    let host = site.host_str()?;
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().ok()?.as_secs() as i64;
    let mut scoped = crate::secrets::cookies_for(cookies, host, true, url.path(), now);
    scoped.retain(|cookie| cookie.secure && !cookie.subdomains && cookie.domain == host);
    scoped.sort_by_key(|cookie| std::cmp::Reverse(cookie.path.len()));
    let value = scoped
        .into_iter()
        .filter(|cookie| {
            reqwest::header::HeaderName::from_bytes(cookie.name.as_bytes()).is_ok()
                && cookie
                    .value
                    .bytes()
                    .all(|c| c.is_ascii_graphic() && !b"\";,\\ ".contains(&c))
        })
        .map(|cookie| format!("{}={}", cookie.name, cookie.value))
        .collect::<Vec<_>>()
        .join("; ");
    if value.is_empty() {
        return None;
    }
    let mut header = reqwest::header::HeaderValue::from_str(&value).ok()?;
    header.set_sensitive(true);
    Some(header)
}

#[cfg(windows)]
struct PublicPhotoDns;

#[cfg(windows)]
impl reqwest::dns::Resolve for PublicPhotoDns {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(async move {
            let addresses = tokio::net::lookup_host((name.as_str(), 0)).await?;
            let addresses = crate::network::public_socket_addresses(addresses)?;
            Ok(Box::new(addresses.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

#[cfg(not(windows))]
pub(crate) async fn fetch_image_bytes_limited(
    _: &str,
    _: &PhotoAsset,
    _: Option<&str>,
    _: usize,
    _: Duration,
    _: Option<&crate::sessions::SessionStore>,
) -> io::Result<Vec<u8>> {
    Err(io::Error::other("gallery_transfer_failed"))
}

#[cfg(windows)]
fn photo_request_error(error: reqwest::Error) -> io::Error {
    use std::error::Error;
    let mut cause = error.source();
    while let Some(current) = cause {
        if current.downcast_ref::<crate::network::PublicRouteError>()
            == Some(&crate::network::PublicRouteError::Private)
        {
            return io::Error::other("gallery_photo_destination_rejected");
        }
        cause = current.source();
    }
    if error.is_timeout() || error.is_connect() {
        io::Error::other("ERROR: Connection timed out")
    } else {
        io::Error::other("gallery_transfer_failed")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn photo_session_only_adds_live_secure_cookies_for_the_exact_host_and_path() {
        let login = crate::secrets::Cookie {
            domain: "photos.example".into(),
            subdomains: false,
            path: "/private".into(),
            secure: true,
            expires: 0,
            name: "session".into(),
            value: "synthetic".into(),
        };
        let mut expired = login.clone();
        expired.expires = 1;
        expired.name = "expired".into();
        let mut wide = login.clone();
        wide.domain = "example".into();
        wide.subdomains = true;
        wide.name = "wide".into();
        let cookies = [login, expired, wide];
        let scoped = |address| site_cookie_header(&Url::parse(address).unwrap(), &cookies);
        let header = scoped("https://photos.example/private/asset.png").unwrap();
        assert_eq!(header, "session=synthetic");
        assert!(header.is_sensitive());
        for address in [
            "https://photos.example/private-other/asset.png",
            "https://sub.photos.example/private/asset.png",
            "https://other.example/private/asset.png",
            "https://photos.example:8443/private/asset.png",
            "http://photos.example/private/asset.png",
        ] {
            assert!(scoped(address).is_none(), "{address}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn a_public_gallery_dns_answer_is_accepted_as_a_whole_or_rejected() {
        use crate::network::{PublicRouteError, public_socket_addresses};
        let public = "93.184.216.34:0".parse().unwrap();
        let public_v6 = "[2606:4700::1111]:0".parse().unwrap();
        let private = "10.10.0.12:0".parse().unwrap();
        assert_eq!(
            public_socket_addresses([public_v6, public]).unwrap(),
            [public_v6, public]
        );
        assert_eq!(
            public_socket_addresses([public, private]),
            Err(PublicRouteError::Private)
        );
        assert_eq!(
            public_socket_addresses([private, public]),
            Err(PublicRouteError::Private)
        );
        assert_eq!(public_socket_addresses([]), Err(PublicRouteError::Empty));
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn a_dns_refusal_is_reported_as_a_non_public_photo_destination() {
        struct RefusedResolver;
        impl reqwest::dns::Resolve for RefusedResolver {
            fn resolve(&self, _: reqwest::dns::Name) -> reqwest::dns::Resolving {
                Box::pin(async { Err(crate::network::PublicRouteError::Private.into()) })
            }
        }
        let client = reqwest::Client::builder()
            .tls_backend_preconfigured(crate::transport::tls_config().unwrap())
            .no_proxy()
            .dns_resolver(RefusedResolver)
            .build()
            .unwrap();
        let error = client
            .get("http://photo.fixture.invalid/image.jpg")
            .send()
            .await
            .unwrap_err();
        assert_eq!(
            photo_request_error(error).to_string(),
            "gallery_photo_destination_rejected"
        );
    }

    #[cfg(windows)]
    #[tokio::test]
    #[ignore = "requires an explicit loopback socket test"]
    async fn photo_download_follows_same_origin_redirects_up_to_five_hops() {
        use std::time::Duration;
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

        let png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
        for redirects in [1, 5, 6] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let origin = format!("http://{}", listener.local_addr().unwrap());
            let server = tokio::spawn(async move {
                for index in 0..(redirects + 1).min(6) {
                    let (socket, _) = listener.accept().await.unwrap();
                    let mut socket = BufReader::new(socket);
                    let mut line = String::new();
                    socket.read_line(&mut line).await.unwrap();
                    assert_eq!(line, format!("GET /photo-{index}.png HTTP/1.1\r\n"));
                    loop {
                        line.clear();
                        assert!(socket.read_line(&mut line).await.unwrap() > 0);
                        if line == "\r\n" {
                            break;
                        }
                        assert!(!line.to_ascii_lowercase().starts_with("referer:"));
                    }
                    let stream = socket.get_mut();
                    if index == redirects {
                        let head = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            png.len()
                        );
                        stream.write_all(head.as_bytes()).await.unwrap();
                        stream.write_all(png).await.unwrap();
                    } else {
                        let next = index + 1;
                        stream.write_all(format!(
                            "HTTP/1.1 302 Found\r\nLocation: /photo-{next}.png\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        ).as_bytes()).await.unwrap();
                    }
                }
            });
            let gallery = format!("{origin}/gallery");
            let asset =
                PhotoAsset::new(&gallery, &format!("{origin}/photo-0.png"), "test", "png").unwrap();
            let result = tokio::time::timeout(
                Duration::from_secs(5),
                fetch_photo(&gallery, &asset, None, None),
            )
            .await
            .unwrap();
            if redirects <= 5 {
                assert_eq!(result.unwrap(), png);
            } else {
                assert_eq!(result.unwrap_err().to_string(), "gallery_photo_redirected");
            }
            server.await.unwrap();
        }
    }

    #[cfg(windows)]
    #[tokio::test]
    #[ignore = "requires an explicit loopback socket test"]
    async fn photo_download_reports_http_redirect_access_missing_and_rate_limit() {
        use std::time::Duration;
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let other_origin = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let redirected = format!(
            "302 Found\r\nLocation: http://{}/next-photo",
            other_origin.local_addr().unwrap()
        );
        for (response, expected) in [
            (redirected.as_str(), "gallery_photo_redirected"),
            ("403 Forbidden", "gallery_photo_access_denied"),
            ("404 Not Found", "gallery_photo_missing"),
            ("429 Too Many Requests", "errRateLimit"),
            ("500 Server Error", "gallery_transfer_failed"),
        ] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let origin = format!("http://{}", listener.local_addr().unwrap());
            let reply =
                format!("HTTP/1.1 {response}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            let server = tokio::spawn(async move {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut request = [0u8; 1024];
                let length = socket.read(&mut request).await.unwrap();
                let fields = std::str::from_utf8(&request[..length]).unwrap();
                assert!(fields.lines().any(|line| {
                    line.eq_ignore_ascii_case(concat!(
                        "user-agent: QuietDLP/",
                        env!("CARGO_PKG_VERSION"),
                        " (https://github.com/Quiet115/QuietDLP)"
                    ))
                }));
                socket.write_all(reply.as_bytes()).await.unwrap();
            });
            let gallery = format!("{origin}/gallery");
            let asset =
                PhotoAsset::new(&gallery, &format!("{origin}/fixture.png"), "test", "png").unwrap();
            let error = tokio::time::timeout(
                Duration::from_secs(5),
                fetch_photo(&gallery, &asset, None, None),
            )
            .await
            .unwrap()
            .unwrap_err();
            server.await.unwrap();
            assert_eq!(
                qdlp_core::errors::friendly_key(&error.to_string()),
                expected
            );
        }
        assert!(
            tokio::time::timeout(Duration::from_millis(100), other_origin.accept())
                .await
                .is_err()
        );
    }

    #[test]
    fn captured_photos_cannot_turn_an_external_gallery_into_a_private_network_request() {
        let public = "https://gallery.example.test/post";
        assert!(PhotoAsset::new(public, "http://127.0.0.1:1234/image", "one", "png").is_none());
        assert!(
            PhotoAsset::new(public, "https://user:pass@example.test/file", "one", "png").is_none()
        );
        assert!(
            PhotoAsset::new(
                public,
                "https://cdn.example.test/file?sig=test",
                "../one",
                "PNG"
            )
            .is_some()
        );
        let local = "http://127.0.0.1:1234/post";
        assert!(PhotoAsset::new(local, "http://127.0.0.1:1234/download", "one", "png").is_some());
        assert!(PhotoAsset::new(local, "http://127.0.0.1:4321/download", "one", "png").is_none());
    }

    #[cfg(windows)]
    #[test]
    fn photo_addresses_from_a_public_gallery_exclude_nonpublic_ranges() {
        let public = "https://gallery.example.test/post";
        for address in [
            "https://0.1.2.3/photo.png",
            "https://100.64.0.3/photo.png",
            "https://192.0.2.3/photo.png",
            "https://198.18.0.3/photo.png",
            "https://198.51.100.3/photo.png",
            "https://203.0.113.3/photo.png",
            "https://[fec0::1]/photo.png",
            "https://[64:ff9b:1::3]/photo.png",
            "https://[100::1]/photo.png",
            "https://[100:0:0:1::1]/photo.png",
            "https://[2001:2::1]/photo.png",
            "https://[2001:db8::1]/photo.png",
            "https://[3fff:fff::1]/photo.png",
        ] {
            assert!(PhotoAsset::new(public, address, "test", "png").is_none());
        }
        assert!(
            PhotoAsset::new(public, "https://93.184.216.34/photo.png", "test", "png").is_some()
        );
    }

    #[test]
    fn a_photo_must_match_its_recorded_format_before_publication() {
        assert!(matching_image("jpg", b"\xff\xd8\xffabcdefghi"));
        assert!(matching_image("png", b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"));
        assert!(matching_image("gif", b"GIF89aabcdef"));
        assert!(!matching_image("png", b"<html>denied"));
        assert!(!matching_image("jpg", b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"));
        assert!(!matching_image("webp", b"RIFF"));
    }
}
