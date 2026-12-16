use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use crate::engine::secure_mem::{secure_zero_string, secure_zero_vec};
use crate::platform::raii::ClipboardLock;
use crate::platform::{
    to_wide_null, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber, GlobalAlloc,
    GlobalFree, GlobalLock, GlobalUnlock, IsClipboardFormatAvailable, RegisterClipboardFormatW,
    SetClipboardData, CF_UNICODETEXT, DWORD, GMEM_MOVEABLE, HWND, UINT,
};

pub const MAX_CLIPBOARD_HISTORY: usize = 20;

static INTERNAL_CLIPBOARD_OP: AtomicBool = AtomicBool::new(false);

struct ExcludedClipboardFormats {
    exclude_monitor: UINT,
    can_include_history: UINT,
    viewer_ignore: UINT,
}

static EXCLUDED_FORMATS: OnceLock<ExcludedClipboardFormats> = OnceLock::new();

fn excluded_formats() -> &'static ExcludedClipboardFormats {
    EXCLUDED_FORMATS.get_or_init(|| {
        // SAFETY: Registers standard Windows clipboard exclusion format names once via `OnceLock`.
        unsafe {
            let f1 = to_wide_null("ExcludeClipboardContentFromMonitorProcessing");
            let f2 = to_wide_null("CanIncludeInClipboardHistory");
            let f3 = to_wide_null("Clipboard Viewer Ignore");
            ExcludedClipboardFormats {
                exclude_monitor: RegisterClipboardFormatW(f1.as_ptr()),
                can_include_history: RegisterClipboardFormatW(f2.as_ptr()),
                viewer_ignore: RegisterClipboardFormatW(f3.as_ptr()),
            }
        }
    })
}

pub fn set_internal_clipboard_guard(active: bool) {
    INTERNAL_CLIPBOARD_OP.store(active, Ordering::SeqCst);
}

pub fn is_internal_clipboard_guard_active() -> bool {
    INTERNAL_CLIPBOARD_OP.load(Ordering::SeqCst)
}

pub fn clipboard_sequence_number() -> u32 {
    // SAFETY: `GetClipboardSequenceNumber` reads the global Win32 clipboard sequence counter without pointers.
    unsafe { GetClipboardSequenceNumber() }
}

pub fn is_clipboard_marked_sensitive(owner: HWND) -> bool {
    let fmts = excluded_formats();
    // SAFETY: Queries standard exclusion clipboard formats and opens `CanIncludeInClipboardHistory` `DWORD` under `ClipboardLock`.
    unsafe {
        if fmts.exclude_monitor != 0 && IsClipboardFormatAvailable(fmts.exclude_monitor) != 0 {
            return true;
        }
        if fmts.viewer_ignore != 0 && IsClipboardFormatAvailable(fmts.viewer_ignore) != 0 {
            return true;
        }
        if fmts.can_include_history != 0
            && IsClipboardFormatAvailable(fmts.can_include_history) != 0
        {
            if let Some(_clip) = ClipboardLock::open(owner) {
                let handle = GetClipboardData(fmts.can_include_history);
                if handle != 0 {
                    let ptr_val = GlobalLock(handle) as *const DWORD;
                    if !ptr_val.is_null() {
                        let disallowed = *ptr_val == 0;
                        GlobalUnlock(handle);
                        if disallowed {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

pub fn push_ram_clipboard_item(
    history: &mut Vec<String>,
    candidate: &str,
    is_sensitive: bool,
) -> bool {
    if is_sensitive {
        return false;
    }
    let trimmed = candidate.trim();
    if trimmed.is_empty() || candidate.len() > 32_768 {
        return false;
    }

    if let Some(pos) = history.iter().position(|existing| existing == candidate) {
        let item = history.remove(pos);
        history.insert(0, item);
        return true;
    }

    while history.len() >= MAX_CLIPBOARD_HISTORY {
        if let Some(mut evicted) = history.pop() {
            secure_zero_string(&mut evicted);
        }
    }

    history.insert(0, candidate.to_string());
    true
}

pub fn wipe_ram_clipboard_history(history: &mut Vec<String>) {
    for item in history.iter_mut() {
        secure_zero_string(item);
    }
    history.clear();
}

pub fn capture_clipboard_update_into_ram(owner: HWND, history: &mut Vec<String>) -> bool {
    if is_internal_clipboard_guard_active() {
        return false;
    }
    let sensitive = is_clipboard_marked_sensitive(owner);
    if sensitive {
        return false;
    }
    let Some(mut text) = get_clipboard_text(owner) else {
        return false;
    };
    let ok = push_ram_clipboard_item(history, &text, false);
    secure_zero_string(&mut text);
    ok
}

pub fn get_clipboard_text(owner: HWND) -> Option<String> {
    // SAFETY: Calls Win32 clipboard APIs under a scoped `ClipboardLock` RAII guard and unlocks the global handle before returning.
    unsafe {
        if IsClipboardFormatAvailable(CF_UNICODETEXT) == 0 {
            return None;
        }
        let _clip = ClipboardLock::open(owner)?;
        let handle = GetClipboardData(CF_UNICODETEXT);
        if handle == 0 {
            return None;
        }
        let ptr_wide = GlobalLock(handle) as *const u16;
        if ptr_wide.is_null() {
            return None;
        }

        let mut len = 0usize;
        while *ptr_wide.add(len) != 0 {
            len += 1;
            if len > 8_000_000 {
                break;
            }
        }
        let slice = std::slice::from_raw_parts(ptr_wide, len);
        let text = String::from_utf16_lossy(slice);

        GlobalUnlock(handle);
        Some(text)
    }
}

pub fn set_clipboard_text(owner: HWND, text: &str) -> bool {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    wide.push(0);
    let ok = write_utf16_clipboard(owner, &wide);
    secure_zero_vec(&mut wide, 0);
    ok
}

fn write_utf16_clipboard(owner: HWND, wide: &[u16]) -> bool {
    let byte_len = std::mem::size_of_val(wide);
    // SAFETY: `ClipboardLock` ensures `CloseClipboard` always runs, and `hmem` is freed if `SetClipboardData` rejects ownership.
    unsafe {
        let Some(_clip) = ClipboardLock::open(owner) else {
            return false;
        };
        if EmptyClipboard() == 0 {
            return false;
        }

        let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len);
        if hmem == 0 {
            return false;
        }

        let dest = GlobalLock(hmem) as *mut u16;
        if dest.is_null() {
            GlobalFree(hmem);
            return false;
        }

        ptr::copy_nonoverlapping(wide.as_ptr(), dest, wide.len());
        GlobalUnlock(hmem);

        let result = SetClipboardData(CF_UNICODETEXT, hmem);
        if result == 0 {
            GlobalFree(hmem);
            return false;
        }

        true
    }
}

pub fn set_clipboard_text_internal(owner: HWND, text: &str) -> bool {
    set_internal_clipboard_guard(true);
    let ok = set_clipboard_text(owner, text);
    set_internal_clipboard_guard(false);
    ok
}
