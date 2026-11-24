//! Send verified paths and fixed destinations to the Windows shell.
use std::{
    io,
    path::{Component, Path, Prefix},
    ptr,
};
use windows::{
    Win32::{
        System::Com::{
            COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoTaskMemFree,
            CoUninitialize,
        },
        UI::{
            Shell::{
                BHID_Transfer, Common::ITEMIDLIST, FOLDERID_RecycleBinFolder, IShellItem,
                ITransferSource, KF_FLAG_DEFAULT, SHCreateItemFromParsingName,
                SHGetKnownFolderItem, SHOpenFolderAndSelectItems, SHParseDisplayName,
                SIGDN_FILESYSPATH, ShellExecuteW, TSF_NORMAL,
            },
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::{PCWSTR, w},
};

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

struct ShellItem(*mut ITEMIDLIST);
impl Drop for ShellItem {
    fn drop(&mut self) {
        unsafe { CoTaskMemFree(Some(self.0.cast())) }
    }
}

fn shell_path(path: &Path) -> io::Result<Vec<u16>> {
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return Err(io::Error::other("unsupported shell path"));
    };
    let full = path
        .to_str()
        .ok_or_else(|| io::Error::other("unsupported shell path"))?;
    let shell_path = match prefix.kind() {
        Prefix::VerbatimDisk(_) => full[4..].to_owned(),
        Prefix::VerbatimUNC(..) => format!(r"\\{}", &full[8..]),
        Prefix::Disk(_) | Prefix::UNC(..) => full.to_owned(),
        _ => return Err(io::Error::other("unsupported shell path")),
    };
    if Path::new(&shell_path).canonicalize()? != path {
        return Err(io::Error::other("shell path changed"));
    }
    Ok(shell_path.encode_utf16().chain([0]).collect())
}

fn shell_apartment(flags: windows::Win32::System::Com::COINIT) -> io::Result<Apartment> {
    unsafe { CoInitializeEx(None, flags) }
        .ok()
        .map_err(io::Error::other)?;
    Ok(Apartment)
}

pub(crate) fn select_file(path: &Path) -> io::Result<()> {
    let wide = shell_path(path)?;
    let _apartment = shell_apartment(COINIT_APARTMENTTHREADED)?;
    let mut item = ShellItem(ptr::null_mut());
    unsafe { SHParseDisplayName(PCWSTR(wide.as_ptr()), None, &mut item.0, 0, None) }
        .map_err(io::Error::other)?;
    if item.0.is_null() {
        return Err(io::Error::other("no shell item"));
    }
    unsafe { SHOpenFolderAndSelectItems(item.0, None, 0) }.map_err(io::Error::other)
}

pub(crate) fn open_media_file(path: &Path) -> io::Result<()> {
    let wide = shell_path(path)?;
    shell_open(&wide).map_err(|_| io::Error::other("history_output_open_failed"))
}

pub(crate) fn open_chapter_folder(path: &Path) -> io::Result<()> {
    shell_open(&shell_path(path)?)
}

/// A missing identity after a successful request means the caller must review the outcome.
pub(crate) fn recycle_file(path: &Path) -> io::Result<Option<crate::storage::FileIdentity>> {
    let _apartment = shell_apartment(COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)
        .map_err(|_| io::Error::other("history_output_recycle_failed"))?;
    recycled_shell_item(path).map(|item| recycled_identity(&item))
}

fn recycled_shell_item(path: &Path) -> io::Result<IShellItem> {
    let failed = |_| io::Error::other("history_output_recycle_failed");
    let source_path = shell_path(path)?;
    let parent_path = shell_path(
        path.parent()
            .ok_or_else(|| io::Error::other("history_output_recycle_failed"))?,
    )?;
    let source: IShellItem =
        unsafe { SHCreateItemFromParsingName(PCWSTR(source_path.as_ptr()), None) }
            .map_err(failed)?;
    let parent: IShellItem =
        unsafe { SHCreateItemFromParsingName(PCWSTR(parent_path.as_ptr()), None) }
            .map_err(failed)?;
    let recycle_bin: IShellItem =
        unsafe { SHGetKnownFolderItem(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT, None) }
            .map_err(failed)?;
    let transfer: ITransferSource =
        unsafe { parent.BindToHandler(None, &BHID_Transfer) }.map_err(failed)?;
    unsafe { transfer.RecycleItem(&source, &recycle_bin, TSF_NORMAL.0 as u32) }.map_err(failed)
}

fn recycled_identity(item: &IShellItem) -> Option<crate::storage::FileIdentity> {
    let path = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }.ok()?;
    let name = unsafe { path.to_string() };
    unsafe { CoTaskMemFree(Some(path.0.cast())) };
    name.ok()
        .and_then(|name| crate::storage::identity(Path::new(&name)).ok().flatten())
}

