use crate::autocompleters::AppCore;
use crate::config::{preferences_file_path, Preferences};
use crate::i18n::{tr, tr1, Msg};
use crate::suggestion::{rgb, ContextAction, IconId, MenuEntry, Modifier, Suggestion, COLOR_ERROR_RED};
use crate::win32::help_window::{open_help_window, show_about_dialog};
use crate::win32::hotkey::GlobalHotkey;
use crate::win32::icons::IconCache;
use crate::win32::input_dialog::show_input_dialog;
use crate::win32::shell;
use crate::win32::tray::{
    show_tray_context_menu, TrayIcon, IDM_TRAY_ABOUT, IDM_TRAY_CLEAR_HISTORY, IDM_TRAY_CLOSE,
    IDM_TRAY_OPEN_FILE_SHORTCUTS, IDM_TRAY_OPEN_PREFERENCES, IDM_TRAY_OPEN_WEB_SHORTCUTS,
    IDM_TRAY_REFERENCE,
};
use crate::win32::{
    from_wide, show_error_box, to_wide, WM_APP_EXIT, WM_APP_HOTKEY_OPEN, WM_APP_OPEN_HELP,
    WM_APP_SEARCH_DONE, WM_APP_TRAY,
};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, ClientToScreen, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint,
    FillRect, GetSysColor, GetTextExtentPoint32W, InvalidateRect, ScreenToClient, SelectObject,
    SetBkColor, SetBkMode, SetTextColor, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, DT_LEFT,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, HBRUSH, HDC, HFONT, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Controls::{
    DRAWITEMSTRUCT, EM_SETSEL, MEASUREITEMSTRUCT, ODS_SELECTED, WM_MOUSELEAVE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, SetFocus, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_APPS, VK_BACK,
    VK_CONTROL, VK_DELETE, VK_DOWN, VK_ESCAPE, VK_MENU, VK_RETURN, VK_SHIFT, VK_TAB, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, BringWindowToTop, CallWindowProcW, CreatePopupMenu, CreateWindowExW,
    DefWindowProcW, DestroyMenu, DestroyWindow, DrawIconEx, GetCursorPos, GetForegroundWindow,
    GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, KillTimer, LoadCursorW, MoveWindow, PostMessageW, PostQuitMessage,
    RegisterClassExW, SendMessageW, SetForegroundWindow, SetMenuItemInfoW, SetTimer,
    SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow, TrackPopupMenu, CS_DBLCLKS,
    CS_HREDRAW, CS_VREDRAW, DI_NORMAL, DLGC_WANTALLKEYS, EN_CHANGE, ES_AUTOHSCROLL, GWLP_USERDATA,
    GWLP_WNDPROC, HMENU, HTCAPTION, HTCLIENT, IDC_ARROW, IDC_SIZEALL, LB_ADDSTRING, LB_GETCURSEL,
    LB_ITEMFROMPOINT, LB_RESETCONTENT, LB_SETCURSEL, LBS_NOINTEGRALHEIGHT, LBS_NOTIFY,
    LBS_OWNERDRAWFIXED, MENUITEMINFOW, MFS_DEFAULT, MF_SEPARATOR, MF_STRING, MIIM_BITMAP,
    MIIM_STATE, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SW_HIDE,
    SW_SHOW, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, TPM_TOPALIGN, WA_INACTIVE,
    WINDOW_STYLE, WM_ACTIVATE, WM_CHAR, WM_CLOSE, WM_COMMAND, WM_CTLCOLOREDIT, WM_DESTROY,
    WM_DRAWITEM, WM_GETDLGCODE, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MEASUREITEM, WM_MOUSEMOVE, WM_NCHITTEST, WM_PAINT, WM_RBUTTONUP, WM_SETCURSOR, WM_SETFONT,
    WM_TIMER, WNDCLASSEXW, WNDPROC, WS_CHILD, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    WS_VISIBLE, WS_VSCROLL,
};

const SEARCH_CLASS: &str = "TraySearchDialogClass";

const DIALOG_WIDTH: i32 = 800;
const BORDER_PX: i32 = 5;
const TOP_BAR_HEIGHT: i32 = 26;
const GAP_PX: i32 = 2;
const ITEM_HEIGHT: i32 = 22;
const DIALOG_HEIGHT_COLLAPSED: i32 = BORDER_PX * 2 + TOP_BAR_HEIGHT;
const DIALOG_HEIGHT_EXPANDED: i32 = 224;

const LEFT_ICON_X: i32 = BORDER_PX + 4;
const LEFT_ICON_Y: i32 = BORDER_PX + 5;
const EDIT_X: i32 = BORDER_PX + 24;
const EDIT_Y: i32 = BORDER_PX + 4;
const EDIT_H: i32 = 19;
const RIGHT_BTN_W: i32 = 24;
const RIGHT_BTN_X: i32 = DIALOG_WIDTH - BORDER_PX - RIGHT_BTN_W;

const IDC_SEARCH_EDIT: usize = 201;
const IDC_SUGGESTIONS_LIST: usize = 202;

const TIMER_DOUBLE_TAB: usize = 1;
const TIMER_SINGLE_CLICK: usize = 2;

const TURQUOISE_COLOR: u32 = rgb(0x00, 0xCC, 0xCA);
const HINT_COLOR_ACTIVE: u32 = rgb(0x80, 0x80, 0x80);
const HINT_COLOR_INACTIVE: u32 = rgb(0xA8, 0xA8, 0xA8);

static ORIG_EDIT_PROC: AtomicIsize = AtomicIsize::new(0);
static ORIG_LIST_PROC: AtomicIsize = AtomicIsize::new(0);

struct SearchJob {
    generation: u64,
    text: String,
    current_suggestion: Option<Suggestion>,
}

struct SearchResult {
    generation: u64,
    suggestions: Vec<Suggestion>,
}

pub struct SearchDialogState {
    hwnd: HWND,
    edit_hwnd: HWND,
    list_hwnd: HWND,
    core: Arc<AppCore>,
    icons: IconCache,
    tray: Option<TrayIcon>,
    _hotkey: Option<GlobalHotkey>,
    already_opened_msg: u32,

    font_main: HFONT,
    font_italic: HFONT,
    brush_turquoise: HBRUSH,
    brush_white: HBRUSH,

    selected_suggestion: Option<Suggestion>,
    suggestions: Vec<Suggestion>,
    is_expanded: bool,
    suppress_en_change: bool,
    popup_or_modal_open: bool,

    double_tab_ready: bool,
    right_btn_hovered: bool,
    right_btn_pressed: bool,
    tracking_mouse: bool,
    pending_click_index: Option<usize>,

    worker_tx: mpsc::Sender<SearchJob>,
    latest_result: Arc<Mutex<Option<SearchResult>>>,
}

