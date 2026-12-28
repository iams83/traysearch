use crate::config::{detect_git_bash, Preferences};
use crate::i18n::{tr, tr1, Msg};
use crate::win32::{show_error_box, to_wide};
use std::path::Path;
use std::process::Command;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::Shell::{ShellExecuteExW, ShellExecuteW, SEE_MASK_INVOKEIDLIST, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;

pub fn copy_to_clipboard(text: &str) -> Result<(), String> {
    let wide = to_wide(text);
    let byte_len = wide.len() * std::mem::size_of::<u16>();
    unsafe {
        OpenClipboard(HWND::default()).map_err(|e| format!("OpenClipboard failed: {e}"))?;
        let _ = EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len)
            .map_err(|e| {
                let _ = CloseClipboard();
                format!("GlobalAlloc failed: {e}")
            })?;
        let ptr = GlobalLock(hmem);
        if ptr.is_null() {
            let _ = CloseClipboard();
            return Err("GlobalLock failed".into());
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, ptr as *mut u8, byte_len);
        let _ = GlobalUnlock(hmem);

        let res = SetClipboardData(CF_UNICODETEXT.0 as u32, HANDLE(hmem.0));
        let _ = CloseClipboard();
        res.map_err(|e| format!("SetClipboardData failed: {e}"))?;
    }
    Ok(())
}

pub fn copy_path_as_c_string(path: &Path) -> Result<(), String> {
    let escaped = path.to_string_lossy().replace('\\', "\\\\");
    copy_to_clipboard(&format!("\"{escaped}\""))
}

pub fn open_file(hwnd: HWND, path: &Path) {
    let path_str = path.to_string_lossy();
    let verb = to_wide("open");
    let file = to_wide(&path_str);
    let ret = unsafe {
        ShellExecuteW(
            hwnd,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        )
    };
    if (ret.0 as isize) <= 32 {
        // Fallback to explorer.exe
        if let Err(e) = Command::new("explorer.exe").arg(path).spawn() {
            show_error_box(hwnd, tr(Msg::Title), &e.to_string());
        }
    }
}

pub fn open_existing_config_file(hwnd: HWND, path: &Path) {
    if !path.exists() {
        show_error_box(
            hwnd,
            tr(Msg::Title),
            &tr1(Msg::FileNotFound, &path.to_string_lossy()),
        );
        return;
    }
    open_file(hwnd, path);
}

pub fn open_file_location(hwnd: HWND, path: &Path) {
    let arg = format!("/select,{}", path.to_string_lossy());
    if let Err(e) = Command::new("explorer.exe").arg(arg).spawn() {
        show_error_box(hwnd, tr(Msg::Title), &e.to_string());
    }
}

pub fn edit_file(hwnd: HWND, path: &Path, prefs: &Preferences) {
    if let Some(ref editor) = prefs.edit_application {
        if let Err(e) = Command::new(editor).arg(path).spawn() {
            show_error_box(hwnd, tr(Msg::Title), &e.to_string());
        }
        return;
    }

    let path_str = path.to_string_lossy();
    let verb = to_wide("edit");
    let file = to_wide(&path_str);
    let ret = unsafe {
        ShellExecuteW(
            hwnd,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        )
    };
    if (ret.0 as isize) <= 32 {
        open_file(hwnd, path);
    }
}

pub fn open_cmd_here(hwnd: HWND, dir: &Path) {
    let dir_str = dir.to_string_lossy();
    let res = Command::new("cmd.exe")
        .args(["/c", "start", "cmd.exe", "/k", "cd", "/d", &dir_str])
        .spawn();
    if let Err(e) = res {
        show_error_box(hwnd, tr(Msg::Title), &e.to_string());
    }
}

pub fn open_git_bash_here(hwnd: HWND, dir: &Path) {
    let Some(git_bash) = detect_git_bash() else {
        return;
    };
    let arg = format!("--cd={}", dir.to_string_lossy());
    if let Err(e) = Command::new(git_bash).arg(arg).spawn() {
        show_error_box(hwnd, tr(Msg::Title), &e.to_string());
    }
}

pub fn play_media(hwnd: HWND, path: &Path, prefs: &Preferences) {
    let Some(ref player) = prefs.media_player_application else {
        return;
    };
    if let Err(e) = Command::new(player).arg(path).spawn() {
        show_error_box(hwnd, tr(Msg::Title), &e.to_string());
    }
}

pub fn display_file_properties(hwnd: HWND, path: &Path) {
    let path_str = path.to_string_lossy();
    let verb = to_wide("properties");
    let file = to_wide(&path_str);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_INVOKEIDLIST,
        hwnd,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        nShow: SW_SHOW.0,
        ..Default::default()
    };
    if let Err(e) = unsafe { ShellExecuteExW(&mut info) } {
        show_error_box(hwnd, tr(Msg::Title), &e.to_string());
    }
}

pub fn browse_url(hwnd: HWND, url: &str) {
    let verb = to_wide("open");
    let target = to_wide(url);
    let ret = unsafe {
        ShellExecuteW(
            hwnd,
            PCWSTR(verb.as_ptr()),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        )
    };
    if (ret.0 as isize) <= 32 {
        show_error_box(hwnd, tr(Msg::Title), &format!("Cannot open URL: {url}"));
    }
}
