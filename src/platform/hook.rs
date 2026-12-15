use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::config::{AppConfig, ToggleShortcut};
use crate::engine::converter::{CaseTransform, TextEncoding};
use crate::engine::{EngineAction, InputEngine};
use crate::platform::app_detect::ForegroundTracker;
use crate::platform::auto_clicker::{
    complete_screen_point_pick, is_auto_clicker_running, is_picking_screen_point, stop_auto_clicker,
};
use crate::platform::clipboard::wipe_ram_clipboard_history;
use crate::platform::hardware::{HardwareReport, PerformanceProfile};
use crate::platform::sender::send_replacement;
use crate::platform::{
    CallNextHookEx, GetAsyncKeyState, GetKeyState, GetModuleHandleW, PostMessageW,
    SetWindowsHookExW, UnhookWindowsHookEx, HC_ACTION, HHOOK, HWND, KBDLLHOOKSTRUCT, LPARAM,
    LRESULT, MSLLHOOKSTRUCT, VFW_AUTOCLICK_MAGIC, VFW_SYNTHETIC_MAGIC, VK_ADD, VK_BACK, VK_CAPITAL,
    VK_CONTROL, VK_DECIMAL, VK_DELETE, VK_DIVIDE, VK_DOWN, VK_END, VK_ESCAPE, VK_F1, VK_F10,
    VK_F24, VK_F5, VK_F6, VK_F7, VK_HOME, VK_INSERT, VK_K, VK_LCONTROL, VK_LEFT, VK_LMENU,
    VK_LSHIFT, VK_LWIN, VK_MENU, VK_MULTIPLY, VK_NEXT, VK_NUMPAD0, VK_NUMPAD9, VK_OEM_1, VK_OEM_2,
    VK_OEM_3, VK_OEM_4, VK_OEM_5, VK_OEM_6, VK_OEM_7, VK_OEM_COMMA, VK_OEM_MINUS, VK_OEM_PERIOD,
    VK_OEM_PLUS, VK_PRIOR, VK_R, VK_RCONTROL, VK_RETURN, VK_RIGHT, VK_RMENU, VK_RSHIFT, VK_RWIN,
    VK_SHIFT, VK_SPACE, VK_SUBTRACT, VK_TAB, VK_UP, VK_Z, WH_KEYBOARD_LL, WH_MOUSE_LL,
    WM_APP_CAPS_FIX, WM_APP_CONVERT_CLIPBOARD, WM_APP_POINT_PICKED, WM_APP_REFRESH_UI,
    WM_APP_RETRO_FIX, WM_APP_SHOW_CARET_BADGE, WM_APP_SHOW_MAIN, WM_APP_STOP_AUTOCLICK,
    WM_APP_TOGGLE_AUTOCLICK, WM_APP_TOGGLE_OSK, WM_APP_TOGGLE_PALETTE, WM_APP_TOGGLE_VE,
    WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_RBUTTONDOWN, WM_SYSKEYDOWN,
    WM_SYSKEYUP, WPARAM,
};

pub struct SharedAppState {
    pub config: AppConfig,
    pub engine: InputEngine,
    pub foreground: ForegroundTracker,
    pub hardware: HardwareReport,
    pub own_pid: u32,
    pub conv_source: TextEncoding,
    pub conv_target: TextEncoding,
    pub conv_case: CaseTransform,
    pub status_banner: String,
    pub osk_selected_vowel: usize,
    pub osk_uppercase: bool,
    pub accent_uppercase: bool,
    pub clipboard_history: Vec<String>,
    pub fullscreen_active: bool,
    pub pre_fullscreen_vn: Option<bool>,
    pub pending_clipboard_restore: Option<String>,
}

impl SharedAppState {
    pub fn effective_performance_profile(&self) -> PerformanceProfile {
        self.hardware
            .effective_profile(self.config.performance_preference)
    }

