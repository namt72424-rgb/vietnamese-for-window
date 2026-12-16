use std::sync::atomic::{AtomicI32, AtomicIsize, AtomicU32, Ordering};

use crate::config::{
    AppConfig, InputMethod, OrbIdleOpacity, OrbSize, OutputCharset, PerformancePreference,
};
use crate::engine::converter::{CaseTransform, TextEncoding};
use crate::platform::compat::{get_window_dpi, scale_by_dpi};
use crate::platform::hardware::PerformanceProfile;
use crate::platform::{
    to_wide_null, CreateWindowExW, GetClientRect, GetWindowTextLengthW, GetWindowTextW, MoveWindow,
    SendMessageW, SetWindowTextW, ShowWindow, ES_AUTOHSCROLL, HFONT, HWND, RECT, SW_HIDE, SW_SHOW,
    WM_SETFONT, WS_BORDER, WS_CHILD, WS_TABSTOP,
};
use crate::ui::theme::create_font;

pub const MAIN_WINDOW_CLASS: &str = "VFW_MainControlWindow";
pub const HIDDEN_OWNER_CLASS: &str = "VFW_HiddenOwner";
pub const TIMER_FOREGROUND_SYNC: usize = 701;
pub const TIMER_RESTORE_CLIPBOARD: usize = 702;

