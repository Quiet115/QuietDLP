#![cfg(windows)]

use qdlp_engine::phone_receiver::{PhoneIdentity, certificate_pin};
use std::{
    fs,
    net::{IpAddr, Ipv4Addr},
    path::{Path, PathBuf},
};

#[test]
fn generated_certificates_have_distinct_pins_and_a_matching_key() {
    let loopback = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let first = PhoneIdentity::generate(loopback).unwrap();
    let second = PhoneIdentity::generate(loopback).unwrap();
    first.tls().unwrap();
    second.tls().unwrap();
    assert_eq!(first.pin(), certificate_pin(first.certificate_der()));
    assert_eq!(first.pin().len(), 43);
    assert_ne!(first.pin(), second.pin());
    assert!(PhoneIdentity::generate(Ipv4Addr::UNSPECIFIED.into()).is_err());
}

#[test]
#[ignore = "uses user DPAPI on newly generated synthetic identity data"]
fn reopening_a_protected_identity_reuses_the_certificate_and_fails_closed_on_damage() {
    let root = fixture_dir();
    let loopback = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let first = PhoneIdentity::open(&root, loopback).unwrap();
    let store = root.join("phone_identity.json");
    let disk = fs::read(&store).unwrap();
    let reopened = PhoneIdentity::open(&root, loopback).unwrap();
    reopened.tls().unwrap();
    assert_eq!(reopened.pin(), first.pin());
    assert!(PhoneIdentity::open(&root, Ipv4Addr::new(127, 0, 0, 2).into()).is_err());
    assert_eq!(fs::read(&store).unwrap(), disk);
    fs::write(&store, r#"{"version":1,"value":[1,2,3,4]}"#).unwrap();
    assert!(PhoneIdentity::open(&root, loopback).is_err());
    fs::remove_file(store).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
#[ignore = "writes only a public synthetic certificate for independent Windows verification"]
fn emit_a_public_certificate_for_the_windows_parser() {
    let Some(output) = std::env::var_os("QDLP_PUBLIC_PHONE_LEAF_DER") else {
        return;
    };
    let leaf = PhoneIdentity::generate(Ipv4Addr::new(192, 168, 77, 23).into()).unwrap();
    let output = PathBuf::from(output);
    let expected = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spikes/evidence");
    assert_eq!(
        output.parent().unwrap().canonicalize().unwrap(),
        expected.canonicalize().unwrap()
    );
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .unwrap();
    file.write_all(leaf.certificate_der()).unwrap();
}

fn fixture_dir() -> PathBuf {
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-data")
        .join(format!("phone-id-{}-{suffix}", std::process::id()));
    fs::create_dir(&root).unwrap();
    root
}
