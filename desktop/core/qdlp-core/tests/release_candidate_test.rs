use qdlp_core::releases::candidate::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn fixture() -> (Value, String) {
    let fixture: Value =
        serde_json::from_str(include_str!("../../../spec/vectors/desktop-release.json")).unwrap();
    (
        fixture["release"].clone(),
        fixture["manifestText"].as_str().unwrap().into(),
    )
}
fn bind_manifest(release: &mut Value, manifest: &Value) -> String {
    let text = manifest.to_string();
    let asset = release["assets"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|asset| asset["name"] == "latest.json")
        .unwrap();
    asset["size"] = json!(text.len());
    asset["digest"] = json!(format!("sha256:{:x}", Sha256::digest(text.as_bytes())));
    text
}
#[test]
fn windows_release_selects_latest_json_then_only_its_final_x64_installer() {
    let (release, text) = fixture();
    let source = release_manifest(&release.to_string(), "Quiet115/QuietDLP", None).unwrap();
    assert_eq!(source.version(), "0.2.0");
    assert!(source.manifest().url.ends_with("/latest.json"));
    let candidate = source.candidate(&text).unwrap();
    assert_eq!(candidate.version, "0.2.0");
    assert_eq!(candidate.installer.size, 32);
    assert_eq!(candidate.installer.sha256.len(), 64);
    assert!(
        candidate
            .installer
            .url
            .ends_with("QuietDLP_0.2.0_x64-setup.exe")
    );
    assert!(!candidate.installer.url.contains("debug"));
    assert!(candidate.notes.contains("Synthetic"));
}
#[test]
fn manifest_and_installer_origins_are_bound_to_the_expected_repository_and_version() {
    let (release, text) = fixture();
    assert!(release_manifest(&release.to_string(), "Other/Repository", None).is_err());
    for address in [
        "http://github.com/Quiet115/QuietDLP/releases/download/desktop-v0.2.0/latest.json",
        "https://github.com.evil.example/latest.json",
        "https://github.com/Other/Repository/releases/download/desktop-v0.2.0/latest.json",
        "https://user:secret@github.com/Quiet115/QuietDLP/releases/download/desktop-v0.2.0/latest.json",
    ] {
        let mut changed = release.clone();
        changed["assets"][2]["browser_download_url"] = json!(address);
        assert!(release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None).is_err());
    }
    for address in [
        "https://github.com/Other/Repository/releases/download/desktop-v0.2.0/QuietDLP_0.2.0_x64-setup.exe",
        "https://github.com/Quiet115/QuietDLP/releases/download/desktop-v0.2.0/QuietDLP_0.2.0_x64-setup.exe?token=synthetic",
        "https://github.com/Quiet115/QuietDLP/releases/download/desktop-v0.2.0/QuietDLP_0.2.0_x64-debug.exe",
        "file:///synthetic/payload.exe",
    ] {
        let mut changed = release.clone();
        let mut manifest: Value = serde_json::from_str(&text).unwrap();
        manifest["platforms"]["windows-x86_64"]["url"] = json!(address);
        let bound = bind_manifest(&mut changed, &manifest);
        assert!(
            release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None)
                .unwrap()
                .candidate(&bound)
                .is_err()
        );
    }
    let mut changed = release.clone();
    changed["assets"][1]["browser_download_url"] = json!("https://other.example/payload.exe");
    assert!(
        release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None)
            .unwrap()
            .candidate(&text)
            .is_err()
    );
}

