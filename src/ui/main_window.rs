use std::sync::atomic::{AtomicI32, AtomicIsize, AtomicU32, Ordering};

use crate::config::{
    AppConfig, InputMethod, OrbIdleOpacity, OrbSize, OutputCharset, PerformancePreference,
    ThemeMode,
};
use crate::engine::converter::{CaseTransform, TextEncoding};
use crate::platform::auto_clicker::{
    auto_clicker_count, clamp_safe_interval_ms, is_auto_clicker_running, latest_picked_point,
};
use crate::platform::autostart::set_autostart_enabled;
use crate::platform::clipboard::{
    capture_clipboard_update_into_ram, set_clipboard_text_internal, set_internal_clipboard_guard,
};
use crate::platform::compat::{
    add_clipboard_listener, apply_modern_window_chrome_ex, get_window_dpi,
    register_session_notifications, remove_clipboard_listener, scale_by_dpi,
    unregister_session_notifications,
};
use crate::platform::fullscreen::is_fullscreen_game_or_presentation;
use crate::platform::hardware::{
    probe_system_hardware, trim_process_working_set, PerformanceProfile,
};
use crate::platform::hook::{
    are_hooks_installed, hook_heal_count, reinstall_global_hooks, set_controller_hwnd, with_state,
};
use crate::platform::{
    get_x_lparam, get_y_lparam, loword, to_wide_null, CloseClipboard, CreateWindowExW,
    DefWindowProcW, DeleteObject, DestroyWindow, EmptyClipboard, GetClientRect, GetModuleHandleW,
    GetWindowTextLengthW, GetWindowTextW, InvalidateRect, KillTimer, LoadCursorW, MoveWindow,
    OpenClipboard, PostQuitMessage, RegisterClassExW, RegisterWindowMessageW, SendMessageW,
    SetCursor, SetForegroundWindow, SetTimer, SetWindowTextW, ShowWindow, UpdateWindow, CS_HREDRAW,
    CS_VREDRAW, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK,
    ES_AUTOHSCROLL, HFONT, HWND, IDC_ARROW, IDC_HAND, LPARAM, LRESULT, MINMAXINFO,
    PBT_APMPOWERSTATUSCHANGE, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMECRITICAL, PBT_APMRESUMESUSPEND,
    RECT, SC_MINIMIZE, SW_HIDE, SW_RESTORE, SW_SHOW, UINT, VK_ESCAPE, WM_APP_CAPS_FIX,
    WM_APP_CONVERT_CLIPBOARD, WM_APP_POINT_PICKED, WM_APP_REFRESH_UI, WM_APP_RETRO_FIX,
    WM_APP_SHOW_CARET_BADGE, WM_APP_SHOW_MAIN, WM_APP_STOP_AUTOCLICK, WM_APP_TOGGLE_AUTOCLICK,
    WM_APP_TOGGLE_OSK, WM_APP_TOGGLE_PALETTE, WM_APP_TOGGLE_VE, WM_APP_TRAY, WM_CLIPBOARDUPDATE,
    WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_ERASEBKGND, WM_GETMINMAXINFO,
    WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONUP, WM_MOUSEMOVE,
    WM_PAINT, WM_POWERBROADCAST, WM_RBUTTONUP, WM_SETFONT, WM_SETTINGCHANGE, WM_SIZE,
    WM_SYSCOMMAND, WM_TIMER, WM_WTSSESSION_CHANGE, WNDCLASSEXW, WPARAM, WS_BORDER, WS_CHILD,
    WS_EX_TOOLWINDOW, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_TABSTOP, WTS_CONSOLE_CONNECT,
    WTS_REMOTE_CONNECT, WTS_SESSION_UNLOCK,
};
use crate::ui::theme::{
    create_font, draw_pill_button, draw_round_box, draw_text_box, draw_toggle_switch,
    fill_solid_rect, paint_double_buffered, resolve_palette, ThemePalette,
};
use crate::ui::tray::{add_tray_icon, get_mode_icon, show_tray_context_menu, update_tray_icon};

pub const MAIN_WINDOW_CLASS: &str = "VFW_MainControlWindow";
const HIDDEN_OWNER_CLASS: &str = "VFW_HiddenOwner";
const TIMER_FOREGROUND_SYNC: usize = 701;
const TIMER_RESTORE_CLIPBOARD: usize = 702;

static HIDDEN_OWNER_HWND: AtomicIsize = AtomicIsize::new(0);
static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static EDIT_SANDBOX_HWND: AtomicIsize = AtomicIsize::new(0);
static EDIT_TRIGGER_HWND: AtomicIsize = AtomicIsize::new(0);
static EDIT_EXPANSION_HWND: AtomicIsize = AtomicIsize::new(0);
static EDIT_FONT: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_TAB: AtomicI32 = AtomicI32::new(0);
static HOVER_ID: AtomicI32 = AtomicI32::new(-1);
static LAST_DISPLAYED_WPM: AtomicU32 = AtomicU32::new(0);
static WM_TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy)]
enum UiAction {
    SelectTab(i32),
    ToggleVietnamese,
    SetMethod(InputMethod),
    SetCharset(OutputCharset),
    CycleShortcut,
    CycleTheme,
    ClearSandbox,
    ToggleFreeTone,
    ToggleModernOrtho,
    ToggleAutoRestoreEnglish,
    ToggleWShortcut,
    ToggleSmartPerApp,
    ToggleCaretIndicator,
    ToggleFloatingOrb,
    ToggleElderLargeUi,
    ToggleMacroEnabled,
    ToggleMacroInEnglish,
    AddMacroFromInputs,
    ToggleMacroItem(usize),
    DeleteMacroItem(usize),
    CycleConvSource,
    CycleConvTarget,
    CycleConvCase,
    RunConvertClipboard,
    RunQuickStripAccentsClipboard,
    OpenSpotlightPalette,
    RunRetroFixHint,
    RunCapsFixHint,
    ToggleClickerHotkeyEnabled,
    CycleClickerHotkey,
    CycleClickerButton,
    ToggleClickerDouble,
    AdjustClickerInterval(i64),
    SetClickerInterval(u64),
    CycleClickerRepeat,
    ToggleClickerFixedLocation,
    PickClickerPoint,
    ToggleAutoClickerNow,
    ToggleFullscreenAutoEnglish,
    SetPerformancePref(PerformancePreference),
    SetOrbSize(OrbSize),
    SetOrbIdleOpacity(OrbIdleOpacity),
    ExportJsonProfile,
    ImportJsonProfile,
    ToggleAutostart,
    OpenOsk,
    OpenAccentPopup,
    TriggerVoice,
    OpenCheatSheet,
    HideToTray,
    QuitApplication,
}

struct HitZone {
    rect: RECT,
    action: UiAction,
}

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

unsafe fn create_child_edits(parent: HWND, hinst: isize, dpi: u32) {
    let edit_cls = to_wide_null("EDIT");
    let empty = to_wide_null("");
    let style = WS_CHILD | WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL;

    let sandbox = CreateWindowExW(
        0,
        edit_cls.as_ptr(),
        empty.as_ptr(),
        style,
        0,
        0,
        240,
        30,
        parent,
        3100,
        hinst,
        std::ptr::null(),
    );
    let trig = CreateWindowExW(
        0,
        edit_cls.as_ptr(),
        empty.as_ptr(),
        style,
        0,
        0,
        100,
        28,
        parent,
        3101,
        hinst,
        std::ptr::null(),
    );
    let exp = CreateWindowExW(
        0,
        edit_cls.as_ptr(),
        empty.as_ptr(),
        style,
        0,
        0,
        200,
        28,
        parent,
        3102,
        hinst,
        std::ptr::null(),
    );

    let font: HFONT = create_font(scale_by_dpi(14, dpi), 400);
    EDIT_FONT.store(font, Ordering::SeqCst);
    for ctrl in [sandbox, trig, exp] {
        if ctrl != 0 {
            SendMessageW(ctrl, WM_SETFONT, font as usize, 1);
        }
    }
    EDIT_SANDBOX_HWND.store(sandbox, Ordering::SeqCst);
    EDIT_TRIGGER_HWND.store(trig, Ordering::SeqCst);
    EDIT_EXPANSION_HWND.store(exp, Ordering::SeqCst);
}

fn read_edit_text(edit_hwnd: HWND) -> String {
    if edit_hwnd == 0 {
        return String::new();
    }
    unsafe {
        let len = GetWindowTextLengthW(edit_hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len as usize) + 2];
        let copied = GetWindowTextW(edit_hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if copied <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..copied as usize])
    }
}

fn clear_edit_text(edit_hwnd: HWND) {
    if edit_hwnd != 0 {
        let empty = to_wide_null("");
        unsafe {
            SetWindowTextW(edit_hwnd, empty.as_ptr());
        }
    }
}

