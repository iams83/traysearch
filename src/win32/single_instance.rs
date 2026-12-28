use crate::win32::to_wide;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, LPARAM, WPARAM,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    PostMessageW, RegisterWindowMessageW, HWND_BROADCAST,
};

pub struct SingleInstanceGuard {
    handle: HANDLE,
    pub already_opened_msg: u32,
}

impl SingleInstanceGuard {
    pub fn acquire() -> Option<Self> {
        let msg_name = to_wide("TraySearch_Native_AlreadyOpened_Msg");
        let already_opened_msg = unsafe { RegisterWindowMessageW(PCWSTR(msg_name.as_ptr())) };

        let mutex_name = to_wide("Local\\TraySearch_Native_SingleInstance_Mutex");
        let handle = unsafe { CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr())) }.ok()?;

        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe {
                let _ = PostMessageW(
                    HWND_BROADCAST,
                    already_opened_msg,
                    WPARAM(0),
                    LPARAM(0),
                );
                let _ = CloseHandle(handle);
            }
            return None;
        }

        Some(Self {
            handle,
            already_opened_msg,
        })
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.handle);
            }
        }
    }
}
