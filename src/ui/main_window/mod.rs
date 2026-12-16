mod actions;
mod chrome;
pub mod state;
#[cfg(feature = "auto-clicker")]
pub mod tab_auto_clicker;
pub mod tab_converter;
#[cfg(not(feature = "auto-clicker"))]
pub mod tab_game;
pub mod tab_general;
pub mod tab_macros;
pub mod tab_system;

use std::sync::atomic::Ordering;

use crate::config::ThemeMode;
use crate::engine::secure_mem::secure_zero_string;
#[cfg(feature = "auto-clicker")]
use crate::platform::auto_clicker::latest_picked_point;
use crate::platform::clipboard::{
    capture_clipboard_update_into_ram, set_clipboard_text_internal, set_internal_clipboard_guard,
};
use crate::platform::compat::{
    add_clipboard_listener, apply_modern_window_chrome_ex, get_window_dpi,
    register_session_notifications, remove_clipboard_listener, scale_by_dpi,
    unregister_session_notifications,
};
use crate::platform::hardware::{
    probe_system_hardware, trim_process_working_set, PerformanceProfile,
};
use crate::platform::hook::{reinstall_global_hooks, set_controller_hwnd, with_state};
use crate::platform::raii::{ClipboardLock, OwnedGdiObj};
use crate::platform::{
    get_x_lparam, get_y_lparam, loword, to_wide_null, CreateWindowExW, DefWindowProcW,
    EmptyClipboard, GetModuleHandleW, InvalidateRect, KillTimer, LoadCursorW, PostQuitMessage,
    RegisterClassExW, RegisterWindowMessageW, SetCursor, SetForegroundWindow, SetTimer, ShowWindow,
    UpdateWindow, CS_HREDRAW, CS_VREDRAW, HWND, IDC_ARROW, IDC_HAND, LPARAM, LRESULT, MINMAXINFO,
    PBT_APMPOWERSTATUSCHANGE, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMECRITICAL, PBT_APMRESUMESUSPEND,
    SC_MINIMIZE, SW_HIDE, SW_RESTORE, SW_SHOW, UINT, VK_ESCAPE, WM_APP_CAPS_FIX,
    WM_APP_CONVERT_CLIPBOARD, WM_APP_FOREGROUND_CHECK, WM_APP_REFRESH_UI, WM_APP_RETRO_FIX,
    WM_APP_SHOW_CARET_BADGE, WM_APP_SHOW_MAIN, WM_APP_TOGGLE_OSK, WM_APP_TOGGLE_PALETTE,
    WM_APP_TOGGLE_VE, WM_APP_TRAY, WM_CLIPBOARDUPDATE, WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE,
    WM_DPICHANGED, WM_ERASEBKGND, WM_GETMINMAXINFO, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WM_POWERBROADCAST, WM_RBUTTONUP,
    WM_SETTINGCHANGE, WM_SIZE, WM_SYSCOMMAND, WM_TIMER, WM_WTSSESSION_CHANGE, WNDCLASSEXW, WPARAM,
    WS_EX_TOOLWINDOW, WS_OVERLAPPEDWINDOW, WS_POPUP, WTS_CONSOLE_CONNECT, WTS_REMOTE_CONNECT,
    WTS_SESSION_UNLOCK,
};
#[cfg(feature = "auto-clicker")]
use crate::platform::{WM_APP_POINT_PICKED, WM_APP_STOP_AUTOCLICK, WM_APP_TOGGLE_AUTOCLICK};
use crate::ui::theme::resolve_palette;
use crate::ui::tray::{add_tray_icon, get_mode_icon, show_tray_context_menu};

use actions::{dispatch_ui_action, handle_foreground_and_watchdog_tick};
use chrome::{current_zones, paint_main_window};
pub use state::MAIN_WINDOW_CLASS;
use state::{
    layout_child_edits, EDIT_FONT, HIDDEN_OWNER_CLASS, HIDDEN_OWNER_HWND, HOVER_ID, MAIN_HWND,
    TIMER_FOREGROUND_SYNC, TIMER_RESTORE_CLIPBOARD, WM_TASKBAR_CREATED,
};