impl SearchDialogState {
    fn edit_text(&self) -> String {
        unsafe {
            let len = GetWindowTextLengthW(self.edit_hwnd);
            if len <= 0 {
                return String::new();
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            GetWindowTextW(self.edit_hwnd, &mut buf);
            from_wide(&buf)
        }
    }

    fn set_edit_text(&mut self, text: &str) {
        self.suppress_en_change = true;
        let wide = to_wide(text);
        unsafe {
            let _ = SetWindowTextW(self.edit_hwnd, PCWSTR(wide.as_ptr()));
            let len = text.encode_utf16().count();
            SendMessageW(self.edit_hwnd, EM_SETSEL, WPARAM(len), LPARAM(len as isize));
        }
        self.suppress_en_change = false;
    }

    fn right_btn_visible(&self, text: &str) -> bool {
        text.is_empty() || self.selected_suggestion.is_some()
    }

    fn right_btn_rect(&self) -> RECT {
        RECT {
            left: RIGHT_BTN_X,
            top: BORDER_PX,
            right: DIALOG_WIDTH - BORDER_PX,
            bottom: BORDER_PX + TOP_BAR_HEIGHT,
        }
    }

    fn update_edit_layout(&self) {
        let text = self.edit_text();
        let max_right = if self.right_btn_visible(&text) {
            RIGHT_BTN_X - 4
        } else {
            DIALOG_WIDTH - BORDER_PX - 4
        };
        let full_w = (max_right - EDIT_X).max(60);

        let hint = self
            .selected_suggestion
            .as_ref()
            .and_then(|s| s.hint.as_deref());

        let edit_w = if hint.is_some() && !text.is_empty() {
            let text_w = self.measure_text_width(&text, self.font_main);
            (text_w + 22).clamp(40, (full_w - 120).max(80))
        } else {
            full_w
        };

        unsafe {
            let _ = MoveWindow(self.edit_hwnd, EDIT_X, EDIT_Y, edit_w, EDIT_H, true);
        }
    }

    fn measure_text_width(&self, text: &str, font: HFONT) -> i32 {
        if text.is_empty() {
            return 0;
        }
        let wide = to_wide(text);
        let len = wide.len().saturating_sub(1) as i32;
        unsafe {
            let hdc = windows::Win32::Graphics::Gdi::GetDC(self.hwnd);
            let old = SelectObject(hdc, font);
            let mut sz = SIZE::default();
            let _ = GetTextExtentPoint32W(hdc, &wide[..len as usize], &mut sz);
            SelectObject(hdc, old);
            windows::Win32::Graphics::Gdi::ReleaseDC(self.hwnd, hdc);
            sz.cx
        }
    }

    fn set_expanded(&mut self, expanded: bool) {
        if self.is_expanded == expanded {
            return;
        }
        self.is_expanded = expanded;
        let h = if expanded {
            DIALOG_HEIGHT_EXPANDED
        } else {
            DIALOG_HEIGHT_COLLAPSED
        };
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                HWND::default(),
                0,
                0,
                DIALOG_WIDTH,
                h,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = ShowWindow(self.list_hwnd, if expanded { SW_SHOW } else { SW_HIDE });
            let _ = InvalidateRect(self.hwnd, None, true);
        }
    }

