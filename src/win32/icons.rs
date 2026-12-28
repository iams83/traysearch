use crate::config::Preferences;
use crate::suggestion::IconId;
use crate::win32::{from_wide, to_wide};
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
    SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP,
};
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CLASSES_ROOT, KEY_READ, REG_VALUE_TYPE,
};
use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON, SHGFI_USEFILEATTRIBUTES};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, DrawIconEx, LoadImageW, DI_NORMAL, HICON, ICONINFO,
    IMAGE_ICON, LR_DEFAULTSIZE,
};

const ICON_APP_PNG: &[u8] = include_bytes!("../../assets/icons/TraySearchIcon.png");
const ICON_APP_MINI_PNG: &[u8] = include_bytes!("../../assets/icons/TraySearchIconMini.png");
const ICON_HELP_PNG: &[u8] = include_bytes!("../../assets/icons/Help.png");
const ICON_LAVANDA_PNG: &[u8] = include_bytes!("../../assets/icons/Lavanda.png");
const ICON_LAVANDA_MINI_PNG: &[u8] = include_bytes!("../../assets/icons/LavandaMini.png");
const ICON_CONFIG_PNG: &[u8] = include_bytes!("../../assets/icons/ConfigurationIcon.png");
const ICON_CONFIG_PRESSED_PNG: &[u8] =
    include_bytes!("../../assets/icons/ConfigurationIconPressed.png");
const ICON_SHORTCUT_PNG: &[u8] = include_bytes!("../../assets/icons/Shortcut.png");
const ICON_SHORTCUT_PRESSED_PNG: &[u8] = include_bytes!("../../assets/icons/ShortcutPressed.png");
const ICON_NOT_FOUND_GIF: &[u8] = include_bytes!("../../assets/icons/FileNotFound.gif");
const ICON_CLIPBOARD_PNG: &[u8] = include_bytes!("../../assets/icons/Clipboard.png");
const ICON_FILE_DETAILS_PNG: &[u8] = include_bytes!("../../assets/icons/FileDetails.png");
const ICON_EDIT_PNG: &[u8] = include_bytes!("../../assets/icons/EditFile.png");
const ICON_MEDIA_PNG: &[u8] = include_bytes!("../../assets/icons/MediaFile.png");
const ICON_CMD_PNG: &[u8] = include_bytes!("../../assets/icons/CMD.png");
const ICON_GIT_BASH_PNG: &[u8] = include_bytes!("../../assets/icons/GitBash.png");
const ICON_INFO_PNG: &[u8] = include_bytes!("../../assets/icons/Info.png");
const ICON_CALC_PNG: &[u8] = include_bytes!("../../assets/icons/CalculatorIcon.png");
const ICON_TEXT_PNG: &[u8] = include_bytes!("../../assets/icons/TextIcon.png");
const ICON_BROWSE_PNG: &[u8] = include_bytes!("../../assets/icons/Browse.png");

pub struct IconCache {
    static_icons: HashMap<IconId, HICON>,
    system_icons: HashMap<String, HICON>,
    menu_bitmaps: HashMap<isize, HBITMAP>,
    app_exe_icon: HICON,
    default_browser_icon: Option<HICON>,
    lavanda_bitmap: Option<(HBITMAP, i32, i32)>,
}

