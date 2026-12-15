use crate::platform::{
    to_wide_null, GetModuleFileNameW, RegCloseKey, RegDeleteValueW, RegOpenKeyExW,
    RegQueryValueExW, RegSetValueExW, DWORD, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE,
    KEY_SET_VALUE, REG_SZ,
};

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE_NAME: &str = "VietnameseForWindow";

pub fn is_autostart_enabled() -> bool {
    unsafe {
        let subkey = to_wide_null(RUN_SUBKEY);
        let mut hkey: HKEY = 0;
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        ) != 0
            || hkey == 0
        {
            return false;
        }
        let val_name = to_wide_null(RUN_VALUE_NAME);
        let mut reg_type: DWORD = 0;
        let mut data_len: DWORD = 0;
        let status = RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            std::ptr::null(),
            &mut reg_type,
            std::ptr::null_mut(),
            &mut data_len,
        );
        RegCloseKey(hkey);
        status == 0 && reg_type == REG_SZ && data_len > 2
    }
}

pub fn set_autostart_enabled(enable: bool) -> bool {
    unsafe {
        let subkey = to_wide_null(RUN_SUBKEY);
        let mut hkey: HKEY = 0;
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE | KEY_QUERY_VALUE,
            &mut hkey,
        ) != 0
            || hkey == 0
        {
            return false;
        }

        let val_name = to_wide_null(RUN_VALUE_NAME);
        let ok = if enable {
            if let Some(cmd) = current_exe_quoted_command() {
                let wide = to_wide_null(&cmd);
                let byte_len = (wide.len() * std::mem::size_of::<u16>()) as DWORD;
                RegSetValueExW(
                    hkey,
                    val_name.as_ptr(),
                    0,
                    REG_SZ,
                    wide.as_ptr() as *const u8,
                    byte_len,
                ) == 0
            } else {
                false
            }
        } else {
            let status = RegDeleteValueW(hkey, val_name.as_ptr());
            status == 0 || status == 2
        };

        RegCloseKey(hkey);
        ok
    }
}

fn current_exe_quoted_command() -> Option<String> {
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
