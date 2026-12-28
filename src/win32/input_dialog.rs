use crate::i18n::{tr, Msg};
use crate::win32::{from_wide, to_wide};
use std::sync::Once;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateFontW, DeleteObject, COLOR_BTNFACE, HBRUSH, HFONT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::EM_SETSEL;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, SetFocus, VK_ESCAPE, VK_RETURN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, GetWindowTextLengthW, GetWindowTextW, LoadCursorW,
    RegisterClassExW, SendMessageW, SetWindowLongPtrW, ShowWindow, TranslateMessage,
    BS_DEFPUSHBUTTON, BS_PUSHBUTTON, CS_HREDRAW, CS_VREDRAW, ES_AUTOHSCROLL, GWLP_USERDATA,
    HICON, IDC_ARROW, MSG, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW, WM_CLOSE, WM_COMMAND, WM_SETFONT,
    WNDCLASSEXW, WS_BORDER, WS_CAPTION, WS_CHILD, WS_EX_DLGMODALFRAME, WS_EX_TOPMOST, WS_POPUP,
    WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
};

const INPUT_DLG_CLASS: &str = "TraySearchInputDialogClass";
const IDC_EDIT: usize = 101;
const IDC_OK: usize = 1;
const IDC_CANCEL: usize = 2;

static REGISTER_ONCE: Once = Once::new();

struct InputDialogState {
    edit_hwnd: HWND,
    done: bool,
    accepted: bool,
    result: Option<String>,
}

pub fn show_input_dialog(
    parent: HWND,
    title: &str,
    prompt: &str,
    default_value: &str,
    app_icon: HICON,
) -> Option<String> {
    let hinst = unsafe { GetModuleHandleW(None).ok()? };
    let class_name = to_wide(INPUT_DLG_CLASS);

    REGISTER_ONCE.call_once(|| unsafe {
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(input_dlg_wnd_proc),
            hInstance: hinst.into(),
            hIcon: app_icon,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 + 1) as *mut _),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);
    });

    let width = 440;
    let height = 148;
    let x = (unsafe { GetSystemMetrics(SM_CXSCREEN) } - width) / 2;
    let y = (unsafe { GetSystemMetrics(SM_CYSCREEN) } - height) / 2;

    let w_title = to_wide(title);
    let dlg_hwnd = unsafe {
        CreateWindowExW(
            WS_EX_DLGMODALFRAME | WS_EX_TOPMOST,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(w_title.as_ptr()),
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
        .ok()?
    };

    let font = create_ui_font();

    let w_static = to_wide("STATIC");
    let w_prompt = to_wide(prompt);
    let label_hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            PCWSTR(w_static.as_ptr()),
            PCWSTR(w_prompt.as_ptr()),
            WS_CHILD | WS_VISIBLE,
            14,
            14,
            396,
            20,
            dlg_hwnd,
            None,
            hinst,
            None,
        )
        .unwrap_or_default()
    };

    let w_edit_cls = to_wide("EDIT");
    let w_default = to_wide(default_value);
    let edit_hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            PCWSTR(w_edit_cls.as_ptr()),
            PCWSTR(w_default.as_ptr()),
            WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            14,
            40,
            396,
            24,
            dlg_hwnd,
            windows::Win32::UI::WindowsAndMessaging::HMENU(IDC_EDIT as *mut _),
            hinst,
            None,
        )
        .unwrap_or_default()
    };

    let w_btn_cls = to_wide("BUTTON");
    let w_ok = to_wide(tr(Msg::Ok));
    let ok_hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            PCWSTR(w_btn_cls.as_ptr()),
            PCWSTR(w_ok.as_ptr()),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
            242,
            76,
            80,
            26,
            dlg_hwnd,
            windows::Win32::UI::WindowsAndMessaging::HMENU(IDC_OK as *mut _),
            hinst,
            None,
        )
        .unwrap_or_default()
    };

    let w_cancel = to_wide(tr(Msg::Cancel));
    let cancel_hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            PCWSTR(w_btn_cls.as_ptr()),
            PCWSTR(w_cancel.as_ptr()),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(BS_PUSHBUTTON as u32),
            330,
            76,
            80,
            26,
            dlg_hwnd,
            windows::Win32::UI::WindowsAndMessaging::HMENU(IDC_CANCEL as *mut _),
            hinst,
            None,
        )
        .unwrap_or_default()
    };

    unsafe {
        for h in [label_hwnd, edit_hwnd, ok_hwnd, cancel_hwnd] {
            SendMessageW(h, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
        }
    }

    let mut state = Box::new(InputDialogState {
        edit_hwnd,
        done: false,
        accepted: false,
        result: None,
    });
    let state_ptr = &mut *state as *mut InputDialogState;

    unsafe {
        SetWindowLongPtrW(dlg_hwnd, GWLP_USERDATA, state_ptr as isize);
        if !parent.is_invalid() {
            let _ = EnableWindow(parent, false);
        }
        let _ = ShowWindow(dlg_hwnd, SW_SHOW);
        let _ = SetFocus(edit_hwnd);
        SendMessageW(edit_hwnd, EM_SETSEL, WPARAM(0), LPARAM(-1));

        let mut msg = MSG::default();
        while !(*state_ptr).done && GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            if msg.message == windows::Win32::UI::WindowsAndMessaging::WM_KEYDOWN {
                if msg.wParam.0 == VK_RETURN.0 as usize {
                    SendMessageW(dlg_hwnd, WM_COMMAND, WPARAM(IDC_OK), LPARAM(0));
                    continue;
                } else if msg.wParam.0 == VK_ESCAPE.0 as usize {
                    SendMessageW(dlg_hwnd, WM_COMMAND, WPARAM(IDC_CANCEL), LPARAM(0));
                    continue;
                }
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

    if state.accepted {
        state.result
    } else {
        None
    }
}

unsafe extern "system" fn input_dlg_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut InputDialogState;
    match msg {
        WM_COMMAND => {
            if !ptr.is_null() {
                let id = wparam.0 & 0xFFFF;
                if id == IDC_OK {
                    let edit = (*ptr).edit_hwnd;
                    let len = GetWindowTextLengthW(edit);
                    let mut buf = vec![0u16; (len + 1) as usize];
                    GetWindowTextW(edit, &mut buf);
                    (*ptr).result = Some(from_wide(&buf));
                    (*ptr).accepted = true;
                    (*ptr).done = true;
                    return LRESULT(0);
                } else if id == IDC_CANCEL {
                    (*ptr).accepted = false;
                    (*ptr).done = true;
                    return LRESULT(0);
                }
            }
        }
        WM_CLOSE => {
            if !ptr.is_null() {
                (*ptr).accepted = false;
                (*ptr).done = true;
            }
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn create_ui_font() -> HFONT {
    let face = to_wide("Segoe UI");
    unsafe {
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
    }
}