impl IconCache {
    pub fn new() -> Self {
        let mut cache = Self {
            static_icons: HashMap::new(),
            system_icons: HashMap::new(),
            menu_bitmaps: HashMap::new(),
            app_exe_icon: HICON::default(),
            default_browser_icon: None,
            lavanda_bitmap: None,
        };

        // Load main .ico from embedded Win32 resource (ID 1 set by winresource)
        unsafe {
            if let Ok(hinst) = GetModuleHandleW(None) {
                if let Ok(handle) =
                    LoadImageW(hinst, PCWSTR(1 as *const u16), IMAGE_ICON, 0, 0, LR_DEFAULTSIZE)
                {
                    cache.app_exe_icon = HICON(handle.0);
                }
            }
        }

        let embedded: &[(IconId, &[u8])] = &[
            (IconId::App, ICON_APP_PNG),
            (IconId::AppMini, ICON_APP_MINI_PNG),
            (IconId::Help, ICON_HELP_PNG),
            (IconId::Lavanda, ICON_LAVANDA_PNG),
            (IconId::LavandaMini, ICON_LAVANDA_MINI_PNG),
            (IconId::Configuration, ICON_CONFIG_PNG),
            (IconId::ConfigurationPressed, ICON_CONFIG_PRESSED_PNG),
            (IconId::Shortcut, ICON_SHORTCUT_PNG),
            (IconId::ShortcutPressed, ICON_SHORTCUT_PRESSED_PNG),
            (IconId::NotFound, ICON_NOT_FOUND_GIF),
            (IconId::Clipboard, ICON_CLIPBOARD_PNG),
            (IconId::FileDetails, ICON_FILE_DETAILS_PNG),
            (IconId::Edit, ICON_EDIT_PNG),
            (IconId::Media, ICON_MEDIA_PNG),
            (IconId::Cmd, ICON_CMD_PNG),
            (IconId::GitBash, ICON_GIT_BASH_PNG),
            (IconId::Info, ICON_INFO_PNG),
            (IconId::Calculator, ICON_CALC_PNG),
            (IconId::Text, ICON_TEXT_PNG),
            (IconId::Browse, ICON_BROWSE_PNG),
        ];

        for (id, bytes) in embedded {
            if let Some(hicon) = decode_bytes_to_hicon(bytes) {
                cache.static_icons.insert(id.clone(), hicon);
            }
        }

        if cache.app_exe_icon.is_invalid() {
            if let Some(&h) = cache.static_icons.get(&IconId::App) {
                cache.app_exe_icon = h;
            }
        }

        cache.default_browser_icon = load_default_browser_hicon();
        cache.lavanda_bitmap = decode_bytes_to_dib_bitmap(ICON_LAVANDA_PNG);

        cache
    }

    pub fn app_icon(&self) -> HICON {
        self.app_exe_icon
    }

    pub fn tray_icon(&self) -> HICON {
        self.static_icons
            .get(&IconId::AppMini)
            .copied()
            .filter(|h| !h.is_invalid())
            .unwrap_or(self.app_exe_icon)
    }

    pub fn lavanda_bitmap(&self) -> Option<(HBITMAP, i32, i32)> {
        self.lavanda_bitmap
    }

    pub fn get_hicon(&mut self, id: &IconId, prefs: &Preferences) -> HICON {
        match id {
            IconId::DefaultBrowser => self
                .default_browser_icon
                .or_else(|| self.static_icons.get(&IconId::Browse).copied())
                .unwrap_or(self.app_exe_icon),
            IconId::EditApp => {
                if let Some(ref edit_path) = prefs.edit_application {
                    if let Some(h) = self.get_system_file_icon(edit_path) {
                        return h;
                    }
                }
                self.static_icons
                    .get(&IconId::Edit)
                    .copied()
                    .unwrap_or(self.app_exe_icon)
            }
            IconId::MediaApp => {
                if let Some(ref media_path) = prefs.media_player_application {
                    if let Some(h) = self.get_system_file_icon(media_path) {
                        return h;
                    }
                }
                self.static_icons
                    .get(&IconId::Media)
                    .copied()
                    .unwrap_or(self.app_exe_icon)
            }
            IconId::SystemFile(path) => self
                .get_system_file_icon(path)
                .or_else(|| self.static_icons.get(&IconId::NotFound).copied())
                .unwrap_or(self.app_exe_icon),
            other => self
                .static_icons
                .get(other)
                .copied()
                .unwrap_or(self.app_exe_icon),
        }
    }