    fn open_dialog(&mut self) {
        let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
        let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) };
        let x = (screen_w - DIALOG_WIDTH) / 2;
        let y = (screen_h - DIALOG_HEIGHT_EXPANDED) / 2;

        self.selected_suggestion = None;
        self.double_tab_ready = false;
        self.set_edit_text("");

        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                HWND::default(),
                x,
                y,
                DIALOG_WIDTH,
                DIALOG_HEIGHT_COLLAPSED,
                SWP_NOZORDER,
            );
            self.is_expanded = false;
            let _ = ShowWindow(self.list_hwnd, SW_HIDE);
            let _ = ShowWindow(self.hwnd, SW_SHOW);
        }

        self.trigger_autocomplete();

        let autofocus = self.core.prefs.lock().unwrap().enable_autofocus;
        if autofocus {
            force_foreground_and_focus(self.hwnd, self.edit_hwnd);
        } else {
            unsafe {
                let _ = SetFocus(self.edit_hwnd);
            }
        }
    }

    fn hide_dialog(&mut self) {
        self.cancel_timers();
        self.double_tab_ready = false;
        self.pending_click_index = None;
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    fn cancel_timers(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_DOUBLE_TAB);
            let _ = KillTimer(self.hwnd, TIMER_SINGLE_CLICK);
        }
    }

    fn trigger_autocomplete(&mut self) {
        let text = self.edit_text();
        if self.selected_suggestion.is_none() {
            self.selected_suggestion = self.core.validate(&text);
        }

        self.update_edit_layout();
        unsafe {
            let _ = InvalidateRect(self.hwnd, None, true);
            let _ = InvalidateRect(self.edit_hwnd, None, true);
        }

        let gen = self.core.search_gen.fetch_add(1, Ordering::AcqRel) + 1;
        let _ = self.worker_tx.send(SearchJob {
            generation: gen,
            text,
            current_suggestion: self.selected_suggestion.clone(),
        });
    }

    fn apply_search_results(&mut self) {
        let result = self.latest_result.lock().unwrap().take();
        let Some(res) = result else {
            return;
        };
        let current_gen = self.core.search_gen.load(Ordering::Acquire);
        if res.generation != current_gen {
            return;
        }

        self.suggestions = res.suggestions;
        unsafe {
            SendMessageW(self.list_hwnd, LB_RESETCONTENT, WPARAM(0), LPARAM(0));
            for s in &self.suggestions {
                let w = to_wide(&s.display_string);
                SendMessageW(
                    self.list_hwnd,
                    LB_ADDSTRING,
                    WPARAM(0),
                    LPARAM(w.as_ptr() as isize),
                );
            }
        }

        if self.suggestions.is_empty() {
            self.set_expanded(false);
        } else {
            self.set_expanded(true);
            unsafe {
                let _ = InvalidateRect(self.list_hwnd, None, true);
            }
        }
    }

    fn execute_suggestion(&mut self, suggestion: Suggestion, modifier: Modifier) {
        let clean = suggestion.complete_suggestion();
        if clean.can_be_saved_in_history {
            self.core.history.lock().unwrap().add_first(clean.clone());
        }
        let prefs = self.core.prefs.lock().unwrap().clone();
        if let Some(action) = clean.primary_action(modifier, &prefs) {
            self.run_context_action(action, Some(&clean), false);
        }
    }

    fn run_context_action(
        &mut self,
        action: ContextAction,
        source_suggestion: Option<&Suggestion>,
        from_menu: bool,
    ) {
        let prefs = self.core.prefs.lock().unwrap().clone();
        match action {
            ContextAction::OpenFile(p) => {
                if from_menu {
                    if let Some(s) = source_suggestion {
                        self.core.history.lock().unwrap().add_first(s.clone());
                    }
                    self.hide_dialog();
                }
                shell::open_file(self.hwnd, &p);
            }
            ContextAction::EditFile(p) => {
                if from_menu {
                    if let Some(s) = source_suggestion {
                        self.core.history.lock().unwrap().add_first(s.clone());
                    }
                    self.hide_dialog();
                }
                shell::edit_file(self.hwnd, &p, &prefs);
            }
            ContextAction::OpenCmdHere(p) => {
                if from_menu {
                    if let Some(s) = source_suggestion {
                        self.core.history.lock().unwrap().add_first(s.clone());
                    }
                    self.hide_dialog();
                }
                shell::open_cmd_here(self.hwnd, &p);
            }
            ContextAction::OpenGitBashHere(p) => {
                if from_menu {
                    if let Some(s) = source_suggestion {
                        self.core.history.lock().unwrap().add_first(s.clone());
                    }
                    self.hide_dialog();
                }
                shell::open_git_bash_here(self.hwnd, &p);
            }
            ContextAction::PlayMedia(p) => {
                if from_menu {
                    if let Some(s) = source_suggestion {
                        self.core.history.lock().unwrap().add_first(s.clone());
                    }
                    self.hide_dialog();
                }
                shell::play_media(self.hwnd, &p, &prefs);
            }
            ContextAction::OpenFileLocation(p) => {
                if from_menu {
                    if let Some(s) = source_suggestion {
                        self.core.history.lock().unwrap().add_first(s.clone());
                    }
                    self.hide_dialog();
                }
                shell::open_file_location(self.hwnd, &p);
            }
            ContextAction::DisplayFileDetails(p) => {
                if from_menu {
                    if let Some(s) = source_suggestion {
                        self.core.history.lock().unwrap().add_first(s.clone());
                    }
                    self.hide_dialog();
                }
                shell::display_file_properties(self.hwnd, &p);
            }
            ContextAction::CopyText(text) => {
                if let Err(e) = shell::copy_to_clipboard(&text) {
                    show_error_box(self.hwnd, tr(Msg::Title), &e);
                }
                if from_menu {
                    if let Some(s) = source_suggestion {
                        self.core.history.lock().unwrap().add_first(s.clone());
                    }
                    self.hide_dialog();
                }
            }
            ContextAction::CopyPathAsCString(p) => {
                if let Err(e) = shell::copy_path_as_c_string(&p) {
                    show_error_box(self.hwnd, tr(Msg::Title), &e);
                }
                if from_menu {
                    if let Some(s) = source_suggestion {
                        self.core.history.lock().unwrap().add_first(s.clone());
                    }
                    self.hide_dialog();
                }
            }
            ContextAction::BrowseUrl(url) => {
                if from_menu {
                    if let Some(s) = source_suggestion {
                        self.core.history.lock().unwrap().add_first(s.clone());
                    }
                    self.hide_dialog();
                }
                shell::browse_url(self.hwnd, &url);
            }
            ContextAction::AddFileShortcut {
                path,
                default_alias,
            } => {
                self.core
                    .file_shortcuts
                    .lock()
                    .unwrap()
                    .add_or_update(path, &[default_alias]);
                self.selected_suggestion = None;
                self.trigger_autocomplete();
            }
            ContextAction::AddFileShortcutAs {
                path,
                default_alias,
            } => {
                self.popup_or_modal_open = true;
                let prompt = tr1(Msg::AddShortcutAs, &default_alias);
                let input = show_input_dialog(
                    self.hwnd,
                    tr(Msg::Title),
                    &prompt,
                    &default_alias,
                    self.icons.app_icon(),
                );
                self.popup_or_modal_open = false;
                if let Some(alias_str) = input {
                    let aliases: Vec<String> = alias_str
                        .split([',', '|'])
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if !aliases.is_empty() {
                        self.core
                            .file_shortcuts
                            .lock()
                            .unwrap()
                            .add_or_update(path, &aliases);
                        self.selected_suggestion = None;
                        self.trigger_autocomplete();
                    }
                }
                force_foreground_and_focus(self.hwnd, self.edit_hwnd);
            }
            ContextAction::RemoveFileShortcut(path) => {
                self.core
                    .file_shortcuts
                    .lock()
                    .unwrap()
                    .remove_by_path(&path);
                self.selected_suggestion = None;
                self.trigger_autocomplete();
            }
            ContextAction::UpdateFileShortcutAlias {
                path,
                current_aliases,
            } => {
                self.popup_or_modal_open = true;
                let default_val = current_aliases.join(", ");
                let input = show_input_dialog(
                    self.hwnd,
                    tr(Msg::Title),
                    tr(Msg::UpdateShortcutAlias),
                    &default_val,
                    self.icons.app_icon(),
                );
                self.popup_or_modal_open = false;
                if let Some(alias_str) = input {
                    let aliases: Vec<String> = alias_str
                        .split([',', '|'])
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if !aliases.is_empty() {
                        self.core
                            .file_shortcuts
                            .lock()
                            .unwrap()
                            .add_or_update(path, &aliases);
                        self.selected_suggestion = None;
                        self.trigger_autocomplete();
                    }
                }
                force_foreground_and_focus(self.hwnd, self.edit_hwnd);
            }
            ContextAction::AddWebShortcutAs(url) => {
                self.popup_or_modal_open = true;
                let input = show_input_dialog(
                    self.hwnd,
                    tr(Msg::Title),
                    tr(Msg::AddShortcutAs),
                    "",
                    self.icons.app_icon(),
                );
                self.popup_or_modal_open = false;
                if let Some(alias_str) = input {
                    let aliases: Vec<String> = alias_str
                        .split([',', '|'])
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if !aliases.is_empty() {
                        self.core
                            .web_shortcuts
                            .lock()
                            .unwrap()
                            .add_or_update(url, &aliases);
                        self.selected_suggestion = None;
                        self.trigger_autocomplete();
                    }
                }
                force_foreground_and_focus(self.hwnd, self.edit_hwnd);
            }
            ContextAction::RemoveWebShortcut(url) => {
                self.core
                    .web_shortcuts
                    .lock()
                    .unwrap()
                    .remove_by_url(&url);
                self.selected_suggestion = None;
                self.trigger_autocomplete();
            }
            ContextAction::UpdateWebShortcutAlias {
                url,
                current_aliases,
            } => {
                self.popup_or_modal_open = true;
                let default_val = current_aliases.join(", ");
                let input = show_input_dialog(
                    self.hwnd,
                    tr(Msg::Title),
                    tr(Msg::UpdateShortcutAlias),
                    &default_val,
                    self.icons.app_icon(),
                );
                self.popup_or_modal_open = false;
                if let Some(alias_str) = input {
                    let aliases: Vec<String> = alias_str
                        .split([',', '|'])
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if !aliases.is_empty() {
                        self.core
                            .web_shortcuts
                            .lock()
                            .unwrap()
                            .add_or_update(url, &aliases);
                        self.selected_suggestion = None;
                        self.trigger_autocomplete();
                    }
                }
                force_foreground_and_focus(self.hwnd, self.edit_hwnd);
            }
            ContextAction::OpenHelp => {
                self.hide_dialog();
                unsafe {
                    let _ = PostMessageW(self.hwnd, WM_APP_OPEN_HELP, WPARAM(0), LPARAM(0));
                }
            }
            ContextAction::ExitApp => {
                self.hide_dialog();
                unsafe {
                    let _ = PostMessageW(self.hwnd, WM_APP_EXIT, WPARAM(0), LPARAM(0));
                }
            }
            ContextAction::AddToHistory => {
                if let Some(s) = source_suggestion {
                    self.core.history.lock().unwrap().add_first(s.clone());
                }
            }
            ContextAction::RemoveFromHistory => {
                if let Some(s) = source_suggestion {
                    self.core.history.lock().unwrap().remove(s);
                    self.trigger_autocomplete();
                    unsafe {
                        let _ = SetFocus(self.edit_hwnd);
                    }
                }
            }
        }
    }

    fn show_suggestion_popup(&mut self, suggestion: Suggestion, screen_pt: POINT) {
        let prefs = self.core.prefs.lock().unwrap().clone();
        let in_history = self.core.history.lock().unwrap().contains(&suggestion);
        let entries = suggestion.context_menu(&prefs, in_history);
        if entries.is_empty() {
            return;
        }

        let chosen_action: Option<ContextAction> = unsafe {
            let Ok(hmenu) = CreatePopupMenu() else {
                return;
            };
            let mut actions: Vec<ContextAction> = Vec::new();

            for entry in entries {
                match entry {
                    MenuEntry::Separator => {
                        let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
                    }
                    MenuEntry::Item {
                        label,
                        icon,
                        bold,
                        action,
                    } => {
                        let cmd_id = (actions.len() + 1) as u32;
                        actions.push(action);
                        let wlabel = to_wide(&label);
                        let _ = AppendMenuW(
                            hmenu,
                            MF_STRING,
                            cmd_id as usize,
                            PCWSTR(wlabel.as_ptr()),
                        );

                        let mut mii = MENUITEMINFOW {
                            cbSize: std::mem::size_of::<MENUITEMINFOW>() as u32,
                            ..Default::default()
                        };
                        if bold {
                            mii.fMask |= MIIM_STATE;
                            mii.fState |= MFS_DEFAULT;
                        }
                        if let Some(ref icon_id) = icon {
                            if let Some(hbmp) = self.icons.get_menu_bitmap(icon_id, &prefs) {
                                mii.fMask |= MIIM_BITMAP;
                                mii.hbmpItem = hbmp;
                            }
                        }
                        if mii.fMask.0 != 0 {
                            let _ = SetMenuItemInfoW(hmenu, cmd_id, false, &mii);
                        }
                    }
                }
            }

            self.popup_or_modal_open = true;
            let cmd = TrackPopupMenu(
                hmenu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_LEFTALIGN | TPM_TOPALIGN,
                screen_pt.x,
                screen_pt.y,
                0,
                self.hwnd,
                None,
            );
            self.popup_or_modal_open = false;
            let _ = DestroyMenu(hmenu);

            if cmd.0 > 0 {
                actions.into_iter().nth((cmd.0 - 1) as usize)
            } else {
                None
            }
        };

        if let Some(action) = chosen_action {
            self.run_context_action(action, Some(&suggestion), true);
        }
    }

    fn handle_tab_key(&mut self) {
        let current_text = self.edit_text();
        if self.double_tab_ready {
            self.double_tab_ready = false;
            unsafe {
                let _ = KillTimer(self.hwnd, TIMER_DOUBLE_TAB);
            }
            if let Some(ref sel) = self.selected_suggestion {
                if let Some(expanded) = sel.expand() {
                    if expanded.display_string != current_text {
                        let ds = expanded.display_string.clone();
                        self.selected_suggestion = Some(expanded);
                        self.set_edit_text(&ds);
                        self.trigger_autocomplete();
                        return;
                    }
                }
            }
        }

        if self.suggestions.len() == 1 {
            let item = self.suggestions[0].clone();
            if item.display_string != current_text {
                let ds = item.display_string.clone();
                self.selected_suggestion = Some(item);
                self.set_edit_text(&ds);
                self.trigger_autocomplete();
                return;
            }
        } else if self.suggestions.len() > 1 {
            let lower_cur = current_text.to_lowercase();
            let mut common: Option<String> = None;

            for item in &self.suggestions {
                if !item.can_be_used_for_tabs {
                    continue;
                }
                if !item.display_string.to_lowercase().starts_with(&lower_cur) {
                    continue;
                }
                match &mut common {
                    None => common = Some(item.display_string.clone()),
                    Some(prefix) => {
                        let p_chars: Vec<char> = prefix.chars().collect();
                        let i_chars: Vec<char> = item.display_string.chars().collect();
                        let mut k = 0;
                        while k < p_chars.len()
                            && k < i_chars.len()
                            && p_chars[k].to_lowercase().to_string()
                                == i_chars[k].to_lowercase().to_string()
                        {
                            k += 1;
                        }
                        *prefix = p_chars[..k].iter().collect();
                    }
                }
            }

            if let Some(new_text) = common {
                if new_text != current_text && new_text.len() > current_text.len() {
                    self.selected_suggestion = None;
                    self.set_edit_text(&new_text);
                    self.trigger_autocomplete();
                    return;
                }
            }
        }

        // Start 500ms double-tab timer
        self.double_tab_ready = true;
        unsafe {
            let _ = SetTimer(self.hwnd, TIMER_DOUBLE_TAB, 500, None);
        }
    }

    fn handle_tray_command(&mut self, cmd: u32) {
        match cmd {
            IDM_TRAY_OPEN_FILE_SHORTCUTS => {
                let p = self.core.prefs.lock().unwrap().file_shortcuts_path.clone();
                shell::open_existing_config_file(self.hwnd, &p);
            }
            IDM_TRAY_OPEN_WEB_SHORTCUTS => {
                let p = self.core.prefs.lock().unwrap().web_shortcuts_path.clone();
                shell::open_existing_config_file(self.hwnd, &p);
            }
            IDM_TRAY_OPEN_PREFERENCES => {
                let p = preferences_file_path();
                if !p.exists() {
                    let _ = self.core.prefs.lock().unwrap().save();
                }
                shell::open_existing_config_file(self.hwnd, &p);
            }
            IDM_TRAY_CLEAR_HISTORY => {
                self.core.history.lock().unwrap().clear();
            }
            IDM_TRAY_REFERENCE => {
                open_help_window(self.icons.app_icon());
            }
            IDM_TRAY_ABOUT => {
                self.popup_or_modal_open = true;
                show_about_dialog(self.hwnd, &self.icons);
                self.popup_or_modal_open = false;
            }
            IDM_TRAY_CLOSE => {
                self.shutdown();
            }
            _ => {}
        }
    }

    fn shutdown(&mut self) {
        self.hide_dialog();
        let _ = self.core.prefs.lock().unwrap().save();
        self.core.history.lock().unwrap().save();
        if let Some(ref tray) = self.tray {
            tray.show_balloon(tr(Msg::Bye), false);
        }
        std::thread::sleep(Duration::from_millis(600));
        if let Some(ref mut tray) = self.tray {
            tray.remove();
        }
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

impl Drop for SearchDialogState {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.font_main);
            let _ = DeleteObject(self.font_italic);
            let _ = DeleteObject(self.brush_turquoise);
            let _ = DeleteObject(self.brush_white);
        }
    }
}