pub fn main_hwnd() -> HWND {
    MAIN_HWND.load(Ordering::SeqCst)
}

pub fn hidden_owner_hwnd() -> HWND {
    HIDDEN_OWNER_HWND.load(Ordering::SeqCst)
}

unsafe fn ensure_hidden_owner(hinst: isize) -> HWND {
    let existing = HIDDEN_OWNER_HWND.load(Ordering::SeqCst);
    if existing != 0 {
        return existing;
    }
    let cls = to_wide_null(HIDDEN_OWNER_CLASS);
    let wc = WNDCLASSEXW {
        cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        lpfn_wnd_proc: Some(DefWindowProcW),
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: hinst,
        h_icon: 0,
        h_cursor: 0,
        hbr_background: 0,
        lpsz_menu_name: std::ptr::null(),
        lpsz_class_name: cls.as_ptr(),
        h_icon_sm: 0,
    };
    RegisterClassExW(&wc);
    let empty = to_wide_null("");
    let owner = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        cls.as_ptr(),
        empty.as_ptr(),
        WS_POPUP,
        0,
        0,
        0,
        0,
        0,
        0,
        hinst,
        std::ptr::null(),
    );
    if owner != 0 {
        HIDDEN_OWNER_HWND.store(owner, Ordering::SeqCst);
    }
    owner
}

pub fn create_main_window(show_immediately: bool) -> HWND {
    // SAFETY: Registers main window class and hidden owner window on the UI thread and returns the created `HWND`.
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let owner = ensure_hidden_owner(hinst);
        let cls = to_wide_null(MAIN_WINDOW_CLASS);
        let vn_on = with_state(|st| st.config.vietnamese_enabled).unwrap_or(true);
        let icon = get_mode_icon(0, vn_on);

        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: Some(main_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: icon,
            h_cursor: LoadCursorW(0, IDC_ARROW),
            hbr_background: 0,
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: cls.as_ptr(),
            h_icon_sm: icon,
        };
        RegisterClassExW(&wc);

        let tb_msg_name = to_wide_null("TaskbarCreated");
        WM_TASKBAR_CREATED.store(
            RegisterWindowMessageW(tb_msg_name.as_ptr()),
            Ordering::SeqCst,
        );

        let dpi = get_window_dpi(0);
        let (elder, theme_mode, profile) = with_state(|st| {
            (
                st.config.elder_large_ui,
                st.config.theme_mode,
                st.effective_performance_profile(),
            )
        })
        .unwrap_or((false, ThemeMode::Auto, PerformanceProfile::Balanced));
        let w = scale_by_dpi(if elder { 1020 } else { 940 }, dpi);
        let h = scale_by_dpi(if elder { 730 } else { 680 }, dpi);

        let title = to_wide_null("Vietnamese for Window v2.1");
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            90,
            50,
            w,
            h,
            owner,
            0,
            hinst,
            std::ptr::null(),
        );

        if hwnd != 0 {
            MAIN_HWND.store(hwnd, Ordering::SeqCst);
            set_controller_hwnd(hwnd);
            state::create_child_edits(hwnd, hinst, dpi);
            let _ = add_clipboard_listener(hwnd);
            let _ = register_session_notifications(hwnd);
            let pal = resolve_palette(theme_mode);
            apply_modern_window_chrome_ex(
                hwnd,
                pal.is_dark,
                false,
                profile.allows_rounded_corners(),
            );
            SetTimer(hwnd, TIMER_FOREGROUND_SYNC, 400, std::ptr::null());
            layout_child_edits(hwnd);

            if show_immediately {
                ShowWindow(hwnd, SW_SHOW);
                UpdateWindow(hwnd);
            }
        }
        hwnd
    }
}

pub(super) fn hide_main_window_and_trim(hwnd: HWND) {
    // SAFETY: `hwnd` is our owned main control window.
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
    }
    trim_process_working_set();
}

pub fn show_and_focus_main_window() {
    let hwnd = main_hwnd();
    if hwnd == 0 {
        return;
    }
    sync_main_window();
    // SAFETY: `hwnd` is our main window handle.
    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
    }
}

