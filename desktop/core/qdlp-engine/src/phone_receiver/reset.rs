use crate::{
    explorer::recycle_file,
    storage::{FileIdentity, handle_identity, is_reparse, lock_directory},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io,
    net::IpAddr,
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

const STORES: [&str; 4] = [
    "phone_receiver",
    "phone_devices",
    "phone_links",
    "phone_identity",
];

#[derive(Debug, PartialEq, Eq)]
pub enum PhoneArchiveError {
    Retry,
    Review,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PhoneArchiveManifest {
    root: FileIdentity,
    entries: Vec<(String, FileIdentity)>,
    #[serde(default)]
    identities: Option<BTreeMap<PathBuf, FileIdentity>>,
}

pub fn phone_archive_manifest(root: &Path) -> Result<PhoneArchiveManifest, PhoneArchiveError> {
    let (root, _parent, root_identity) = archive_root(root)?;
    let targets = targets(&root)?;
    let identities = targets
        .iter()
        .find(|(path, _, _)| path.ends_with("phone-identities"))
        .map(|(path, _, _)| identity_tree(path))
        .transpose()?;
    let entries = targets
        .into_iter()
        .map(|(path, _, identity)| {
            (
                path.file_name()
                    .expect("archive leaf")
                    .to_string_lossy()
                    .into_owned(),
                identity,
            )
        })
        .collect();
    Ok(PhoneArchiveManifest {
        root: root_identity,
        entries,
        identities,
    })
}

/// Recycle only the phone stores in a locked state directory. Never permanently delete them.
pub fn archive_phone_state(
    root: &Path,
    manifest: &PhoneArchiveManifest,
) -> Result<(), PhoneArchiveError> {
    archive_with(root, manifest, recycle_file)
}

fn archive_with(
    root: &Path,
    manifest: &PhoneArchiveManifest,
    mut recycle: impl FnMut(&Path) -> io::Result<Option<FileIdentity>>,
) -> Result<(), PhoneArchiveError> {
    use PhoneArchiveError::{Retry, Review};
    let (root, _parent, root_identity) = archive_root(root)?;
    if !manifest.root.same_file(&root_identity) {
        return Err(Review);
    }
    let targets = targets(&root)?;
    if targets.iter().any(|(path, _, current)| {
        let leaf = path.file_name().and_then(|name| name.to_str());
        !manifest
            .entries
            .iter()
            .any(|(name, id)| Some(name.as_str()) == leaf && id.same_file(current))
    }) {
        return Err(Review);
    }
    let matches_tree = |path: &Path| {
        if !path.ends_with("phone-identities") {
            return Ok(());
        }
        let expected = manifest.identities.as_ref().ok_or(Review)?;
        let current = identity_tree(path)?;
        if current.len() != expected.len()
            || current
                .iter()
                .any(|(name, found)| !expected.get(name).is_some_and(|id| id.same_file(found)))
        {
            return Err(Review);
        }
        Ok(())
    };
    for (path, _, _) in &targets {
        matches_tree(path)?;
    }
    for (path, opened, identity) in targets {
        let original_matches = || {
            open(&path)
                .and_then(|file| handle_identity(&file))
                .ok()
                .flatten()
                .is_some_and(|current| identity.same_file(&current))
        };
        if !original_matches() {
            return Err(Review);
        }
        matches_tree(&path)?;
        match recycle(&path) {
            Ok(Some(moved)) if identity.same_file(&moved) => {
                if !matches!(fs::symlink_metadata(&path), Err(error) if error.kind() == io::ErrorKind::NotFound)
                {
                    return Err(Review);
                }
            }
            Err(_) if original_matches() => return Err(Retry),
            _ => return Err(Review),
        }
        drop(opened);
    }
    Ok(())
}

fn archive_root(root: &Path) -> Result<(PathBuf, File, FileIdentity), PhoneArchiveError> {
    use PhoneArchiveError::{Retry, Review};
    let metadata = fs::symlink_metadata(root).map_err(|_| Retry)?;
    if is_reparse(&metadata) || !metadata.is_dir() {
        return Err(Review);
    }
    let root = root.canonicalize().map_err(|_| Retry)?;
    let guard = lock_directory(&root).map_err(|_| Review)?;
    let identity = handle_identity(&guard)
        .map_err(|_| Retry)?
        .filter(FileIdentity::can_track_rename)
        .ok_or(Review)?;
    Ok((root, guard, identity))
}

type Target = (PathBuf, File, FileIdentity);

fn targets(root: &Path) -> Result<Vec<Target>, PhoneArchiveError> {
    let mut targets = Vec::new();
    for store in STORES {
        for extension in ["json", "bak"] {
            prepare(
                &root.join(format!("{store}.{extension}")),
                false,
                &mut targets,
            )?;
        }
    }
    prepare(&root.join("phone-identities"), true, &mut targets)?;
    Ok(targets)
}

fn open(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .share_mode(5)
        .custom_flags(0x0200_0000 | 0x0020_0000)
        .open(path)
}

fn prepare(
    path: &Path,
    directory: bool,
    targets: &mut Vec<Target>,
) -> Result<(), PhoneArchiveError> {
    use PhoneArchiveError::{Retry, Review};
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err(Retry),
        Ok(metadata)
            if is_reparse(&metadata)
                || metadata.is_dir() != directory
                || (!directory && !metadata.is_file()) =>
        {
            return Err(Review);
        }
        Ok(_) => {}
    }
    let (file, identity) = checked_open(path, directory)?;
    targets.push((path.to_owned(), file, identity));
    Ok(())
}

fn checked_open(path: &Path, directory: bool) -> Result<(File, FileIdentity), PhoneArchiveError> {
    use PhoneArchiveError::{Retry, Review};
    let file = open(path).map_err(|_| Retry)?;
    let metadata = file.metadata().map_err(|_| Retry)?;
    if is_reparse(&metadata)
        || metadata.is_dir() != directory
        || (!directory && !metadata.is_file())
        || path.canonicalize().map_err(|_| Review)? != path
    {
        return Err(Review);
    }
    let identity = handle_identity(&file)
        .map_err(|_| Retry)?
        .filter(FileIdentity::can_track_rename)
        .ok_or(Review)?;
    Ok((file, identity))
}

fn identity_tree(root: &Path) -> Result<BTreeMap<PathBuf, FileIdentity>, PhoneArchiveError> {
    use PhoneArchiveError::{Retry, Review};
    let mut identities = BTreeMap::new();
    for entry in fs::read_dir(root).map_err(|_| Retry)? {
        let entry = entry.map_err(|_| Retry)?;
        let name = entry.file_name();
        if !name
            .to_str()
            .is_some_and(|name| name.replace('_', ":").parse::<IpAddr>().is_ok())
        {
            return Err(Review);
        }
        let (_directory, identity) = checked_open(&entry.path(), true)?;
        identities.insert(PathBuf::from(&name), identity);
        for file in fs::read_dir(entry.path()).map_err(|_| Retry)? {
            let file = file.map_err(|_| Retry)?;
            let leaf = file.file_name();
            if !leaf.to_str().is_some_and(|name| {
                matches!(name, "phone_identity.json" | "phone_identity.bak")
                    || [".phone_identity-", ".backup-"].iter().any(|prefix| {
                        name.strip_prefix(prefix)
                            .and_then(|tail| tail.strip_suffix(".new"))
                            .and_then(|digits| digits.split_once('-'))
                            .is_some_and(|(pid, number)| {
                                [pid, number].into_iter().all(|part| {
                                    !part.is_empty()
                                        && part.bytes().all(|byte| byte.is_ascii_digit())
                                })
                            })
                    })
            }) {
                return Err(Review);
            }
            let (_, identity) = checked_open(&file.path(), false)?;
            identities.insert(Path::new(&name).join(leaf), identity);
        }
    }
    Ok(identities)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{identity, temporary};

    fn fixture() -> PathBuf {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-fixtures");
        fs::create_dir_all(&parent).unwrap();
        let root = temporary(&parent, "phone-archive");
        fs::create_dir(&root).unwrap();
        root.canonicalize().unwrap()
    }

    #[test]
    fn the_phone_manifest_never_adopts_a_replacement_or_an_unrelated_file() {
        let root = fixture();
        let path = root.join("phone_links.json");
        let other = root.join("queue.json");
        let retained = root.join("fixture-original.json");
        fs::write(&path, b"synthetic phone data").unwrap();
        fs::write(&other, b"separate queue").unwrap();
        let manifest = phone_archive_manifest(&root).unwrap();
        fs::rename(&path, &retained).unwrap();
        fs::write(&path, b"synthetic phone data").unwrap();

        assert_eq!(
            archive_with(&root, &manifest, |_| panic!(
                "archive only recorded identities"
            )),
            Err(PhoneArchiveError::Review)
        );
        assert_eq!(fs::read(&path).unwrap(), fs::read(&retained).unwrap());
        assert_ne!(identity(&path).unwrap(), identity(&retained).unwrap());
        assert_eq!(fs::read(&other).unwrap(), b"separate queue");
    }

    #[test]
    fn a_replacement_state_directory_cannot_complete_an_old_archive() {
        let parent = fixture();
        let root = parent.join("state");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("phone_receiver.json"), b"synthetic preference").unwrap();
        let manifest = phone_archive_manifest(&root).unwrap();
        fs::rename(&root, parent.join("displaced")).unwrap();
        fs::create_dir(&root).unwrap();
        assert_eq!(
            archive_with(&root, &manifest, |_| panic!("changed state directory")),
            Err(PhoneArchiveError::Review)
        );
        assert_eq!(
            fs::read(parent.join("displaced/phone_receiver.json")).unwrap(),
            b"synthetic preference"
        );
    }

    #[test]
    fn replacing_a_certificate_inside_the_recorded_directory_requires_review() {
        let root = fixture();
        let identities = root.join("phone-identities/127.0.0.1");
        let certificate = identities.join("phone_identity.json");
        let original = root.join("fixture-original.json");
        fs::create_dir_all(&identities).unwrap();
        fs::write(&certificate, b"synthetic private identity").unwrap();
        let manifest = phone_archive_manifest(&root).unwrap();
        fs::rename(&certificate, &original).unwrap();
        fs::write(&certificate, b"synthetic private identity").unwrap();

        assert_eq!(
            archive_with(&root, &manifest, |_| panic!(
                "archive only recorded identities"
            )),
            Err(PhoneArchiveError::Review)
        );
        assert!(certificate.is_file());
        assert!(original.is_file());
    }

    #[test]
    fn an_older_pending_manifest_does_not_adopt_unrecorded_certificates() {
        let root = fixture();
        let identities = root.join("phone-identities/127.0.0.1");
        fs::create_dir_all(&identities).unwrap();
        fs::write(identities.join("phone_identity.bak"), b"synthetic backup").unwrap();
        let manifest = phone_archive_manifest(&root).unwrap();
        let saved = serde_json::to_vec(&manifest).unwrap();
        let round_trip: PhoneArchiveManifest = serde_json::from_slice(&saved).unwrap();
        assert_eq!(round_trip.identities, manifest.identities);

        let old = serde_json::json!({"root": manifest.root, "entries": manifest.entries});
        let old = serde_json::from_value(old).unwrap();
        assert_eq!(
            archive_with(&root, &old, |_| panic!(
                "the inner files were never recorded"
            )),
            Err(PhoneArchiveError::Review)
        );
        assert_eq!(
            fs::read(identities.join("phone_identity.bak")).unwrap(),
            b"synthetic backup"
        );
    }

    #[test]
    fn an_interrupted_archive_can_finish_using_only_the_remaining_phone_identities() {
        let root = fixture();
        let retired = root.join("retired");
        let identities = root.join("phone-identities/127.0.0.1");
        fs::create_dir(&retired).unwrap();
        fs::create_dir_all(&identities).unwrap();
        fs::write(
            identities.join("phone_identity.json"),
            b"synthetic identity",
        )
        .unwrap();
        fs::write(root.join("phone_receiver.json"), b"synthetic preference").unwrap();
        fs::write(root.join("phone_devices.bak"), b"synthetic backup").unwrap();
        fs::write(root.join("settings.json"), b"separate settings").unwrap();
        let manifest = phone_archive_manifest(&root).unwrap();
        let archive = |path: &Path| {
            let dest = retired.join(path.file_name().unwrap());
            fs::rename(path, &dest)?;
            identity(&dest)
        };
        let mut count = 0;
        let interrupted = archive_with(&root, &manifest, |path| {
            count += 1;
            if count == 2 {
                return Err(io::Error::other("synthetic interruption"));
            }
            archive(path)
        });
        assert_eq!(interrupted, Err(PhoneArchiveError::Retry));
        archive_with(&root, &manifest, archive).unwrap();
        archive_with(&root, &manifest, |_| panic!("nothing to archive twice")).unwrap();
        assert_eq!(fs::read_dir(&retired).unwrap().count(), 3);
        assert_eq!(
            fs::read(root.join("settings.json")).unwrap(),
            b"separate settings"
        );
    }

    #[test]
    #[ignore = "uses Windows Recycle Bin for a synthetic phone store and its identity directory"]
    fn windows_shell_recycles_the_registered_synthetic_phone_state() {
        let root = fixture();
        let identities = root.join("phone-identities/127.0.0.1");
        fs::create_dir_all(&identities).unwrap();
        fs::write(
            identities.join("phone_identity.json"),
            b"QuietDLP synthetic phone identity fixture",
        )
        .unwrap();
        fs::write(
            root.join("phone_devices.json"),
            b"QuietDLP synthetic phone devices fixture",
        )
        .unwrap();
        fs::write(root.join("settings.json"), b"unrelated fixture settings").unwrap();
        let manifest = phone_archive_manifest(&root).unwrap();

        archive_phone_state(&root, &manifest).unwrap();
        assert!(!root.join("phone_devices.json").exists());
        assert!(!root.join("phone-identities").exists());
        assert_eq!(
            fs::read(root.join("settings.json")).unwrap(),
            b"unrelated fixture settings"
        );
    }
}