#[test]
fn flat_and_nsis_manifest_forms_remain_bounded_and_do_not_fall_back_from_a_broken_specific_target()
{
    let (release, text) = fixture();
    let original: Value = serde_json::from_str(&text).unwrap();
    let mut flat = original.clone();
    flat["url"] = flat["platforms"]["windows-x86_64"]["url"].clone();
    flat["signature"] = flat["platforms"]["windows-x86_64"]["signature"].clone();
    flat.as_object_mut().unwrap().remove("platforms");
    let mut changed = release.clone();
    let bound = bind_manifest(&mut changed, &flat);
    assert!(
        release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None)
            .unwrap()
            .candidate(&bound)
            .is_ok()
    );
    let mut specific = original.clone();
    specific["platforms"]["windows-x86_64-nsis"] = specific["platforms"]["windows-x86_64"].clone();
    let bound = bind_manifest(&mut changed, &specific);
    assert!(
        release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None)
            .unwrap()
            .candidate(&bound)
            .is_ok()
    );
    specific["platforms"]["windows-x86_64-nsis"] = Value::Null;
    let bound = bind_manifest(&mut changed, &specific);
    assert!(
        release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None)
            .unwrap()
            .candidate(&bound)
            .is_err()
    );
    for signature in [
        Value::Null,
        json!(""),
        json!(" leading"),
        json!("line\nbreak"),
        json!("x".repeat(16385)),
    ] {
        let mut broken = original.clone();
        broken["platforms"]["windows-x86_64"]["signature"] = signature;
        let bound = bind_manifest(&mut changed, &broken);
        assert!(
            release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None)
                .unwrap()
                .candidate(&bound)
                .is_err()
        );
    }
    let mut renamed = original.clone();
    let name = "QuietDLP-Setup-0.2.0-x64.exe";
    let url =
        format!("https://github.com/Quiet115/QuietDLP/releases/download/desktop-v0.2.0/{name}");
    changed = release.clone();
    changed["assets"][1]["name"] = json!(name);
    changed["assets"][1]["browser_download_url"] = json!(url);
    renamed["platforms"]["windows-x86_64"]["url"] = json!(url);
    let bound = bind_manifest(&mut changed, &renamed);
    assert!(
        release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None)
            .unwrap()
            .candidate(&bound)
            .is_ok()
    );
}
#[test]
fn only_an_explicit_loopback_source_can_supply_a_development_candidate() {
    let (mut release, text) = fixture();
    let mut manifest: Value = serde_json::from_str(&text).unwrap();
    let origin = "http://127.0.0.1:8765/";
    for asset in release["assets"].as_array_mut().unwrap() {
        asset["browser_download_url"] =
            json!(format!("{origin}{}", asset["name"].as_str().unwrap()));
    }
    manifest["platforms"]["windows-x86_64"]["url"] =
        json!(format!("{origin}QuietDLP_0.2.0_x64-setup.exe"));
    let bound = bind_manifest(&mut release, &manifest);
    assert!(release_manifest(&release.to_string(), "Quiet115/QuietDLP", None).is_err());
    assert!(
        release_manifest(&release.to_string(), "Quiet115/QuietDLP", Some(origin))
            .unwrap()
            .candidate(&bound)
            .is_ok()
    );
    for denied in [
        "http://127.0.0.1:8766/",
        "http://127.0.0.1.evil.example:8765/",
        "http://example.test:8765/",
        "http://user:secret@127.0.0.1:8765/",
        "http://127.0.0.1:8765/subdir/",
    ] {
        assert!(release_manifest(&release.to_string(), "Quiet115/QuietDLP", Some(denied)).is_err());
    }
}
#[test]
fn tampering_and_unbounded_or_incomplete_metadata_never_yield_a_candidate() {
    let (release, text) = fixture();
    let source = release_manifest(&release.to_string(), "Quiet115/QuietDLP", None).unwrap();
    assert_eq!(
        source.candidate(&(text.clone() + " ")).unwrap_err(),
        CandidateError::Integrity
    );
    for field in ["draft", "prerelease"] {
        let mut changed = release.clone();
        changed[field] = json!(true);
        assert!(release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None).is_err());
    }
    for tag in [
        "v0.2.0",
        "desktop-v0.2.0-beta",
        "desktop-v01.2.0",
        "desktop-v1.2",
        "desktop-v1.2.3.4",
    ] {
        let mut changed = release.clone();
        changed["tag_name"] = json!(tag);
        assert!(release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None).is_err());
    }
    for field in ["size", "digest", "browser_download_url"] {
        let mut changed = release.clone();
        changed["assets"][2].as_object_mut().unwrap().remove(field);
        assert!(release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None).is_err());
    }
    let mut duplicate = release.clone();
    duplicate["assets"]
        .as_array_mut()
        .unwrap()
        .push(release["assets"][2].clone());
    assert!(release_manifest(&duplicate.to_string(), "Quiet115/QuietDLP", None).is_err());
    for value in [
        json!(0),
        json!(-1),
        json!(1.5),
        json!(true),
        json!(MAX_INSTALLER_BYTES + 1),
    ] {
        let mut changed = release.clone();
        changed["assets"][1]["size"] = value;
        assert!(
            release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None)
                .unwrap()
                .candidate(&text)
                .is_err()
        );
    }
    for value in [
        Value::Null,
        json!(""),
        json!("sha256:bad"),
        json!("sha256:".to_owned() + &"g".repeat(64)),
    ] {
        let mut changed = release.clone();
        changed["assets"][1]["digest"] = value;
        assert!(
            release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None)
                .unwrap()
                .candidate(&text)
                .is_err()
        );
    }
    for field in ["version", "notes"] {
        let mut changed = release.clone();
        let mut manifest: Value = serde_json::from_str(&text).unwrap();
        manifest[field] = json!(true);
        let bound = bind_manifest(&mut changed, &manifest);
        assert!(
            release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None)
                .unwrap()
                .candidate(&bound)
                .is_err()
        );
    }
    let mut changed = release.clone();
    let mut manifest: Value = serde_json::from_str(&text).unwrap();
    manifest["version"] = json!("99.0.0");
    let bound = bind_manifest(&mut changed, &manifest);
    assert!(
        release_manifest(&changed.to_string(), "Quiet115/QuietDLP", None)
            .unwrap()
            .candidate(&bound)
            .is_err()
    );
    assert!(
        release_manifest(
            &"x".repeat(MAX_METADATA_BYTES + 1),
            "Quiet115/QuietDLP",
            None
        )
        .is_err()
    );
    let mut too_many = release.clone();
    too_many["assets"] = json!(vec![Value::Null; 129]);
    assert_eq!(
        release_manifest(&too_many.to_string(), "Quiet115/QuietDLP", None).unwrap_err(),
        CandidateError::TooLarge
    );
    let mut duplicate_payload = release.clone();
    duplicate_payload["assets"]
        .as_array_mut()
        .unwrap()
        .push(release["assets"][1].clone());
    assert!(
        release_manifest(&duplicate_payload.to_string(), "Quiet115/QuietDLP", None)
            .unwrap()
            .candidate(&text)
            .is_err()
    );
}