fn hide_main_window_and_trim(hwnd: HWND) {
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
    unsafe {
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
}

fn sandbox_rects(rc: RECT, dpi: u32) -> (RECT, RECT, RECT) {
    let sidebar_w = scale_by_dpi(225, dpi);
    let pad = scale_by_dpi(18, dpi);
    let c_left = sidebar_w + pad;
    let c_right = (rc.right - pad).max(c_left + 320);

    let card_top = pad + scale_by_dpi(150, dpi);
    let card_h = scale_by_dpi(74, dpi);
    let inner = scale_by_dpi(12, dpi);
    let edit_top = card_top + scale_by_dpi(32, dpi);
    let edit_h = scale_by_dpi(32, dpi);
    let clear_w = scale_by_dpi(96, dpi);
    let gap = scale_by_dpi(8, dpi);

    let r_card = RECT::new(c_left, card_top, c_right, card_top + card_h);
    let r_clear = RECT::new(
        c_right - inner - clear_w,
        edit_top,
        c_right - inner,
        edit_top + edit_h,
    );
    let r_edit = RECT::new(
        c_left + inner,
        edit_top,
        (r_clear.left - gap).max(c_left + inner + 120),
        edit_top + edit_h,
    );
    (r_card, r_edit, r_clear)
}

fn macro_input_rects(rc: RECT, dpi: u32) -> (RECT, RECT, RECT) {
    let sidebar_w = scale_by_dpi(225, dpi);
    let pad = scale_by_dpi(18, dpi);
    let content_left = sidebar_w + pad;
    let content_right = (rc.right - pad).max(content_left + 320);

    let add_card_top = pad + scale_by_dpi(142, dpi);
    let inner = scale_by_dpi(14, dpi);
    let input_top = add_card_top + scale_by_dpi(40, dpi);
    let input_h = scale_by_dpi(32, dpi);

    let trig_w = scale_by_dpi(118, dpi);
    let btn_w = scale_by_dpi(126, dpi);
    let gap = scale_by_dpi(10, dpi);

    let r_trig = RECT::new(
        content_left + inner,
        input_top,
        content_left + inner + trig_w,
        input_top + input_h,
    );
    let r_btn = RECT::new(
        content_right - inner - btn_w,
        input_top,
        content_right - inner,
        input_top + input_h,
    );
    let r_exp = RECT::new(
        r_trig.right + gap,
        input_top,
        (r_btn.left - gap).max(r_trig.right + gap + 60),
        input_top + input_h,
    );
    (r_trig, r_exp, r_btn)
}

fn layout_child_edits(hwnd: HWND) {
    let sandbox = EDIT_SANDBOX_HWND.load(Ordering::SeqCst);
    let trig = EDIT_TRIGGER_HWND.load(Ordering::SeqCst);
    let exp = EDIT_EXPANSION_HWND.load(Ordering::SeqCst);
    let tab = ACTIVE_TAB.load(Ordering::SeqCst);

    let mut rc = RECT::default();
    unsafe {
        GetClientRect(hwnd, &mut rc);
    }
    let dpi = get_window_dpi(hwnd);

    unsafe {
        if sandbox != 0 {
            if tab == 0 {
                let (_, r_edit, _) = sandbox_rects(rc, dpi);
                MoveWindow(
                    sandbox,
                    r_edit.left,
                    r_edit.top,
                    r_edit.width(),
                    r_edit.height(),
                    1,
                );
                ShowWindow(sandbox, SW_SHOW);
            } else {
                ShowWindow(sandbox, SW_HIDE);
            }
        }

        if trig != 0 && exp != 0 {
            if tab == 1 {
                let (r_trig, r_exp, _) = macro_input_rects(rc, dpi);
                MoveWindow(
                    trig,
                    r_trig.left,
                    r_trig.top,
                    r_trig.width(),
                    r_trig.height(),
                    1,
                );
                MoveWindow(exp, r_exp.left, r_exp.top, r_exp.width(), r_exp.height(), 1);
                ShowWindow(trig, SW_SHOW);
                ShowWindow(exp, SW_SHOW);
            } else {
                ShowWindow(trig, SW_HIDE);
                ShowWindow(exp, SW_HIDE);
            }
        }
    }
}

fn build_hit_zones(rc: RECT, dpi: u32, tab: i32, macro_count: usize) -> Vec<HitZone> {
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
            let hero_top = pad;
            let inner = scale_by_dpi(14, dpi);

            let ve_btn = RECT::new(
                c_right - inner - scale_by_dpi(164, dpi),
                hero_top + inner,
                c_right - inner,
                hero_top + inner + scale_by_dpi(40, dpi),
            );
            zones.push(HitZone {
                rect: ve_btn,
                action: UiAction::ToggleVietnamese,
            });

            let row1_y = hero_top + scale_by_dpi(64, dpi);
            let pill_h = scale_by_dpi(30, dpi);
            let gap = scale_by_dpi(8, dpi);
            let m_start = c_left + scale_by_dpi(92, dpi);
            let mw = scale_by_dpi(72, dpi);
            for (i, m) in [InputMethod::Telex, InputMethod::Vni, InputMethod::Viqr]
                .iter()
                .enumerate()
            {
                let l = m_start + (i as i32) * (mw + gap);
                zones.push(HitZone {
                    rect: RECT::new(l, row1_y, l + mw, row1_y + pill_h),
                    action: UiAction::SetMethod(*m),
                });
            }

            let hk_w = scale_by_dpi(162, dpi);
            zones.push(HitZone {
                rect: RECT::new(
                    c_right - inner - hk_w,
                    row1_y,
                    c_right - inner,
                    row1_y + pill_h,
                ),
                action: UiAction::CycleShortcut,
            });

            let row2_y = row1_y + pill_h + scale_by_dpi(8, dpi);
            let cw = scale_by_dpi(80, dpi);
            for (i, cs) in [
                OutputCharset::Unicode,
                OutputCharset::UnicodeCompound,
                OutputCharset::VniWindows,
                OutputCharset::Tcvn3,
            ]
            .iter()
            .enumerate()
            {
                let l = m_start + (i as i32) * (cw + gap);
                zones.push(HitZone {
                    rect: RECT::new(l, row2_y, l + cw, row2_y + pill_h),
                    action: UiAction::SetCharset(*cs),
                });
            }

            let th_w = scale_by_dpi(114, dpi);
            zones.push(HitZone {
                rect: RECT::new(
                    c_right - inner - th_w,
                    row2_y,
                    c_right - inner,
                    row2_y + pill_h,
                ),
                action: UiAction::CycleTheme,
            });

            let (r_sandbox, _, r_clear) = sandbox_rects(rc, dpi);
            zones.push(HitZone {
                rect: r_clear,
                action: UiAction::ClearSandbox,
            });

            let stats_top = r_sandbox.bottom + scale_by_dpi(8, dpi);
            let stats_h = scale_by_dpi(40, dpi);

            let grid_top = stats_top + stats_h + scale_by_dpi(10, dpi);
            let col_gap = scale_by_dpi(12, dpi);
            let col_w = (c_width - col_gap) / 2;
            let avail_h = (rc.bottom - pad - grid_top).max(190);
            let row_gap = scale_by_dpi(8, dpi);
            let card_h =
                ((avail_h - row_gap * 3) / 4).clamp(scale_by_dpi(54, dpi), scale_by_dpi(78, dpi));

            let toggle_actions = [
                UiAction::ToggleFreeTone,
                UiAction::ToggleModernOrtho,
                UiAction::ToggleAutoRestoreEnglish,
                UiAction::ToggleWShortcut,
                UiAction::ToggleSmartPerApp,
                UiAction::ToggleCaretIndicator,
                UiAction::ToggleFloatingOrb,
                UiAction::ToggleElderLargeUi,
            ];

            for (idx, act) in toggle_actions.iter().enumerate() {
                let col = (idx % 2) as i32;
                let row = (idx / 2) as i32;
                let left = c_left + col * (col_w + col_gap);
                let top = grid_top + row * (card_h + row_gap);
                zones.push(HitZone {
                    rect: RECT::new(left, top, left + col_w, top + card_h),
                    action: *act,
                });
            }
        }
        1 => {
            let opt_top = pad + scale_by_dpi(66, dpi);
            let col_gap = scale_by_dpi(12, dpi);
            let col_w = (c_width - col_gap) / 2;
            let opt_h = scale_by_dpi(54, dpi);
            zones.push(HitZone {
                rect: RECT::new(c_left, opt_top, c_left + col_w, opt_top + opt_h),
                action: UiAction::ToggleMacroEnabled,
            });
            zones.push(HitZone {
                rect: RECT::new(c_left + col_w + col_gap, opt_top, c_right, opt_top + opt_h),
                action: UiAction::ToggleMacroInEnglish,
            });

            let (_, _, r_add_btn) = macro_input_rects(rc, dpi);
            zones.push(HitZone {
                rect: r_add_btn,
                action: UiAction::AddMacroFromInputs,
            });

            let list_top = pad + scale_by_dpi(240, dpi);
            let row_h = scale_by_dpi(38, dpi);
            let row_gap = scale_by_dpi(6, dpi);
            let max_visible = ((rc.bottom - pad - list_top) / (row_h + row_gap)).max(1) as usize;
            for idx in 0..macro_count.min(max_visible) {
                let y = list_top + (idx as i32) * (row_h + row_gap);
                let del_r = RECT::new(
                    c_right - scale_by_dpi(74, dpi),
                    y + scale_by_dpi(5, dpi),
                    c_right - scale_by_dpi(10, dpi),
                    y + row_h - scale_by_dpi(5, dpi),
                );
                let tog_r = RECT::new(
                    del_r.left - scale_by_dpi(88, dpi),
                    y + scale_by_dpi(5, dpi),
                    del_r.left - scale_by_dpi(8, dpi),
                    y + row_h - scale_by_dpi(5, dpi),
                );
                zones.push(HitZone {
                    rect: tog_r,
                    action: UiAction::ToggleMacroItem(idx),
                });
                zones.push(HitZone {
                    rect: del_r,
                    action: UiAction::DeleteMacroItem(idx),
                });
            }
        }
        2 => {
            let mut cur_y = pad + scale_by_dpi(44, dpi);
            let card_h = scale_by_dpi(56, dpi);
            let gap = scale_by_dpi(10, dpi);

            zones.push(HitZone {
                rect: RECT::new(c_left, cur_y, c_right, cur_y + card_h),
                action: UiAction::CycleConvSource,
            });
            cur_y += card_h + gap;
            zones.push(HitZone {
                rect: RECT::new(c_left, cur_y, c_right, cur_y + card_h),
                action: UiAction::CycleConvTarget,
            });
            cur_y += card_h + gap;
            zones.push(HitZone {
                rect: RECT::new(c_left, cur_y, c_right, cur_y + card_h),
                action: UiAction::CycleConvCase,
            });
            cur_y += card_h + scale_by_dpi(12, dpi);

            let btn_h = scale_by_dpi(44, dpi);
            let strip_w = scale_by_dpi(190, dpi);
            zones.push(HitZone {
                rect: RECT::new(c_left, cur_y, c_right - strip_w - gap, cur_y + btn_h),
                action: UiAction::RunConvertClipboard,
            });
            zones.push(HitZone {
                rect: RECT::new(c_right - strip_w, cur_y, c_right, cur_y + btn_h),
                action: UiAction::RunQuickStripAccentsClipboard,
            });
            cur_y += btn_h + scale_by_dpi(14, dpi);

            let col_w = (c_width - gap * 2) / 3;
            let tool_h = scale_by_dpi(88, dpi);
            zones.push(HitZone {
                rect: RECT::new(c_left, cur_y, c_left + col_w, cur_y + tool_h),
                action: UiAction::OpenSpotlightPalette,
            });
            zones.push(HitZone {
                rect: RECT::new(
                    c_left + col_w + gap,
                    cur_y,
                    c_left + col_w * 2 + gap,
                    cur_y + tool_h,
                ),
                action: UiAction::RunRetroFixHint,
            });
            zones.push(HitZone {
                rect: RECT::new(c_left + col_w * 2 + gap * 2, cur_y, c_right, cur_y + tool_h),
                action: UiAction::RunCapsFixHint,
            });
        }
        3 => {
            let mut cur_y = pad + scale_by_dpi(44, dpi);
            let row_h = scale_by_dpi(54, dpi);
            let gap = scale_by_dpi(10, dpi);
            let half_w = (c_width - gap) / 2;

            zones.push(HitZone {
                rect: RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h),
                action: UiAction::ToggleClickerHotkeyEnabled,
            });
            zones.push(HitZone {
                rect: RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h),
                action: UiAction::CycleClickerHotkey,
            });
            cur_y += row_h + gap;

            zones.push(HitZone {
                rect: RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h),
                action: UiAction::CycleClickerButton,
            });
            zones.push(HitZone {
                rect: RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h),
                action: UiAction::ToggleClickerDouble,
            });
            cur_y += row_h + gap;

            let interval_card_h = scale_by_dpi(78, dpi);
            let inner = scale_by_dpi(12, dpi);
            let btn_y = cur_y + scale_by_dpi(36, dpi);
            let btn_h = scale_by_dpi(32, dpi);
            let presets: [(UiAction, i32); 6] = [
                (UiAction::AdjustClickerInterval(-10), 56),
                (UiAction::SetClickerInterval(10), 56),
                (UiAction::SetClickerInterval(50), 56),
                (UiAction::SetClickerInterval(100), 62),
                (UiAction::SetClickerInterval(500), 62),
                (UiAction::AdjustClickerInterval(50), 62),
            ];
            let mut bx = c_right - inner;
            for (act, bw_base) in presets.iter().rev() {
                let bw = scale_by_dpi(*bw_base, dpi);
                let l = bx - bw;
                zones.push(HitZone {
                    rect: RECT::new(l, btn_y, bx, btn_y + btn_h),
                    action: *act,
                });
                bx = l - scale_by_dpi(6, dpi);
            }
            cur_y += interval_card_h + gap;

            zones.push(HitZone {
                rect: RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h),
                action: UiAction::CycleClickerRepeat,
            });
            zones.push(HitZone {
                rect: RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h),
                action: UiAction::ToggleClickerFixedLocation,
            });
            cur_y += row_h + gap;

            let pick_w = scale_by_dpi(210, dpi);
            let act_h = scale_by_dpi(48, dpi);
            zones.push(HitZone {
                rect: RECT::new(c_left, cur_y, c_left + pick_w, cur_y + act_h),
                action: UiAction::PickClickerPoint,
            });
            zones.push(HitZone {
                rect: RECT::new(c_left + pick_w + gap, cur_y, c_right, cur_y + act_h),
                action: UiAction::ToggleAutoClickerNow,
            });
            cur_y += act_h + gap;

            zones.push(HitZone {
                rect: RECT::new(c_left, cur_y, c_right, cur_y + row_h),
                action: UiAction::ToggleFullscreenAutoEnglish,
            });
        }
        _ => {
            let mut cur_y = pad + scale_by_dpi(42, dpi);
            let gap = scale_by_dpi(10, dpi);
            let hw_h = scale_by_dpi(176, dpi);
            let inner = scale_by_dpi(12, dpi);

            let q_y = cur_y + scale_by_dpi(68, dpi);
            let q_h = scale_by_dpi(28, dpi);
            let q_lbl_w = scale_by_dpi(88, dpi);
            let q_gap = scale_by_dpi(6, dpi);
            let prefs = [
                PerformancePreference::Auto,
                PerformancePreference::HighQuality,
                PerformancePreference::Balanced,
                PerformancePreference::UltraLight,
            ];
            let mut qx = c_left + inner + q_lbl_w;
            let q_avail = (c_right - inner - qx - q_gap * 3).max(160);
            let q_widths = [
                (q_avail * 36) / 100,
                (q_avail * 18) / 100,
                (q_avail * 22) / 100,
                q_avail - (q_avail * 36) / 100 - (q_avail * 18) / 100 - (q_avail * 22) / 100,
            ];
            for (i, pref) in prefs.iter().enumerate() {
                zones.push(HitZone {
                    rect: RECT::new(qx, q_y, qx + q_widths[i], q_y + q_h),
                    action: UiAction::SetPerformancePref(*pref),
                });
                qx += q_widths[i] + q_gap;
            }

            let o_y = cur_y + scale_by_dpi(104, dpi);
            let o_lbl_w = scale_by_dpi(118, dpi);
            let ox_start = c_left + inner + o_lbl_w;
            let o_avail = (c_right - inner - ox_start - q_gap * 2).max(180);
            let o_w = o_avail / 3;
            let mut ox = ox_start;
            for sz in [OrbSize::Small, OrbSize::Medium, OrbSize::Large] {
                zones.push(HitZone {
                    rect: RECT::new(ox, o_y, ox + o_w, o_y + q_h),
                    action: UiAction::SetOrbSize(sz),
                });
                ox += o_w + q_gap;
            }

            let f_y = cur_y + scale_by_dpi(138, dpi);
            let mut fx = ox_start;
            for op in [
                OrbIdleOpacity::Ghost78,
                OrbIdleOpacity::Half50,
                OrbIdleOpacity::Full100,
            ] {
                zones.push(HitZone {
                    rect: RECT::new(fx, f_y, fx + o_w, f_y + q_h),
                    action: UiAction::SetOrbIdleOpacity(op),
                });
                fx += o_w + q_gap;
            }
            cur_y += hw_h + gap;

            let util_h = scale_by_dpi(46, dpi);
            let third_w = (c_width - gap * 2) / 3;
            zones.push(HitZone {
                rect: RECT::new(c_left, cur_y, c_left + third_w, cur_y + util_h),
                action: UiAction::ExportJsonProfile,
            });
            zones.push(HitZone {
                rect: RECT::new(
                    c_left + third_w + gap,
                    cur_y,
                    c_left + third_w * 2 + gap,
                    cur_y + util_h,
                ),
                action: UiAction::ImportJsonProfile,
            });
            zones.push(HitZone {
                rect: RECT::new(
                    c_left + third_w * 2 + gap * 2,
                    cur_y,
                    c_right,
                    cur_y + util_h,
                ),
                action: UiAction::ToggleAutostart,
            });
            cur_y += util_h + gap;

            let col_w = (c_width - gap) / 2;
            let avail_h = (rc.bottom - pad - scale_by_dpi(46, dpi) - cur_y - gap).max(140);
            let row_h = avail_h / 2;

            zones.push(HitZone {
                rect: RECT::new(c_left, cur_y, c_left + col_w, cur_y + row_h),
                action: UiAction::OpenOsk,
            });
            zones.push(HitZone {
                rect: RECT::new(c_left + col_w + gap, cur_y, c_right, cur_y + row_h),
                action: UiAction::OpenAccentPopup,
            });
            zones.push(HitZone {
                rect: RECT::new(
                    c_left,
                    cur_y + row_h + gap,
                    c_left + col_w,
                    cur_y + row_h * 2 + gap,
                ),
                action: UiAction::TriggerVoice,
            });
            zones.push(HitZone {
                rect: RECT::new(
                    c_left + col_w + gap,
                    cur_y + row_h + gap,
                    c_right,
                    cur_y + row_h * 2 + gap,
                ),
                action: UiAction::OpenCheatSheet,
            });
        }
    }

    zones
}

