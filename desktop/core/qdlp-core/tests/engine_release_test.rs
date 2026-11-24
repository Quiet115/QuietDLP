use qdlp_core::releases::engine::{
    EngineReleaseError, select_download_engine, select_gallery_engine,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const BEFORE: &str = "2026.09.30";
const TAG: &str = "2026.10.26";
const SOURCE: &str = "https://github.com/yt-dlp/yt-dlp/releases/download/2026.10.26/";
const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

#[test]
fn gallery_releases_use_the_exact_codeberg_executable_and_checksum_document() {
    let base = "https://codeberg.org/mikf/gallery-dl/releases/download/v1.32.20";
    let digest = format!("{SHA}  gallery-dl_x86.exe\n{SHA} *gallery-dl.exe\n");
    let mut data = json!({
        "tag_name":"v1.32.20",
        "draft":false,
        "prerelease":false,
        "assets":[
            {"name":"gallery-dl_x86.exe","browser_download_url":format!("{base}/gallery-dl_x86.exe"),"size":90},
            {"name":"gallery-dl.exe","browser_download_url":format!("{base}/gallery-dl.exe"),"size":99},
            {"name":"SHA256SUMS","browser_download_url":format!("{base}/SHA256SUMS"),"size":digest.len()}
        ]
    });
    let candidate = select_gallery_engine(&data.to_string(), "1.32.9")
        .unwrap()
        .unwrap();
    assert_eq!(candidate.version(), "1.32.20");
    assert_eq!(candidate.binary().url(), format!("{base}/gallery-dl.exe"));
    assert_eq!(candidate.binary().size(), 99);
    assert_eq!(
        candidate.executable_checksum(digest.as_bytes()).unwrap(),
        SHA
    );
    assert!(
        select_gallery_engine(&data.to_string(), "1.32.20")
            .unwrap()
            .is_none()
    );
    assert!(
        select_gallery_engine(&data.to_string(), "1.32.21")
            .unwrap()
            .is_none()
    );
    let conflicting = format!("{SHA}  gallery-dl.exe\n{SHA} *gallery-dl.exe\n");
    data["assets"][2]["size"] = conflicting.len().into();
    let candidate = select_gallery_engine(&data.to_string(), "1.32.9")
        .unwrap()
        .unwrap();
    assert_eq!(
        candidate
            .executable_checksum(conflicting.as_bytes())
            .unwrap_err(),
        EngineReleaseError::Integrity
    );
    data["assets"][1]["browser_download_url"] = format!("{base}/gallery-dl_x86.exe").into();
    assert_eq!(
        select_gallery_engine(&data.to_string(), "1.32.9").unwrap_err(),
        EngineReleaseError::Origin
    );
    data["tag_name"] = "v1.32.20-dev".into();
    assert_eq!(
        select_gallery_engine(&data.to_string(), "1.32.9").unwrap_err(),
        EngineReleaseError::Metadata
    );
}

fn release(checksums: &str) -> Value {
    json!({
        "tag_name": TAG,
        "draft": false,
        "prerelease": false,
        "assets": [
            {"name":"yt-dlp.exe", "browser_download_url":format!("{SOURCE}yt-dlp.exe"),
             "state":"uploaded", "size":12345, "digest":format!("sha256:{SHA}")},
            {"name":"SHA2-256SUMS", "browser_download_url":format!("{SOURCE}SHA2-256SUMS"),
             "state":"uploaded", "size":checksums.len(),
             "digest":format!("sha256:{:x}", Sha256::digest(checksums.as_bytes()))},
        ]
    })
}

#[test]
fn a_newer_official_release_requires_the_exact_binary_hash_from_its_checksum_list() {
    let text = format!("{SHA}  yt-dlp.exe\r\n{SHA}  yt-dlp_arm64.exe\r\n");
    let json = release(&text).to_string();
    let selected = select_download_engine(&json, BEFORE).unwrap().unwrap();
    assert_eq!(selected.version(), TAG);
    assert_eq!(selected.binary().url(), format!("{SOURCE}yt-dlp.exe"));
    assert_eq!(selected.binary().size(), 12345);
    assert_eq!(selected.checksums().url(), format!("{SOURCE}SHA2-256SUMS"));
    assert_eq!(selected.executable_checksum(text.as_bytes()).unwrap(), SHA);
    assert!(select_download_engine(&json, TAG).unwrap().is_none());
    assert!(
        select_download_engine(&json, "2026.11.01")
            .unwrap()
            .is_none()
    );
    assert!(select_download_engine(&json, "unavailable").is_err());
}

#[test]
fn ambiguous_or_nonofficial_assets_are_rejected_before_transport() {
    let text = format!("{SHA}  yt-dlp.exe\n");
    let mut data = release(&text);
    let binary = data["assets"][0].clone();
    data["assets"].as_array_mut().unwrap().push(binary);
    assert_eq!(
        select_download_engine(&data.to_string(), BEFORE).unwrap_err(),
        EngineReleaseError::Metadata
    );

    for url in [
        "https://example.invalid/yt-dlp.exe".to_owned(),
        format!("{SOURCE}yt-dlp.exe?token=synthetic"),
        format!("{SOURCE}yt-dlp_arm64.exe"),
    ] {
        let mut data = release(&text);
        data["assets"][0]["browser_download_url"] = url.into();
        assert_eq!(
            select_download_engine(&data.to_string(), BEFORE).unwrap_err(),
            EngineReleaseError::Origin
        );
    }
    for key in ["draft", "prerelease"] {
        let mut data = release(&text);
        data[key] = true.into();
        assert_eq!(
            select_download_engine(&data.to_string(), BEFORE).unwrap_err(),
            EngineReleaseError::Metadata
        );
    }
}

#[test]
fn missing_conflicting_or_altered_checksums_cannot_authorize_a_binary() {
    for text in [
        format!("{SHA}  yt-dlp_arm64.exe\n"),
        format!("{SHA}  yt-dlp.exe\n{SHA} *yt-dlp.exe\n"),
        format!("{}  yt-dlp.exe\n", "b".repeat(64)),
        "invalid  yt-dlp.exe\n".into(),
    ] {
        let candidate = select_download_engine(&release(&text).to_string(), BEFORE)
            .unwrap()
            .unwrap();
        assert_eq!(
            candidate.executable_checksum(text.as_bytes()).unwrap_err(),
            EngineReleaseError::Integrity
        );
    }
    let text = format!("{SHA} *yt-dlp.exe\n");
    let candidate = select_download_engine(&release(&text).to_string(), BEFORE)
        .unwrap()
        .unwrap();
    let altered = text.replace('*', " ");
    assert_eq!(
        candidate
            .executable_checksum(altered.as_bytes())
            .unwrap_err(),
        EngineReleaseError::Integrity
    );
}

#[test]
fn release_bounds_apply_and_an_absent_api_digest_never_bypasses_the_published_checksum() {
    let text = format!("{SHA}  yt-dlp.exe\n");
    let mut data = release(&text);
    data["assets"][0]["size"] = (128 * 1024 * 1024 + 1).into();
    assert_eq!(
        select_download_engine(&data.to_string(), BEFORE).unwrap_err(),
        EngineReleaseError::Bounds
    );
    assert_eq!(
        select_download_engine(&" ".repeat(1024 * 1024 + 1), BEFORE).unwrap_err(),
        EngineReleaseError::Bounds
    );
    let mut data = release(&text);
    data["assets"][0]["digest"] = Value::Null;
    data["assets"][1]["digest"] = Value::Null;
    let selected = select_download_engine(&data.to_string(), BEFORE)
        .unwrap()
        .unwrap();
    assert_eq!(selected.executable_checksum(text.as_bytes()).unwrap(), SHA);
    assert_eq!(
        selected
            .executable_checksum(&text.as_bytes()[..text.len() - 1])
            .unwrap_err(),
        EngineReleaseError::Integrity
    );
}
