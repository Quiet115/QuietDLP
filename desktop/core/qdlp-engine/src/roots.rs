//! Explicit state/work locations. No migration or inspection of old app identifiers.
use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct DataRoots {
    pub state_root: PathBuf,
    pub work_root: PathBuf,
}
fn invalid() -> io::Error {
    io::Error::other("invalid_data_roots")
}
fn normalized(path: &Path) -> io::Result<PathBuf> {
    #[cfg(windows)]
    {
        Ok(PathBuf::from(
            path.to_str().ok_or_else(invalid)?.replace('/', "\\"),
        ))
    }
    #[cfg(not(windows))]
    {
        Ok(path.to_path_buf())
    }
}
fn check_path(path: &Path) -> io::Result<()> {
    if !path.is_absolute()
        || path
            .components()
            .any(|part| matches!(part, Component::ParentDir))
    {
        return Err(invalid());
    }
    for ancestor in path.ancestors() {
        match fs::symlink_metadata(ancestor) {
            Ok(metadata) => {
                if !metadata.is_dir() || metadata.file_type().is_symlink() {
                    return Err(invalid());
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if metadata.file_attributes() & 0x400 != 0 {
                        return Err(invalid());
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
fn disjoint(state: &Path, work: &Path) -> io::Result<()> {
    if state.starts_with(work) || work.starts_with(state) {
        return Err(invalid());
    }
    Ok(())
}
impl DataRoots {
    pub fn work_dir(&self, relative: &str) -> io::Result<PathBuf> {
        let relative = normalized(Path::new(relative))?;
        if relative.as_os_str().is_empty()
            || relative
                .components()
                .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(invalid());
        }
        let path = self.work_root.join(relative);
        check_path(&path)?;
        fs::create_dir_all(&path)?;
        check_path(&path)?;
        path.canonicalize()
    }
    pub fn from_known_folders(roaming: &Path, local: &Path) -> io::Result<Self> {
        let roots = Self {
            state_root: normalized(roaming)?.join("QuietDLP"),
            work_root: normalized(local)?.join("QuietDLP"),
        };
        check_path(&roots.state_root)?;
        check_path(&roots.work_root)?;
        disjoint(&roots.state_root, &roots.work_root)?;
        Ok(roots)
    }
    pub fn isolated(root: &Path) -> io::Result<Self> {
        let root = normalized(root)?;
        check_path(&root)?;
        Ok(Self {
            state_root: root.join("state"),
            work_root: root.join("work"),
        })
    }
    /// Validate both roots before creating either. Recheck after creation and resolve aliases.
    pub fn prepare(self) -> io::Result<Self> {
        let self_roots = Self {
            state_root: normalized(&self.state_root)?,
            work_root: normalized(&self.work_root)?,
        };
        self_roots.prepare_normalized()
    }
    fn prepare_normalized(self) -> io::Result<Self> {
        check_path(&self.state_root)?;
        check_path(&self.work_root)?;
        disjoint(&self.state_root, &self.work_root)?;
        fs::create_dir_all(&self.state_root)?;
        fs::create_dir_all(&self.work_root)?;
        check_path(&self.state_root)?;
        check_path(&self.work_root)?;
        let roots = Self {
            state_root: self.state_root.canonicalize()?,
            work_root: self.work_root.canonicalize()?,
        };
        disjoint(&roots.state_root, &roots.work_root)?;
        Ok(roots)
    }
    #[cfg(windows)]
    pub fn production() -> io::Result<Self> {
        use windows::{
            Win32::{
                System::Com::CoTaskMemFree,
                UI::Shell::{
                    FOLDERID_LocalAppData, FOLDERID_RoamingAppData, KF_FLAG_DEFAULT,
                    SHGetKnownFolderPath,
                },
            },
            core::GUID,
        };
        fn known(id: &GUID) -> io::Result<PathBuf> {
            let value = unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) }
                .map_err(io::Error::other)?;
            let text = unsafe { value.to_string() };
            unsafe { CoTaskMemFree(Some(value.0.cast())) };
            Ok(PathBuf::from(text.map_err(io::Error::other)?))
        }
        Self::from_known_folders(
            &known(&FOLDERID_RoamingAppData)?,
            &known(&FOLDERID_LocalAppData)?,
        )
    }
}