fn current_zones(hwnd: HWND) -> Vec<HitZone> {
    let mut rc = RECT::default();
    unsafe {
        GetClientRect(hwnd, &mut rc);
    }
    let dpi = get_window_dpi(hwnd);
    let tab = ACTIVE_TAB.load(Ordering::SeqCst);
    let macro_count = with_state(|st| st.config.macros.len()).unwrap_or(0);
    build_hit_zones(rc, dpi, tab, macro_count)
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
                    prev_text.as_bytes_mut().fill(0);
                } else if OpenClipboard(hwnd) != 0 {
                    EmptyClipboard();
                    CloseClipboard();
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
            crate::ui::caret_indicator::trigger_caret_indicator();
            0
        }
        WM_APP_TOGGLE_AUTOCLICK => {
            crate::ui::action_toggle_auto_clicker();
            0
        }
        WM_APP_STOP_AUTOCLICK => {
            crate::ui::action_stop_auto_clicker();
            0
        }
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
            crate::platform::auto_clicker::shutdown_auto_clicker();
            let font = EDIT_FONT.swap(0, Ordering::SeqCst);
            if font != 0 {
                DeleteObject(font);
            }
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
    if !are_hooks_installed() {
        let _ = reinstall_global_hooks();
    }

    let own_pid = std::process::id();
    let is_fs = is_fullscreen_game_or_presentation(own_pid);

    let (need_refresh, entered_fs, show_caret, current_wpm) = with_state(|st| {
        let mut refresh = false;
        let mut caret = false;
        let mut just_entered_fs = false;

        if is_fs != st.fullscreen_active {
            st.fullscreen_active = is_fs;
            refresh = true;
            if is_fs {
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

        (
            refresh,
            just_entered_fs,
            caret,
            st.engine.stats.current_wpm(),
        )
    })
    .unwrap_or((false, false, false, 0));

    if entered_fs {
        crate::ui::caret_indicator::hide_caret_indicator();
    }
    if need_refresh {
        crate::ui::refresh_all_windows();
    }
    if show_caret {
        crate::ui::floating_bar::flash_orb_on_mode_change();
        crate::ui::caret_indicator::trigger_caret_indicator();
    }
    if LAST_DISPLAYED_WPM.swap(current_wpm, Ordering::Relaxed) != current_wpm {
        let m_hwnd = main_hwnd();
        if m_hwnd != 0 && ACTIVE_TAB.load(Ordering::SeqCst) == 0 {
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
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::CycleConvSource => {
            let _ = with_state(|st| st.conv_source = st.conv_source.next_source());
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::CycleConvTarget => {
            let _ = with_state(|st| st.conv_target = st.conv_target.next_target());
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::CycleConvCase => {
            let _ = with_state(|st| st.conv_case = st.conv_case.next());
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
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::ToggleClickerHotkeyEnabled => {
            toggle_bool_setting(|c| &mut c.clicker_hotkey_enabled)
        }
        UiAction::CycleClickerHotkey => {
            let _ = with_state(|st| {
                st.config.cycle_clicker_hotkey();
                let _ = st.config.save_runtime();
            });
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::CycleClickerButton => {
            let _ = with_state(|st| {
                st.config.clicker_button = st.config.clicker_button.next();
                let _ = st.config.save_runtime();
            });
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::ToggleClickerDouble => toggle_bool_setting(|c| &mut c.clicker_double),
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
        UiAction::SetClickerInterval(ms) => {
            let _ = with_state(|st| {
                st.config.clicker_interval_ms = clamp_safe_interval_ms(ms);
                let _ = st.config.save_runtime();
            });
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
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
        UiAction::ToggleClickerFixedLocation => {
            toggle_bool_setting(|c| &mut c.clicker_fixed_location)
        }
        UiAction::PickClickerPoint => crate::ui::action_arm_clicker_point_picker(),
        UiAction::ToggleAutoClickerNow => crate::ui::action_toggle_auto_clicker(),
        UiAction::ToggleFullscreenAutoEnglish => {
            toggle_bool_setting(|c| &mut c.auto_english_in_fullscreen)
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
        UiAction::QuitApplication => unsafe {
            DestroyWindow(hwnd);
        },
    }
}

fn toggle_bool_setting(field_fn: impl FnOnce(&mut AppConfig) -> &mut bool) {
    let _ = with_state(|st| {
        st.engine.reset();
        let field = field_fn(&mut st.config);
        *field = !*field;
        let _ = st.config.save_runtime();
    });
    crate::ui::refresh_all_windows();
}

struct PaintSnapshot {
    cfg: AppConfig,
    conv_src: TextEncoding,
    conv_dst: TextEncoding,
    conv_case: CaseTransform,
    status_msg: String,
    hw_summary: String,
    active_profile: PerformanceProfile,
    wpm: u32,
    total_words: u64,
    vn_pct: u32,
    macros_used: u64,
    retro_fixes: u64,
    fullscreen: bool,
}

fn paint_main_window(hwnd: HWND) {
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

        let f_brand = create_font(scale_by_dpi(if elder { 18 } else { 16 }, dpi), 700);
        let f_sub = create_font(scale_by_dpi(if elder { 13 } else { 12 }, dpi), 400);
        let f_h1 = create_font(scale_by_dpi(if elder { 20 } else { 18 }, dpi), 700);
        let f_card_title = create_font(scale_by_dpi(if elder { 15 } else { 14 }, dpi), 700);
        let f_body = create_font(scale_by_dpi(if elder { 14 } else { 13 }, dpi), 500);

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

        let nav_labels = [
            "Bộ gõ & Gõ thử",
            "Gõ tắt Động",
            "Chuyển mã & Cứu chữ",
            "Auto Clicker & Game",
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
            0 => paint_tab_general(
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
            1 => paint_tab_macros(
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
            2 => paint_tab_converter_and_rescue(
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
            3 => paint_tab_clicker_and_game(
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
            _ => paint_tab_system_and_accessibility(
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

        unsafe {
            DeleteObject(f_brand);
            DeleteObject(f_sub);
            DeleteObject(f_h1);
            DeleteObject(f_card_title);
            DeleteObject(f_body);
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn paint_tab_general(
    hdc: isize,
    rc: RECT,
    c_left: i32,
    c_right: i32,
    pad: i32,
    dpi: u32,
    snap: &PaintSnapshot,
    pal: &ThemePalette,
    f_h1: HFONT,
    f_card_title: HFONT,
    f_body: HFONT,
    f_sub: HFONT,
) {
    let cfg = &snap.cfg;
    let hero_h = scale_by_dpi(140, dpi);
    let hero_rc = RECT::new(c_left, pad, c_right, pad + hero_h);
    let rad = scale_by_dpi(12, dpi);
    let inner = scale_by_dpi(14, dpi);
    draw_round_box(hdc, hero_rc, rad, pal.card_bg, Some(pal.border));

    let headline = if cfg.vietnamese_enabled {
        "Bộ gõ Tiếng Việt đang hoạt động"
    } else {
        "Đang tạm tắt dấu (Chế độ Tiếng Anh)"
    };
    draw_text_box(
        hdc,
        headline,
        RECT::new(
            c_left + inner,
            pad + scale_by_dpi(10, dpi),
            c_right - scale_by_dpi(186, dpi),
            pad + scale_by_dpi(34, dpi),
        ),
        f_h1,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_text_box(
        hdc,
        &snap.hw_summary,
        RECT::new(
            c_left + inner,
            pad + scale_by_dpi(34, dpi),
            c_right - scale_by_dpi(186, dpi),
            pad + scale_by_dpi(54, dpi),
        ),
        f_sub,
        pal.text_muted,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );

    let ve_btn = RECT::new(
        c_right - inner - scale_by_dpi(164, dpi),
        pad + inner,
        c_right - inner,
        pad + inner + scale_by_dpi(40, dpi),
    );
    let (ve_fill, ve_lbl) = if cfg.vietnamese_enabled {
        (pal.accent_vn, "Đang bật [V] • Tắt")
    } else {
        (pal.accent_en, "Đang [E] • Bật Việt")
    };
    draw_pill_button(
        hdc,
        ve_btn,
        ve_lbl,
        ve_fill,
        None,
        pal.white,
        scale_by_dpi(10, dpi),
        f_card_title,
    );

    let row1_y = pad + scale_by_dpi(64, dpi);
    let pill_h = scale_by_dpi(30, dpi);
    let gap = scale_by_dpi(8, dpi);
    draw_text_box(
        hdc,
        "Kiểu gõ:",
        RECT::new(
            c_left + inner,
            row1_y,
            c_left + scale_by_dpi(90, dpi),
            row1_y + pill_h,
        ),
        f_card_title,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let m_start = c_left + scale_by_dpi(92, dpi);
    let mw = scale_by_dpi(72, dpi);
    for (i, m) in [InputMethod::Telex, InputMethod::Vni, InputMethod::Viqr]
        .iter()
        .enumerate()
    {
        let l = m_start + (i as i32) * (mw + gap);
        let active = cfg.input_method == *m;
        draw_pill_button(
            hdc,
            RECT::new(l, row1_y, l + mw, row1_y + pill_h),
            m.label(),
            if active {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if active { None } else { Some(pal.border) },
            if active { pal.white } else { pal.text_primary },
            scale_by_dpi(8, dpi),
            f_card_title,
        );
    }

    let hk_w = scale_by_dpi(162, dpi);
    let hk_lbl = format!("Phím đổi: {}", cfg.toggle_shortcut.label());
    draw_pill_button(
        hdc,
        RECT::new(
            c_right - inner - hk_w,
            row1_y,
            c_right - inner,
            row1_y + pill_h,
        ),
        &hk_lbl,
        pal.card_alt_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(8, dpi),
        f_body,
    );

    let row2_y = row1_y + pill_h + scale_by_dpi(8, dpi);
    draw_text_box(
        hdc,
        "Bảng mã:",
        RECT::new(
            c_left + inner,
            row2_y,
            c_left + scale_by_dpi(90, dpi),
            row2_y + pill_h,
        ),
        f_card_title,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let cw = scale_by_dpi(80, dpi);
    for (i, cs) in [
        OutputCharset::Unicode,
        OutputCharset::UnicodeCompound,
        OutputCharset::VniWindows,
        OutputCharset::Tcvn3,
    ]
    .iter()
    .enumerate()
    {
        let l = m_start + (i as i32) * (cw + gap);
        let active = cfg.charset == *cs;
        draw_pill_button(
            hdc,
            RECT::new(l, row2_y, l + cw, row2_y + pill_h),
            cs.short_label(),
            if active {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if active { None } else { Some(pal.border) },
            if active { pal.white } else { pal.text_primary },
            scale_by_dpi(8, dpi),
            f_body,
        );
    }

    let th_w = scale_by_dpi(114, dpi);
    let th_lbl = format!("Màu: {}", cfg.theme_mode.label());
    draw_pill_button(
        hdc,
        RECT::new(
            c_right - inner - th_w,
            row2_y,
            c_right - inner,
            row2_y + pill_h,
        ),
        &th_lbl,
        pal.card_alt_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(8, dpi),
        f_body,
    );

    let (r_sandbox, _, r_clear) = sandbox_rects(rc, dpi);
    draw_round_box(
        hdc,
        r_sandbox,
        scale_by_dpi(10, dpi),
        pal.card_bg,
        Some(pal.border),
    );
    draw_text_box(
        hdc,
        "Ô Gõ Thử Trực Tiếp (Telex, VNI, Gõ tắt động, Cứu chữ Ctrl+Shift+R):",
        RECT::new(
            r_sandbox.left + scale_by_dpi(12, dpi),
            r_sandbox.top + scale_by_dpi(5, dpi),
            r_sandbox.right - scale_by_dpi(12, dpi),
            r_sandbox.top + scale_by_dpi(26, dpi),
        ),
        f_sub,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_pill_button(
        hdc,
        r_clear,
        "Xóa ô thử",
        pal.card_alt_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(7, dpi),
        f_sub,
    );

    let stats_top = r_sandbox.bottom + scale_by_dpi(8, dpi);
    let stats_h = scale_by_dpi(40, dpi);
    let stats_rc = RECT::new(c_left, stats_top, c_right, stats_top + stats_h);
    draw_round_box(
        hdc,
        stats_rc,
        scale_by_dpi(10, dpi),
        pal.card_alt_bg,
        Some(pal.border),
    );
    let stats_summary = format!(
        "Gõ Offline:  {} WPM  •  {} từ  •  {}% Việt  •  {} gõ tắt  •  {} cứu chữ",
        snap.wpm, snap.total_words, snap.vn_pct, snap.macros_used, snap.retro_fixes
    );
    draw_text_box(
        hdc,
        &stats_summary,
        RECT::new(
            stats_rc.left + scale_by_dpi(14, dpi),
            stats_rc.top,
            stats_rc.right - scale_by_dpi(14, dpi),
            stats_rc.bottom,
        ),
        f_body,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let grid_top = stats_rc.bottom + scale_by_dpi(10, dpi);
    let col_gap = scale_by_dpi(12, dpi);
    let col_w = ((c_right - c_left) - col_gap) / 2;
    let avail_h = (rc.bottom - pad - grid_top).max(190);
    let row_gap = scale_by_dpi(8, dpi);
    let card_h = ((avail_h - row_gap * 3) / 4).clamp(scale_by_dpi(54, dpi), scale_by_dpi(78, dpi));

    let items: [(&str, &str, bool); 8] = [
        (
            "Đặt dấu thanh tự do",
            "Gõ dấu cuối từ hoặc sau nguyên âm",
            cfg.free_tone_marking,
        ),
        (
            "Chính tả kiểu mới (hoà, thuỷ)",
            "Tắt để dùng chuẩn truyền thống (hòa, thủy)",
            cfg.modern_orthography,
        ),
        (
            "Tự khôi phục từ Tiếng Anh",
            "Giữ nguyên window, raw, text, framework",
            cfg.auto_restore_english,
        ),
        (
            "Phím W gõ nhanh chữ Ư",
            "Gõ nhanh w thành ư ở đầu âm tiết",
            cfg.w_as_u_horn_shortcut,
        ),
        (
            "Nhớ V/E theo từng phần mềm",
            "Tự đổi V/E riêng cho Word, Zalo, Code",
            cfg.smart_per_app_memory,
        ),
        (
            "Chỉ báo V/E cạnh con trỏ",
            "Hiện viên thuốc V/E mờ dần khi đổi chế độ",
            cfg.show_caret_indicator,
        ),
        (
            "Bong bóng tròn nổi (V / E)",
            "Hiện nút tròn V/E kéo thả trên màn hình",
            cfg.show_floating_bar,
        ),
        (
            "Chế độ chữ to dễ nhìn",
            "Phóng to chữ và nút cho người lớn tuổi",
            cfg.elder_large_ui,
        ),
    ];

    let sw_w = scale_by_dpi(42, dpi);
    let sw_h = scale_by_dpi(22, dpi);
    let c_pad = scale_by_dpi(12, dpi);

    for (idx, (title, sub, checked)) in items.iter().enumerate() {
        let col = (idx % 2) as i32;
        let row = (idx / 2) as i32;
        let left = c_left + col * (col_w + col_gap);
        let top = grid_top + row * (card_h + row_gap);
        let box_rc = RECT::new(left, top, left + col_w, top + card_h);
        draw_round_box(
            hdc,
            box_rc,
            scale_by_dpi(10, dpi),
            pal.card_bg,
            Some(pal.border),
        );

        let sw_top = top + (card_h - sw_h) / 2;
        let sw_rc = RECT::new(
            box_rc.right - c_pad - sw_w,
            sw_top,
            box_rc.right - c_pad,
            sw_top + sw_h,
        );
        draw_toggle_switch(hdc, sw_rc, *checked, pal);

        let text_right = sw_rc.left - scale_by_dpi(8, dpi);
        draw_text_box(
            hdc,
            title,
            RECT::new(
                left + c_pad,
                top + scale_by_dpi(6, dpi),
                text_right,
                top + scale_by_dpi(26, dpi),
            ),
            f_card_title,
            pal.text_primary,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        draw_text_box(
            hdc,
            sub,
            RECT::new(
                left + c_pad,
                top + scale_by_dpi(27, dpi),
                text_right,
                box_rc.bottom - scale_by_dpi(4, dpi),
            ),
            f_sub,
            pal.text_muted,
            DT_LEFT | DT_WORDBREAK,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_tab_macros(
    hdc: isize,
    rc: RECT,
    c_left: i32,
    c_right: i32,
    pad: i32,
    dpi: u32,
    cfg: &AppConfig,
    pal: &ThemePalette,
    f_h1: HFONT,
    f_card_title: HFONT,
    f_body: HFONT,
    f_sub: HFONT,
) {
    draw_text_box(
        hdc,
        "Bảng Gõ tắt Động (Hỗ trợ biến ngày giờ thời gian thực)",
        RECT::new(c_left, pad, c_right, pad + scale_by_dpi(28, dpi)),
        f_h1,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_text_box(
        hdc,
        "Biến động:  {date} (15/12/2026)  •  {iso_date}  •  {time}  •  {datetime}  •  {weekday_vn} (Thứ Ba)",
        RECT::new(
            c_left,
            pad + scale_by_dpi(30, dpi),
            c_right,
            pad + scale_by_dpi(54, dpi),
        ),
        f_sub,
        pal.accent_vn,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let col_gap = scale_by_dpi(12, dpi);
    let col_w = ((c_right - c_left) - col_gap) / 2;
    let opt_top = pad + scale_by_dpi(66, dpi);
    let opt_h = scale_by_dpi(54, dpi);
    let sw_w = scale_by_dpi(42, dpi);
    let sw_h = scale_by_dpi(22, dpi);
    let c_pad = scale_by_dpi(12, dpi);

    for (idx, (lbl, val)) in [
        ("Bật gõ tắt khi nhấn Phím cách / Dấu câu", cfg.macro_enabled),
        (
            "Gõ tắt cả khi ở chế độ Tiếng Anh (E)",
            cfg.macro_in_english_mode,
        ),
    ]
    .iter()
    .enumerate()
    {
        let left = c_left + (idx as i32) * (col_w + col_gap);
        let card = RECT::new(left, opt_top, left + col_w, opt_top + opt_h);
        draw_round_box(
            hdc,
            card,
            scale_by_dpi(10, dpi),
            pal.card_bg,
            Some(pal.border),
        );
        let sw_rc = RECT::new(
            card.right - c_pad - sw_w,
            opt_top + (opt_h - sw_h) / 2,
            card.right - c_pad,
            opt_top + (opt_h + sw_h) / 2,
        );
        draw_toggle_switch(hdc, sw_rc, *val, pal);
        draw_text_box(
            hdc,
            lbl,
            RECT::new(
                left + c_pad,
                opt_top + scale_by_dpi(6, dpi),
                sw_rc.left - 8,
                opt_top + opt_h - scale_by_dpi(6, dpi),
            ),
            f_card_title,
            pal.text_primary,
            DT_LEFT | DT_WORDBREAK,
        );
    }

    let add_top = pad + scale_by_dpi(142, dpi);
    let add_card = RECT::new(c_left, add_top, c_right, add_top + scale_by_dpi(84, dpi));
    draw_round_box(
        hdc,
        add_card,
        scale_by_dpi(10, dpi),
        pal.card_bg,
        Some(pal.border),
    );

    let (r_trig, r_exp, r_btn) = macro_input_rects(rc, dpi);
    let hint_trig = format!("Từ viết tắt (VD: vn, {})", concat!("/", "/date"));
    draw_text_box(
        hdc,
        &hint_trig,
        RECT::new(
            r_trig.left,
            add_top + scale_by_dpi(10, dpi),
            r_trig.right + 40,
            r_trig.top - 2,
        ),
        f_sub,
        pal.text_muted,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_text_box(
        hdc,
        "Nội dung mở rộng (VD: Việt Nam hoặc Hôm nay là {weekday_vn}, {date})",
        RECT::new(
            r_exp.left,
            add_top + scale_by_dpi(10, dpi),
            r_exp.right,
            r_exp.top - 2,
        ),
        f_sub,
        pal.text_muted,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_pill_button(
        hdc,
        r_btn,
        "+ Thêm / Lưu",
        pal.accent_vn,
        None,
        pal.white,
        scale_by_dpi(8, dpi),
        f_card_title,
    );

    let list_top = pad + scale_by_dpi(240, dpi);
    let row_h = scale_by_dpi(38, dpi);
    let row_gap = scale_by_dpi(6, dpi);
    let max_visible = ((rc.bottom - pad - list_top) / (row_h + row_gap)).max(1) as usize;

    for (idx, item) in cfg.macros.iter().take(max_visible).enumerate() {
        let y = list_top + (idx as i32) * (row_h + row_gap);
        let row_rc = RECT::new(c_left, y, c_right, y + row_h);
        draw_round_box(
            hdc,
            row_rc,
            scale_by_dpi(8, dpi),
            pal.card_bg,
            Some(pal.border),
        );

        let del_r = RECT::new(
            c_right - scale_by_dpi(74, dpi),
            y + scale_by_dpi(5, dpi),
            c_right - scale_by_dpi(10, dpi),
            y + row_h - scale_by_dpi(5, dpi),
        );
        let tog_r = RECT::new(
            del_r.left - scale_by_dpi(88, dpi),
            y + scale_by_dpi(5, dpi),
            del_r.left - scale_by_dpi(8, dpi),
            y + row_h - scale_by_dpi(5, dpi),
        );

        let summary = format!("{}    →    {}", item.trigger, item.expansion);
        draw_text_box(
            hdc,
            &summary,
            RECT::new(
                c_left + scale_by_dpi(14, dpi),
                y,
                tog_r.left - scale_by_dpi(10, dpi),
                y + row_h,
            ),
            f_body,
            if item.enabled {
                pal.text_primary
            } else {
                pal.text_muted
            },
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        draw_pill_button(
            hdc,
            tog_r,
            if item.enabled {
                "Đang bật"
            } else {
                "Đã tắt"
            },
            if item.enabled {
                pal.accent_vn_soft
            } else {
                pal.card_alt_bg
            },
            Some(pal.border),
            pal.text_primary,
            scale_by_dpi(6, dpi),
            f_sub,
        );
        draw_pill_button(
            hdc,
            del_r,
            "Xóa",
            pal.card_alt_bg,
            Some(pal.border),
            pal.accent_vn,
            scale_by_dpi(6, dpi),
            f_sub,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_tab_converter_and_rescue(
    hdc: isize,
    c_left: i32,
    c_right: i32,
    pad: i32,
    dpi: u32,
    snap: &PaintSnapshot,
    pal: &ThemePalette,
    f_h1: HFONT,
    f_card_title: HFONT,
    f_body: HFONT,
    f_sub: HFONT,
) {
    draw_text_box(
        hdc,
        "Chuyển mã Clipboard, Spotlight & Cứu chữ gõ nhầm",
        RECT::new(c_left, pad, c_right, pad + scale_by_dpi(30, dpi)),
        f_h1,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let mut cur_y = pad + scale_by_dpi(44, dpi);
    let card_h = scale_by_dpi(56, dpi);
    let gap = scale_by_dpi(10, dpi);
    let inner = scale_by_dpi(14, dpi);
    let rad = scale_by_dpi(10, dpi);

    for (title, val) in [
        ("Bảng mã nguồn (Bấm để đổi):", snap.conv_src.label()),
        (
            "Bảng mã đích cần chuyển sang (Bấm để đổi):",
            snap.conv_dst.label(),
        ),
        (
            "Chuyển đổi HOA / thường (Bấm để đổi):",
            snap.conv_case.label(),
        ),
    ] {
        let box_rc = RECT::new(c_left, cur_y, c_right, cur_y + card_h);
        draw_round_box(hdc, box_rc, rad, pal.card_bg, Some(pal.border));
        draw_text_box(
            hdc,
            title,
            RECT::new(
                c_left + inner,
                cur_y,
                c_left + scale_by_dpi(340, dpi),
                cur_y + card_h,
            ),
            f_body,
            pal.text_secondary,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        let pill_rc = RECT::new(
            c_right - inner - scale_by_dpi(210, dpi),
            cur_y + scale_by_dpi(11, dpi),
            c_right - inner,
            cur_y + card_h - scale_by_dpi(11, dpi),
        );
        draw_pill_button(
            hdc,
            pill_rc,
            val,
            pal.accent_vn_soft,
            Some(pal.accent_vn),
            pal.text_primary,
            scale_by_dpi(8, dpi),
            f_card_title,
        );
        cur_y += card_h + gap;
    }

    cur_y += scale_by_dpi(2, dpi);
    let btn_h = scale_by_dpi(44, dpi);
    let strip_w = scale_by_dpi(190, dpi);
    draw_pill_button(
        hdc,
        RECT::new(c_left, cur_y, c_right - strip_w - gap, cur_y + btn_h),
        "Chuyển đổi Clipboard ngay (Ctrl+Shift+F6)",
        pal.accent_vn,
        None,
        pal.white,
        rad,
        f_card_title,
    );
    draw_pill_button(
        hdc,
        RECT::new(c_right - strip_w, cur_y, c_right, cur_y + btn_h),
        "Bỏ dấu Clipboard nhanh",
        pal.card_bg,
        Some(pal.border),
        pal.text_primary,
        rad,
        f_card_title,
    );

    cur_y += btn_h + scale_by_dpi(14, dpi);
    let col_w = ((c_right - c_left) - gap * 2) / 3;
    let tool_h = scale_by_dpi(88, dpi);
    let tool_cards = [
        (
            "Spotlight (Ctrl+Alt+Space)",
            "Lịch sử Clipboard RAM-Only & Kho ký tự đặc biệt",
            RECT::new(c_left, cur_y, c_left + col_w, cur_y + tool_h),
        ),
        (
            "Cứu chữ (Ctrl+Shift+R)",
            "Bôi đen chữ quên bật Việt để chuyển thành có dấu",
            RECT::new(
                c_left + col_w + gap,
                cur_y,
                c_left + col_w * 2 + gap,
                cur_y + tool_h,
            ),
        ),
        (
            "Sửa CapsLock (Ctrl+Shift+K)",
            "Đảo nhanh xIN CHÀO mỌI nGƯỜI về chuẩn câu",
            RECT::new(c_left + col_w * 2 + gap * 2, cur_y, c_right, cur_y + tool_h),
        ),
    ];

    for (title, sub, box_rc) in tool_cards {
        draw_round_box(hdc, box_rc, rad, pal.card_bg, Some(pal.border));
        draw_text_box(
            hdc,
            title,
            RECT::new(
                box_rc.left + scale_by_dpi(10, dpi),
                box_rc.top + scale_by_dpi(8, dpi),
                box_rc.right - scale_by_dpi(10, dpi),
                box_rc.top + scale_by_dpi(32, dpi),
            ),
            f_card_title,
            pal.accent_vn,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        draw_text_box(
            hdc,
            sub,
            RECT::new(
                box_rc.left + scale_by_dpi(10, dpi),
                box_rc.top + scale_by_dpi(34, dpi),
                box_rc.right - scale_by_dpi(10, dpi),
                box_rc.bottom - scale_by_dpi(8, dpi),
            ),
            f_sub,
            pal.text_secondary,
            DT_LEFT | DT_WORDBREAK,
        );
    }

    cur_y += tool_h + scale_by_dpi(14, dpi);
    let banner = RECT::new(c_left, cur_y, c_right, cur_y + scale_by_dpi(66, dpi));
    draw_round_box(hdc, banner, rad, pal.card_alt_bg, Some(pal.border));
    draw_text_box(
        hdc,
        &snap.status_msg,
        RECT::new(
            banner.left + inner,
            banner.top + scale_by_dpi(8, dpi),
            banner.right - inner,
            banner.bottom - scale_by_dpi(8, dpi),
        ),
        f_body,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_WORDBREAK,
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_tab_clicker_and_game(
    hdc: isize,
    c_left: i32,
    c_right: i32,
    pad: i32,
    dpi: u32,
    snap: &PaintSnapshot,
    pal: &ThemePalette,
    f_h1: HFONT,
    f_card_title: HFONT,
    f_body: HFONT,
    f_sub: HFONT,
) {
    let cfg = &snap.cfg;
    let running = is_auto_clicker_running();
    let count = auto_clicker_count();

    draw_text_box(
        hdc,
        "Auto Clicker thuần Rust (0% CPU khi nghỉ) & Chế độ Game Fullscreen",
        RECT::new(c_left, pad, c_right, pad + scale_by_dpi(30, dpi)),
        f_h1,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let mut cur_y = pad + scale_by_dpi(44, dpi);
    let row_h = scale_by_dpi(54, dpi);
    let gap = scale_by_dpi(10, dpi);
    let half_w = ((c_right - c_left) - gap) / 2;
    let rad = scale_by_dpi(10, dpi);
    let inner = scale_by_dpi(12, dpi);
    let sw_w = scale_by_dpi(42, dpi);
    let sw_h = scale_by_dpi(22, dpi);

    let r1_l = RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h);
    draw_round_box(hdc, r1_l, rad, pal.card_bg, Some(pal.border));
    let sw1 = RECT::new(
        r1_l.right - inner - sw_w,
        cur_y + (row_h - sw_h) / 2,
        r1_l.right - inner,
        cur_y + (row_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw1, cfg.clicker_hotkey_enabled, pal);
    draw_text_box(
        hdc,
        "Cho phép phím tắt Auto Clicker (Tắt mặc định)",
        RECT::new(
            r1_l.left + inner,
            cur_y + scale_by_dpi(4, dpi),
            sw1.left - 8,
            cur_y + row_h - scale_by_dpi(4, dpi),
        ),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_WORDBREAK,
    );

    let r1_r = RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h);
    draw_round_box(hdc, r1_r, rad, pal.card_bg, Some(pal.border));
    draw_text_box(
        hdc,
        "Phím tắt bật/tắt (Bấm để đổi):",
        RECT::new(
            r1_r.left + inner,
            cur_y,
            r1_r.right - scale_by_dpi(110, dpi),
            cur_y + row_h,
        ),
        f_body,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_pill_button(
        hdc,
        RECT::new(
            r1_r.right - inner - scale_by_dpi(88, dpi),
            cur_y + scale_by_dpi(11, dpi),
            r1_r.right - inner,
            cur_y + row_h - scale_by_dpi(11, dpi),
        ),
        cfg.clicker_hotkey_label(),
        pal.accent_vn_soft,
        Some(pal.accent_vn),
        pal.text_primary,
        scale_by_dpi(8, dpi),
        f_card_title,
    );
    cur_y += row_h + gap;

    let r2_l = RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h);
    draw_round_box(hdc, r2_l, rad, pal.card_bg, Some(pal.border));
    draw_text_box(
        hdc,
        "Nút chuột bấm:",
        RECT::new(
            r2_l.left + inner,
            cur_y,
            r2_l.right - scale_by_dpi(125, dpi),
            cur_y + row_h,
        ),
        f_body,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_pill_button(
        hdc,
        RECT::new(
            r2_l.right - inner - scale_by_dpi(116, dpi),
            cur_y + scale_by_dpi(11, dpi),
            r2_l.right - inner,
            cur_y + row_h - scale_by_dpi(11, dpi),
        ),
        cfg.clicker_button.label(),
        pal.card_alt_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(8, dpi),
        f_card_title,
    );

    let r2_r = RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h);
    draw_round_box(hdc, r2_r, rad, pal.card_bg, Some(pal.border));
    let sw2 = RECT::new(
        r2_r.right - inner - sw_w,
        cur_y + (row_h - sw_h) / 2,
        r2_r.right - inner,
        cur_y + (row_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw2, cfg.clicker_double, pal);
    draw_text_box(
        hdc,
        if cfg.clicker_double {
            "Kiểu bấm: Nhấp đúp (Double Click)"
        } else {
            "Kiểu bấm: Nhấp đơn (Single Click)"
        },
        RECT::new(r2_r.left + inner, cur_y, sw2.left - 8, cur_y + row_h),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    cur_y += row_h + gap;

    let interval_card_h = scale_by_dpi(78, dpi);
    let r3 = RECT::new(c_left, cur_y, c_right, cur_y + interval_card_h);
    draw_round_box(hdc, r3, rad, pal.card_bg, Some(pal.border));
    let int_lbl = format!(
        "Chu kỳ giữa mỗi lần bấm:  {} ms   (Ngưỡng an toàn tối thiểu >= 10 ms)",
        cfg.clicker_interval_ms
    );
    draw_text_box(
        hdc,
        &int_lbl,
        RECT::new(
            r3.left + inner,
            cur_y + scale_by_dpi(8, dpi),
            r3.right - inner,
            cur_y + scale_by_dpi(30, dpi),
        ),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let btn_y = cur_y + scale_by_dpi(36, dpi);
    let btn_h = scale_by_dpi(32, dpi);
    let presets: [(&str, i32, bool); 6] = [
        ("-10ms", 56, false),
        ("10ms", 56, cfg.clicker_interval_ms == 10),
        ("50ms", 56, cfg.clicker_interval_ms == 50),
        ("100ms", 62, cfg.clicker_interval_ms == 100),
        ("500ms", 62, cfg.clicker_interval_ms == 500),
        ("+50ms", 62, false),
    ];
    let mut bx = c_right - inner;
    for (lbl, bw_base, active) in presets.iter().rev() {
        let bw = scale_by_dpi(*bw_base, dpi);
        let l = bx - bw;
        draw_pill_button(
            hdc,
            RECT::new(l, btn_y, bx, btn_y + btn_h),
            lbl,
            if *active {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if *active { None } else { Some(pal.border) },
            if *active { pal.white } else { pal.text_primary },
            scale_by_dpi(7, dpi),
            f_sub,
        );
        bx = l - scale_by_dpi(6, dpi);
    }
    cur_y += interval_card_h + gap;

    let r4_l = RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h);
    draw_round_box(hdc, r4_l, rad, pal.card_bg, Some(pal.border));
    let rep_lbl = if cfg.clicker_repeat_count == 0 {
        "Vô hạn".to_string()
    } else {
        format!("{} lần", cfg.clicker_repeat_count)
    };
    draw_text_box(
        hdc,
        "Số lần lặp:",
        RECT::new(
            r4_l.left + inner,
            cur_y,
            r4_l.right - scale_by_dpi(110, dpi),
            cur_y + row_h,
        ),
        f_body,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_pill_button(
        hdc,
        RECT::new(
            r4_l.right - inner - scale_by_dpi(98, dpi),
            cur_y + scale_by_dpi(11, dpi),
            r4_l.right - inner,
            cur_y + row_h - scale_by_dpi(11, dpi),
        ),
        &rep_lbl,
        pal.card_alt_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(8, dpi),
        f_card_title,
    );

    let r4_r = RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h);
    draw_round_box(hdc, r4_r, rad, pal.card_bg, Some(pal.border));
    let loc_txt = if cfg.clicker_fixed_location {
        format!("Cố định tại ({}, {})", cfg.clicker_x, cfg.clicker_y)
    } else {
        "Theo vị trí con trỏ chuột".to_string()
    };
    draw_text_box(
        hdc,
        &loc_txt,
        RECT::new(
            r4_r.left + inner,
            cur_y,
            r4_r.right - scale_by_dpi(54, dpi),
            cur_y + row_h,
        ),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    let sw3 = RECT::new(
        r4_r.right - inner - sw_w,
        cur_y + (row_h - sw_h) / 2,
        r4_r.right - inner,
        cur_y + (row_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw3, cfg.clicker_fixed_location, pal);
    cur_y += row_h + gap;

    let pick_w = scale_by_dpi(210, dpi);
    let act_h = scale_by_dpi(48, dpi);
    draw_pill_button(
        hdc,
        RECT::new(c_left, cur_y, c_left + pick_w, cur_y + act_h),
        "Chọn điểm (X, Y) trên màn hình",
        pal.card_bg,
        Some(pal.border),
        pal.text_primary,
        rad,
        f_body,
    );
    let run_lbl = if running {
        format!("ĐANG CHẠY ({} lần) • Bấm để DỪNG (Shift+Esc)", count)
    } else {
        format!(
            "Bắt đầu Auto Clicker ({}) • Dừng khẩn cấp: Shift+Esc",
            cfg.clicker_hotkey_label()
        )
    };
    draw_pill_button(
        hdc,
        RECT::new(c_left + pick_w + gap, cur_y, c_right, cur_y + act_h),
        &run_lbl,
        if running {
            pal.accent_vn
        } else {
            pal.accent_en
        },
        None,
        pal.white,
        rad,
        f_card_title,
    );
    cur_y += act_h + gap;

    let fs_rc = RECT::new(c_left, cur_y, c_right, cur_y + row_h);
    draw_round_box(hdc, fs_rc, rad, pal.card_bg, Some(pal.border));
    let sw_fs = RECT::new(
        fs_rc.right - inner - sw_w,
        cur_y + (row_h - sw_h) / 2,
        fs_rc.right - inner,
        cur_y + (row_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw_fs, cfg.auto_english_in_fullscreen, pal);
    let fs_title = if snap.fullscreen {
        "Chế độ Game / Trình chiếu Fullscreen (Đang phát hiện Toàn màn hình)"
    } else {
        "Tự chuyển về Tiếng Anh [E] & ẩn Bong bóng khi vào Game / Trình chiếu Fullscreen"
    };
    draw_text_box(
        hdc,
        fs_title,
        RECT::new(
            fs_rc.left + inner,
            cur_y + scale_by_dpi(4, dpi),
            sw_fs.left - 8,
            cur_y + row_h - scale_by_dpi(4, dpi),
        ),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_WORDBREAK,
    );

    cur_y += row_h + gap;
    draw_text_box(
        hdc,
        &snap.status_msg,
        RECT::new(c_left, cur_y, c_right, cur_y + scale_by_dpi(38, dpi)),
        f_sub,
        pal.text_muted,
        DT_LEFT | DT_WORDBREAK,
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_tab_system_and_accessibility(
    hdc: isize,
    rc: RECT,
    c_left: i32,
    c_right: i32,
    pad: i32,
    dpi: u32,
    snap: &PaintSnapshot,
    pal: &ThemePalette,
    f_h1: HFONT,
    f_card_title: HFONT,
    f_body: HFONT,
    f_sub: HFONT,
) {
    draw_text_box(
        hdc,
        "Tối ưu Phần cứng (GPU & RAM), Sao lưu Hồ sơ & Trợ năng 1 chạm",
        RECT::new(c_left, pad, c_right, pad + scale_by_dpi(30, dpi)),
        f_h1,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let mut cur_y = pad + scale_by_dpi(42, dpi);
    let gap = scale_by_dpi(10, dpi);
    let rad = scale_by_dpi(12, dpi);
    let inner = scale_by_dpi(12, dpi);

    let hw_h = scale_by_dpi(176, dpi);
    let hw_rc = RECT::new(c_left, cur_y, c_right, cur_y + hw_h);
    draw_round_box(hdc, hw_rc, rad, pal.card_bg, Some(pal.border));
    draw_text_box(
        hdc,
        &snap.hw_summary,
        RECT::new(
            c_left + inner,
            cur_y + scale_by_dpi(10, dpi),
            c_right - inner,
            cur_y + scale_by_dpi(34, dpi),
        ),
        f_card_title,
        pal.accent_vn,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );
    draw_text_box(
        hdc,
        &format!(
            "Hồ sơ đang áp dụng: {}  •  Watchdog tự phục hồi Hook: {} lần",
            snap.active_profile.label(),
            hook_heal_count()
        ),
        RECT::new(
            c_left + inner,
            cur_y + scale_by_dpi(36, dpi),
            c_right - inner,
            cur_y + scale_by_dpi(58, dpi),
        ),
        f_sub,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let q_y = cur_y + scale_by_dpi(68, dpi);
    let q_h = scale_by_dpi(28, dpi);
    let q_lbl_w = scale_by_dpi(88, dpi);
    let q_gap = scale_by_dpi(6, dpi);
    draw_text_box(
        hdc,
        "Chất lượng:",
        RECT::new(c_left + inner, q_y, c_left + inner + q_lbl_w, q_y + q_h),
        f_body,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    let prefs = [
        (PerformancePreference::Auto, "Tự động (GPU & RAM)"),
        (PerformancePreference::HighQuality, "Cao"),
        (PerformancePreference::Balanced, "Cân bằng"),
        (PerformancePreference::UltraLight, "Siêu nhẹ"),
    ];
    let mut qx = c_left + inner + q_lbl_w;
    let q_avail = (c_right - inner - qx - q_gap * 3).max(160);
    let q_widths = [
        (q_avail * 36) / 100,
        (q_avail * 18) / 100,
        (q_avail * 22) / 100,
        q_avail - (q_avail * 36) / 100 - (q_avail * 18) / 100 - (q_avail * 22) / 100,
    ];
    for (i, (pref, lbl)) in prefs.iter().enumerate() {
        let active = snap.cfg.performance_preference == *pref;
        draw_pill_button(
            hdc,
            RECT::new(qx, q_y, qx + q_widths[i], q_y + q_h),
            lbl,
            if active {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if active { None } else { Some(pal.border) },
            if active { pal.white } else { pal.text_primary },
            scale_by_dpi(7, dpi),
            f_sub,
        );
        qx += q_widths[i] + q_gap;
    }

    let o_y = cur_y + scale_by_dpi(104, dpi);
    let o_lbl_w = scale_by_dpi(118, dpi);
    draw_text_box(
        hdc,
        "Cỡ bong bóng V/E:",
        RECT::new(c_left + inner, o_y, c_left + inner + o_lbl_w, o_y + q_h),
        f_body,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    let ox_start = c_left + inner + o_lbl_w;
    let o_avail = (c_right - inner - ox_start - q_gap * 2).max(180);
    let o_w = o_avail / 3;
    let mut ox = ox_start;
    for sz in [OrbSize::Small, OrbSize::Medium, OrbSize::Large] {
        let active = snap.cfg.orb_size == sz;
        draw_pill_button(
            hdc,
            RECT::new(ox, o_y, ox + o_w, o_y + q_h),
            sz.label(),
            if active {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if active { None } else { Some(pal.border) },
            if active { pal.white } else { pal.text_primary },
            scale_by_dpi(7, dpi),
            f_sub,
        );
        ox += o_w + q_gap;
    }

    let f_y = cur_y + scale_by_dpi(138, dpi);
    draw_text_box(
        hdc,
        "Độ mờ khi nghỉ:",
        RECT::new(c_left + inner, f_y, c_left + inner + o_lbl_w, f_y + q_h),
        f_body,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    let mut fx = ox_start;
    for op in [
        OrbIdleOpacity::Ghost78,
        OrbIdleOpacity::Half50,
        OrbIdleOpacity::Full100,
    ] {
        let active = snap.cfg.orb_idle_opacity == op;
        draw_pill_button(
            hdc,
            RECT::new(fx, f_y, fx + o_w, f_y + q_h),
            op.label(),
            if active {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if active { None } else { Some(pal.border) },
            if active { pal.white } else { pal.text_primary },
            scale_by_dpi(7, dpi),
            f_sub,
        );
        fx += o_w + q_gap;
    }
    cur_y += hw_h + gap;

    let util_h = scale_by_dpi(46, dpi);
    let c_width = c_right - c_left;
    let third_w = (c_width - gap * 2) / 3;
    draw_pill_button(
        hdc,
        RECT::new(c_left, cur_y, c_left + third_w, cur_y + util_h),
        "Xuất cài đặt (.json)",
        pal.card_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(10, dpi),
        f_card_title,
    );
    draw_pill_button(
        hdc,
        RECT::new(
            c_left + third_w + gap,
            cur_y,
            c_left + third_w * 2 + gap,
            cur_y + util_h,
        ),
        "Nhập cài đặt (.json)",
        pal.card_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(10, dpi),
        f_card_title,
    );
    let auto_rc = RECT::new(
        c_left + third_w * 2 + gap * 2,
        cur_y,
        c_right,
        cur_y + util_h,
    );
    draw_round_box(
        hdc,
        auto_rc,
        scale_by_dpi(10, dpi),
        pal.card_bg,
        Some(pal.border),
    );
    let sw_w = scale_by_dpi(40, dpi);
    let sw_h = scale_by_dpi(22, dpi);
    let sw_rc = RECT::new(
        auto_rc.right - scale_by_dpi(10, dpi) - sw_w,
        cur_y + (util_h - sw_h) / 2,
        auto_rc.right - scale_by_dpi(10, dpi),
        cur_y + (util_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw_rc, snap.cfg.autostart_windows, pal);
    draw_text_box(
        hdc,
        "Khởi động Windows",
        RECT::new(
            auto_rc.left + scale_by_dpi(10, dpi),
            cur_y,
            sw_rc.left - 6,
            cur_y + util_h,
        ),
        f_body,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    cur_y += util_h + gap;

    let col_w = (c_width - gap) / 2;
    let avail_h = (rc.bottom - pad - scale_by_dpi(46, dpi) - cur_y - gap).max(140);
    let row_h = avail_h / 2;

    let cards = [
        (
            "Bàn phím ảo Tiếng Việt 1 chạm",
            "Chọn nguyên âm rồi bấm chuột trực tiếp vào chữ có sẵn dấu, giữ nguyên con trỏ đang soạn.",
            "Mở Bàn phím ảo (Ctrl+Shift+F7)",
            RECT::new(c_left, cur_y, c_left + col_w, cur_y + row_h),
        ),
        (
            "Bảng chọn dấu nhanh bằng chuột",
            "Khung nổi thu gọn gồm 12 hàng nguyên âm Tiếng Việt và chữ Đ để chèn chữ 1 chạm.",
            "Mở Bảng chọn dấu",
            RECT::new(c_left + col_w + gap, cur_y, c_right, cur_y + row_h),
        ),
        (
            "Nói ra chữ Tiếng Việt 1 chạm",
            "Kích hoạt ngay bộ nhập liệu giọng nói Windows (Win+H) tại vị trí đang gõ.",
            "Bắt đầu Nói ra chữ",
            RECT::new(c_left, cur_y + row_h + gap, c_left + col_w, cur_y + row_h * 2 + gap),
        ),
        (
            "Bảng hướng dẫn gõ dấu trực quan",
            "Tra cứu chữ to, rõ ràng cho Telex, VNI, VIQR và tất cả phím tắt v2.0.",
            "Xem Bảng hướng dẫn",
            RECT::new(
                c_left + col_w + gap,
                cur_y + row_h + gap,
                c_right,
                cur_y + row_h * 2 + gap,
            ),
        ),
    ];

    for (title, desc, btn_txt, box_rc) in cards {
        draw_round_box(hdc, box_rc, rad, pal.card_bg, Some(pal.border));
        draw_text_box(
            hdc,
            title,
            RECT::new(
                box_rc.left + inner,
                box_rc.top + scale_by_dpi(8, dpi),
                box_rc.right - inner,
                box_rc.top + scale_by_dpi(28, dpi),
            ),
            f_card_title,
            pal.text_primary,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        let btn_h = scale_by_dpi(30, dpi);
        let btn_rc = RECT::new(
            box_rc.left + inner,
            box_rc.bottom - scale_by_dpi(8, dpi) - btn_h,
            box_rc.right - inner,
            box_rc.bottom - scale_by_dpi(8, dpi),
        );
        draw_text_box(
            hdc,
            desc,
            RECT::new(
                box_rc.left + inner,
                box_rc.top + scale_by_dpi(30, dpi),
                box_rc.right - inner,
                btn_rc.top - scale_by_dpi(4, dpi),
            ),
            f_sub,
            pal.text_secondary,
            DT_LEFT | DT_WORDBREAK,
        );
        draw_pill_button(
            hdc,
            btn_rc,
            btn_txt,
            pal.accent_vn,
            None,
            pal.white,
            scale_by_dpi(8, dpi),
            f_card_title,
        );
    }

    let foot_rc = RECT::new(
        c_left,
        rc.bottom - pad - scale_by_dpi(36, dpi),
        c_right,
        rc.bottom - pad,
    );
    draw_round_box(
        hdc,
        foot_rc,
        scale_by_dpi(8, dpi),
        pal.card_alt_bg,
        Some(pal.border),
    );
    draw_text_box(
        hdc,
        &snap.status_msg,
        RECT::new(
            foot_rc.left + inner,
            foot_rc.top,
            foot_rc.right - inner,
            foot_rc.bottom,
        ),
        f_sub,
        pal.text_muted,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );
}
