use std::sync::atomic::{AtomicIsize, Ordering};

use crate::config::{AppConfig, InputMethod, OutputCharset};
use crate::platform::compat::{get_window_dpi, scale_by_dpi};
use crate::platform::{
    to_wide_null, AppendMenuW, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos,
    PostMessageW, SetForegroundWindow, Shell_NotifyIconW, TrackPopupMenu, HICON, HWND, MF_CHECKED,
    MF_SEPARATOR, MF_STRING, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW, POINT, TPM_BOTTOMALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP_TRAY,
};
use crate::ui::theme::create_runtime_badge_icon;

pub const TRAY_ICON_ID: u32 = 1001;

pub const CMD_TRAY_TOGGLE_VE: u16 = 2001;
pub const CMD_TRAY_TELEX: u16 = 2002;
pub const CMD_TRAY_VNI: u16 = 2003;
pub const CMD_TRAY_VIQR: u16 = 2004;
pub const CMD_TRAY_UNICODE: u16 = 2010;
pub const CMD_TRAY_COMPOUND: u16 = 2011;
pub const CMD_TRAY_VNI_WIN: u16 = 2012;
pub const CMD_TRAY_TCVN3: u16 = 2013;
pub const CMD_TRAY_OSK: u16 = 2020;
pub const CMD_TRAY_ACCENT_POPUP: u16 = 2021;
pub const CMD_TRAY_VOICE: u16 = 2022;
pub const CMD_TRAY_CONVERT_CLIP: u16 = 2023;
pub const CMD_TRAY_FLOATING_BAR: u16 = 2024;
pub const CMD_TRAY_CHEAT_SHEET: u16 = 2025;
pub const CMD_TRAY_PALETTE: u16 = 2026;
pub const CMD_TRAY_RETRO_FIX: u16 = 2027;
pub const CMD_TRAY_CAPS_FIX: u16 = 2028;
pub const CMD_TRAY_ORB_SIZE: u16 = 2029;
pub const CMD_TRAY_OPEN_MAIN: u16 = 2030;
pub const CMD_TRAY_ORB_OPACITY: u16 = 2031;
pub const CMD_TRAY_EXIT: u16 = 2099;

static ICON_VN: AtomicIsize = AtomicIsize::new(0);
static ICON_EN: AtomicIsize = AtomicIsize::new(0);

fn ensure_tray_icons(hwnd: HWND) -> (HICON, HICON) {
    let mut vn = ICON_VN.load(Ordering::SeqCst);
    let mut en = ICON_EN.load(Ordering::SeqCst);
    if vn == 0 || en == 0 {
        let dpi = get_window_dpi(hwnd);
        let size = scale_by_dpi(20, dpi).clamp(16, 64);
        if vn == 0 {
            vn = create_runtime_badge_icon(size, true);
            ICON_VN.store(vn, Ordering::SeqCst);
        }
        if en == 0 {
            en = create_runtime_badge_icon(size, false);
            ICON_EN.store(en, Ordering::SeqCst);
        }
    }
    (vn, en)
}

pub fn get_mode_icon(hwnd: HWND, vietnamese_enabled: bool) -> HICON {
    let (vn, en) = ensure_tray_icons(hwnd);
    if vietnamese_enabled {
        vn
    } else {
        en
    }
}

fn fill_nid(hwnd: HWND, config: &AppConfig) -> NOTIFYICONDATAW {
    // SAFETY: `NOTIFYICONDATAW` is a plain C struct safely zero-initialized before setting `cb_size`.
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.h_wnd = hwnd;
    nid.u_id = TRAY_ICON_ID;
    nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.u_callback_message = WM_APP_TRAY;
    nid.h_icon = get_mode_icon(hwnd, config.vietnamese_enabled);

    let mode_text = if config.vietnamese_enabled {
        format!(
            "Vietnamese for Window v2.0 — Tiếng Việt ({}, {})",
            config.input_method.label(),
            config.charset.short_label()
        )
    } else {
        "Vietnamese for Window v2.0 — Chế độ Tiếng Anh (E)".to_string()
    };

    for (idx, unit) in mode_text.encode_utf16().take(127).enumerate() {
        nid.sz_tip[idx] = unit;
    }
    nid
}

