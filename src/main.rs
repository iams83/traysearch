#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autocompleters;
mod calc;
mod config;
mod history;
mod i18n;
mod markdown_rtf;
mod suggestion;
mod win32;

use crate::i18n::{tr, Msg};
use crate::win32::search_dialog::run_application;
use crate::win32::show_error_box;
use crate::win32::single_instance::SingleInstanceGuard;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};

fn main() {
    let Some(guard) = SingleInstanceGuard::acquire() else {
        return;
    };

    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let result = run_application(guard.already_opened_msg);

    unsafe {
        CoUninitialize();
    }

    if let Err(err) = result {
        show_error_box(HWND::default(), tr(Msg::Title), &err);
    }
}