    pub fn get_menu_bitmap(&mut self, id: &IconId, prefs: &Preferences) -> Option<HBITMAP> {
        let hicon = self.get_hicon(id, prefs);
        if hicon.is_invalid() {
            return None;
        }
        let key = hicon.0 as isize;
        if let Some(&hbmp) = self.menu_bitmaps.get(&key) {
            return Some(hbmp);
        }
        let hbmp = hicon_to_32bit_bitmap(hicon, 16, 16)?;
        self.menu_bitmaps.insert(key, hbmp);
        Some(hbmp)
    }

    fn get_system_file_icon(&mut self, path: &Path) -> Option<HICON> {
        // Determine a smart cache key to keep GDI handle usage low while preserving per-exe/lnk icons
        let cache_key = if path.is_dir() {
            // Drive roots have distinct icons; normal directories share unless desktop.ini exists
            let s = path.to_string_lossy();
            if s.len() <= 3 {
                format!("drive:{}", s.to_lowercase())
            } else {
                "dir:generic".to_string()
            }
        } else {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            if matches!(ext.as_str(), "exe" | "lnk" | "ico" | "cur" | "msc" | "cpl") {
                format!("file:{}", path.to_string_lossy().to_lowercase())
            } else if !ext.is_empty() {
                format!("ext:.{ext}")
            } else {
                "ext:none".to_string()
            }
        };

        if let Some(&hicon) = self.system_icons.get(&cache_key) {
            return Some(hicon);
        }

        // Prevent unbounded GDI handle growth
        if self.system_icons.len() > 250 {
            for (_, h) in self.system_icons.drain() {
                unsafe {
                    let _ = DestroyIcon(h);
                }
            }
        }

        let hicon = if let Some(ext_dot) = cache_key.strip_prefix("ext:.") {
            // Fast lookup by extension without hitting disk
            let dummy = format!("dummy.{ext_dot}");
            sh_get_small_icon(&dummy, true)
        } else {
            sh_get_small_icon(&path.to_string_lossy(), false)
        }?;

        self.system_icons.insert(cache_key, hicon);
        Some(hicon)
    }
}

impl Drop for IconCache {
    fn drop(&mut self) {
        unsafe {
            for (_, h) in self.static_icons.drain() {
                let _ = DestroyIcon(h);
            }
            for (_, h) in self.system_icons.drain() {
                let _ = DestroyIcon(h);
            }
            for (_, b) in self.menu_bitmaps.drain() {
                let _ = DeleteObject(b);
            }
            if let Some(h) = self.default_browser_icon.take() {
                let _ = DestroyIcon(h);
            }
            if let Some((b, _, _)) = self.lavanda_bitmap.take() {
                let _ = DeleteObject(b);
            }
        }
    }
}

fn sh_get_small_icon(path_str: &str, use_file_attributes: bool) -> Option<HICON> {
    let wide = to_wide(path_str);
    let mut info = SHFILEINFOW::default();
    let flags = if use_file_attributes {
        SHGFI_ICON | SHGFI_SMALLICON | SHGFI_USEFILEATTRIBUTES
    } else {
        SHGFI_ICON | SHGFI_SMALLICON
    };
    let attrs = if use_file_attributes {
        FILE_ATTRIBUTE_NORMAL
    } else {
        Default::default()
    };
    let res = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            attrs,
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            flags,
        )
    };
    if res != 0 && !info.hIcon.is_invalid() {
        Some(info.hIcon)
    } else {
        None
    }
}

