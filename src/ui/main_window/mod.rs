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

use crate::config::{AppConfig, ThemeMode};
use crate::engine::secure_mem::secure_zero_string;
#[cfg(feature = "auto-clicker")]
use crate::platform::auto_clicker::{clamp_safe_interval_ms, latest_picked_point};
use crate::platform::autostart::set_autostart_enabled;
use crate::platform::clipboard::{
    capture_clipboard_update_into_ram, set_clipboard_text_internal, set_internal_clipboard_guard,
};
use crate::platform::compat::{
    add_clipboard_listener, apply_modern_window_chrome_ex, get_window_dpi,
    register_session_notifications, remove_clipboard_listener, scale_by_dpi,
    unregister_session_notifications,
};
use crate::platform::fullscreen::{
    detect_foreground_protected_game, evaluate_game_mode_directive,
    is_fullscreen_game_or_presentation, GameHookDirective,
};
use crate::platform::hardware::{
    probe_system_hardware, trim_process_working_set, PerformanceProfile,
};
use crate::platform::hook::{
    are_hooks_installed, is_hook_suspended_for_game, reinstall_global_hooks,
    resume_keyboard_hook_from_game, set_controller_hwnd, suspend_keyboard_hook_for_game,
    sync_fast_hook_flags, with_state,
};
use crate::platform::raii::{ClipboardLock, OwnedGdiObj};
use crate::platform::{
    get_x_lparam, get_y_lparam, loword, to_wide_null, CreateWindowExW, DefWindowProcW,
    DestroyWindow, EmptyClipboard, GetClientRect, GetModuleHandleW, InvalidateRect, KillTimer,
    LoadCursorW, PostQuitMessage, RegisterClassExW, RegisterWindowMessageW, SetCursor,
    SetForegroundWindow, SetTimer, ShowWindow, UpdateWindow, CS_HREDRAW, CS_VREDRAW, DT_LEFT,
    DT_SINGLELINE, DT_VCENTER, HWND, IDC_ARROW, IDC_HAND, LPARAM, LRESULT, MINMAXINFO,
    PBT_APMPOWERSTATUSCHANGE, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMECRITICAL, PBT_APMRESUMESUSPEND,
    RECT, SC_MINIMIZE, SW_HIDE, SW_RESTORE, SW_SHOW, UINT, VK_ESCAPE, WM_APP_CAPS_FIX,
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
use crate::ui::theme::{
    create_font, draw_pill_button, draw_round_box, draw_text_box, fill_solid_rect,
    paint_double_buffered, resolve_palette,
};
use crate::ui::tray::{add_tray_icon, get_mode_icon, show_tray_context_menu, update_tray_icon};

#[cfg(not(feature = "auto-clicker"))]
use state::EDIT_GAME_EXE_HWND;
pub use state::MAIN_WINDOW_CLASS;
use state::{
    clear_edit_text, create_child_edits, layout_child_edits, read_edit_text, HitZone,
    PaintSnapshot, UiAction, ACTIVE_TAB, EDIT_EXPANSION_HWND, EDIT_FONT, EDIT_SANDBOX_HWND,
    EDIT_TRIGGER_HWND, HIDDEN_OWNER_CLASS, HIDDEN_OWNER_HWND, HOVER_ID, LAST_DISPLAYED_WPM,
    MAIN_HWND, TIMER_FOREGROUND_SYNC, TIMER_RESTORE_CLIPBOARD, WM_TASKBAR_CREATED,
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

        let title = to_wide_null("Vietnamese for Window v2.0");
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
            create_child_edits(hwnd, hinst, dpi);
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

fn hide_main_window_and_trim(hwnd: HWND) {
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

fn build_hit_zones(
    rc: RECT,
    dpi: u32,
    tab: i32,
    macro_count: usize,
    exclusion_count: usize,
) -> Vec<HitZone> {
    let mut zones = Vec::with_capacity(56);
    let sidebar_w = scale_by_dpi(225, dpi);
    let s_pad = scale_by_dpi(12, dpi);

    zones.push(HitZone {
        rect: RECT::new(
            s_pad,
            scale_by_dpi(72, dpi),
            sidebar_w - s_pad,
            scale_by_dpi(114, dpi),
        ),
        action: UiAction::ToggleVietnamese,
    });

    let nav_start = scale_by_dpi(132, dpi);
    let nav_h = scale_by_dpi(38, dpi);
    let nav_gap = scale_by_dpi(6, dpi);
    for idx in 0..5 {
        let top = nav_start + idx * (nav_h + nav_gap);
        zones.push(HitZone {
            rect: RECT::new(s_pad, top, sidebar_w - s_pad, top + nav_h),
            action: UiAction::SelectTab(idx),
        });
    }

    let bot_h = scale_by_dpi(34, dpi);
    let quit_rc = RECT::new(
        s_pad,
        rc.bottom - s_pad - bot_h,
        sidebar_w - s_pad,
        rc.bottom - s_pad,
    );
    let hide_rc = RECT::new(
        s_pad,
        quit_rc.top - scale_by_dpi(8, dpi) - bot_h,
        sidebar_w - s_pad,
        quit_rc.top - scale_by_dpi(8, dpi),
    );
    zones.push(HitZone {
        rect: hide_rc,
        action: UiAction::HideToTray,
    });
    zones.push(HitZone {
        rect: quit_rc,
        action: UiAction::QuitApplication,
    });

    let pad = scale_by_dpi(18, dpi);
    let c_left = sidebar_w + pad;
    let c_right = (rc.right - pad).max(c_left + 320);
    let c_width = c_right - c_left;

    match tab {
        0 => {
            tab_general::push_hit_zones_general(&mut zones, rc, c_left, c_right, c_width, pad, dpi)
        }
        1 => tab_macros::push_hit_zones_macros(
            &mut zones,
            rc,
            c_left,
            c_right,
            pad,
            dpi,
            macro_count,
        ),
        2 => {
            tab_converter::push_hit_zones_converter(&mut zones, c_left, c_right, c_width, pad, dpi)
        }
        #[cfg(feature = "auto-clicker")]
        3 => tab_auto_clicker::push_hit_zones_auto_clicker(
            &mut zones, c_left, c_right, c_width, pad, dpi,
        ),
        #[cfg(not(feature = "auto-clicker"))]
        3 => tab_game::push_hit_zones_game(
            &mut zones,
            rc,
            c_left,
            c_right,
            pad,
            dpi,
            exclusion_count,
        ),
        _ => tab_system::push_hit_zones_system(&mut zones, rc, c_left, c_right, c_width, pad, dpi),
    }

    let _ = exclusion_count;
    zones
}

fn current_zones(hwnd: HWND) -> Vec<HitZone> {
    let mut rc = RECT::default();
    // SAFETY: Queries client bounds of valid `hwnd`.
    unsafe {
        GetClientRect(hwnd, &mut rc);
    }
    let dpi = get_window_dpi(hwnd);
    let tab = ACTIVE_TAB.load(Ordering::SeqCst);
    let (macro_count, exclusion_count) =
        with_state(|st| (st.config.macros.len(), st.config.game_exclusions.len()))
            .unwrap_or((0, 0));
    build_hit_zones(rc, dpi, tab, macro_count, exclusion_count)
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

fn handle_foreground_and_watchdog_tick() {
    let Some((own_pid, exclusions, suspend_in_games)) = with_state(|st| {
        (
            st.own_pid,
            st.config.game_exclusions.clone(),
            st.config.suspend_hook_in_games,
        )
    }) else {
        return;
    };

    let is_fs = is_fullscreen_game_or_presentation(own_pid);
    let is_game_proc = detect_foreground_protected_game(own_pid, &exclusions);
    let directive = evaluate_game_mode_directive(is_fs, is_game_proc, suspend_in_games);
    let effective_game_active = is_fs || is_game_proc;

    let mut hook_transitioned = false;
    if directive == GameHookDirective::SuspendForGame && !is_hook_suspended_for_game() {
        suspend_keyboard_hook_for_game();
        hook_transitioned = true;
    } else if directive == GameHookDirective::KeepActive && is_hook_suspended_for_game() {
        let _ = resume_keyboard_hook_from_game();
        hook_transitioned = true;
    }

    if !are_hooks_installed() {
        let _ = reinstall_global_hooks();
    }

    let (need_refresh, entered_fs, show_caret, current_wpm) = with_state(|st| {
        let mut refresh = hook_transitioned;
        let mut caret = false;
        let mut just_entered_fs = false;

        if effective_game_active != st.fullscreen_active || is_game_proc != st.protected_game_active
        {
            st.fullscreen_active = effective_game_active;
            st.protected_game_active = is_game_proc;
            refresh = true;
            if effective_game_active {
                just_entered_fs = true;
                if st.config.auto_english_in_fullscreen && st.config.vietnamese_enabled {
                    st.pre_fullscreen_vn = Some(true);
                    st.config.vietnamese_enabled = false;
                    st.engine.reset();
                }
            } else if let Some(prev) = st.pre_fullscreen_vn.take() {
                st.config.vietnamese_enabled = prev;
                st.engine.reset();
            }
        }

        if let Some(exe) = st.foreground.poll_foreground_change(st.own_pid) {
            st.engine.reset();
            if st.config.smart_per_app_memory && !st.fullscreen_active {
                if let Some(saved) = st.config.get_app_mode(&exe) {
                    if st.config.vietnamese_enabled != saved {
                        st.config.vietnamese_enabled = saved;
                        refresh = true;
                        caret = true;
                    }
                }
            }
        }

        sync_fast_hook_flags(
            st.config.vietnamese_enabled,
            st.config.macro_in_english_mode,
        );

        (
            refresh,
            just_entered_fs,
            caret,
            st.engine.stats.current_wpm(),
        )
    })
    .unwrap_or((false, false, false, 0));

    if entered_fs || is_hook_suspended_for_game() {
        crate::ui::caret_indicator::hide_caret_indicator();
    }
    if need_refresh {
        crate::ui::refresh_all_windows();
    }
    if show_caret && !is_hook_suspended_for_game() {
        crate::ui::floating_bar::flash_orb_on_mode_change();
        crate::ui::caret_indicator::trigger_caret_indicator();
    }
    if LAST_DISPLAYED_WPM.swap(current_wpm, Ordering::Relaxed) != current_wpm {
        let m_hwnd = main_hwnd();
        if m_hwnd != 0 && ACTIVE_TAB.load(Ordering::SeqCst) == 0 {
            // SAFETY: Triggers redraw for WPM badge in Overview tab.
            unsafe {
                InvalidateRect(m_hwnd, std::ptr::null(), 0);
            }
        }
    }
}

fn dispatch_ui_action(hwnd: HWND, action: UiAction) {
    match action {
        UiAction::SelectTab(idx) => {
            ACTIVE_TAB.store(idx, Ordering::SeqCst);
            layout_child_edits(hwnd);
            // SAFETY: Repaints window for newly selected tab.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::ToggleVietnamese => crate::ui::action_toggle_vietnamese(),
        UiAction::SetMethod(m) => crate::ui::action_set_input_method(m),
        UiAction::SetCharset(c) => crate::ui::action_set_charset(c),
        UiAction::CycleShortcut => {
            let _ = with_state(|st| {
                st.config.toggle_shortcut = st.config.toggle_shortcut.next();
                let _ = st.config.save_runtime();
            });
            crate::ui::refresh_all_windows();
        }
        UiAction::CycleTheme => {
            let _ = with_state(|st| {
                st.config.theme_mode = st.config.theme_mode.next();
                let _ = st.config.save_runtime();
            });
            crate::ui::refresh_all_windows();
        }
        UiAction::ClearSandbox => {
            clear_edit_text(EDIT_SANDBOX_HWND.load(Ordering::SeqCst));
            let _ = with_state(|st| st.engine.reset());
        }
        UiAction::ToggleFreeTone => toggle_bool_setting(|c| &mut c.free_tone_marking),
        UiAction::ToggleModernOrtho => toggle_bool_setting(|c| &mut c.modern_orthography),
        UiAction::ToggleAutoRestoreEnglish => toggle_bool_setting(|c| &mut c.auto_restore_english),
        UiAction::ToggleWShortcut => toggle_bool_setting(|c| &mut c.w_as_u_horn_shortcut),
        UiAction::ToggleSmartPerApp => toggle_bool_setting(|c| &mut c.smart_per_app_memory),
        UiAction::ToggleCaretIndicator => toggle_bool_setting(|c| &mut c.show_caret_indicator),
        UiAction::ToggleFloatingOrb => crate::ui::action_toggle_floating_bar(),
        UiAction::ToggleElderLargeUi => toggle_bool_setting(|c| &mut c.elder_large_ui),
        UiAction::ToggleMacroEnabled => toggle_bool_setting(|c| &mut c.macro_enabled),
        UiAction::ToggleMacroInEnglish => toggle_bool_setting(|c| &mut c.macro_in_english_mode),
        UiAction::AddMacroFromInputs => {
            let trig = read_edit_text(EDIT_TRIGGER_HWND.load(Ordering::SeqCst));
            let exp = read_edit_text(EDIT_EXPANSION_HWND.load(Ordering::SeqCst));
            let added = with_state(|st| {
                if st.config.upsert_macro(&trig, &exp) {
                    let _ = st.config.save_runtime();
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
            if added {
                clear_edit_text(EDIT_TRIGGER_HWND.load(Ordering::SeqCst));
                clear_edit_text(EDIT_EXPANSION_HWND.load(Ordering::SeqCst));
                // SAFETY: Repaints macro list.
                unsafe {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
        }
        UiAction::ToggleMacroItem(idx) => {
            let _ = with_state(|st| {
                if st.config.toggle_macro(idx) {
                    let _ = st.config.save_runtime();
                }
            });
            // SAFETY: Repaints macro list.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::DeleteMacroItem(idx) => {
            let _ = with_state(|st| {
                if st.config.remove_macro(idx) {
                    let _ = st.config.save_runtime();
                }
            });
            // SAFETY: Repaints macro list.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::CycleConvSource => {
            let _ = with_state(|st| st.conv_source = st.conv_source.next_source());
            // SAFETY: Repaints converter card.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::CycleConvTarget => {
            let _ = with_state(|st| st.conv_target = st.conv_target.next_target());
            // SAFETY: Repaints converter card.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::CycleConvCase => {
            let _ = with_state(|st| st.conv_case = st.conv_case.next());
            // SAFETY: Repaints converter card.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::RunConvertClipboard => crate::ui::action_convert_clipboard(false),
        UiAction::RunQuickStripAccentsClipboard => crate::ui::action_convert_clipboard(true),
        UiAction::OpenSpotlightPalette => crate::ui::action_toggle_palette(),
        UiAction::RunRetroFixHint => {
            let _ = with_state(|st| {
                st.status_banner =
                    "Mẹo: Bôi đen chữ gõ nhầm (VD: tooi yeeu vieetj nam) rồi bấm Ctrl+Shift+R để cứu chữ tức thì!"
                        .to_string();
            });
            // SAFETY: Updates hint banner.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::RunCapsFixHint => {
            let _ = with_state(|st| {
                st.status_banner =
                    "Mẹo: Bôi đen đoạn bị ngược CapsLock (VD: xIN CHÀO) rồi bấm Ctrl+Shift+K để chuẩn hóa ngay!"
                        .to_string();
            });
            // SAFETY: Updates hint banner.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::ToggleClickerHotkeyEnabled => {
            toggle_bool_setting(|c| &mut c.clicker_hotkey_enabled)
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::CycleClickerHotkey => {
            let _ = with_state(|st| {
                st.config.cycle_clicker_hotkey();
                let _ = st.config.save_runtime();
            });
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::CycleClickerButton => {
            let _ = with_state(|st| {
                st.config.clicker_button = st.config.clicker_button.next();
                let _ = st.config.save_runtime();
            });
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::ToggleClickerDouble => toggle_bool_setting(|c| &mut c.clicker_double),
        #[cfg(feature = "auto-clicker")]
        UiAction::AdjustClickerInterval(delta) => {
            let _ = with_state(|st| {
                let current = st.config.clicker_interval_ms as i64;
                let next = (current + delta).max(10) as u64;
                st.config.clicker_interval_ms = clamp_safe_interval_ms(next);
                let _ = st.config.save_runtime();
            });
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::SetClickerInterval(ms) => {
            let _ = with_state(|st| {
                st.config.clicker_interval_ms = clamp_safe_interval_ms(ms);
                let _ = st.config.save_runtime();
            });
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::CycleClickerRepeat => {
            let _ = with_state(|st| {
                st.config.clicker_repeat_count = match st.config.clicker_repeat_count {
                    0 => 10,
                    10 => 50,
                    50 => 100,
                    100 => 500,
                    _ => 0,
                };
                let _ = st.config.save_runtime();
            });
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::ToggleClickerFixedLocation => {
            toggle_bool_setting(|c| &mut c.clicker_fixed_location)
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::PickClickerPoint => crate::ui::action_arm_clicker_point_picker(),
        #[cfg(feature = "auto-clicker")]
        UiAction::ToggleAutoClickerNow => crate::ui::action_toggle_auto_clicker(),
        UiAction::ToggleFullscreenAutoEnglish => {
            toggle_bool_setting(|c| &mut c.auto_english_in_fullscreen)
        }
        UiAction::ToggleSuspendHookInGames => toggle_bool_setting(|c| &mut c.suspend_hook_in_games),
        #[cfg(not(feature = "auto-clicker"))]
        UiAction::AddGameExclusionFromInput => {
            let exe = read_edit_text(EDIT_GAME_EXE_HWND.load(Ordering::SeqCst));
            let added = with_state(|st| {
                if st.config.add_game_exclusion(&exe) {
                    st.status_banner = format!("Đã thêm ngoại lệ Game: {}.", exe.trim());
                    let _ = st.config.save_runtime();
                    true
                } else {
                    st.status_banner =
                        "Tên tệp .exe không hợp lệ hoặc đã có trong danh sách ngoại lệ."
                            .to_string();
                    false
                }
            })
            .unwrap_or(false);
            if added {
                clear_edit_text(EDIT_GAME_EXE_HWND.load(Ordering::SeqCst));
            }
            // SAFETY: Repaints Game tab list & status banner.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(not(feature = "auto-clicker"))]
        UiAction::DeleteGameExclusion(idx) => {
            let _ = with_state(|st| {
                if st.config.remove_game_exclusion(idx) {
                    let _ = st.config.save_runtime();
                }
            });
            // SAFETY: Repaints Game tab exclusion list.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::SetPerformancePref(pref) => crate::ui::action_set_performance_pref(pref),
        UiAction::SetOrbSize(size) => crate::ui::action_set_orb_size(size),
        UiAction::SetOrbIdleOpacity(opacity) => crate::ui::action_set_orb_idle_opacity(opacity),
        UiAction::ExportJsonProfile => crate::ui::action_export_json_profile(),
        UiAction::ImportJsonProfile => crate::ui::action_import_json_profile(),
        UiAction::ToggleAutostart => {
            let _ = with_state(|st| {
                let target = !st.config.autostart_windows;
                if set_autostart_enabled(target) {
                    st.config.autostart_windows = target;
                    let _ = st.config.save_runtime();
                }
            });
            crate::ui::refresh_all_windows();
        }
        UiAction::OpenOsk => crate::ui::action_toggle_osk(),
        UiAction::OpenAccentPopup => crate::ui::action_toggle_accent_popup(),
        UiAction::TriggerVoice => crate::ui::action_trigger_voice(),
        UiAction::OpenCheatSheet => crate::ui::cheat_sheet::show_cheat_sheet_window(),
        UiAction::HideToTray => hide_main_window_and_trim(hwnd),
        UiAction::QuitApplication => {
            // SAFETY: `hwnd` is our owned main control window.
            unsafe {
                DestroyWindow(hwnd);
            }
        }
    }
}

fn toggle_bool_setting(field_fn: impl FnOnce(&mut AppConfig) -> &mut bool) {
    let _ = with_state(|st| {
        st.engine.reset();
        let field = field_fn(&mut st.config);
        *field = !*field;
        sync_fast_hook_flags(
            st.config.vietnamese_enabled,
            st.config.macro_in_english_mode,
        );
        let _ = st.config.save_runtime();
    });
    crate::ui::refresh_all_windows();
}

fn paint_main_window(hwnd: HWND) {
    let hook_suspended = is_hook_suspended_for_game();
    let Some(snap) = with_state(|st| {
        let active_profile = st.effective_performance_profile();
        let hw_summary = st.hardware.summary_line(st.config.performance_preference);
        PaintSnapshot {
            cfg: st.config.clone(),
            conv_src: st.conv_source,
            conv_dst: st.conv_target,
            conv_case: st.conv_case,
            status_msg: st.status_banner.clone(),
            hw_summary,
            active_profile,
            wpm: st.engine.stats.current_wpm(),
            total_words: st.engine.stats.total_words,
            vn_pct: st.engine.stats.vietnamese_percentage(),
            macros_used: st.engine.stats.macros_expanded,
            retro_fixes: st.engine.stats.retro_fixes,
            fullscreen: st.fullscreen_active,
            protected_game: st.protected_game_active,
            hook_suspended,
            current_fg_exe: st.foreground.last_exe().to_string(),
        }
    }) else {
        return;
    };

    update_tray_icon(hwnd, &snap.cfg);

    let dpi = get_window_dpi(hwnd);
    let tab = ACTIVE_TAB.load(Ordering::SeqCst);
    let pal = resolve_palette(snap.cfg.theme_mode);
    let elder = snap.cfg.elder_large_ui;

    paint_double_buffered(hwnd, |hdc, rc| {
        fill_solid_rect(hdc, rc, pal.window_bg);

        let sidebar_w = scale_by_dpi(225, dpi);
        let s_pad = scale_by_dpi(12, dpi);
        fill_solid_rect(hdc, RECT::new(0, 0, sidebar_w, rc.bottom), pal.sidebar_bg);
        fill_solid_rect(
            hdc,
            RECT::new(sidebar_w - 1, 0, sidebar_w, rc.bottom),
            pal.border,
        );

        let _f_brand = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 18 } else { 16 }, dpi),
            700,
        ));
        let _f_sub = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 13 } else { 12 }, dpi),
            400,
        ));
        let _f_h1 = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 20 } else { 18 }, dpi),
            700,
        ));
        let _f_card_title = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 15 } else { 14 }, dpi),
            700,
        ));
        let _f_body = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 14 } else { 13 }, dpi),
            500,
        ));

        let f_brand = _f_brand.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let f_sub = _f_sub.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let f_h1 = _f_h1.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let f_card_title = _f_card_title.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let f_body = _f_body.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);

        draw_text_box(
            hdc,
            "Vietnamese for Window",
            RECT::new(
                s_pad,
                scale_by_dpi(16, dpi),
                sidebar_w - s_pad,
                scale_by_dpi(42, dpi),
            ),
            f_brand,
            pal.text_primary,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        draw_text_box(
            hdc,
            "v2.0.0 • Flagship Pure Rust",
            RECT::new(
                s_pad,
                scale_by_dpi(42, dpi),
                sidebar_w - s_pad,
                scale_by_dpi(62, dpi),
            ),
            f_sub,
            pal.text_muted,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let status_pill = RECT::new(
            s_pad,
            scale_by_dpi(72, dpi),
            sidebar_w - s_pad,
            scale_by_dpi(114, dpi),
        );
        let (badge_bg, badge_txt) = if snap.cfg.vietnamese_enabled {
            (pal.accent_vn, "V  •  TIẾNG VIỆT")
        } else {
            (pal.accent_en, "E  •  ENGLISH")
        };
        draw_pill_button(
            hdc,
            status_pill,
            badge_txt,
            badge_bg,
            None,
            pal.white,
            scale_by_dpi(10, dpi),
            f_card_title,
        );

        #[cfg(feature = "auto-clicker")]
        let tab3_lbl = "Auto Clicker & Game";
        #[cfg(not(feature = "auto-clicker"))]
        let tab3_lbl = "Chế độ Game";

        let nav_labels = [
            "Bộ gõ & Gõ thử",
            "Gõ tắt Động",
            "Chuyển mã & Cứu chữ",
            tab3_lbl,
            "Hệ thống & Trợ năng",
        ];
        let nav_start = scale_by_dpi(132, dpi);
        let nav_h = scale_by_dpi(38, dpi);
        let nav_gap = scale_by_dpi(6, dpi);
        for (idx, lbl) in nav_labels.iter().enumerate() {
            let top = nav_start + (idx as i32) * (nav_h + nav_gap);
            let item_rc = RECT::new(s_pad, top, sidebar_w - s_pad, top + nav_h);
            let active = tab == idx as i32;
            let fill = if active {
                if snap.cfg.vietnamese_enabled {
                    pal.accent_vn_soft
                } else {
                    pal.accent_en_soft
                }
            } else {
                pal.sidebar_bg
            };
            let fg = if active {
                pal.text_primary
            } else {
                pal.text_secondary
            };
            draw_round_box(
                hdc,
                item_rc,
                scale_by_dpi(8, dpi),
                fill,
                if active { Some(pal.border) } else { None },
            );
            draw_text_box(
                hdc,
                lbl,
                RECT::new(
                    item_rc.left + scale_by_dpi(12, dpi),
                    item_rc.top,
                    item_rc.right - scale_by_dpi(8, dpi),
                    item_rc.bottom,
                ),
                if active { f_card_title } else { f_body },
                fg,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
        }

        let bot_h = scale_by_dpi(34, dpi);
        let quit_rc = RECT::new(
            s_pad,
            rc.bottom - s_pad - bot_h,
            sidebar_w - s_pad,
            rc.bottom - s_pad,
        );
        let hide_rc = RECT::new(
            s_pad,
            quit_rc.top - scale_by_dpi(8, dpi) - bot_h,
            sidebar_w - s_pad,
            quit_rc.top - scale_by_dpi(8, dpi),
        );
        draw_pill_button(
            hdc,
            hide_rc,
            "Ẩn xuống Khay hệ thống",
            pal.card_alt_bg,
            Some(pal.border),
            pal.text_secondary,
            scale_by_dpi(8, dpi),
            f_sub,
        );
        draw_pill_button(
            hdc,
            quit_rc,
            "Thoát hẳn phần mềm",
            pal.card_alt_bg,
            Some(pal.border),
            pal.accent_vn,
            scale_by_dpi(8, dpi),
            f_sub,
        );

        let pad = scale_by_dpi(18, dpi);
        let c_left = sidebar_w + pad;
        let c_right = (rc.right - pad).max(c_left + 320);

        match tab {
            0 => tab_general::paint_tab_general(
                hdc,
                rc,
                c_left,
                c_right,
                pad,
                dpi,
                &snap,
                &pal,
                f_h1,
                f_card_title,
                f_body,
                f_sub,
            ),
            1 => tab_macros::paint_tab_macros(
                hdc,
                rc,
                c_left,
                c_right,
                pad,
                dpi,
                &snap.cfg,
                &pal,
                f_h1,
                f_card_title,
                f_body,
                f_sub,
            ),
            2 => tab_converter::paint_tab_converter_and_rescue(
                hdc,
                c_left,
                c_right,
                pad,
                dpi,
                &snap,
                &pal,
                f_h1,
                f_card_title,
                f_body,
                f_sub,
            ),
            #[cfg(feature = "auto-clicker")]
            3 => tab_auto_clicker::paint_tab_auto_clicker(
                hdc,
                c_left,
                c_right,
                pad,
                dpi,
                &snap,
                &pal,
                f_h1,
                f_card_title,
                f_body,
                f_sub,
            ),
            #[cfg(not(feature = "auto-clicker"))]
            3 => tab_game::paint_tab_game(
                hdc,
                rc,
                c_left,
                c_right,
                pad,
                dpi,
                &snap,
                &pal,
                f_h1,
                f_card_title,
                f_body,
                f_sub,
            ),
            _ => tab_system::paint_tab_system_and_accessibility(
                hdc,
                rc,
                c_left,
                c_right,
                pad,
                dpi,
                &snap,
                &pal,
                f_h1,
                f_card_title,
                f_body,
                f_sub,
            ),
        }
    });
}
