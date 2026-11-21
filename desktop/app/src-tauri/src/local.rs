//! One pending native read grant. IPC carries an opaque token, never a path.
use qdlp_engine::conversion::SelectedInput;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicU64, Ordering},
};

pub struct Selections<T = SelectedInput> {
    value: Mutex<Option<(String, Arc<T>)>>,
    next: AtomicU64,
    picking: AtomicBool,
}
impl<T> Default for Selections<T> {
    fn default() -> Self {
        Self {
            value: Mutex::default(),
            next: AtomicU64::default(),
            picking: AtomicBool::default(),
        }
    }
}
pub struct SlideshowSelection {
    pub photos: Vec<SelectedInput>,
    pub audio: Arc<SelectedInput>,
}
impl SlideshowSelection {
    pub fn ordered_photos(&self, order: &[usize]) -> Result<Vec<SelectedInput>, String> {
        let mut seen = vec![false; self.photos.len()];
        if order.len() != seen.len() {
            return Err("invalid_slideshow".into());
        }
        order
            .iter()
            .map(|&index| {
                let used = seen.get_mut(index).ok_or("invalid_slideshow")?;
                if std::mem::replace(used, true) {
                    return Err("invalid_slideshow".into());
                }
                Ok(self.photos[index].clone())
            })
            .collect()
    }
}
pub struct Picking<'a>(&'a AtomicBool);
impl Drop for Picking<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
impl<T> Selections<T> {
    pub fn begin_pick(&self) -> Result<Picking<'_>, String> {
        self.picking
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| "local_selection_busy".to_owned())?;
        Ok(Picking(&self.picking))
    }
    pub fn store(&self, selected: T) -> Result<String, String> {
        let token = format!("local-{}", self.next.fetch_add(1, Ordering::Relaxed));
        *self
            .value
            .lock()
            .map_err(|_| "local_selection_unavailable")? =
            Some((token.clone(), Arc::new(selected)));
        Ok(token)
    }
    pub fn get(&self, token: &str) -> Result<Arc<T>, String> {
        self.value
            .lock()
            .map_err(|_| "local_selection_unavailable")?
            .as_ref()
            .filter(|(current, _)| current == token)
            .map(|(_, selected)| selected.clone())
            .ok_or_else(|| "local_selection_expired".into())
    }
    pub fn clear(&self, token: &str) -> Result<(), String> {
        let mut value = self
            .value
            .lock()
            .map_err(|_| "local_selection_unavailable")?;
        if value.as_ref().is_some_and(|(current, _)| current == token) {
            *value = None;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacing_or_clearing_an_old_selection_never_grants_or_revokes_the_new_one() {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-fixtures/native-selections");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join(format!(
            "{}-{}.media",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        std::io::Write::write_all(&mut file, b"synthetic").unwrap();
        drop(file);
        let selections = Selections::<SelectedInput>::default();
        let first = selections
            .store(SelectedInput::from_native_selection(&path).unwrap())
            .unwrap();
        let second = selections
            .store(SelectedInput::from_native_selection(&path).unwrap())
            .unwrap();
        assert_ne!(first, second);
        assert!(selections.get(&first).is_err());
        assert!(selections.get(path.to_str().unwrap()).is_err());
        selections.clear(&first).unwrap();
        assert_eq!(
            selections.get(&second).unwrap().title(),
            path.file_stem().unwrap().to_str().unwrap()
        );
        selections.clear(&second).unwrap();
        assert!(selections.get(&second).is_err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn only_one_picker_can_be_pending_and_drop_releases_it() {
        let selections = Selections::<SelectedInput>::default();
        let first = selections.begin_pick().unwrap();
        assert!(selections.begin_pick().is_err());
        drop(first);
        assert!(selections.begin_pick().is_ok());
    }
}