pub fn run_application(already_opened_msg: u32) -> Result<(), String> {
    let hinst = unsafe { GetModuleHandleW(None) }.map_err(|e| e.to_string())?;
    let class_name = to_wide(SEARCH_CLASS);

    let icons = IconCache::new();
    let app_icon = icons.app_icon();
    let tray_hicon = icons.tray_icon();

    let brush_turquoise = unsafe { CreateSolidBrush(COLORREF(TURQUOISE_COLOR)) };
    let brush_white = unsafe { CreateSolidBrush(COLORREF(rgb(255, 255, 255))) };

    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
        lpfnWndProc: Some(search_wnd_proc),
        hInstance: hinst.into(),
        hIcon: app_icon,
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() },
        hbrBackground: brush_turquoise,
        lpszClassName: PCWSTR(class_name.as_ptr()),
        ..Default::default()
    };

    unsafe {
        if RegisterClassExW(&wc) == 0 {
            return Err("RegisterClassExW failed".into());
        }
    }

    let title = to_wide(tr(Msg::Title));
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            0,
            0,
            DIALOG_WIDTH,
            DIALOG_HEIGHT_COLLAPSED,
            HWND::default(),
            None,
            hinst,
            None,
        )
    }
    .map_err(|e| format!("CreateWindowExW failed: {e}"))?;

    let font_face = to_wide("Verdana");
    let font_main = unsafe {
        CreateFontW(
            -15,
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
            PCWSTR(font_face.as_ptr()),
        )
    };
    let font_italic = unsafe {
        CreateFontW(
            -11,
            0,
            0,
            0,
            400,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            PCWSTR(font_face.as_ptr()),
        )
    };

    let w_edit_cls = to_wide("EDIT");
    let edit_hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            PCWSTR(w_edit_cls.as_ptr()),
            PCWSTR::null(),
            WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            EDIT_X,
            EDIT_Y,
            RIGHT_BTN_X - EDIT_X - 4,
            EDIT_H,
            hwnd,
            HMENU(IDC_SEARCH_EDIT as *mut _),
            hinst,
            None,
        )
    }
    .map_err(|e| format!("Failed creating EDIT control: {e}"))?;

    let w_list_cls = to_wide("LISTBOX");
    let list_y = BORDER_PX + TOP_BAR_HEIGHT + GAP_PX;
    let list_h = DIALOG_HEIGHT_EXPANDED - list_y - BORDER_PX;
    let list_hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            PCWSTR(w_list_cls.as_ptr()),
            PCWSTR::null(),
            WS_CHILD
                | WS_VSCROLL
                | WINDOW_STYLE((LBS_OWNERDRAWFIXED | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT) as u32),
            BORDER_PX,
            list_y,
            DIALOG_WIDTH - BORDER_PX * 2,
            list_h,
            hwnd,
            HMENU(IDC_SUGGESTIONS_LIST as *mut _),
            hinst,
            None,
        )
    }
    .map_err(|e| format!("Failed creating LISTBOX control: {e}"))?;

    unsafe {
        SendMessageW(edit_hwnd, WM_SETFONT, WPARAM(font_main.0 as usize), LPARAM(1));
        SendMessageW(list_hwnd, WM_SETFONT, WPARAM(font_main.0 as usize), LPARAM(1));

        let orig_edit = SetWindowLongPtrW(
            edit_hwnd,
            GWLP_WNDPROC,
            edit_subclass_proc as *const () as isize,
        );
        ORIG_EDIT_PROC.store(orig_edit, Ordering::SeqCst);
        SetWindowLongPtrW(edit_hwnd, GWLP_USERDATA, hwnd.0 as isize);

        let orig_list = SetWindowLongPtrW(
            list_hwnd,
            GWLP_WNDPROC,
            list_subclass_proc as *const () as isize,
        );
        ORIG_LIST_PROC.store(orig_list, Ordering::SeqCst);
        SetWindowLongPtrW(list_hwnd, GWLP_USERDATA, hwnd.0 as isize);
    }

    let core = AppCore::new();
    let latest_result: Arc<Mutex<Option<SearchResult>>> = Arc::new(Mutex::new(None));
    let (worker_tx, worker_rx) = mpsc::channel::<SearchJob>();

    // Persistent background search worker thread
    {
        let core_bg = Arc::clone(&core);
        let latest_bg = Arc::clone(&latest_result);
        let hwnd_raw = hwnd.0 as isize;
        std::thread::spawn(move || {
            while let Ok(mut job) = worker_rx.recv() {
                // Drain queued stale jobs so we only process the latest keystroke
                while let Ok(newer) = worker_rx.try_recv() {
                    job = newer;
                }
                if core_bg.search_gen.load(Ordering::Acquire) != job.generation {
                    continue;
                }
                let suggestions = core_bg.compute_suggestions(
                    &job.text,
                    job.generation,
                    job.current_suggestion.as_ref(),
                );
                if core_bg.search_gen.load(Ordering::Acquire) == job.generation {
                    *latest_bg.lock().unwrap() = Some(SearchResult {
                        generation: job.generation,
                        suggestions,
                    });
                    unsafe {
                        let _ = PostMessageW(
                            HWND(hwnd_raw as *mut _),
                            WM_APP_SEARCH_DONE,
                            WPARAM(job.generation as usize),
                            LPARAM(0),
                        );
                    }
                }
            }
        });
    }

    let tray = TrayIcon::add(hwnd, tray_hicon)?;
    let hotkey = match GlobalHotkey::install(hwnd) {
        Ok(h) => Some(h),
        Err(e) => {
            show_error_box(hwnd, tr(Msg::Title), &e);
            None
        }
    };

    let state = Box::new(SearchDialogState {
        hwnd,
        edit_hwnd,
        list_hwnd,
        core,
        icons,
        tray: Some(tray),
        _hotkey: hotkey,
        already_opened_msg,
        font_main,
        font_italic,
        brush_turquoise,
        brush_white,
        selected_suggestion: None,
        suggestions: Vec::new(),
        is_expanded: false,
        suppress_en_change: false,
        popup_or_modal_open: false,
        double_tab_ready: false,
        right_btn_hovered: false,
        right_btn_pressed: false,
        tracking_mouse: false,
        pending_click_index: None,
        worker_tx,
        latest_result,
    });

    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
    }

    // Standard Win32 message loop
    unsafe {
        let mut msg = windows::Win32::UI::WindowsAndMessaging::MSG::default();
        while windows::Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, HWND::default(), 0, 0)
            .as_bool()
        {
            let _ = windows::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
            windows::Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
        }
    }

    Ok(())
}

