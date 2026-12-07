//! Local OS-version data and browser dispatch for feedback and support.
use std::io;

pub fn windows_version() -> Option<String> {
    #[cfg(windows)]
    {
        use windows::{
            System::Profile::AnalyticsInfo,
            Win32::{
                Foundation::RPC_E_CHANGED_MODE,
                System::WinRT::{
                    RO_INIT_MULTITHREADED, RO_INIT_SINGLETHREADED, RoInitialize, RoUninitialize,
                },
            },
        };
        struct Apartment;
        impl Drop for Apartment {
            fn drop(&mut self) {
                unsafe { RoUninitialize() };
            }
        }
        match unsafe { RoInitialize(RO_INIT_MULTITHREADED) } {
            Ok(()) => {}
            Err(error) if error.code() == RPC_E_CHANGED_MODE => {
                unsafe { RoInitialize(RO_INIT_SINGLETHREADED) }.ok()?
            }
            Err(_) => return None,
        }
        let _apartment = Apartment;
        let value = AnalyticsInfo::VersionInfo()
            .ok()?
            .DeviceFamilyVersion()
            .ok()?;
        qdlp_core::feedback::windows_family_version(&value.to_string())
    }
    #[cfg(not(windows))]
    {
        None
    }
}

pub fn open_feedback_issue(url: &str) -> io::Result<()> {
    let query = url
        .strip_prefix(qdlp_core::feedback::NEW_ISSUE_URL)
        .and_then(|suffix| suffix.strip_prefix('?'));
    if url.len() > 2000
        || query.is_none_or(str::is_empty)
        || !url
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && byte != b'#')
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid feedback link",
        ));
    }
    open_in_browser(url)
}

pub fn open_donation_page() -> io::Result<()> {
    open_in_browser("https://ko-fi.com/quiet115")
}

fn open_in_browser(url: &str) -> io::Result<()> {
    #[cfg(windows)]
    {
        let wide: Vec<_> = url.encode_utf16().chain([0]).collect();
        crate::explorer::shell_open(&wide)
    }
    #[cfg(not(windows))]
    {
        let _ = url;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "browser unavailable",
        ))
    }
}
