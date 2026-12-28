use crate::config::APP_VERSION;
use crate::i18n::{quick_reference_markdown, tr, Msg};
use crate::markdown_rtf::markdown_to_rtf;
use crate::win32::icons::IconCache;
use crate::win32::{from_wide, shell, to_wide};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Once;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleDC, CreateFontW, DeleteDC, DeleteObject, EndPaint,
    SelectObject, COLOR_BTNFACE, COLOR_WINDOW, HBITMAP, HBRUSH, PAINTSTRUCT, SRCCOPY,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, LoadLibraryW};
use windows::Win32::UI::Controls::RichEdit::{
    EDITSTREAM, EM_AUTOURLDETECT, EM_GETTEXTRANGE, EM_SETEVENTMASK, EM_STREAMIN, ENM_LINK,
    EN_LINK, ENLINK, MSFTEDIT_CLASS, SF_RTF, TEXTRANGEW,
};
use windows::Win32::UI::Controls::{EM_SETSEL, NMHDR};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus, VK_ESCAPE, VK_RETURN};
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetClientRect, GetMessageW, GetSystemMetrics, GetWindowLongPtrW, LoadCursorW, MoveWindow,
    RegisterClassExW, SendMessageW, SetForegroundWindow, SetWindowLongPtrW, ShowWindow,
    TranslateMessage, BS_DEFPUSHBUTTON, CS_HREDRAW, CS_VREDRAW, ES_AUTOVSCROLL, ES_MULTILINE,
    ES_READONLY, GWLP_USERDATA, GWLP_WNDPROC, HICON, HMENU, IDC_ARROW, MSG, SM_CXSCREEN,
    SM_CYSCREEN, SW_RESTORE, SW_SHOW, WINDOW_STYLE, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_KEYDOWN,
    WM_LBUTTONUP, WM_NOTIFY, WM_PAINT, WM_SETFONT, WM_SIZE, WNDCLASSEXW, WNDPROC, WS_CAPTION,
    WS_CHILD, WS_EX_DLGMODALFRAME, WS_EX_TOPMOST, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_SYSMENU,
    WS_VISIBLE, WS_VSCROLL,
};

const HELP_CLASS: &str = "TraySearchHelpWindowClass";
const ABOUT_CLASS: &str = "TraySearchAboutDialogClass";
const HELP_PADDING: i32 = 14;

static HELP_REGISTER: Once = Once::new();
static RICHEDIT_LOAD: Once = Once::new();
static ABOUT_REGISTER: Once = Once::new();
static ACTIVE_HELP_HWND: AtomicIsize = AtomicIsize::new(0);
static ORIG_HELP_EDIT_PROC: AtomicIsize = AtomicIsize::new(0);

struct HelpWindowState {
    edit_hwnd: HWND,
}

struct RtfStreamCookie<'a> {
    bytes: &'a [u8],
    offset: usize,
}

