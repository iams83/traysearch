pub mod help_window;
pub mod hotkey;
pub mod icons;
pub mod input_dialog;
pub mod search_dialog;
pub mod shell;
pub mod single_instance;
pub mod tray;

use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK, WM_APP};

pub const WM_APP_TRAY: u32 = WM_APP + 1;
pub const WM_APP_HOTKEY_OPEN: u32 = WM_APP + 2;
pub const WM_APP_SEARCH_DONE: u32 = WM_APP + 3;
pub const WM_APP_EXIT: u32 = WM_APP + 4;
pub const WM_APP_OPEN_HELP: u32 = WM_APP + 5;

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn show_error_box(hwnd: HWND, title: &str, msg: &str) {
    let t = to_wide(title);
    let m = to_wide(msg);
    unsafe {
        MessageBoxW(
            hwnd,
            PCWSTR(m.as_ptr()),
            PCWSTR(t.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}