pub fn sync_main_window() {
    let hwnd = main_hwnd();
    if hwnd == 0 {
        return;
    }
    let (theme_mode, profile) =
        with_state(|st| (st.config.theme_mode, st.effective_performance_profile()))
            .unwrap_or((ThemeMode::Auto, PerformanceProfile::Balanced));
    let pal = resolve_palette(theme_mode);
    apply_modern_window_chrome_ex(hwnd, pal.is_dark, false, profile.allows_rounded_corners());
    layout_child_edits(hwnd);
    // SAFETY: Requests repaint of client area without erasing background.
    unsafe {
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
}

unsafe extern "system" fn main_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    let tb_msg = WM_TASKBAR_CREATED.load(Ordering::Relaxed);
    if tb_msg != 0 && msg == tb_msg {
        if let Some(cfg) = with_state(|st| st.config.clone()) {
            add_tray_icon(hwnd, &cfg);
        }
        return 0;
    }

    match msg {
        WM_ERASEBKGND => 1,
        WM_GETMINMAXINFO => {
            if l_param != 0 {
                let dpi = get_window_dpi(hwnd);
                let mmi = &mut *(l_param as *mut MINMAXINFO);
                mmi.pt_min_track_size.x = scale_by_dpi(840, dpi);
                mmi.pt_min_track_size.y = scale_by_dpi(600, dpi);
            }
            0
        }
        WM_SIZE | WM_DPICHANGED => {
            layout_child_edits(hwnd);
            InvalidateRect(hwnd, std::ptr::null(), 0);
            0
        }
        WM_DISPLAYCHANGE => {
            let fresh_hw = probe_system_hardware();
            let _ = with_state(|st| st.hardware = fresh_hw);
            crate::ui::refresh_all_windows();
            0
        }
        WM_SETTINGCHANGE => {
            crate::ui::refresh_all_windows();
            0
        }
        WM_CLIPBOARDUPDATE => {
            let captured =
                with_state(|st| capture_clipboard_update_into_ram(hwnd, &mut st.clipboard_history))
                    .unwrap_or(false);
            if captured {
                crate::ui::palette::sync_spotlight_palette();
            }
            0
        }
        WM_POWERBROADCAST => {
            if w_param == PBT_APMPOWERSTATUSCHANGE {
                let fresh_hw = probe_system_hardware();
                let _ = with_state(|st| st.hardware = fresh_hw);
                crate::ui::refresh_all_windows();
            } else if matches!(
                w_param,
                PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND | PBT_APMRESUMECRITICAL
            ) {
                let fresh_hw = probe_system_hardware();
                let _ = with_state(|st| st.hardware = fresh_hw);
                let _ = reinstall_global_hooks();
                crate::ui::refresh_all_windows();
            }
            1
        }
        WM_WTSSESSION_CHANGE => {
            if matches!(
                w_param,
                WTS_SESSION_UNLOCK | WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT
            ) {
                let _ = reinstall_global_hooks();
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_SYSCOMMAND => {
            if (w_param & 0xFFF0) == SC_MINIMIZE {
                hide_main_window_and_trim(hwnd);
                return 0;
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }
        WM_KEYDOWN => {
            if (w_param as u32) == VK_ESCAPE {
                hide_main_window_and_trim(hwnd);
                return 0;
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }
        WM_TIMER => {
            if w_param == TIMER_FOREGROUND_SYNC {
                handle_foreground_and_watchdog_tick();
            } else if w_param == TIMER_RESTORE_CLIPBOARD {
                KillTimer(hwnd, TIMER_RESTORE_CLIPBOARD);
                let saved = with_state(|st| st.pending_clipboard_restore.take()).flatten();
                if let Some(mut prev_text) = saved {
                    let _ = set_clipboard_text_internal(hwnd, &prev_text);
                    secure_zero_string(&mut prev_text);
                } else if let Some(_clip) = ClipboardLock::open(hwnd) {
                    EmptyClipboard();
                }
                set_internal_clipboard_guard(false);
            }
            0
        }
        WM_MOUSEMOVE => {
            let x = get_x_lparam(l_param);
            let y = get_y_lparam(l_param);
            let zones = current_zones(hwnd);
            let hit = zones
                .iter()
                .position(|z| z.rect.contains(x, y))
                .map(|i| i as i32)
                .unwrap_or(-1);
            SetCursor(LoadCursorW(0, if hit >= 0 { IDC_HAND } else { IDC_ARROW }));
            if HOVER_ID.swap(hit, Ordering::SeqCst) != hit {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let x = get_x_lparam(l_param);
            let y = get_y_lparam(l_param);
            let zones = current_zones(hwnd);
            if let Some(zone) = zones.into_iter().find(|z| z.rect.contains(x, y)) {
                dispatch_ui_action(hwnd, zone.action);
            }
            0
        }
        WM_APP_TRAY => {
            let event = loword(l_param as usize) as u32;
            match event {
                WM_LBUTTONUP => crate::ui::action_toggle_vietnamese(),
                WM_LBUTTONDBLCLK => show_and_focus_main_window(),
                WM_MBUTTONUP => crate::ui::action_toggle_floating_bar(),
                WM_RBUTTONUP => {
                    if let Some(cfg) = with_state(|st| st.config.clone()) {
                        let cmd = show_tray_context_menu(hwnd, &cfg);
                        crate::ui::action_handle_tray_cmd(hwnd, cmd);
                    }
                }
                _ => {}
            }
            0
        }
        WM_APP_TOGGLE_VE => {
            crate::ui::action_toggle_vietnamese();
            0
        }
        WM_APP_SHOW_MAIN => {
            show_and_focus_main_window();
            0
        }
        WM_APP_FOREGROUND_CHECK => {
            handle_foreground_and_watchdog_tick();
            0
        }
        WM_APP_CONVERT_CLIPBOARD => {
            crate::ui::action_convert_clipboard(false);
            0
        }
        WM_APP_TOGGLE_OSK => {
            crate::ui::action_toggle_osk();
            0
        }
        WM_APP_TOGGLE_PALETTE => {
            crate::ui::action_toggle_palette();
            0
        }
        WM_APP_RETRO_FIX => {
            crate::ui::action_retro_fix_selection(false);
            0
        }
        WM_APP_CAPS_FIX => {
            crate::ui::action_retro_fix_selection(true);
            0
        }
        WM_APP_SHOW_CARET_BADGE => {
            crate::ui::floating_bar::flash_orb_on_mode_change();
            crate::ui::caret_indicator::trigger_caret_indicator();
            0
        }
        #[cfg(feature = "auto-clicker")]
        WM_APP_TOGGLE_AUTOCLICK => {
            crate::ui::action_toggle_auto_clicker();
            0
        }
        #[cfg(feature = "auto-clicker")]
        WM_APP_STOP_AUTOCLICK => {
            crate::ui::action_stop_auto_clicker();
            0
        }
        #[cfg(feature = "auto-clicker")]
        WM_APP_POINT_PICKED => {
            let (px, py) = latest_picked_point();
            let _ = with_state(|st| {
                st.config.clicker_x = px;
                st.config.clicker_y = py;
                st.config.clicker_fixed_location = true;
                st.status_banner = format!("Đã lưu tọa độ Auto Clicker mới: ({}, {}).", px, py);
                let _ = st.config.save_runtime();
            });
            show_and_focus_main_window();
            0
        }
        WM_APP_REFRESH_UI => {
            crate::ui::refresh_all_windows();
            0
        }
        WM_CLOSE => {
            hide_main_window_and_trim(hwnd);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_FOREGROUND_SYNC);
            KillTimer(hwnd, TIMER_RESTORE_CLIPBOARD);
            remove_clipboard_listener(hwnd);
            unregister_session_notifications(hwnd);
            #[cfg(feature = "auto-clicker")]
            crate::platform::auto_clicker::shutdown_auto_clicker();
            let _edit_font_drop = OwnedGdiObj::new(EDIT_FONT.swap(0, Ordering::SeqCst));
            PostQuitMessage(0);
            0
        }
        WM_PAINT => {
            paint_main_window(hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}