unsafe extern "system" fn rtf_stream_callback(
    dw_cookie: usize,
    pb_buff: *mut u8,
    cb: i32,
    pcb: *mut i32,
) -> u32 {
    let cookie = &mut *(dw_cookie as *mut RtfStreamCookie<'_>);
    let remaining = cookie.bytes.len().saturating_sub(cookie.offset);
    let to_copy = remaining.min(cb.max(0) as usize);
    if to_copy > 0 {
        std::ptr::copy_nonoverlapping(
            cookie.bytes.as_ptr().add(cookie.offset),
            pb_buff,
            to_copy,
        );
        cookie.offset += to_copy;
    }
    if !pcb.is_null() {
        *pcb = to_copy as i32;
    }
    0
}

pub fn open_help_window(app_icon: HICON) {
    let existing = ACTIVE_HELP_HWND.load(Ordering::SeqCst);
    if existing != 0 {
        let hwnd = HWND(existing as *mut _);
        unsafe {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
        return;
    }

    // Load native Windows RichEdit 4.1 (msftedit.dll)
    RICHEDIT_LOAD.call_once(|| {
        let dll = to_wide("msftedit.dll");
        unsafe {
            let _ = LoadLibraryW(PCWSTR(dll.as_ptr()));
        }
    });

    let Ok(hinst) = (unsafe { GetModuleHandleW(None) }) else {
        return;
    };
    let class_name = to_wide(HELP_CLASS);

    HELP_REGISTER.call_once(|| unsafe {
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(help_wnd_proc),
            hInstance: hinst.into(),
            hIcon: app_icon,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as *mut _),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);
    });

    let width = 880;
    let height = 560;
    let x = (unsafe { GetSystemMetrics(SM_CXSCREEN) } - width) / 2;
    let y = (unsafe { GetSystemMetrics(SM_CYSCREEN) } - height) / 2;

    let title = to_wide(tr(Msg::ReferenceTitle));
    let Ok(hwnd) = (unsafe {
        CreateWindowExW(
            Default::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_OVERLAPPEDWINDOW,
            x,
            y,
            width,
            height,
            HWND::default(),
            None,
            hinst,
            None,
        )
    }) else {
        return;
    };

    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }

    let edit_hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            MSFTEDIT_CLASS,
            PCWSTR::null(),
            WS_CHILD
                | WS_VISIBLE
                | WS_VSCROLL
                | WINDOW_STYLE((ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32),
            HELP_PADDING,
            HELP_PADDING,
            (rc.right - rc.left - HELP_PADDING * 2).max(100),
            (rc.bottom - rc.top - HELP_PADDING * 2).max(100),
            hwnd,
            None,
            hinst,
            None,
        )
        .unwrap_or_default()
    };

    let rtf = markdown_to_rtf(quick_reference_markdown());
    let mut cookie = RtfStreamCookie {
        bytes: rtf.as_bytes(),
        offset: 0,
    };
    let mut stream = EDITSTREAM {
        dwCookie: (&mut cookie as *mut RtfStreamCookie<'_>) as usize,
        dwError: 0,
        pfnCallback: Some(rtf_stream_callback),
    };

    unsafe {
        // Enable clickable URLs and stream rendered Markdown RTF into RichEdit
        SendMessageW(edit_hwnd, EM_AUTOURLDETECT, WPARAM(1), LPARAM(0));
        SendMessageW(edit_hwnd, EM_SETEVENTMASK, WPARAM(0), LPARAM(ENM_LINK as isize));
        SendMessageW(
            edit_hwnd,
            EM_STREAMIN,
            WPARAM(SF_RTF as usize),
            LPARAM((&mut stream as *mut EDITSTREAM) as isize),
        );
        // Ensure scroll starts at the very top with no selection
        SendMessageW(edit_hwnd, EM_SETSEL, WPARAM(0), LPARAM(0));

        let prev = SetWindowLongPtrW(
            edit_hwnd,
            GWLP_WNDPROC,
            help_edit_subclass_proc as *const () as isize,
        );
        ORIG_HELP_EDIT_PROC.store(prev, Ordering::SeqCst);
        SetWindowLongPtrW(edit_hwnd, GWLP_USERDATA, hwnd.0 as isize);

        let state = Box::new(HelpWindowState { edit_hwnd });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
        ACTIVE_HELP_HWND.store(hwnd.0 as isize, Ordering::SeqCst);

        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(edit_hwnd);
    }
}

