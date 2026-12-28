use crate::config::Preferences;
use crate::i18n::{tr, Msg};
use crate::suggestion::IconId;
use crate::win32::icons::IconCache;
use crate::win32::{to_wide, WM_APP_TRAY};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIIF_NONE, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, PostMessageW, SetForegroundWindow,
    SetMenuItemInfoW, TrackPopupMenu, HICON, MENUITEMINFOW, MF_SEPARATOR, MF_STRING, MIIM_BITMAP,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_NULL,
};

pub const IDM_TRAY_OPEN_FILE_SHORTCUTS: u32 = 1001;
pub const IDM_TRAY_OPEN_WEB_SHORTCUTS: u32 = 1002;
pub const IDM_TRAY_OPEN_PREFERENCES: u32 = 1003;
pub const IDM_TRAY_CLEAR_HISTORY: u32 = 1004;
pub const IDM_TRAY_REFERENCE: u32 = 1005;
pub const IDM_TRAY_ABOUT: u32 = 1006;
pub const IDM_TRAY_CLOSE: u32 = 1007;

const TRAY_ICON_UID: u32 = 1;

pub struct TrayIcon {
    hwnd: HWND,
    added: bool,
}

impl TrayIcon {
    pub fn add(hwnd: HWND, hicon: HICON) -> Result<Self, String> {
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: TRAY_ICON_UID,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_APP_TRAY,
            hIcon: hicon,
            ..Default::default()
        };
        copy_wide_fixed(&mut nid.szTip, tr(Msg::Title));

        let ok = unsafe { Shell_NotifyIconW(NIM_ADD, &nid) };
        if !ok.as_bool() {
            return Err(tr(Msg::ProblemAddingTrayIcon).to_string());
        }
        Ok(Self { hwnd, added: true })
    }

    pub fn show_balloon(&self, message: &str, info_icon: bool) {
        if !self.added {
            return;
        }
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: TRAY_ICON_UID,
            uFlags: NIF_INFO,
            dwInfoFlags: if info_icon { NIIF_INFO } else { NIIF_NONE },
            ..Default::default()
        };
        copy_wide_fixed(&mut nid.szInfoTitle, tr(Msg::Title));
        copy_wide_fixed(&mut nid.szInfo, message);
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    pub fn remove(&mut self) {
        if !self.added {
            return;
        }
        let nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: TRAY_ICON_UID,
            ..Default::default()
        };
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        }
        self.added = false;
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        self.remove();
    }
}

pub fn show_tray_context_menu(
    hwnd: HWND,
    icons: &mut IconCache,
    prefs: &Preferences,
) -> Option<u32> {
    unsafe {
        let hmenu = CreatePopupMenu().ok()?;

        append_item(
            hmenu,
            IDM_TRAY_OPEN_FILE_SHORTCUTS,
            tr(Msg::OpenFileShortcutsFile),
            None,
            icons,
            prefs,
        );
        append_item(
            hmenu,
            IDM_TRAY_OPEN_WEB_SHORTCUTS,
            tr(Msg::OpenWebShortcutsFile),
            None,
            icons,
            prefs,
        );
        let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());

        append_item(
            hmenu,
            IDM_TRAY_OPEN_PREFERENCES,
            tr(Msg::OpenPreferencesFile),
            None,
            icons,
            prefs,
        );
        append_item(
            hmenu,
            IDM_TRAY_CLEAR_HISTORY,
            tr(Msg::ClearHistory),
            None,
            icons,
            prefs,
        );
        let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());

        append_item(
            hmenu,
            IDM_TRAY_REFERENCE,
            tr(Msg::Reference),
            Some(&IconId::Help),
            icons,
            prefs,
        );
        append_item(
            hmenu,
            IDM_TRAY_ABOUT,
            tr(Msg::About),
            Some(&IconId::LavandaMini),
            icons,
            prefs,
        );
        append_item(
            hmenu,
            IDM_TRAY_CLOSE,
            tr(Msg::Close),
            None,
            icons,
            prefs,
        );

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);

        let cmd = TrackPopupMenu(
            hmenu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_LEFTALIGN | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            None,
        );
        let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(hmenu);

        if cmd.0 != 0 {
            Some(cmd.0 as u32)
        } else {
            None
        }
    }
}

unsafe fn append_item(
    hmenu: windows::Win32::UI::WindowsAndMessaging::HMENU,
    id: u32,
    label: &str,
    icon: Option<&IconId>,
    icons: &mut IconCache,
    prefs: &Preferences,
) {
    let wlabel = to_wide(label);
    let _ = AppendMenuW(hmenu, MF_STRING, id as usize, PCWSTR(wlabel.as_ptr()));
    if let Some(icon_id) = icon {
        if let Some(hbmp) = icons.get_menu_bitmap(icon_id, prefs) {
            let mii = MENUITEMINFOW {
                cbSize: std::mem::size_of::<MENUITEMINFOW>() as u32,
                fMask: MIIM_BITMAP,
                hbmpItem: hbmp,
                ..Default::default()
            };
            let _ = SetMenuItemInfoW(hmenu, id, false, &mii);
        }
    }
}

fn copy_wide_fixed<const N: usize>(dst: &mut [u16; N], s: &str) {
    dst.fill(0);
    for (i, ch) in s.encode_utf16().take(N.saturating_sub(1)).enumerate() {
        dst[i] = ch;
    }
}
