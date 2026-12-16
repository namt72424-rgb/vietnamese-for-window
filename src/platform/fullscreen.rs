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

pub const KNOWN_DESKTOP_PRODUCTIVITY_APPS: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "brave.exe",
    "opera.exe",
    "vivaldi.exe",
    "coccoc.exe",
    "browser.exe",
    "chromium.exe",
    "waterfox.exe",
    "zen.exe",
    "code.exe",
    "cursor.exe",
    "windsurf.exe",
    "devenv.exe",
    "notepad.exe",
    "notepad++.exe",
    "sublime_text.exe",
    "zed.exe",
    "obsidian.exe",
    "notion.exe",
    "winword.exe",
    "excel.exe",
    "powerpnt.exe",
    "onenote.exe",
    "soffice.bin",
    "wps.exe",
    "acrobat.exe",
    "acrord32.exe",
    "foxitreader.exe",
    "discord.exe",
    "slack.exe",
    "teams.exe",
    "ms-teams.exe",
    "zalo.exe",
    "telegram.exe",
    "windowsterminal.exe",
    "wt.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "conhost.exe",
    "alacritty.exe",
    "wezterm-gui.exe",
    "mintty.exe",
    "putty.exe",
    "kitty.exe",
    "explorer.exe",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameHookDirective {
    KeepActive,
    SuspendForGame,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FullscreenProbe {
    pub overlay_fullscreen: bool,
    pub game_fullscreen: bool,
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

pub fn is_known_desktop_productivity_app(exe_name: &str) -> bool {
    let normalized = exe_name.trim().to_ascii_lowercase();
    !normalized.is_empty() && KNOWN_DESKTOP_PRODUCTIVITY_APPS.contains(&normalized.as_str())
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

pub fn probe_foreground_fullscreen(own_pid: u32) -> FullscreenProbe {
    let qstate = query_user_notification_state();
    if qstate == Some(3) {
        return FullscreenProbe {
            overlay_fullscreen: true,
            game_fullscreen: true,
        };
    }

    // SAFETY: Inspects foreground window style, bounding rectangle, monitor bounds, and process basename for fullscreen classification.
    unsafe {
        let fg = GetForegroundWindow();
        if fg != 0 && fg != GetDesktopWindow() && fg != GetShellWindow() {
            let mut pid: DWORD = 0;
            GetWindowThreadProcessId(fg, &mut pid);
            if pid != 0 && pid != own_pid && !is_shell_background_class(fg) {
                let style = GetWindowLongW(fg, GWL_STYLE) as u32;
                let mut wnd_rc = RECT::default();
                let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
                if (style & WS_CAPTION) != WS_CAPTION
                    && GetWindowRect(fg, &mut wnd_rc) != 0
                    && mon != 0
                {
                    let mut mi: MONITORINFO = std::mem::zeroed();
                    mi.cb_size = std::mem::size_of::<MONITORINFO>() as DWORD;
                    if GetMonitorInfoW(mon, &mut mi) != 0
                        && wnd_rc.left <= mi.rc_monitor.left
                        && wnd_rc.top <= mi.rc_monitor.top
                        && wnd_rc.right >= mi.rc_monitor.right
                        && wnd_rc.bottom >= mi.rc_monitor.bottom
                        && mi.rc_monitor.width() >= 640
                        && mi.rc_monitor.height() >= 480
                    {
                        let exe = query_process_exe_basename(pid);
                        let is_prod = exe
                            .as_deref()
                            .map(is_known_desktop_productivity_app)
                            .unwrap_or(false);
                        return FullscreenProbe {
                            overlay_fullscreen: true,
                            game_fullscreen: !is_prod,
                        };
                    }
                }
            }
        }
    }

    if qstate == Some(4) {
        return FullscreenProbe {
            overlay_fullscreen: true,
            game_fullscreen: false,
        };
    }

    FullscreenProbe::default()
}

pub fn is_fullscreen_game_or_presentation(own_pid: u32) -> bool {
    probe_foreground_fullscreen(own_pid).overlay_fullscreen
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
