use std::path::Path;

use crate::platform::raii::OwnedHandle;
use crate::platform::{
    GetForegroundWindow, GetWindowThreadProcessId, OpenProcess, QueryFullProcessImageNameW, DWORD,
    HWND, PROCESS_QUERY_LIMITED_INFORMATION,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InjectionStrategy {
    StandardBatch,
    ChromiumOmnibox,
    TerminalSafe,
}

pub fn classify_injection_strategy(exe_name: &str) -> InjectionStrategy {
    let lower = exe_name.trim().to_ascii_lowercase();
    match lower.as_str() {
        "chrome.exe" | "msedge.exe" | "brave.exe" | "opera.exe" | "vivaldi.exe" | "coccoc.exe"
        | "browser.exe" | "chromium.exe" | "firefox.exe" | "waterfox.exe" | "zen.exe"
        | "code.exe" | "discord.exe" | "slack.exe" | "obsidian.exe" | "notion.exe"
        | "teams.exe" | "ms-teams.exe" => InjectionStrategy::ChromiumOmnibox,
        "windowsterminal.exe"
        | "wt.exe"
        | "cmd.exe"
        | "powershell.exe"
        | "pwsh.exe"
        | "conhost.exe"
        | "alacritty.exe"
        | "wezterm-gui.exe"
        | "mintty.exe"
        | "putty.exe"
        | "kitty.exe" => InjectionStrategy::TerminalSafe,
        _ => InjectionStrategy::StandardBatch,
    }
}

pub struct ForegroundTracker {
    last_hwnd: HWND,
    last_exe_name: String,
    last_editor_hwnd: HWND,
    last_strategy: InjectionStrategy,
}

impl Default for ForegroundTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl ForegroundTracker {
    pub fn new() -> Self {
        Self {
            last_hwnd: 0,
            last_exe_name: String::new(),
            last_editor_hwnd: 0,
            last_strategy: InjectionStrategy::StandardBatch,
        }
    }

    pub fn last_exe(&self) -> &str {
        &self.last_exe_name
    }

    pub fn last_external_hwnd(&self) -> HWND {
        self.last_editor_hwnd
    }

    pub fn current_injection_strategy(&self) -> InjectionStrategy {
        self.last_strategy
    }

    pub fn poll_foreground_change(&mut self, own_pid: u32) -> Option<String> {
        // SAFETY: `GetForegroundWindow` and `GetWindowThreadProcessId` read foreground state safely without mutating external handles.
        let fg = unsafe { GetForegroundWindow() };
        if fg == 0 || fg == self.last_hwnd {
            return None;
        }
        self.last_hwnd = fg;

        let mut pid: DWORD = 0;
        // SAFETY: `pid` is stack-allocated and `fg` is a non-zero foreground window handle.
        unsafe {
            GetWindowThreadProcessId(fg, &mut pid);
        }
        if pid == 0 || pid == own_pid {
            return None;
        }

        self.last_editor_hwnd = fg;
        if let Some(exe) = query_process_exe_basename(pid) {
            self.last_strategy = classify_injection_strategy(&exe);
            self.last_exe_name = exe.clone();
            return Some(exe);
        }
        None
    }
}

pub fn query_process_exe_basename(pid: u32) -> Option<String> {
    // SAFETY: Opens the target process with `PROCESS_QUERY_LIMITED_INFORMATION` guarded by `OwnedHandle` and reads its executable path into a fixed buffer.
    unsafe {
        let handle = OwnedHandle::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid));
        if !handle.is_valid() {
            return None;
        }
        let mut buf = [0u16; 520];
        let mut len: DWORD = buf.len() as DWORD;
        let ok = QueryFullProcessImageNameW(handle.as_raw(), 0, buf.as_mut_ptr(), &mut len);
        if ok == 0 || len == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        Path::new(&full)
            .file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
    }
}
