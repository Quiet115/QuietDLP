#![cfg(windows)]

use qdlp_engine::phone_receiver::{AuthError, PairError, PhoneAuth, PhonePairing};
use std::time::{Duration, Instant};

fn other_code(code: &str) -> &str {
    if code == "000000" { "000001" } else { "000000" }
}

#[test]
fn pairing_rejects_invisible_format_controls_and_separators() {
    for character in [
        '\u{202e}', '\u{2066}', '\u{2069}', '\u{200b}', '\u{2028}', '\u{2029}', '\n',
    ] {
        let pairing = PhonePairing::default();
        let now = Instant::now();
        let code = pairing.issue(now).unwrap();
        let name = format!("Teléfono{character} Azul");
        assert_eq!(
            pairing.begin(&code, &name, now).err(),
            Some(PairError::BadName)
        );
        let corrected = pairing.begin(&code, "Teléfono Azul", now).unwrap();
        assert_eq!(corrected.name(), "Teléfono Azul");
    }
}

#[test]
fn five_wrong_attempts_invalidate_the_code() {
    let pairing = PhonePairing::default();
    let now = Instant::now();
    let code = pairing.issue(now).unwrap();
    for _ in 0..4 {
        assert_eq!(
            pairing
                .begin(other_code(&code), "Synthetic phone", now)
                .err(),
            Some(PairError::BadCode)
        );
    }
    assert_eq!(
        pairing
            .begin(other_code(&code), "Synthetic phone", now)
            .err(),
        Some(PairError::TooMany)
    );
    assert_eq!(
        pairing.begin(&code, "Synthetic phone", now).err(),
        Some(PairError::TooMany)
    );
    let new_code = pairing.issue(now).unwrap();
    assert!(pairing.begin(&new_code, "Synthetic phone", now).is_ok());
}

#[test]
fn code_is_single_use_and_denial_does_not_allow_another_request() {
    let pairing = PhonePairing::default();
    let now = Instant::now();
    let code = pairing.issue(now).unwrap();
    assert_eq!(code.len(), 6);
    assert!(code.bytes().all(|character| character.is_ascii_digit()));
    let pending = pairing.begin(&code, "  Teléfono de prueba  ", now).unwrap();
    assert_eq!(pending.name(), "Teléfono de prueba");
    assert_eq!(
        pairing.begin(&code, "Other", now).err(),
        Some(PairError::BadCode)
    );
    assert_eq!(pairing.issue(now).err(), Some(PairError::Busy));
    assert_eq!(
        pairing.finish(pending, false, now).err(),
        Some(PairError::Denied)
    );
    assert_eq!(
        pairing.begin(&code, "Other", now).err(),
        Some(PairError::BadCode)
    );
}

#[test]
fn deadline_and_canonical_device_credentials_are_enforced() {
    let pairing = PhonePairing::default();
    let now = Instant::now();
    let code = pairing.issue(now).unwrap();
    assert_eq!(
        pairing
            .begin(&code, "Synthetic", now + Duration::from_secs(300))
            .err(),
        Some(PairError::BadCode)
    );
    let code = pairing.issue(now).unwrap();
    assert_eq!(
        pairing.begin(&code, "Bad\nname", now).err(),
        Some(PairError::BadName)
    );
    let stale = pairing.begin(&code, "Synthetic", now).unwrap();
    let later = now + Duration::from_secs(60);
    let new_code = pairing.issue(later).unwrap();
    let current = pairing.begin(&new_code, "Current", later).unwrap();
    assert_eq!(
        pairing.finish(stale, true, later).err(),
        Some(PairError::Timeout)
    );
    let credentials = pairing.finish(current, true, later).unwrap();
    assert!(qdlp_core::phone_link::valid_uuid(credentials.device_id()));
    assert_eq!(credentials.device_id().as_bytes()[14], b'4');
    assert!(b"89ab".contains(&credentials.device_id().as_bytes()[19]));
    assert_eq!(credentials.key().len(), 32);
    assert_eq!(credentials.name(), "Current");
    let next = pairing.issue(later).unwrap();
    let next = pairing.begin(&next, "Another", later).unwrap();
    let next = pairing.finish(next, true, later).unwrap();
    assert_ne!(credentials.device_id(), next.device_id());
    assert!(credentials.key() != next.key());
}

#[test]
#[ignore = "uses user DPAPI on a newly generated synthetic phone"]
fn confirmed_phone_and_its_mode_reopen_and_revocation_never_uses_the_backup() {
    use std::{
        fs,
        path::Path,
        time::{SystemTime, UNIX_EPOCH},
    };

    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-data")
        .join(format!("phone-devices-{}-{id}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let pairing = PhonePairing::default();
    let now = Instant::now();
    let code = pairing.issue(now).unwrap();
    let candidate = pairing.begin(&code, "Teléfono sintético", now).unwrap();
    let credentials = pairing.finish(candidate, true, now).unwrap();
    let id = credentials.device_id();
    let store = PhoneAuth::open(&root).unwrap();
    store.pair_confirmed(&credentials, true).unwrap();
    assert_eq!(
        store.pair_confirmed(&credentials, false),
        Err(AuthError::DeviceAlreadyPaired)
    );
    assert!(
        !String::from_utf8(fs::read(root.join("phone_devices.json")).unwrap())
            .unwrap()
            .contains("sintético")
    );
    drop(store);

    let reopened = PhoneAuth::open(&root).unwrap();
    let phones = reopened.paired_phones().unwrap();
    assert_eq!(phones.len(), 1);
    assert_eq!(phones[0].id, id);
    assert_eq!(phones[0].name, "Teléfono sintético");
    assert!(phones[0].ask_on_pc);
    reopened.set_ask_on_pc(id, false).unwrap();
    drop(reopened);

    let reopened = PhoneAuth::open(&root).unwrap();
    assert!(!reopened.paired_phones().unwrap()[0].ask_on_pc);
    reopened.revoke(id).unwrap();
    drop(reopened);

    let revoked = PhoneAuth::open(&root).unwrap();
    assert!(revoked.paired_phones().unwrap().is_empty());
    drop(revoked);
    fs::write(root.join("phone_devices.json"), b"corrupt").unwrap();
    assert!(root.join("phone_devices.bak").is_file());
    assert!(PhoneAuth::open(&root).is_err());
    fs::remove_file(root.join("phone_devices.json")).unwrap();
    fs::remove_file(root.join("phone_devices.bak")).unwrap();
    fs::remove_dir(root).unwrap();
}
