use crate::platform::app_detect::query_process_exe_basename;
use crate::platform::compat::query_user_notification_state;
use crate::platform::{
    GetClassNameW, GetDesktopWindow, GetForegroundWindow, GetMonitorInfoW, GetShellWindow,
    GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, MonitorFromWindow, DWORD, GWL_STYLE,
    HWND, MONITORINFO, MONITOR_DEFAULTTONEAREST, RECT, WS_CAPTION,
};

pub const BUILTIN_PROTECTED_GAME_PROCESSES: &[&str] = &[
    "valorant.exe",
    "valorant-win64-shipping.exe",
    "riotclientservices.exe",
    "league of legends.exe",
    "leagueclient.exe",
    "leagueclientux.exe",
    "cs2.exe",
    "csgo.exe",
    "dota2.exe",
    "fortniteclient-win64-shipping.exe",
    "r5apex.exe",
    "tslgame.exe",
    "genshinimpact.exe",
    "yuanshen.exe",
    "starrail.exe",
    "zenlesszonezero.exe",
    "client-win64-shipping.exe",
    "robloxplayerbeta.exe",
    "overwatch.exe",
    "cod.exe",
    "gta5.exe",
    "eldenring.exe",
    "fc24.exe",
    "fc25.exe",
    "naraka.exe",
    "crossfire.exe",
    "audition.exe",
    "fo4.exe",
    "garena.exe",
    "easyanticheat_eos.exe",
    "beservice.exe",
    "vgtray.exe",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameHookDirective {
    KeepActive,
    SuspendForGame,
}

pub fn is_protected_game_process(exe_name: &str, custom_exclusions: &[String]) -> bool {
    let normalized = exe_name.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return false;
    }
    if BUILTIN_PROTECTED_GAME_PROCESSES.contains(&normalized.as_str()) {
        return true;
    }
    custom_exclusions
        .iter()
        .any(|custom| custom.trim().eq_ignore_ascii_case(&normalized))
}

pub fn evaluate_game_mode_directive(
    is_fullscreen: bool,
    is_protected_game: bool,
    suspend_hook_in_games: bool,
) -> GameHookDirective {
    if suspend_hook_in_games && (is_fullscreen || is_protected_game) {
        GameHookDirective::SuspendForGame
    } else {
        GameHookDirective::KeepActive
    }
}

pub fn detect_foreground_protected_game(own_pid: u32, custom_exclusions: &[String]) -> bool {
    // SAFETY: `GetForegroundWindow` and `GetWindowThreadProcessId` query foreground PID without modifying external state.
    unsafe {
        let fg = GetForegroundWindow();
        if fg == 0 || fg == GetDesktopWindow() || fg == GetShellWindow() {
            return false;
        }
        let mut pid: DWORD = 0;
        GetWindowThreadProcessId(fg, &mut pid);
        if pid == 0 || pid == own_pid {
            return false;
        }
        if let Some(exe) = query_process_exe_basename(pid) {
            return is_protected_game_process(&exe, custom_exclusions);
        }
    }
    false
}

pub fn is_fullscreen_game_or_presentation(own_pid: u32) -> bool {
    if let Some(qstate) = query_user_notification_state() {
        if qstate == 3 || qstate == 4 {
            return true;
        }
    }

    // SAFETY: Inspects foreground window style, bounding rectangle, and monitor bounds for exclusive fullscreen detection.
    unsafe {
        let fg = GetForegroundWindow();
        if fg == 0 || fg == GetDesktopWindow() || fg == GetShellWindow() {
            return false;
        }

        let mut pid: DWORD = 0;
        GetWindowThreadProcessId(fg, &mut pid);
        if pid == 0 || pid == own_pid {
            return false;
        }

        if is_shell_background_class(fg) {
            return false;
        }

        let style = GetWindowLongW(fg, GWL_STYLE) as u32;
        if (style & WS_CAPTION) == WS_CAPTION {
            return false;
        }

        let mut wnd_rc = RECT::default();
        if GetWindowRect(fg, &mut wnd_rc) == 0 {
            return false;
        }

        let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
        if mon == 0 {
            return false;
        }

        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cb_size = std::mem::size_of::<MONITORINFO>() as DWORD;
        if GetMonitorInfoW(mon, &mut mi) == 0 {
            return false;
        }

        wnd_rc.left <= mi.rc_monitor.left
            && wnd_rc.top <= mi.rc_monitor.top
            && wnd_rc.right >= mi.rc_monitor.right
            && wnd_rc.bottom >= mi.rc_monitor.bottom
            && mi.rc_monitor.width() >= 640
            && mi.rc_monitor.height() >= 480
    }
}

unsafe fn is_shell_background_class(hwnd: HWND) -> bool {
    let mut cls_buf = [0u16; 64];
    let len = GetClassNameW(hwnd, cls_buf.as_mut_ptr(), cls_buf.len() as i32);
    if len <= 0 {
        return false;
    }
    let name = String::from_utf16_lossy(&cls_buf[..len as usize]);
    matches!(
        name.as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    )
}
