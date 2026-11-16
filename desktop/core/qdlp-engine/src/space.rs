use qdlp_core::gate::{Space, space_status};
use std::path::Path;
/// Available bytes for this caller on the volume containing an existing directory.
/// An unsupported platform, missing directory or OS failure remains unknown.
pub fn available_bytes(path: &Path) -> Option<u64> {
    let path = path.canonicalize().ok()?;
    if !path.is_dir() {
        return None;
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::{Win32::Storage::FileSystem::GetDiskFreeSpaceExW, core::PCWSTR};
        let wide = path
            .as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>();
        let mut available = 0;
        unsafe {
            GetDiskFreeSpaceExW(PCWSTR(wide.as_ptr()), Some(&mut available), None, None).ok()?;
        }
        Some(available)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        None
    }
}
pub fn status(path: &Path) -> Space {
    space_status(available_bytes(path))
}