pub(crate) fn shell_open(wide: &[u16]) -> io::Result<()> {
    if wide
        .strip_suffix(&[0])
        .is_none_or(|text| text.is_empty() || text.contains(&0))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid shell text",
        ));
    }
    let _apartment = shell_apartment(COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)?;
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if (result.0 as isize) <= 32 {
        return Err(io::Error::other("Windows shell open failed"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{identity, temporary};
    use std::{fs, thread, time::Duration};
    use windows::{
        Win32::{
            Foundation::HWND,
            UI::Shell::{BHID_SFObject, CMINVOKECOMMANDINFO, IContextMenu, IShellFolder},
        },
        core::s,
    };

    #[test]
    #[ignore = "moves a newly generated fixture file to the Windows Recycle Bin and restores that exact item"]
    fn windows_shell_restores_the_exact_recycled_fixture_to_its_original_path() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-fixtures");
        fs::create_dir_all(&fixtures).unwrap();
        let root = temporary(&fixtures, "shell-restore");
        fs::create_dir(&root).unwrap();
        let path = root
            .canonicalize()
            .unwrap()
            .join("QuietDLP synthetic restore.mp4");
        let contents = b"QuietDLP synthetic Shell Restore test";
        fs::write(&path, contents).unwrap();
        let original = identity(&path).unwrap().unwrap();

        let _apartment =
            shell_apartment(COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).unwrap();
        let item = recycled_shell_item(&path).unwrap();
        assert!(original.same_file(&recycled_identity(&item).unwrap()));
        assert!(!path.exists());

        let recycle_bin: IShellItem =
            unsafe { SHGetKnownFolderItem(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT, None) }
                .unwrap();
        let folder: IShellFolder =
            unsafe { recycle_bin.BindToHandler(None, &BHID_SFObject) }.unwrap();
        let moved = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }.unwrap();
        let mut child = ShellItem(ptr::null_mut());
        let status = unsafe {
            folder.ParseDisplayName(
                HWND::default(),
                None,
                PCWSTR(moved.0),
                None,
                &mut child.0,
                ptr::null_mut(),
            )
        };
        unsafe { CoTaskMemFree(Some(moved.0.cast())) };
        status.unwrap();
        let parsed: IShellItem =
            unsafe { windows::Win32::UI::Shell::SHCreateItemWithParent(None, &folder, child.0) }
                .unwrap();
        assert!(original.same_file(&recycled_identity(&parsed).unwrap()));
        let menu: IContextMenu =
            unsafe { folder.GetUIObjectOf(HWND::default(), &[child.0], None) }.unwrap();
        let command = CMINVOKECOMMANDINFO {
            cbSize: std::mem::size_of::<CMINVOKECOMMANDINFO>() as u32,
            lpVerb: s!("undelete"),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        unsafe { menu.InvokeCommand(&command) }.unwrap();
        for _ in 0..50 {
            if path.exists() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(fs::read(&path).unwrap(), contents);
        assert!(original.same_file(&identity(&path).unwrap().unwrap()));
    }
}