    pub fn wipe_sensitive_ram(&mut self) {
        self.engine.reset();
        wipe_ram_clipboard_history(&mut self.clipboard_history);
        if let Some(mut saved) = self.pending_clipboard_restore.take() {
            unsafe {
                saved.as_bytes_mut().fill(0);
            }
        }
    }
}

static APP_STATE: OnceLock<Mutex<SharedAppState>> = OnceLock::new();
static CONTROLLER_HWND: AtomicIsize = AtomicIsize::new(0);
static KEYBOARD_HOOK: AtomicIsize = AtomicIsize::new(0);
static MOUSE_HOOK: AtomicIsize = AtomicIsize::new(0);
static CTRL_SHIFT_ARMED: AtomicBool = AtomicBool::new(false);
static HOOK_HEAL_COUNT: AtomicU64 = AtomicU64::new(0);

pub fn init_shared_state(config: AppConfig, hardware: HardwareReport) {
    let own_pid = std::process::id();
    let _ = APP_STATE.set(Mutex::new(SharedAppState {
        config,
        engine: InputEngine::new(),
        foreground: ForegroundTracker::new(),
        hardware,
        own_pid,
        conv_source: TextEncoding::Auto,
        conv_target: TextEncoding::Unicode,
        conv_case: CaseTransform::Unchanged,
        status_banner: "Flagship v2.0 — 100% Offline, Bảo mật RAM-Only & Tự phục hồi Hook."
            .to_string(),
        osk_selected_vowel: 0,
        osk_uppercase: false,
        accent_uppercase: false,
        clipboard_history: Vec::with_capacity(20),
        fullscreen_active: false,
        pre_fullscreen_vn: None,
        pending_clipboard_restore: None,
    }));
}

pub fn with_state<R>(f: impl FnOnce(&mut SharedAppState) -> R) -> Option<R> {
    let lock = APP_STATE.get()?;
    let mut guard = lock.lock().ok()?;
    Some(f(&mut guard))
}

pub fn try_with_state<R>(f: impl FnOnce(&mut SharedAppState) -> R) -> Option<R> {
    let lock = APP_STATE.get()?;
    let mut guard = lock.try_lock().ok()?;
    Some(f(&mut guard))
}

pub fn set_controller_hwnd(hwnd: HWND) {
    CONTROLLER_HWND.store(hwnd, Ordering::SeqCst);
}

pub fn controller_hwnd() -> HWND {
    CONTROLLER_HWND.load(Ordering::SeqCst)
}

pub fn hook_heal_count() -> u64 {
    HOOK_HEAL_COUNT.load(Ordering::Relaxed)
}

pub fn install_global_hooks() -> bool {
    unsafe {
        let hmod = GetModuleHandleW(std::ptr::null());
        let kb = SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_keyboard_proc), hmod, 0);
        if kb == 0 {
            return false;
        }
        KEYBOARD_HOOK.store(kb, Ordering::SeqCst);

        let ms = SetWindowsHookExW(WH_MOUSE_LL, Some(low_level_mouse_proc), hmod, 0);
        if ms != 0 {
            MOUSE_HOOK.store(ms, Ordering::SeqCst);
        }
        true
    }
}

pub fn uninstall_global_hooks() {
    let kb = KEYBOARD_HOOK.swap(0, Ordering::SeqCst);
    if kb != 0 {
        unsafe {
            UnhookWindowsHookEx(kb as HHOOK);
        }
    }
    let ms = MOUSE_HOOK.swap(0, Ordering::SeqCst);
    if ms != 0 {
        unsafe {
            UnhookWindowsHookEx(ms as HHOOK);
        }
    }
}

pub fn reinstall_global_hooks() -> bool {
    CTRL_SHIFT_ARMED.store(false, Ordering::SeqCst);
    let _ = try_with_state(|st| st.engine.reset());
    uninstall_global_hooks();
    let ok = install_global_hooks();
    if ok {
        HOOK_HEAL_COUNT.fetch_add(1, Ordering::Relaxed);
    }
    ok
}

