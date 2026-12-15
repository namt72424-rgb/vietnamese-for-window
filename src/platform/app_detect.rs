use std::path::Path;

use crate::platform::{
    CloseHandle, GetForegroundWindow, GetWindowThreadProcessId, OpenProcess,
    QueryFullProcessImageNameW, DWORD, HWND, PROCESS_QUERY_LIMITED_INFORMATION,
};

pub struct ForegroundTracker {
    last_hwnd: HWND,
    last_exe_name: String,
    last_editor_hwnd: HWND,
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
        }
    }

    pub fn last_exe(&self) -> &str {
        &self.last_exe_name
    }

    pub fn last_external_hwnd(&self) -> HWND {
        self.last_editor_hwnd
    }

    pub fn poll_foreground_change(&mut self, own_pid: u32) -> Option<String> {
        let fg = unsafe { GetForegroundWindow() };
        if fg == 0 || fg == self.last_hwnd {
            return None;
        }
        self.last_hwnd = fg;

        let mut pid: DWORD = 0;
        unsafe {
            GetWindowThreadProcessId(fg, &mut pid);
        }
        if pid == 0 || pid == own_pid {
            return None;
        }

        self.last_editor_hwnd = fg;
        if let Some(exe) = query_process_exe_basename(pid) {
            self.last_exe_name = exe.clone();
            return Some(exe);
        }
        None
    }
}

pub fn query_process_exe_basename(pid: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle == 0 {
            return None;
        }
        let mut buf = [0u16; 520];
        let mut len: DWORD = buf.len() as DWORD;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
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
