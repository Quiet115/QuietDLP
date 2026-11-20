//! A process-owned Windows power request. It lasts only as long as this guard.
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows::{
    Win32::{
        Foundation::HANDLE,
        System::{
            Power::{
                PowerClearRequest, PowerCreateRequest, PowerRequestSystemRequired, PowerSetRequest,
            },
            Threading::{POWER_REQUEST_CONTEXT_SIMPLE_STRING, REASON_CONTEXT, REASON_CONTEXT_0},
        },
    },
    core::PWSTR,
};

pub struct KeepAwakeRequest(OwnedHandle);

impl KeepAwakeRequest {
    pub fn acquire(spanish: bool) -> windows::core::Result<Self> {
        let reason = if spanish {
            "QuietDLP está descargando archivos"
        } else {
            "QuietDLP is downloading files"
        };
        let mut reason = reason.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
        let context = REASON_CONTEXT {
            Version: 0, // POWER_REQUEST_CONTEXT_VERSION
            Flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
            Reason: REASON_CONTEXT_0 {
                SimpleReasonString: PWSTR(reason.as_mut_ptr()),
            },
        };
        let handle = unsafe { PowerCreateRequest(&context)? };
        // The successful create transfers one handle. Close it even if Set fails.
        let owned = unsafe { OwnedHandle::from_raw_handle(handle.0) };
        unsafe { PowerSetRequest(handle, PowerRequestSystemRequired)? };
        Ok(Self(owned))
    }
}

impl Drop for KeepAwakeRequest {
    fn drop(&mut self) {
        // Closing the owned handle also removes this power request if Clear fails.
        let handle = HANDLE(self.0.as_raw_handle());
        let _ = unsafe { PowerClearRequest(handle, PowerRequestSystemRequired) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::{ERROR_INVALID_HANDLE, GetHandleInformation};

    #[test]
    #[ignore = "Makes a short-lived power request on the Windows host"]
    fn windows_accepts_and_releases_a_keep_awake_request() {
        for spanish in [false, true] {
            let request = KeepAwakeRequest::acquire(spanish).expect("Windows power request");
            let handle = HANDLE(request.0.as_raw_handle());
            let mut flags = 0;
            unsafe { GetHandleInformation(handle, &mut flags) }.expect("request handle is open");
            drop(request);
            let error = unsafe { GetHandleInformation(handle, &mut flags) }
                .expect_err("request handle must be closed");
            assert_eq!(error.code(), ERROR_INVALID_HANDLE.to_hresult());
        }
    }
}