pub fn are_hooks_installed() -> bool {
    KEYBOARD_HOOK.load(Ordering::SeqCst) != 0
}

fn is_vk_down(vk: u32) -> bool {
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

fn is_caps_lock_on() -> bool {
    unsafe { (GetKeyState(VK_CAPITAL as i32) & 0x0001) != 0 }
}

fn is_ctrl_modifier(vk: u32) -> bool {
    matches!(vk, VK_CONTROL | VK_LCONTROL | VK_RCONTROL)
}

fn is_shift_modifier(vk: u32) -> bool {
    matches!(vk, VK_SHIFT | VK_LSHIFT | VK_RSHIFT)
}

fn is_alt_modifier(vk: u32) -> bool {
    matches!(vk, VK_MENU | VK_LMENU | VK_RMENU)
}

fn is_win_modifier(vk: u32) -> bool {
    matches!(vk, VK_LWIN | VK_RWIN)
}

unsafe extern "system" fn low_level_mouse_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    let hook = MOUSE_HOOK.load(Ordering::Relaxed);
    if n_code == HC_ACTION && l_param != 0 {
        let ms = &*(l_param as *const MSLLHOOKSTRUCT);
        if ms.dw_extra_info == VFW_AUTOCLICK_MAGIC || ms.dw_extra_info == VFW_SYNTHETIC_MAGIC {
            return CallNextHookEx(hook, n_code, w_param, l_param);
        }

        let msg = w_param as u32;
        if msg == WM_LBUTTONDOWN
            && is_picking_screen_point()
            && complete_screen_point_pick(ms.pt.x, ms.pt.y)
        {
            let target = controller_hwnd();
            if target != 0 {
                PostMessageW(target, WM_APP_POINT_PICKED, 0, 0);
            }
            return 1;
        }

        if matches!(msg, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
            let _ = try_with_state(|st| {
                st.engine.reset();
            });
        }
    }
    CallNextHookEx(hook, n_code, w_param, l_param)
}