pub static HIDDEN_OWNER_HWND: AtomicIsize = AtomicIsize::new(0);
pub static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_SANDBOX_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_TRIGGER_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_EXPANSION_HWND: AtomicIsize = AtomicIsize::new(0);
#[cfg(not(feature = "auto-clicker"))]
pub static EDIT_GAME_EXE_HWND: AtomicIsize = AtomicIsize::new(0);
pub static EDIT_FONT: AtomicIsize = AtomicIsize::new(0);
pub static ACTIVE_TAB: AtomicI32 = AtomicI32::new(0);
pub static HOVER_ID: AtomicI32 = AtomicI32::new(-1);
pub static LAST_DISPLAYED_WPM: AtomicU32 = AtomicU32::new(0);
pub static WM_TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy)]
pub enum UiAction {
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
    #[cfg(feature = "auto-clicker")]
    ToggleClickerHotkeyEnabled,
    #[cfg(feature = "auto-clicker")]
    CycleClickerHotkey,
    #[cfg(feature = "auto-clicker")]
    CycleClickerButton,
    #[cfg(feature = "auto-clicker")]
    ToggleClickerDouble,
    #[cfg(feature = "auto-clicker")]
    AdjustClickerInterval(i64),
    #[cfg(feature = "auto-clicker")]
    SetClickerInterval(u64),
    #[cfg(feature = "auto-clicker")]
    CycleClickerRepeat,
    #[cfg(feature = "auto-clicker")]
    ToggleClickerFixedLocation,
    #[cfg(feature = "auto-clicker")]
    PickClickerPoint,
    #[cfg(feature = "auto-clicker")]
    ToggleAutoClickerNow,
    ToggleFullscreenAutoEnglish,
    ToggleSuspendHookInGames,
    #[cfg(not(feature = "auto-clicker"))]
    AddGameExclusionFromInput,
    #[cfg(not(feature = "auto-clicker"))]
    DeleteGameExclusion(usize),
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

pub struct HitZone {
    pub rect: RECT,
    pub action: UiAction,
}

pub struct PaintSnapshot {
    pub cfg: AppConfig,
    pub conv_src: TextEncoding,
    pub conv_dst: TextEncoding,
    pub conv_case: CaseTransform,
    pub status_msg: String,
    pub hw_summary: String,
    pub active_profile: PerformanceProfile,
    pub wpm: u32,
    pub total_words: u64,
    pub vn_pct: u32,
    pub macros_used: u64,
    pub retro_fixes: u64,
    pub fullscreen: bool,
    pub protected_game: bool,
    pub hook_suspended: bool,
    pub current_fg_exe: String,
}

pub fn create_child_edits(parent: HWND, hinst: isize, dpi: u32) {
    let edit_cls = to_wide_null("EDIT");
    let empty = to_wide_null("");
    let style = WS_CHILD | WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL;

    // SAFETY: Creates owned child `EDIT` controls parented to valid `parent` window and assigns an owned GDI font tracked in `EDIT_FONT`.
    unsafe {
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

        #[cfg(not(feature = "auto-clicker"))]
        let game_exe = CreateWindowExW(
            0,
            edit_cls.as_ptr(),
            empty.as_ptr(),
            style,
            0,
            0,
            200,
            28,
            parent,
            3103,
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
        #[cfg(not(feature = "auto-clicker"))]
        if game_exe != 0 {
            SendMessageW(game_exe, WM_SETFONT, font as usize, 1);
            EDIT_GAME_EXE_HWND.store(game_exe, Ordering::SeqCst);
        }

        EDIT_SANDBOX_HWND.store(sandbox, Ordering::SeqCst);
        EDIT_TRIGGER_HWND.store(trig, Ordering::SeqCst);
        EDIT_EXPANSION_HWND.store(exp, Ordering::SeqCst);
    }
}

pub fn read_edit_text(edit_hwnd: HWND) -> String {
    if edit_hwnd == 0 {
        return String::new();
    }
    // SAFETY: Queries UTF-16 character length and copies text into a pre-sized buffer for a valid EDIT child `HWND`.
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

pub fn clear_edit_text(edit_hwnd: HWND) {
    if edit_hwnd != 0 {
        let empty = to_wide_null("");
        // SAFETY: `empty` is null-terminated UTF-16 and `edit_hwnd` is an existing child control.
        unsafe {
            SetWindowTextW(edit_hwnd, empty.as_ptr());
        }
    }
}

pub fn sandbox_rects(rc: RECT, dpi: u32) -> (RECT, RECT, RECT) {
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

pub fn macro_input_rects(rc: RECT, dpi: u32) -> (RECT, RECT, RECT) {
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

#[cfg(not(feature = "auto-clicker"))]
pub fn game_exclusion_input_rects(rc: RECT, dpi: u32) -> (RECT, RECT, RECT) {
    let sidebar_w = scale_by_dpi(225, dpi);
    let pad = scale_by_dpi(18, dpi);
    let content_left = sidebar_w + pad;
    let content_right = (rc.right - pad).max(content_left + 320);

    let card_top = pad + scale_by_dpi(216, dpi);
    let inner = scale_by_dpi(14, dpi);
    let input_top = card_top + scale_by_dpi(36, dpi);
    let input_h = scale_by_dpi(32, dpi);
    let btn_w = scale_by_dpi(148, dpi);
    let gap = scale_by_dpi(10, dpi);

    let r_card = RECT::new(
        content_left,
        card_top,
        content_right,
        card_top + scale_by_dpi(80, dpi),
    );
    let r_btn = RECT::new(
        content_right - inner - btn_w,
        input_top,
        content_right - inner,
        input_top + input_h,
    );
    let r_edit = RECT::new(
        content_left + inner,
        input_top,
        (r_btn.left - gap).max(content_left + inner + 120),
        input_top + input_h,
    );
    (r_card, r_edit, r_btn)
}

pub fn layout_child_edits(hwnd: HWND) {
    let sandbox = EDIT_SANDBOX_HWND.load(Ordering::SeqCst);
    let trig = EDIT_TRIGGER_HWND.load(Ordering::SeqCst);
    let exp = EDIT_EXPANSION_HWND.load(Ordering::SeqCst);
    #[cfg(not(feature = "auto-clicker"))]
    let game_exe = EDIT_GAME_EXE_HWND.load(Ordering::SeqCst);
    let tab = ACTIVE_TAB.load(Ordering::SeqCst);

    let mut rc = RECT::default();
    // SAFETY: `hwnd` is our main window and `rc` is stack-allocated.
    unsafe {
        GetClientRect(hwnd, &mut rc);
    }
    let dpi = get_window_dpi(hwnd);

    // SAFETY: Repositions and toggles visibility of valid owned child EDIT windows within client bounds.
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

        #[cfg(not(feature = "auto-clicker"))]
        if game_exe != 0 {
            if tab == 3 {
                let (_, r_edit, _) = game_exclusion_input_rects(rc, dpi);
                MoveWindow(
                    game_exe,
                    r_edit.left,
                    r_edit.top,
                    r_edit.width(),
                    r_edit.height(),
                    1,
                );
                ShowWindow(game_exe, SW_SHOW);
            } else {
                ShowWindow(game_exe, SW_HIDE);
            }
        }
    }
}