fn current_modifier() -> Modifier {
    unsafe {
        let ctrl = (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
        let shift = (GetKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
        let alt = (GetKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0;

        if shift && ctrl {
            Modifier::ShiftControl
        } else if shift && alt {
            Modifier::ShiftAlt
        } else if ctrl {
            Modifier::Control
        } else if shift {
            Modifier::Shift
        } else if alt {
            Modifier::Alt
        } else {
            Modifier::None
        }
    }
}

fn force_foreground_and_focus(hwnd: HWND, focus_child: HWND) {
    unsafe {
        let fg = GetForegroundWindow();
        let cur_tid = GetCurrentThreadId();
        let fg_tid = if !fg.is_invalid() {
            GetWindowThreadProcessId(fg, None)
        } else {
            0
        };
        let attached = fg_tid != 0 && fg_tid != cur_tid && AttachThreadInput(fg_tid, cur_tid, true).as_bool();
        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(focus_child);
        if attached {
            let _ = AttachThreadInput(fg_tid, cur_tid, false);
        }
    }
}

fn pt_in_rect(rc: &RECT, x: i32, y: i32) -> bool {
    x >= rc.left && x < rc.right && y >= rc.top && y < rc.bottom
}

unsafe fn get_state<'a>(hwnd: HWND) -> Option<&'a mut SearchDialogState> {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SearchDialogState;
    if ptr.is_null() {
        None
    } else {
        Some(&mut *ptr)
    }
}

unsafe extern "system" fn edit_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let parent = HWND(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut _);
    match msg {
        WM_GETDLGCODE => return LRESULT(DLGC_WANTALLKEYS as isize),
        WM_CHAR => {
            let ch = wparam.0 as u32;
            if ch == 0x09 || ch == 0x0D || ch == 0x1B {
                return LRESULT(0);
            }
        }
        WM_KEYDOWN => {
            if let Some(state) = get_state(parent) {
                let vk = wparam.0 as u16;
                if vk == VK_TAB.0 {
                    state.handle_tab_key();
                    return LRESULT(0);
                }

                // Any non-Tab key cancels double-tab timer
                if state.double_tab_ready {
                    state.double_tab_ready = false;
                    let _ = KillTimer(parent, TIMER_DOUBLE_TAB);
                }

                if vk == VK_RETURN.0 {
                    if let Some(sel) = state.selected_suggestion.clone() {
                        let modifier = current_modifier();
                        state.hide_dialog();
                        state.execute_suggestion(sel, modifier);
                    }
                    return LRESULT(0);
                } else if vk == VK_ESCAPE.0 {
                    state.hide_dialog();
                    return LRESULT(0);
                } else if vk == VK_DOWN.0 {
                    if !state.suggestions.is_empty() {
                        let _ = SetFocus(state.list_hwnd);
                        SendMessageW(state.list_hwnd, LB_SETCURSEL, WPARAM(0), LPARAM(0));
                    }
                    return LRESULT(0);
                } else if vk == VK_APPS.0 {
                    if let Some(sel) = state.selected_suggestion.clone() {
                        let mut pt = POINT {
                            x: EDIT_X,
                            y: BORDER_PX + TOP_BAR_HEIGHT,
                        };
                        let _ = ClientToScreen(parent, &mut pt);
                        state.show_suggestion_popup(sel, pt);
                    }
                    return LRESULT(0);
                } else if (vk == b'C' as u16 || vk == b'X' as u16)
                    && (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0
                {
                    if let Some(sel) = state.selected_suggestion.clone() {
                        state.core.history.lock().unwrap().add_first(sel);
                        state.trigger_autocomplete();
                    }
                }
            }
        }
        WM_RBUTTONUP => {
            if let Some(state) = get_state(parent) {
                if let Some(sel) = state.selected_suggestion.clone() {
                    let mut pt = POINT::default();
                    let _ = GetCursorPos(&mut pt);
                    state.show_suggestion_popup(sel, pt);
                    return LRESULT(0);
                }
            }
        }
        _ => {}
    }

    let orig = ORIG_EDIT_PROC.load(Ordering::SeqCst);
    let proc: WNDPROC = std::mem::transmute(orig);
    CallWindowProcW(proc, hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn list_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let parent = HWND(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut _);
    match msg {
        WM_GETDLGCODE => return LRESULT(DLGC_WANTALLKEYS as isize),
        WM_KEYDOWN => {
            if let Some(state) = get_state(parent) {
                let vk = wparam.0 as u16;
                let cur_idx = SendMessageW(hwnd, LB_GETCURSEL, WPARAM(0), LPARAM(0)).0;

                if vk == VK_UP.0 && cur_idx <= 0 {
                    SendMessageW(hwnd, LB_SETCURSEL, WPARAM(usize::MAX), LPARAM(0));
                    let _ = SetFocus(state.edit_hwnd);
                    return LRESULT(0);
                } else if vk == VK_UP.0 || vk == VK_DOWN.0 {
                    // Let ListBox handle navigation
                } else if vk == VK_ESCAPE.0 {
                    SendMessageW(hwnd, LB_SETCURSEL, WPARAM(usize::MAX), LPARAM(0));
                    let _ = SetFocus(state.edit_hwnd);
                    return LRESULT(0);
                } else if vk == VK_RETURN.0 {
                    if cur_idx >= 0 {
                        if let Some(item) = state.suggestions.get(cur_idx as usize).cloned() {
                            let modifier = current_modifier();
                            state.hide_dialog();
                            state.execute_suggestion(item, modifier);
                        }
                    }
                    return LRESULT(0);
                } else if vk == VK_DELETE.0 || vk == VK_BACK.0 {
                    if cur_idx >= 0 {
                        if let Some(item) = state.suggestions.get(cur_idx as usize).cloned() {
                            state.core.history.lock().unwrap().remove(&item);
                            state.trigger_autocomplete();
                            let _ = SetFocus(state.edit_hwnd);
                        }
                    }
                    return LRESULT(0);
                } else if vk == VK_APPS.0 {
                    if cur_idx >= 0 {
                        if let Some(item) = state.suggestions.get(cur_idx as usize).cloned() {
                            let mut pt = POINT::default();
                            let _ = GetCursorPos(&mut pt);
                            state.show_suggestion_popup(item, pt);
                        }
                    }
                    return LRESULT(0);
                } else if vk != VK_CONTROL.0 && vk != VK_SHIFT.0 && vk != VK_MENU.0 {
                    if cur_idx >= 0 {
                        if let Some(item) = state.suggestions.get(cur_idx as usize).cloned() {
                            let ctrl = (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
                            if ctrl && (vk == b'C' as u16 || vk == b'X' as u16) {
                                state.core.history.lock().unwrap().add_first(item.clone());
                            }
                            let ds = item.display_string.clone();
                            state.selected_suggestion = Some(item);
                            state.set_edit_text(&ds);
                            SendMessageW(hwnd, LB_SETCURSEL, WPARAM(usize::MAX), LPARAM(0));
                            let _ = SetFocus(state.edit_hwnd);
                            state.trigger_autocomplete();
                        }
                    }
                    return LRESULT(0);
                }
            }
        }
        WM_LBUTTONDOWN => {
            let orig = ORIG_LIST_PROC.load(Ordering::SeqCst);
            let proc: WNDPROC = std::mem::transmute(orig);
            let res = CallWindowProcW(proc, hwnd, msg, wparam, lparam);
            if let Some(state) = get_state(parent) {
                let idx = SendMessageW(hwnd, LB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
                if idx >= 0 && (idx as usize) < state.suggestions.len() {
                    state.pending_click_index = Some(idx as usize);
                    let _ = SetTimer(parent, TIMER_SINGLE_CLICK, 320, None);
                }
            }
            return res;
        }
        WM_LBUTTONDBLCLK => {
            if let Some(state) = get_state(parent) {
                state.pending_click_index = None;
                let _ = KillTimer(parent, TIMER_SINGLE_CLICK);
                let idx = SendMessageW(hwnd, LB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
                if idx >= 0 {
                    if let Some(item) = state.suggestions.get(idx as usize).cloned() {
                        let modifier = current_modifier();
                        state.hide_dialog();
                        state.execute_suggestion(item, modifier);
                    }
                }
            }
            return LRESULT(0);
        }
        WM_RBUTTONUP => {
            if let Some(state) = get_state(parent) {
                let item_res = SendMessageW(hwnd, LB_ITEMFROMPOINT, WPARAM(0), lparam).0 as u32;
                let idx = (item_res & 0xFFFF) as usize;
                let outside = (item_res >> 16) != 0;
                if !outside && idx < state.suggestions.len() {
                    SendMessageW(hwnd, LB_SETCURSEL, WPARAM(idx), LPARAM(0));
                    let item = state.suggestions[idx].clone();
                    let mut pt = POINT::default();
                    let _ = GetCursorPos(&mut pt);
                    state.show_suggestion_popup(item, pt);
                }
            }
            return LRESULT(0);
        }
        _ => {}
    }

    let orig = ORIG_LIST_PROC.load(Ordering::SeqCst);
    let proc: WNDPROC = std::mem::transmute(orig);
    CallWindowProcW(proc, hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn search_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(state) = get_state(hwnd) {
        if msg == state.already_opened_msg && state.already_opened_msg != 0 {
            if let Some(ref tray) = state.tray {
                tray.show_balloon(tr(Msg::AlreadyOpened), true);
            }
            return LRESULT(0);
        }
    }

    match msg {
        WM_APP_HOTKEY_OPEN => {
            if let Some(state) = get_state(hwnd) {
                state.open_dialog();
            }
            return LRESULT(0);
        }
        WM_APP_SEARCH_DONE => {
            if let Some(state) = get_state(hwnd) {
                state.apply_search_results();
            }
            return LRESULT(0);
        }
        WM_APP_OPEN_HELP => {
            if let Some(state) = get_state(hwnd) {
                open_help_window(state.icons.app_icon());
            }
            return LRESULT(0);
        }
        WM_APP_EXIT => {
            if let Some(state) = get_state(hwnd) {
                state.shutdown();
            }
            return LRESULT(0);
        }
        WM_APP_TRAY => {
            let mouse_msg = (lparam.0 & 0xFFFF) as u32;
            if let Some(state) = get_state(hwnd) {
                if mouse_msg == WM_LBUTTONUP || mouse_msg == WM_LBUTTONDBLCLK {
                    state.open_dialog();
                } else if mouse_msg == WM_RBUTTONUP {
                    let prefs = state.core.prefs.lock().unwrap().clone();
                    state.popup_or_modal_open = true;
                    let cmd = show_tray_context_menu(hwnd, &mut state.icons, &prefs);
                    state.popup_or_modal_open = false;
                    if let Some(c) = cmd {
                        state.handle_tray_command(c);
                    }
                }
            }
            return LRESULT(0);
        }
        WM_ACTIVATE => {
            let active = (wparam.0 & 0xFFFF) as u32;
            if active == WA_INACTIVE {
                if let Some(state) = get_state(hwnd) {
                    if !state.popup_or_modal_open {
                        state.hide_dialog();
                    }
                }
            }
            return LRESULT(0);
        }
        WM_NCHITTEST => {
            let mut pt = POINT {
                x: (lparam.0 & 0xFFFF) as i16 as i32,
                y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
            };
            let _ = ScreenToClient(hwnd, &mut pt);
            let mut rc = RECT::default();
            let _ = GetWindowRect(hwnd, &mut rc);
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;
            if pt.x < BORDER_PX
                || pt.x >= w - BORDER_PX
                || pt.y < BORDER_PX
                || pt.y >= h - BORDER_PX
            {
                return LRESULT(HTCAPTION as isize);
            }
            return LRESULT(HTCLIENT as isize);
        }
        WM_SETCURSOR => {
            let hit = (lparam.0 & 0xFFFF) as u32;
            if hit == HTCAPTION {
                if let Ok(cur) = LoadCursorW(None, IDC_SIZEALL) {
                    windows::Win32::UI::WindowsAndMessaging::SetCursor(cur);
                    return LRESULT(1);
                }
            }
        }
        WM_CTLCOLOREDIT => {
            if let Some(state) = get_state(hwnd) {
                let hdc = HDC(wparam.0 as *mut _);
                let text = state.edit_text();
                let color = if text.is_empty() {
                    rgb(0, 0, 0)
                } else if let Some(ref sel) = state.selected_suggestion {
                    sel.color.unwrap_or(rgb(0, 0, 0))
                } else {
                    COLOR_ERROR_RED
                };
                SetTextColor(hdc, COLORREF(color));
                SetBkColor(hdc, COLORREF(rgb(255, 255, 255)));
                return LRESULT(state.brush_white.0 as isize);
            }
        }
        WM_COMMAND => {
            let id = wparam.0 & 0xFFFF;
            let notify = ((wparam.0 >> 16) & 0xFFFF) as u32;
            if id == IDC_SEARCH_EDIT && notify == EN_CHANGE {
                if let Some(state) = get_state(hwnd) {
                    if !state.suppress_en_change {
                        state.selected_suggestion = None;
                        state.trigger_autocomplete();
                    }
                }
                return LRESULT(0);
            }
        }
        WM_TIMER => {
            if let Some(state) = get_state(hwnd) {
                if wparam.0 == TIMER_DOUBLE_TAB {
                    state.double_tab_ready = false;
                    let _ = KillTimer(hwnd, TIMER_DOUBLE_TAB);
                } else if wparam.0 == TIMER_SINGLE_CLICK {
                    let _ = KillTimer(hwnd, TIMER_SINGLE_CLICK);
                    if let Some(idx) = state.pending_click_index.take() {
                        if let Some(item) = state.suggestions.get(idx).cloned() {
                            let cur = state.edit_text();
                            if item.display_string != cur {
                                let ds = item.display_string.clone();
                                state.selected_suggestion = Some(item);
                                state.set_edit_text(&ds);
                                SendMessageW(
                                    state.list_hwnd,
                                    LB_SETCURSEL,
                                    WPARAM(usize::MAX),
                                    LPARAM(0),
                                );
                                let _ = SetFocus(state.edit_hwnd);
                                state.trigger_autocomplete();
                            }
                        }
                    }
                }
            }
            return LRESULT(0);
        }
        WM_MOUSEMOVE => {
            if let Some(state) = get_state(hwnd) {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let btn_rc = state.right_btn_rect();
                let hovered = pt_in_rect(&btn_rc, x, y);
                if hovered != state.right_btn_hovered {
                    state.right_btn_hovered = hovered;
                    let _ = InvalidateRect(hwnd, Some(&btn_rc), false);
                }
                if !state.tracking_mouse {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                    state.tracking_mouse = true;
                }
            }
            return LRESULT(0);
        }
        WM_MOUSELEAVE => {
            if let Some(state) = get_state(hwnd) {
                state.tracking_mouse = false;
                state.right_btn_hovered = false;
                state.right_btn_pressed = false;
                let btn_rc = state.right_btn_rect();
                let _ = InvalidateRect(hwnd, Some(&btn_rc), false);
            }
            return LRESULT(0);
        }
        WM_LBUTTONDOWN => {
            if let Some(state) = get_state(hwnd) {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let btn_rc = state.right_btn_rect();
                if pt_in_rect(&btn_rc, x, y) {
                    state.right_btn_pressed = true;
                    let _ = InvalidateRect(hwnd, Some(&btn_rc), false);
                } else {
                    // Clicking on the hint/upper bar focuses the search box at end
                    let text_len = state.edit_text().encode_utf16().count();
                    let _ = SetFocus(state.edit_hwnd);
                    SendMessageW(
                        state.edit_hwnd,
                        EM_SETSEL,
                        WPARAM(text_len),
                        LPARAM(text_len as isize),
                    );
                }
            }
            return LRESULT(0);
        }
        WM_LBUTTONUP => {
            if let Some(state) = get_state(hwnd) {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let was_pressed = state.right_btn_pressed;
                state.right_btn_pressed = false;
                let btn_rc = state.right_btn_rect();
                let _ = InvalidateRect(hwnd, Some(&btn_rc), false);

                if was_pressed && pt_in_rect(&btn_rc, x, y) {
                    let text = state.edit_text();
                    if let Some(sel) = state.selected_suggestion.clone() {
                        let mut pt = POINT {
                            x: RIGHT_BTN_X,
                            y: BORDER_PX + TOP_BAR_HEIGHT,
                        };
                        let _ = ClientToScreen(hwnd, &mut pt);
                        state.show_suggestion_popup(sel, pt);
                    } else if text.is_empty() {
                        state.selected_suggestion = None;
                        state.set_edit_text("*");
                        let _ = SetFocus(state.edit_hwnd);
                        state.trigger_autocomplete();
                    }
                }
            }
            return LRESULT(0);
        }
        WM_RBUTTONUP => {
            if let Some(state) = get_state(hwnd) {
                if let Some(sel) = state.selected_suggestion.clone() {
                    let mut pt = POINT::default();
                    let _ = GetCursorPos(&mut pt);
                    state.show_suggestion_popup(sel, pt);
                }
            }
            return LRESULT(0);
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            if let Some(state) = get_state(hwnd) {
                let top_bar_rc = RECT {
                    left: BORDER_PX,
                    top: BORDER_PX,
                    right: DIALOG_WIDTH - BORDER_PX,
                    bottom: BORDER_PX + TOP_BAR_HEIGHT,
                };
                FillRect(hdc, &top_bar_rc, state.brush_white);

                let prefs = state.core.prefs.lock().unwrap().clone();
                let text = state.edit_text();

                // Left icon
                let left_icon_id = if let Some(ref sel) = state.selected_suggestion {
                    sel.icon.clone()
                } else {
                    IconId::AppMini
                };
                let left_hicon = state.icons.get_hicon(&left_icon_id, &prefs);
                let _ = DrawIconEx(
                    hdc,
                    LEFT_ICON_X,
                    LEFT_ICON_Y,
                    left_hicon,
                    16,
                    16,
                    0,
                    None,
                    DI_NORMAL,
                );

                // Upper bar hint text (next to EDIT)
                if let Some(ref sel) = state.selected_suggestion {
                    if let Some(ref hint) = sel.hint {
                        let mut edit_rc = RECT::default();
                        let _ = GetWindowRect(state.edit_hwnd, &mut edit_rc);
                        let mut edit_right_pt = POINT {
                            x: edit_rc.right,
                            y: edit_rc.top,
                        };
                        let _ = ScreenToClient(hwnd, &mut edit_right_pt);
                        let hint_right = if state.right_btn_visible(&text) {
                            RIGHT_BTN_X - 4
                        } else {
                            DIALOG_WIDTH - BORDER_PX - 6
                        };
                        if edit_right_pt.x + 10 < hint_right {
                            let mut hint_rc = RECT {
                                left: edit_right_pt.x + 6,
                                top: BORDER_PX + 2,
                                right: hint_right,
                                bottom: BORDER_PX + TOP_BAR_HEIGHT - 2,
                            };
                            let old_font = SelectObject(hdc, state.font_italic);
                            SetBkMode(hdc, TRANSPARENT);
                            SetTextColor(hdc, COLORREF(HINT_COLOR_ACTIVE));
                            let mut w_hint = to_wide(hint);
                            w_hint.pop();
                            DrawTextW(
                                hdc,
                                &mut w_hint,
                                &mut hint_rc,
                                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                            );
                            SelectObject(hdc, old_font);
                        }
                    }
                }

                // Right shortcut / config button icon
                if state.right_btn_visible(&text) {
                    let show_pressed = state.right_btn_hovered && !state.right_btn_pressed;
                    let btn_icon_id = if text.is_empty() {
                        if show_pressed {
                            IconId::ShortcutPressed
                        } else {
                            IconId::Shortcut
                        }
                    } else if show_pressed {
                        IconId::ConfigurationPressed
                    } else {
                        IconId::Configuration
                    };
                    let btn_hicon = state.icons.get_hicon(&btn_icon_id, &prefs);
                    let _ = DrawIconEx(
                        hdc,
                        RIGHT_BTN_X + 4,
                        BORDER_PX + 5,
                        btn_hicon,
                        16,
                        16,
                        0,
                        None,
                        DI_NORMAL,
                    );
                }
            }
            let _ = EndPaint(hwnd, &ps);
            return LRESULT(0);
        }
        WM_MEASUREITEM => {
            let mis = &mut *(lparam.0 as *mut MEASUREITEMSTRUCT);
            if mis.CtlID == IDC_SUGGESTIONS_LIST as u32 {
                mis.itemHeight = ITEM_HEIGHT as u32;
                return LRESULT(1);
            }
        }
        WM_DRAWITEM => {
            let dis = &*(lparam.0 as *const DRAWITEMSTRUCT);
            if dis.CtlID == IDC_SUGGESTIONS_LIST as u32 && dis.itemID != u32::MAX {
                if let Some(state) = get_state(hwnd) {
                    if let Some(item) = state.suggestions.get(dis.itemID as usize).cloned() {
                        let prefs = state.core.prefs.lock().unwrap().clone();
                        draw_suggestion_row(dis, &item, state, &prefs);
                        return LRESULT(1);
                    }
                }
            }
        }
        WM_CLOSE => {
            if let Some(state) = get_state(hwnd) {
                state.hide_dialog();
            }
            return LRESULT(0);
        }
        WM_DESTROY => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SearchDialogState;
            if !ptr.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr));
            }
            PostQuitMessage(0);
            return LRESULT(0);
        }
        _ => {}
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn draw_suggestion_row(
    dis: &DRAWITEMSTRUCT,
    item: &Suggestion,
    state: &mut SearchDialogState,
    prefs: &Preferences,
) {
    let hdc = dis.hDC;
    let rc = dis.rcItem;
    let is_selected = (dis.itemState.0 & ODS_SELECTED.0) != 0;

    let bg_color = if is_selected {
        GetSysColor(COLOR_HIGHLIGHT)
    } else {
        item.background.unwrap_or(rgb(255, 255, 255))
    };

    let bg_brush = CreateSolidBrush(COLORREF(bg_color));
    FillRect(hdc, &rc, bg_brush);
    let _ = DeleteObject(bg_brush);

    // Draw 16x16 icon
    let hicon = state.icons.get_hicon(&item.icon, prefs);
    let icon_y = rc.top + (ITEM_HEIGHT - 16) / 2;
    let _ = DrawIconEx(hdc, rc.left + 4, icon_y, hicon, 16, 16, 0, None, DI_NORMAL);

    // Draw display_string
    let text_color = if is_selected {
        GetSysColor(COLOR_HIGHLIGHTTEXT)
    } else {
        item.color.unwrap_or(rgb(0, 0, 0))
    };

    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, COLORREF(text_color));
    let old_font = SelectObject(hdc, state.font_main);

    let mut w_text = to_wide(&item.display_string);
    w_text.pop();
    let mut text_rc = RECT {
        left: rc.left + 24,
        top: rc.top,
        right: rc.right - 6,
        bottom: rc.bottom,
    };
    DrawTextW(
        hdc,
        &mut w_text,
        &mut text_rc,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );

    // Measure text width to place hint right after it
    if let Some(ref hint) = item.hint {
        let mut sz = SIZE::default();
        let _ = GetTextExtentPoint32W(hdc, &w_text, &mut sz);
        let hint_left = rc.left + 24 + sz.cx + 10;
        if hint_left + 20 < rc.right {
            SelectObject(hdc, state.font_italic);
            let hint_color = if is_selected {
                GetSysColor(COLOR_HIGHLIGHTTEXT)
            } else {
                HINT_COLOR_INACTIVE
            };
            SetTextColor(hdc, COLORREF(hint_color));
            let mut w_hint = to_wide(hint);
            w_hint.pop();
            let mut hint_rc = RECT {
                left: hint_left,
                top: rc.top + 1,
                right: rc.right - 6,
                bottom: rc.bottom,
            };
            DrawTextW(
                hdc,
                &mut w_hint,
                &mut hint_rc,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
        }
    }

    SelectObject(hdc, old_font);
}