unsafe extern "system" fn low_level_keyboard_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    let hook = KEYBOARD_HOOK.load(Ordering::Relaxed);
    if n_code != HC_ACTION || l_param == 0 {
        return CallNextHookEx(hook, n_code, w_param, l_param);
    }

    let kb = &*(l_param as *const KBDLLHOOKSTRUCT);
    if kb.dw_extra_info == VFW_SYNTHETIC_MAGIC || kb.dw_extra_info == VFW_AUTOCLICK_MAGIC {
        return CallNextHookEx(hook, n_code, w_param, l_param);
    }

    let msg = w_param as u32;
    let is_keydown = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
    let is_keyup = msg == WM_KEYUP || msg == WM_SYSKEYUP;
    let vk = kb.vk_code;

    let ctrl_held =
        is_ctrl_modifier(vk) && is_keydown || (!is_ctrl_modifier(vk) && is_vk_down(VK_CONTROL));
    let shift_held =
        is_shift_modifier(vk) && is_keydown || (!is_shift_modifier(vk) && is_vk_down(VK_SHIFT));
    let alt_held =
        is_alt_modifier(vk) && is_keydown || (!is_alt_modifier(vk) && is_vk_down(VK_MENU));
    let win_held = is_win_modifier(vk) && is_keydown
        || (!is_win_modifier(vk) && (is_vk_down(VK_LWIN) || is_vk_down(VK_RWIN)));

    if is_keydown {
        if (is_ctrl_modifier(vk) && is_vk_down(VK_SHIFT))
            || (is_shift_modifier(vk) && is_vk_down(VK_CONTROL))
        {
            if !alt_held && !win_held {
                CTRL_SHIFT_ARMED.store(true, Ordering::SeqCst);
            }
        } else if !is_ctrl_modifier(vk) && !is_shift_modifier(vk) {
            CTRL_SHIFT_ARMED.store(false, Ordering::SeqCst);
        }
    } else if is_keyup
        && (is_ctrl_modifier(vk) || is_shift_modifier(vk))
        && CTRL_SHIFT_ARMED.swap(false, Ordering::SeqCst)
    {
        let uses_ctrl_shift =
            try_with_state(|st| st.config.toggle_shortcut == ToggleShortcut::CtrlShift)
                .unwrap_or(false);
        if uses_ctrl_shift {
            let target = controller_hwnd();
            if target != 0 {
                PostMessageW(target, WM_APP_TOGGLE_VE, 0, 0);
            }
        }
    }

    if !is_keydown {
        return CallNextHookEx(hook, n_code, w_param, l_param);
    }

    if is_ctrl_modifier(vk) || is_shift_modifier(vk) || is_alt_modifier(vk) || is_win_modifier(vk) {
        return CallNextHookEx(hook, n_code, w_param, l_param);
    }

    let target = controller_hwnd();

    if shift_held
        && !ctrl_held
        && !alt_held
        && !win_held
        && vk == VK_ESCAPE
        && is_auto_clicker_running()
        && stop_auto_clicker()
    {
        if target != 0 {
            PostMessageW(target, WM_APP_STOP_AUTOCLICK, 0, 0);
        }
        return 1;
    }

    if !ctrl_held && !shift_held && !alt_held && !win_held && (VK_F6..=VK_F10).contains(&vk) {
        let matches_clicker_hk = try_with_state(|st| {
            st.config.clicker_hotkey_enabled && st.config.clicker_hotkey_vk == vk
        })
        .unwrap_or(false);
        if matches_clicker_hk && target != 0 {
            PostMessageW(target, WM_APP_TOGGLE_AUTOCLICK, 0, 0);
            return 1;
        }
    }

    if ctrl_held && alt_held && !shift_held && !win_held && vk == VK_SPACE && target != 0 {
        PostMessageW(target, WM_APP_TOGGLE_PALETTE, 0, 0);
        return 1;
    }

    if ctrl_held && shift_held && !alt_held && !win_held && target != 0 {
        match vk {
            VK_F6 => {
                PostMessageW(target, WM_APP_CONVERT_CLIPBOARD, 0, 0);
                return 1;
            }
            VK_F5 => {
                PostMessageW(target, WM_APP_SHOW_MAIN, 0, 0);
                return 1;
            }
            VK_F7 => {
                PostMessageW(target, WM_APP_TOGGLE_OSK, 0, 0);
                return 1;
            }
            VK_R => {
                PostMessageW(target, WM_APP_RETRO_FIX, 0, 0);
                return 1;
            }
            VK_K => {
                PostMessageW(target, WM_APP_CAPS_FIX, 0, 0);
                return 1;
            }
            _ => {}
        }
    }

    if alt_held && !ctrl_held && !shift_held && !win_held && vk == VK_Z {
        let uses_alt_z =
            try_with_state(|st| st.config.toggle_shortcut == ToggleShortcut::AltZ).unwrap_or(false);
        if uses_alt_z {
            if target != 0 {
                PostMessageW(target, WM_APP_TOGGLE_VE, 0, 0);
            }
            return 1;
        }
    }

    if ctrl_held || alt_held || win_held {
        let _ = try_with_state(|st| st.engine.reset());
        return CallNextHookEx(hook, n_code, w_param, l_param);
    }

    let outcome = try_with_state(|st| {
        if let Some(new_exe) = st.foreground.poll_foreground_change(st.own_pid) {
            st.engine.reset();
            if st.config.smart_per_app_memory && !st.fullscreen_active {
                if let Some(saved_mode) = st.config.get_app_mode(&new_exe) {
                    if st.config.vietnamese_enabled != saved_mode {
                        st.config.vietnamese_enabled = saved_mode;
                        if target != 0 {
                            PostMessageW(target, WM_APP_REFRESH_UI, 0, 0);
                            PostMessageW(target, WM_APP_SHOW_CARET_BADGE, 0, 0);
                        }
                    }
                }
            }
        }

        if vk == VK_BACK {
            return Some(st.engine.process_backspace());
        }

        if vk == VK_RETURN || vk == VK_TAB {
            if let Some((bs, text)) = st.engine.process_control_boundary(&st.config) {
                send_replacement(bs, &text);
            } else {
                st.engine.reset();
            }
            return Some(EngineAction::PassThrough);
        }

        if is_navigation_or_function_vk(vk) {
            st.engine.reset();
            return Some(EngineAction::PassThrough);
        }

        let caps = is_caps_lock_on();
        if let Some(ch) = translate_vk_to_char(vk, shift_held, caps) {
            return Some(st.engine.process_char(ch, &st.config));
        }

        None
    })
    .flatten();

    if let Some(EngineAction::Replace { backspaces, text }) = outcome {
        send_replacement(backspaces, &text);
        return 1;
    }

    CallNextHookEx(hook, n_code, w_param, l_param)
}

