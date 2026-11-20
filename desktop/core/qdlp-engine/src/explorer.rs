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
                Common::ITEMIDLIST, SHOpenFolderAndSelectItems, SHParseDisplayName, ShellExecuteW,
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