unsafe extern "system" fn help_edit_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_KEYDOWN && wparam.0 == VK_ESCAPE.0 as usize {
        let parent_raw = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
        if parent_raw != 0 {
            let _ = DestroyWindow(HWND(parent_raw as *mut _));
        }
        return LRESULT(0);
    }
    let orig = ORIG_HELP_EDIT_PROC.load(Ordering::SeqCst);
    let proc: WNDPROC = std::mem::transmute(orig);
    CallWindowProcW(proc, hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn help_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut HelpWindowState;
    match msg {
        WM_SIZE => {
            if !ptr.is_null() {
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let _ = MoveWindow(
                    (*ptr).edit_hwnd,
                    HELP_PADDING,
                    HELP_PADDING,
                    (rc.right - rc.left - HELP_PADDING * 2).max(50),
                    (rc.bottom - rc.top - HELP_PADDING * 2).max(50),
                    true,
                );
            }
            return LRESULT(0);
        }
        WM_NOTIFY => {
            if !ptr.is_null() {
                let nmhdr = &*(lparam.0 as *const NMHDR);
                if nmhdr.code == EN_LINK {
                    let enlink = &*(lparam.0 as *const ENLINK);
                    if enlink.msg == WM_LBUTTONUP {
                        let len = (enlink.chrg.cpMax - enlink.chrg.cpMin).max(0) as usize;
                        if len > 0 && len < 2048 {
                            let mut buf = vec![0u16; len + 1];
                            let mut trng = TEXTRANGEW {
                                chrg: enlink.chrg,
                                lpstrText: windows::core::PWSTR(buf.as_mut_ptr()),
                            };
                            SendMessageW(
                                (*ptr).edit_hwnd,
                                EM_GETTEXTRANGE,
                                WPARAM(0),
                                LPARAM((&mut trng as *mut TEXTRANGEW) as isize),
                            );
                            let url = from_wide(&buf);
                            if !url.is_empty() {
                                shell::browse_url(hwnd, &url);
                            }
                        }
                    }
                    return LRESULT(0);
                }
            }
        }
        WM_KEYDOWN => {
            if wparam.0 == VK_ESCAPE.0 as usize {
                let _ = DestroyWindow(hwnd);
                return LRESULT(0);
            }
        }
        WM_DESTROY => {
            ACTIVE_HELP_HWND.store(0, Ordering::SeqCst);
            if !ptr.is_null() {
                drop(Box::from_raw(ptr));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

struct AboutState {
    done: bool,
    bitmap: Option<(HBITMAP, i32, i32)>,
}

pub fn show_about_dialog(parent: HWND, icons: &IconCache) {
    let Ok(hinst) = (unsafe { GetModuleHandleW(None) }) else {
        return;
    };
    let class_name = to_wide(ABOUT_CLASS);

    ABOUT_REGISTER.call_once(|| unsafe {
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(about_wnd_proc),
            hInstance: hinst.into(),
            hIcon: icons.app_icon(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 + 1) as *mut _),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);
    });

    let width = 460;
    let height = 175;
    let x = (unsafe { GetSystemMetrics(SM_CXSCREEN) } - width) / 2;
    let y = (unsafe { GetSystemMetrics(SM_CYSCREEN) } - height) / 2;

    let title = to_wide(tr(Msg::About).trim_end_matches("..."));
    let Ok(dlg_hwnd) = (unsafe {
        CreateWindowExW(
            WS_EX_DLGMODALFRAME | WS_EX_TOPMOST,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP | WS_CAPTION | WS_SYSMENU,
            x,
            y,
            width,
            height,
            parent,
            None,
            hinst,
            None,
        )
    }) else {
        return;
    };

    let face = to_wide("Segoe UI");
    let font = unsafe {
        CreateFontW(
            -13,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            PCWSTR(face.as_ptr()),
        )
    };

    let about_text = format!(
        "{} {}, {}\r\n\r\n{}",
        tr(Msg::Title),
        APP_VERSION,
        tr(Msg::CreatedBy),
        tr(Msg::LicensedUnder)
    );
    let w_static = to_wide("STATIC");
    let w_text = to_wide(&about_text);
    let label = unsafe {
        CreateWindowExW(
            Default::default(),
            PCWSTR(w_static.as_ptr()),
            PCWSTR(w_text.as_ptr()),
            WS_CHILD | WS_VISIBLE,
            92,
            20,
            340,
            66,
            dlg_hwnd,
            None,
            hinst,
            None,
        )
        .unwrap_or_default()
    };

    let w_btn = to_wide("BUTTON");
    let w_ok = to_wide(tr(Msg::Ok));
    let ok_btn = unsafe {
        CreateWindowExW(
            Default::default(),
            PCWSTR(w_btn.as_ptr()),
            PCWSTR(w_ok.as_ptr()),
            WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
            185,
            98,
            84,
            28,
            dlg_hwnd,
            HMENU(1 as *mut _),
            hinst,
            None,
        )
        .unwrap_or_default()
    };

    unsafe {
        SendMessageW(label, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
        SendMessageW(ok_btn, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
    }

    let mut state = Box::new(AboutState {
        done: false,
        bitmap: icons.lavanda_bitmap(),
    });
    let state_ptr = &mut *state as *mut AboutState;

    unsafe {
        SetWindowLongPtrW(dlg_hwnd, GWLP_USERDATA, state_ptr as isize);
        if !parent.is_invalid() {
            let _ = EnableWindow(parent, false);
        }
        let _ = ShowWindow(dlg_hwnd, SW_SHOW);
        let _ = SetFocus(ok_btn);

        let mut msg = MSG::default();
        while !(*state_ptr).done && GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            if msg.message == WM_KEYDOWN
                && (msg.wParam.0 == VK_RETURN.0 as usize || msg.wParam.0 == VK_ESCAPE.0 as usize)
            {
                (*state_ptr).done = true;
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !parent.is_invalid() {
            let _ = EnableWindow(parent, true);
        }
        let _ = DestroyWindow(dlg_hwnd);
        let _ = DeleteObject(font);
    }
}

unsafe extern "system" fn about_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AboutState;
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !ptr.is_null() {
                if let Some((hbmp, w, h)) = (*ptr).bitmap {
                    let mem_dc = CreateCompatibleDC(hdc);
                    let old = SelectObject(mem_dc, hbmp);
                    let _ = BitBlt(hdc, 18, 18, w, h, mem_dc, 0, 0, SRCCOPY);
                    SelectObject(mem_dc, old);
                    let _ = DeleteDC(mem_dc);
                }
            }
            let _ = EndPaint(hwnd, &ps);
            return LRESULT(0);
        }
        WM_COMMAND => {
            if !ptr.is_null() && (wparam.0 & 0xFFFF) == 1 {
                (*ptr).done = true;
                return LRESULT(0);
            }
        }
        WM_CLOSE => {
            if !ptr.is_null() {
                (*ptr).done = true;
            }
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}