fn is_navigation_or_function_vk(vk: u32) -> bool {
    matches!(
        vk,
        VK_ESCAPE
            | VK_PRIOR
            | VK_NEXT
            | VK_END
            | VK_HOME
            | VK_LEFT
            | VK_UP
            | VK_RIGHT
            | VK_DOWN
            | VK_INSERT
            | VK_DELETE
    ) || (VK_F1..=VK_F24).contains(&vk)
}

pub fn translate_vk_to_char(vk: u32, shift: bool, caps_lock: bool) -> Option<char> {
    if (0x41..=0x5A).contains(&vk) {
        let upper = shift ^ caps_lock;
        let base = (vk as u8) as char;
        return Some(if upper {
            base
        } else {
            base.to_ascii_lowercase()
        });
    }

    if (0x30..=0x39).contains(&vk) {
        if !shift {
            return Some((vk as u8) as char);
        }
        let sym = match vk {
            0x30 => ')',
            0x31 => '!',
            0x32 => '@',
            0x33 => '#',
            0x34 => '$',
            0x35 => '%',
            0x36 => '^',
            0x37 => '&',
            0x38 => '*',
            0x39 => '(',
            _ => return None,
        };
        return Some(sym);
    }

    if (VK_NUMPAD0..=VK_NUMPAD9).contains(&vk) {
        return Some((b'0' + (vk - VK_NUMPAD0) as u8) as char);
    }

    let mapped = match vk {
        VK_SPACE => ' ',
        VK_MULTIPLY => '*',
        VK_ADD => '+',
        VK_SUBTRACT => '-',
        VK_DECIMAL => '.',
        VK_DIVIDE => '/',
        VK_OEM_1 => {
            if shift {
                ':'
            } else {
                ';'
            }
        }
        VK_OEM_PLUS => {
            if shift {
                '+'
            } else {
                '='
            }
        }
        VK_OEM_COMMA => {
            if shift {
                '<'
            } else {
                ','
            }
        }
        VK_OEM_MINUS => {
            if shift {
                '_'
            } else {
                '-'
            }
        }
        VK_OEM_PERIOD => {
            if shift {
                '>'
            } else {
                '.'
            }
        }
        VK_OEM_2 => {
            if shift {
                '?'
            } else {
                '/'
            }
        }
        VK_OEM_3 => {
            if shift {
                '~'
            } else {
                '`'
            }
        }
        VK_OEM_4 => {
            if shift {
                '{'
            } else {
                '['
            }
        }
        VK_OEM_5 => {
            if shift {
                '|'
            } else {
                '\\'
            }
        }
        VK_OEM_6 => {
            if shift {
                '}'
            } else {
                ']'
            }
        }
        VK_OEM_7 => {
            if shift {
                '"'
            } else {
                '\''
            }
        }
        _ => return None,
    };

    Some(mapped)
}
