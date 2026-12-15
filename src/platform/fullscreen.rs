use crate::platform::compat::query_user_notification_state;
use crate::platform::{
    GetClassNameW, GetDesktopWindow, GetForegroundWindow, GetMonitorInfoW, GetShellWindow,
    GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, MonitorFromWindow, DWORD, GWL_STYLE,
    HWND, MONITORINFO, MONITOR_DEFAULTTONEAREST, RECT, WS_CAPTION,
};

pub fn is_fullscreen_game_or_presentation(own_pid: u32) -> bool {
    if let Some(qstate) = query_user_notification_state() {
        if qstate == 3 || qstate == 4 {
            return true;
        }
    }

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
