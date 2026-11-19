//! Select a verified filesystem entry in Windows Explorer.
use std::{
    io,
    path::{Component, Path, Prefix},
    ptr,
};
use windows::{
    Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize},
        UI::Shell::{Common::ITEMIDLIST, SHOpenFolderAndSelectItems, SHParseDisplayName},
    },
    core::PCWSTR,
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

pub(crate) fn select_file(path: &Path) -> io::Result<()> {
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
    let wide: Vec<_> = shell_path.encode_utf16().chain([0]).collect();
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
        .ok()
        .map_err(io::Error::other)?;
    let _apartment = Apartment;
    let mut item = ShellItem(ptr::null_mut());
    unsafe { SHParseDisplayName(PCWSTR(wide.as_ptr()), None, &mut item.0, 0, None) }
        .map_err(io::Error::other)?;
    if item.0.is_null() {
        return Err(io::Error::other("no shell item"));
    }
    unsafe { SHOpenFolderAndSelectItems(item.0, None, 0) }.map_err(io::Error::other)
}