pub fn add_tray_icon(hwnd: HWND, config: &AppConfig) {
    let nid = fill_nid(hwnd, config);
    // SAFETY: `nid` has valid `cb_size` and valid tray owner `hwnd`.
    unsafe {
        Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

pub fn update_tray_icon(hwnd: HWND, config: &AppConfig) {
    let nid = fill_nid(hwnd, config);
    // SAFETY: `nid` has valid `cb_size` and valid tray owner `hwnd`.
    unsafe {
        Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

pub fn remove_tray_icon(hwnd: HWND) {
    // SAFETY: `NOTIFYICONDATAW` is zero-initialized with valid `cb_size` and icon handles are destroyed once.
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.h_wnd = hwnd;
    nid.u_id = TRAY_ICON_ID;
    // SAFETY: Removes tray notification icon for `hwnd` before destroying cached icon handles.
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }

    let vn = ICON_VN.swap(0, Ordering::SeqCst);
    if vn != 0 {
        // SAFETY: `vn` was swapped out atomically so `DestroyIcon` runs at most once.
        unsafe {
            DestroyIcon(vn);
        }
    }
    let en = ICON_EN.swap(0, Ordering::SeqCst);
    if en != 0 {
        // SAFETY: `en` was swapped out atomically so `DestroyIcon` runs at most once.
        unsafe {
            DestroyIcon(en);
        }
    }
}

fn append_menu_item(menu: isize, id: u16, checked: bool, label: &str) {
    let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
    let wide = to_wide_null(label);
    // SAFETY: `menu` is an open popup menu handle and `wide` is null-terminated UTF-16.
    unsafe {
        AppendMenuW(menu, flags, id as usize, wide.as_ptr());
    }
}

pub fn show_tray_context_menu(hwnd: HWND, config: &AppConfig) -> u16 {
    // SAFETY: Creates and tracks a synchronous Win32 popup menu owned by `hwnd` and destroys it before returning.
    unsafe {
        let menu = CreatePopupMenu();
        if menu == 0 {
            return 0;
        }

        let toggle_label = if config.vietnamese_enabled {
            "Đang bật Tiếng Việt [V]  (Bấm để chuyển sang E)"
        } else {
            "Đang ở Tiếng Anh [E]  (Bấm để bật Tiếng Việt)"
        };
        append_menu_item(
            menu,
            CMD_TRAY_TOGGLE_VE,
            config.vietnamese_enabled,
            toggle_label,
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());

        append_menu_item(
            menu,
            CMD_TRAY_TELEX,
            config.input_method == InputMethod::Telex,
            "Kiểu gõ: Telex",
        );
        append_menu_item(
            menu,
            CMD_TRAY_VNI,
            config.input_method == InputMethod::Vni,
            "Kiểu gõ: VNI",
        );
        append_menu_item(
            menu,
            CMD_TRAY_VIQR,
            config.input_method == InputMethod::Viqr,
            "Kiểu gõ: VIQR",
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());

        append_menu_item(
            menu,
            CMD_TRAY_UNICODE,
            config.charset == OutputCharset::Unicode,
            "Bảng mã: Unicode (Chuẩn)",
        );
        append_menu_item(
            menu,
            CMD_TRAY_COMPOUND,
            config.charset == OutputCharset::UnicodeCompound,
            "Bảng mã: Unicode Tổ hợp",
        );
        append_menu_item(
            menu,
            CMD_TRAY_VNI_WIN,
            config.charset == OutputCharset::VniWindows,
            "Bảng mã: VNI Windows",
        );
        append_menu_item(
            menu,
            CMD_TRAY_TCVN3,
            config.charset == OutputCharset::Tcvn3,
            "Bảng mã: TCVN3 (ABC)",
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());

        append_menu_item(
            menu,
            CMD_TRAY_PALETTE,
            false,
            "Hộp công cụ Spotlight (Ctrl+Alt+Space)",
        );
        append_menu_item(
            menu,
            CMD_TRAY_RETRO_FIX,
            false,
            "Cứu chữ quên bật Tiếng Việt (Ctrl+Shift+R)",
        );
        append_menu_item(
            menu,
            CMD_TRAY_CAPS_FIX,
            false,
            "Sửa lỗi bật nhầm CapsLock (Ctrl+Shift+K)",
        );
        append_menu_item(
            menu,
            CMD_TRAY_OSK,
            false,
            "Bàn phím ảo Tiếng Việt 1 chạm (Ctrl+Shift+F7)",
        );
        append_menu_item(
            menu,
            CMD_TRAY_ACCENT_POPUP,
            config.show_accent_popup,
            "Bảng chọn dấu nhanh bằng chuột",
        );
        append_menu_item(menu, CMD_TRAY_VOICE, false, "Nói ra chữ Tiếng Việt (Win+H)");
        append_menu_item(
            menu,
            CMD_TRAY_CONVERT_CLIP,
            false,
            "Chuyển mã Clipboard nhanh (Ctrl+Shift+F6)",
        );
        append_menu_item(
            menu,
            CMD_TRAY_FLOATING_BAR,
            config.show_floating_bar,
            "Hiện Bong bóng tròn nổi (V / E)",
        );
        append_menu_item(
            menu,
            CMD_TRAY_ORB_SIZE,
            false,
            &format!("Cỡ bong bóng tròn: {}", config.orb_size.label()),
        );
        append_menu_item(
            menu,
            CMD_TRAY_ORB_OPACITY,
            false,
            &format!(
                "Độ mờ bong bóng khi nghỉ: {}",
                config.orb_idle_opacity.label()
            ),
        );
        append_menu_item(
            menu,
            CMD_TRAY_CHEAT_SHEET,
            false,
            "Bảng hướng dẫn gõ Tiếng Việt",
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());

        append_menu_item(
            menu,
            CMD_TRAY_OPEN_MAIN,
            false,
            "Mở Bảng điều khiển chính (Ctrl+Shift+F5)",
        );
        append_menu_item(menu, CMD_TRAY_EXIT, false, "Thoát Vietnamese for Window");

        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_RETURNCMD,
            pt.x,
            pt.y,
            0,
            hwnd,
            std::ptr::null(),
        ) as u16;
        PostMessageW(hwnd, 0, 0, 0);
        DestroyMenu(menu);
        cmd
    }
}
