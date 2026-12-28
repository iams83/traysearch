use crate::win32::WM_APP_HOTKEY_OPEN;
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, KEYEVENTF_KEYUP, VK_LWIN, VK_RWIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, PostMessageW, SetWindowsHookExW, UnhookWindowsHookEx, HHOOK, KBDLLHOOKSTRUCT,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

const VK_Z: u32 = 0x5A;
const MAX_WIN_HOLD_MILLIS: u64 = 5000;

static TARGET_HWND: AtomicIsize = AtomicIsize::new(0);
static WIN_PRESSED_MS: AtomicU64 = AtomicU64::new(0);

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

unsafe extern "system" fn low_level_keyboard_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0 {
        let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        let msg = wparam.0 as u32;
        let vk = kb.vkCode;

        if vk == VK_LWIN.0 as u32 || vk == VK_RWIN.0 as u32 {
            match msg {
                WM_KEYDOWN | WM_SYSKEYDOWN => {
                    WIN_PRESSED_MS.store(now_millis(), Ordering::Relaxed);
                }
                WM_KEYUP | WM_SYSKEYUP => {
                    WIN_PRESSED_MS.store(0, Ordering::Relaxed);
                }
                _ => {}
            }
        } else if vk == VK_Z && (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN) {
            let pressed_at = WIN_PRESSED_MS.load(Ordering::Relaxed);
            if pressed_at > 0 && now_millis().saturating_sub(pressed_at) < MAX_WIN_HOLD_MILLIS {
                let raw_hwnd = TARGET_HWND.load(Ordering::Relaxed);
                if raw_hwnd != 0 {
                    // Send a dummy key-up so releasing Win does not pop open the Start menu
                    keybd_event(0xFF, 0, KEYEVENTF_KEYUP, 0);
                    let _ = PostMessageW(
                        HWND(raw_hwnd as *mut _),
                        WM_APP_HOTKEY_OPEN,
                        WPARAM(0),
                        LPARAM(0),
                    );
                    return LRESULT(1);
                }
            }
        }
    }

    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}

pub struct GlobalHotkey {
    hook: HHOOK,
}

impl GlobalHotkey {
    pub fn install(target_hwnd: HWND) -> Result<Self, String> {
        TARGET_HWND.store(target_hwnd.0 as isize, Ordering::SeqCst);
        let hmod = unsafe { GetModuleHandleW(None) }.unwrap_or_default();
        let hook = unsafe {
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_keyboard_proc), hmod, 0)
        }
        .map_err(|e| format!("SetWindowsHookExW failed: {e}"))?;
        Ok(Self { hook })
    }
}

impl Drop for GlobalHotkey {
    fn drop(&mut self) {
        TARGET_HWND.store(0, Ordering::SeqCst);
        if !self.hook.is_invalid() {
            unsafe {
                let _ = UnhookWindowsHookEx(self.hook);
            }
        }
    }
}
