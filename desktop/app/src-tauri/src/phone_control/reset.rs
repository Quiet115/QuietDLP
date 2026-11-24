use super::UNAVAILABLE;
use qdlp_engine::{phone_receiver::PhoneArchiveManifest, storage::AtomicStore};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) const PENDING: &str = "phone_reset_pending";
pub(super) const REVIEW: &str = "phone_reset_review";
const PREFIX: &str = "phone-state-";

#[derive(Deserialize, Serialize)]
#[serde(tag = "phase", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum State {
    Active {
        generation: String,
    },
    Pending {
        generation: String,
        previous: Option<String>,
        #[serde(default)]
        manifest: Option<PhoneArchiveManifest>,
    },
    Review,
}

fn load(root: &Path) -> Result<(AtomicStore, Option<State>), &'static str> {
    let store = AtomicStore::new(root, "phone_reset").map_err(|_| REVIEW)?;
    let state = match store.load::<State>().map_err(|_| REVIEW)? {
        Some(loaded) if !loaded.recovered => Some(loaded.value),
        Some(_) => return Err(REVIEW),
        None => None,
    };
    Ok((store, state))
}

fn directory(root: &Path, generation: &str) -> Result<PathBuf, &'static str> {
    if generation.len() > 96
        || !generation.strip_prefix(PREFIX).is_some_and(|suffix| {
            suffix.split('-').count() == 3
                && suffix
                    .split('-')
                    .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
        })
    {
        return Err(REVIEW);
    }
    let root = root.canonicalize().map_err(|_| REVIEW)?;
    let path = root.join(generation);
    let metadata = fs::symlink_metadata(&path).map_err(|_| REVIEW)?;
    if !metadata.is_dir()
        || metadata.file_attributes() & 0x400 != 0
        || path.canonicalize().map_err(|_| REVIEW)? != path
    {
        return Err(REVIEW);
    }
    Ok(path)
}

pub(super) fn active_root(root: &Path) -> Result<PathBuf, &'static str> {
    match load(root)?.1 {
        Some(State::Active { generation }) => directory(root, &generation),
        Some(State::Pending { .. }) => Err(PENDING),
        Some(State::Review) => Err(REVIEW),
        None => Ok(root.to_owned()),
    }
}

pub(super) struct Reset {
    pub store: AtomicStore,
    pub generation: String,
    pub old: PathBuf,
    pub fresh: PathBuf,
    pub previous: Option<String>,
    pub manifest: Option<PhoneArchiveManifest>,
}

pub(super) fn begin(root: &Path) -> Result<Reset, &'static str> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let (store, current) = load(root)?;
    let already_pending = matches!(current, Some(State::Pending { .. }));
    let (generation, previous, manifest) = match current {
        Some(State::Review) => return Err(REVIEW),
        Some(State::Pending {
            generation,
            previous,
            manifest,
        }) => (generation, previous, manifest),
        previous => {
            let previous = match previous {
                Some(State::Active { generation }) => {
                    directory(root, &generation)?;
                    Some(generation)
                }
                None => None,
                _ => return Err(REVIEW),
            };
            let time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| UNAVAILABLE)?
                .as_nanos();
            let serial = NEXT.fetch_add(1, Ordering::Relaxed);
            let generation = format!("{PREFIX}{}-{time}-{serial}", std::process::id());
            fs::create_dir(root.join(&generation)).map_err(|_| UNAVAILABLE)?;
            (generation, previous, None)
        }
    };
    if previous.as_deref() == Some(generation.as_str()) {
        return Err(REVIEW);
    }
    let old = previous
        .as_deref()
        .map(|name| directory(root, name))
        .transpose()?
        .unwrap_or_else(|| root.to_owned());
    let fresh = directory(root, &generation)?;
    if !already_pending {
        store
            .save(&State::Pending {
                generation: generation.clone(),
                previous: previous.clone(),
                manifest: None,
            })
            .map_err(|_| UNAVAILABLE)?;
    }
    Ok(Reset {
        store,
        generation,
        old,
        fresh,
        previous,
        manifest,
    })
}
