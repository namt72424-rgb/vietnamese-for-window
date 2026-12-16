use crate::platform::raii::OwnedRegKey;
use crate::platform::{
    to_wide_null, GetModuleFileNameW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
    RegSetValueExW, DWORD, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ,
};

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE_NAME: &str = "VietnameseForWindow";

pub fn is_autostart_enabled() -> bool {
    let subkey = to_wide_null(RUN_SUBKEY);
    let mut hkey: HKEY = 0;
    // SAFETY: `subkey` is null-terminated UTF-16 and `hkey` receives the opened `HKCU` handle if `RegOpenKeyExW` returns 0.
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        )
    };
    if status != 0 || hkey == 0 {
        return false;
    }
    let key_guard = OwnedRegKey::new(hkey);
    let val_name = to_wide_null(RUN_VALUE_NAME);
    let mut reg_type: DWORD = 0;
    let mut data_len: DWORD = 0;
    // SAFETY: Queries byte length only (`lp_data` is null) on valid `key_guard.as_raw()`.
    let q_status = unsafe {
        RegQueryValueExW(
            key_guard.as_raw(),
            val_name.as_ptr(),
            std::ptr::null(),
            &mut reg_type,
            std::ptr::null_mut(),
            &mut data_len,
        )
    };
    q_status == 0 && reg_type == REG_SZ && data_len > 2
}

pub fn set_autostart_enabled(enable: bool) -> bool {
    let subkey = to_wide_null(RUN_SUBKEY);
    let mut hkey: HKEY = 0;
    // SAFETY: `subkey` is null-terminated UTF-16 and `hkey` receives an owned registry key closed by `OwnedRegKey`.
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE | KEY_QUERY_VALUE,
            &mut hkey,
        )
    };
    if status != 0 || hkey == 0 {
        return false;
    }
    let key_guard = OwnedRegKey::new(hkey);

    let val_name = to_wide_null(RUN_VALUE_NAME);
    if enable {
        let Some(cmd) = current_exe_quoted_command() else {
            return false;
        };
        let wide = to_wide_null(&cmd);
        let byte_len = (wide.len() * std::mem::size_of::<u16>()) as DWORD;
        // SAFETY: `wide` is null-terminated UTF-16 and `byte_len` matches `wide.len() * 2`.
        unsafe {
            RegSetValueExW(
                key_guard.as_raw(),
                val_name.as_ptr(),
                0,
                REG_SZ,
                wide.as_ptr() as *const u8,
                byte_len,
            ) == 0
        }
    } else {
        // SAFETY: `val_name` is null-terminated UTF-16 and `key_guard` is open for `KEY_SET_VALUE`.
        let del = unsafe { RegDeleteValueW(key_guard.as_raw(), val_name.as_ptr()) };
        del == 0 || del == 2
    }
}

fn current_exe_quoted_command() -> Option<String> {
    // SAFETY: Queries current process executable path into a stack-allocated UTF-16 buffer of length `buf.len()`.
    unsafe {
        let mut buf = [0u16; 1024];
        let len = GetModuleFileNameW(0, buf.as_mut_ptr(), buf.len() as DWORD);
        if len == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        Some(format!("\"{}\" --autostart", path))
    }
}