fn load_default_browser_hicon() -> Option<HICON> {
    let subkey = to_wide(r"http\shell\open\command");
    let mut hkey = HKEY::default();
    let ok = unsafe {
        RegOpenKeyExW(
            HKEY_CLASSES_ROOT,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_READ,
            &mut hkey,
        )
    };
    if ok.is_err() {
        return None;
    }

    let mut buf = vec![0u16; 512];
    let mut byte_len = (buf.len() * 2) as u32;
    let mut reg_type = REG_VALUE_TYPE::default();
    let res = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR::null(),
            None,
            Some(&mut reg_type),
            Some(buf.as_mut_ptr() as *mut u8),
            Some(&mut byte_len),
        )
    };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    if res.is_err() {
        return None;
    }

    let cmd = from_wide(&buf);
    let exe_path = if let Some(rest) = cmd.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        cmd.split_whitespace().next().unwrap_or("")
    };
    if exe_path.is_empty() {
        return None;
    }
    let path = PathBuf::from(exe_path);
    if path.exists() {
        sh_get_small_icon(&path.to_string_lossy(), false)
    } else {
        None
    }
}

fn decode_bytes_to_dib_bitmap(bytes: &[u8]) -> Option<(HBITMAP, i32, i32)> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32), // top-down DIB
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut bits_ptr: *mut c_void = std::ptr::null_mut();
    unsafe {
        let hdc = GetDC(HWND::default());
        let hbmp = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0).ok()?;
        ReleaseDC(HWND::default(), hdc);
        if bits_ptr.is_null() {
            let _ = DeleteObject(hbmp);
            return None;
        }
        let dst = std::slice::from_raw_parts_mut(bits_ptr as *mut u8, (w * h * 4) as usize);
        for (src_px, dst_px) in img.pixels().zip(dst.chunks_exact_mut(4)) {
            let [r, g, b, a] = src_px.0;
            // Premultiply for Win32 alpha blending / menu bitmaps
            let af = a as u16;
            dst_px[0] = ((b as u16 * af) / 255) as u8;
            dst_px[1] = ((g as u16 * af) / 255) as u8;
            dst_px[2] = ((r as u16 * af) / 255) as u8;
            dst_px[3] = a;
        }
        Some((hbmp, w as i32, h as i32))
    }
}

fn decode_bytes_to_hicon(bytes: &[u8]) -> Option<HICON> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut bits_ptr: *mut c_void = std::ptr::null_mut();
    unsafe {
        let hdc = GetDC(HWND::default());
        let hbm_color = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0).ok()?;
        ReleaseDC(HWND::default(), hdc);
        if bits_ptr.is_null() {
            let _ = DeleteObject(hbm_color);
            return None;
        }
        let dst = std::slice::from_raw_parts_mut(bits_ptr as *mut u8, (w * h * 4) as usize);
        for (src_px, dst_px) in img.pixels().zip(dst.chunks_exact_mut(4)) {
            let [r, g, b, a] = src_px.0;
            dst_px[0] = b;
            dst_px[1] = g;
            dst_px[2] = r;
            dst_px[3] = a;
        }

        let hbm_mask = CreateBitmap(w as i32, h as i32, 1, 1, None);
        let icon_info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };
        let hicon = CreateIconIndirect(&icon_info).ok();
        let _ = DeleteObject(hbm_color);
        let _ = DeleteObject(hbm_mask);
        hicon
    }
}

fn hicon_to_32bit_bitmap(hicon: HICON, width: i32, height: i32) -> Option<HBITMAP> {
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits_ptr: *mut c_void = std::ptr::null_mut();
    unsafe {
        let screen_dc = GetDC(HWND::default());
        let mem_dc = CreateCompatibleDC(screen_dc);
        let hbmp = CreateDIBSection(screen_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0).ok()?;
        ReleaseDC(HWND::default(), screen_dc);
        if !bits_ptr.is_null() {
            std::ptr::write_bytes(bits_ptr as *mut u8, 0, (width * height * 4) as usize);
        }
        let old = SelectObject(mem_dc, hbmp);
        let _ = DrawIconEx(mem_dc, 0, 0, hicon, width, height, 0, None, DI_NORMAL);
        SelectObject(mem_dc, old);
        let _ = DeleteDC(mem_dc);
        Some(hbmp)
    }
}
