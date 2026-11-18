//! Local OS-version read only. No model, device identifier, account, path or network query.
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
