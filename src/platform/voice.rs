use std::env;
use std::path::PathBuf;

use crate::platform::compat::detect_windows_version;
use crate::platform::sender::send_key_chord;
use crate::platform::{
    to_wide_null, MessageBoxW, SetForegroundWindow, ShellExecuteW, HWND, MB_ICONINFORMATION, MB_OK,
    SW_SHOWNORMAL, VK_H, VK_LWIN,
};

pub fn trigger_voice_typing(target_editor_hwnd: HWND, fallback_owner_hwnd: HWND) {
    if target_editor_hwnd != 0 {
        // SAFETY: Focuses the previously active editor window before triggering `Win+H`.
        unsafe {
            SetForegroundWindow(target_editor_hwnd);
        }
    }

    let ver = detect_windows_version();
    if ver.supports_win_h_voice_typing() {
        send_key_chord(&[VK_LWIN as u16, VK_H as u16]);
        return;
    }

    let windir = env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    let sapi_path = PathBuf::from(windir)
        .join("Speech")
        .join("Common")
        .join("sapisvr.exe");

    if sapi_path.exists() {
        let op = to_wide_null("open");
        let file = to_wide_null(&sapi_path.to_string_lossy());
        let params = to_wide_null("-SpeechUX");
        // SAFETY: Launches Windows built-in Speech Recognition UI via null-terminated wide strings.
        let res = unsafe {
            ShellExecuteW(
                0,
                op.as_ptr(),
                file.as_ptr(),
                params.as_ptr(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if res > 32 {
            return;
        }
    }

    let msg = to_wide_null(
        "Tính năng Nói ra chữ Tiếng Việt 1 chạm sử dụng bộ nhận diện giọng nói có sẵn của Windows (Win + H trên Windows 10/11).\n\nTrên phiên bản Windows cũ này, bạn có thể dùng Bàn phím ảo Tiếng Việt 1 chạm để bấm chữ có dấu cực dễ!",
    );
    let title = to_wide_null("Vietnamese for Window — Nói ra chữ");
    // SAFETY: Displays an informational modal message box using null-terminated UTF-16 buffers.
    unsafe {
        MessageBoxW(
            fallback_owner_hwnd,
            msg.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}
