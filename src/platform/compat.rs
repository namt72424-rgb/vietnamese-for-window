use std::ffi::c_void;
use std::mem::transmute;
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::platform::raii::{OwnedLib, OwnedRegKey, OwnedScreenDc};
use crate::platform::{
    to_wide_null, GetDeviceCaps, GetModuleHandleW, GetProcAddress, LoadLibraryW, RegOpenKeyExW,
    RegQueryValueExW, BOOL, DWORD, HINSTANCE, HKEY, HKEY_CURRENT_USER, HMODULE, HWND, KEY_READ,
    LOGPIXELSX, LPARAM, REG_DWORD, UINT, WORD,
};

static USER32_MOD: OnceLock<HMODULE> = OnceLock::new();
static SHCORE_MOD: OnceLock<HMODULE> = OnceLock::new();
static DWMAPI_MOD: OnceLock<HMODULE> = OnceLock::new();
static SHELL32_MOD: OnceLock<HMODULE> = OnceLock::new();
static WTSAPI32_MOD: OnceLock<HMODULE> = OnceLock::new();

fn cached_module(slot: &OnceLock<HMODULE>, dll_name: &str) -> HMODULE {
    *slot.get_or_init(|| {
        let wide = to_wide_null(dll_name);
        // SAFETY: `wide` is null-terminated UTF-16; the returned `HMODULE` stays loaded for the process lifetime via `OnceLock`.
        unsafe {
            let loaded = GetModuleHandleW(wide.as_ptr());
            if loaded != 0 {
                loaded
            } else {
                LoadLibraryW(wide.as_ptr())
            }
        }
    })
}

type FnSetProcessDpiAwarenessContext = unsafe extern "system" fn(isize) -> BOOL;
type FnSetProcessDpiAwareness = unsafe extern "system" fn(i32) -> i32;
type FnSetProcessDpiAware = unsafe extern "system" fn() -> BOOL;
type FnGetDpiForWindow = unsafe extern "system" fn(HWND) -> UINT;
type FnGetDpiForSystem = unsafe extern "system" fn() -> UINT;
type FnDwmSetWindowAttribute = unsafe extern "system" fn(HWND, DWORD, *const c_void, DWORD) -> i32;
type FnRtlGetVersion = unsafe extern "system" fn(*mut OsVersionInfoExW) -> i32;
type FnShQueryUserNotificationState = unsafe extern "system" fn(*mut i32) -> i32;
type FnAddClipboardFormatListener = unsafe extern "system" fn(HWND) -> BOOL;
type FnRemoveClipboardFormatListener = unsafe extern "system" fn(HWND) -> BOOL;
type FnWtsRegisterSessionNotification = unsafe extern "system" fn(HWND, DWORD) -> BOOL;
type FnWtsUnRegisterSessionNotification = unsafe extern "system" fn(HWND) -> BOOL;
type FnGetOpenFileNameW = unsafe extern "system" fn(*mut OpenFileNameW) -> BOOL;
type FnGetSaveFileNameW = unsafe extern "system" fn(*mut OpenFileNameW) -> BOOL;

#[repr(C)]
struct OsVersionInfoExW {
    dw_os_version_info_size: DWORD,
    dw_major_version: DWORD,
    dw_minor_version: DWORD,
    dw_build_number: DWORD,
    dw_platform_id: DWORD,
    sz_csd_version: [u16; 128],
    w_service_pack_major: u16,
    w_service_pack_minor: u16,
    w_suite_mask: u16,
    w_product_type: u8,
    w_reserved: u8,
}

#[repr(C)]
struct OpenFileNameW {
    l_struct_size: DWORD,
    hwnd_owner: HWND,
    h_instance: HINSTANCE,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: DWORD,
    n_filter_index: DWORD,
    lpstr_file: *mut u16,
    n_max_file: DWORD,
    lpstr_file_title: *mut u16,
    n_max_file_title: DWORD,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: DWORD,
    n_file_offset: WORD,
    n_file_extension: WORD,
    lpstr_def_ext: *const u16,
    l_cust_data: LPARAM,
    lpfn_hook: *const c_void,
    lp_template_name: *const u16,
    pv_reserved: *mut c_void,
    dw_reserved: DWORD,
    flags_ex: DWORD,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowsVersion {
    pub major: u32,
    pub minor: u32,
    pub build: u32,
}

impl WindowsVersion {
    pub fn is_win10_or_later(self) -> bool {
        self.major >= 10
    }

    pub fn supports_win_h_voice_typing(self) -> bool {
        self.major > 10 || (self.major == 10 && self.build >= 16299)
    }
}

pub fn detect_windows_version() -> WindowsVersion {
    // SAFETY: Queries `RtlGetVersion` dynamically from loaded `ntdll.dll` into a zero-initialized `OsVersionInfoExW`.
    unsafe {
        let ntdll = to_wide_null("ntdll.dll");
        let hmod = GetModuleHandleW(ntdll.as_ptr());
        if hmod != 0 {
            let proc_addr = GetProcAddress(hmod, c"RtlGetVersion".as_ptr());
            if !proc_addr.is_null() {
                let func: FnRtlGetVersion = transmute(proc_addr);
                let mut info: OsVersionInfoExW = std::mem::zeroed();
                info.dw_os_version_info_size = std::mem::size_of::<OsVersionInfoExW>() as DWORD;
                if func(&mut info) == 0 {
                    return WindowsVersion {
                        major: info.dw_major_version,
                        minor: info.dw_minor_version,
                        build: info.dw_build_number,
                    };
                }
            }
        }
    }
    WindowsVersion {
        major: 6,
        minor: 1,
        build: 7601,
    }
}

pub fn init_dpi_awareness() {
    // SAFETY: Dynamically resolves optional Win8.1/Win10 DPI APIs from cached system DLL handles with safe Win7 fallback.
    unsafe {
        let user32 = cached_module(&USER32_MOD, "user32.dll");
        if user32 != 0 {
            let addr = GetProcAddress(user32, c"SetProcessDpiAwarenessContext".as_ptr());
            if !addr.is_null() {
                let func: FnSetProcessDpiAwarenessContext = transmute(addr);
                if func(-4) != 0 {
                    return;
                }
                if func(-3) != 0 {
                    return;
                }
            }
        }

        let shcore = cached_module(&SHCORE_MOD, "shcore.dll");
        if shcore != 0 {
            let addr = GetProcAddress(shcore, c"SetProcessDpiAwareness".as_ptr());
            if !addr.is_null() {
                let func: FnSetProcessDpiAwareness = transmute(addr);
                if func(2) == 0 {
                    return;
                }
            }
        }

        if user32 != 0 {
            let addr = GetProcAddress(user32, c"SetProcessDPIAware".as_ptr());
            if !addr.is_null() {
                let func: FnSetProcessDpiAware = transmute(addr);
                let _ = func();
            }
        }
    }
}

pub fn get_window_dpi(hwnd: HWND) -> u32 {
    // SAFETY: Dynamically resolves optional Win10 DPI queries from `user32.dll` or falls back to `OwnedScreenDc` + `GetDeviceCaps`.
    unsafe {
        let user32 = cached_module(&USER32_MOD, "user32.dll");
        if user32 != 0 {
            if hwnd != 0 {
                let addr = GetProcAddress(user32, c"GetDpiForWindow".as_ptr());
                if !addr.is_null() {
                    let func: FnGetDpiForWindow = transmute(addr);
                    let dpi = func(hwnd);
                    if dpi >= 72 {
                        return dpi;
                    }
                }
            }
            let sys_addr = GetProcAddress(user32, c"GetDpiForSystem".as_ptr());
            if !sys_addr.is_null() {
                let func: FnGetDpiForSystem = transmute(sys_addr);
                let dpi = func();
                if dpi >= 72 {
                    return dpi;
                }
            }
        }

        if let Some(screen_dc) = OwnedScreenDc::get(0) {
            let dpi = GetDeviceCaps(screen_dc.as_raw(), LOGPIXELSX);
            if dpi >= 72 {
                return dpi as u32;
            }
        }
    }
    96
}

pub fn scale_by_dpi(px: i32, dpi: u32) -> i32 {
    ((px as i64 * dpi as i64 + 48) / 96) as i32
}

pub fn apply_modern_window_chrome(hwnd: HWND, dark_mode: bool, small_round_corners: bool) {
    apply_modern_window_chrome_ex(hwnd, dark_mode, small_round_corners, true);
}

pub fn apply_modern_window_chrome_ex(
    hwnd: HWND,
    dark_mode: bool,
    small_round_corners: bool,
    enable_rounded_corners: bool,
) {
    if hwnd == 0 {
        return;
    }
    // SAFETY: Dynamically queries `DwmSetWindowAttribute` on a cached `dwmapi.dll` handle for a non-zero `HWND`.
    unsafe {
        let dwm = cached_module(&DWMAPI_MOD, "dwmapi.dll");
        if dwm == 0 {
            return;
        }
        let addr = GetProcAddress(dwm, c"DwmSetWindowAttribute".as_ptr());
        if addr.is_null() {
            return;
        }
        let dwm_set_attr: FnDwmSetWindowAttribute = transmute(addr);

        let dark_val: BOOL = if dark_mode { 1 } else { 0 };
        let val_size = std::mem::size_of::<BOOL>() as DWORD;
        let result_20 = dwm_set_attr(
            hwnd,
            20,
            &dark_val as *const BOOL as *const c_void,
            val_size,
        );
        if result_20 != 0 {
            let _ = dwm_set_attr(
                hwnd,
                19,
                &dark_val as *const BOOL as *const c_void,
                val_size,
            );
        }

        let corner_pref: DWORD = if !enable_rounded_corners {
            1
        } else if small_round_corners {
            3
        } else {
            2
        };
        let _ = dwm_set_attr(
            hwnd,
            33,
            &corner_pref as *const DWORD as *const c_void,
            std::mem::size_of::<DWORD>() as DWORD,
        );
    }
}

pub fn is_system_dark_mode() -> bool {
    let subkey = to_wide_null("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let mut hkey: HKEY = 0;
    // SAFETY: `subkey` is null-terminated UTF-16 and `hkey` receives the opened `HKCU` handle if successful.
    let status =
        unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if status != 0 || hkey == 0 {
        return false;
    }
    let key_guard = OwnedRegKey::new(hkey);
    let val_name = to_wide_null("AppsUseLightTheme");
    let mut reg_type: DWORD = 0;
    let mut data: DWORD = 1;
    let mut data_len: DWORD = std::mem::size_of::<DWORD>() as DWORD;
    // SAFETY: `data` is a stack-allocated 4-byte buffer matching `data_len`.
    let query = unsafe {
        RegQueryValueExW(
            key_guard.as_raw(),
            val_name.as_ptr(),
            std::ptr::null(),
            &mut reg_type,
            &mut data as *mut DWORD as *mut u8,
            &mut data_len,
        )
    };
    query == 0 && reg_type == REG_DWORD && data == 0
}

pub fn query_user_notification_state() -> Option<i32> {
    // SAFETY: Resolves optional `SHQueryUserNotificationState` from cached `shell32.dll` handle.
    unsafe {
        let hmod = cached_module(&SHELL32_MOD, "shell32.dll");
        if hmod == 0 {
            return None;
        }
        let addr = GetProcAddress(hmod, c"SHQueryUserNotificationState".as_ptr());
        if addr.is_null() {
            return None;
        }
        let func: FnShQueryUserNotificationState = transmute(addr);
        let mut state: i32 = 0;
        if func(&mut state) == 0 {
            Some(state)
        } else {
            None
        }
    }
}

pub fn add_clipboard_listener(hwnd: HWND) -> bool {
    if hwnd == 0 {
        return false;
    }
    // SAFETY: Resolves WinVista+ `AddClipboardFormatListener` from cached `user32.dll`.
    unsafe {
        let user32 = cached_module(&USER32_MOD, "user32.dll");
        if user32 == 0 {
            return false;
        }
        let addr = GetProcAddress(user32, c"AddClipboardFormatListener".as_ptr());
        if addr.is_null() {
            return false;
        }
        let func: FnAddClipboardFormatListener = transmute(addr);
        func(hwnd) != 0
    }
}

pub fn remove_clipboard_listener(hwnd: HWND) {
    if hwnd == 0 {
        return;
    }
    // SAFETY: Resolves `RemoveClipboardFormatListener` from cached `user32.dll`.
    unsafe {
        let user32 = cached_module(&USER32_MOD, "user32.dll");
        if user32 == 0 {
            return;
        }
        let addr = GetProcAddress(user32, c"RemoveClipboardFormatListener".as_ptr());
        if !addr.is_null() {
            let func: FnRemoveClipboardFormatListener = transmute(addr);
            let _ = func(hwnd);
        }
    }
}

pub fn register_session_notifications(hwnd: HWND) -> bool {
    if hwnd == 0 {
        return false;
    }
    // SAFETY: Resolves `WTSRegisterSessionNotification` from cached `wtsapi32.dll`.
    unsafe {
        let hmod = cached_module(&WTSAPI32_MOD, "wtsapi32.dll");
        if hmod == 0 {
            return false;
        }
        let addr = GetProcAddress(hmod, c"WTSRegisterSessionNotification".as_ptr());
        if addr.is_null() {
            return false;
        }
        let func: FnWtsRegisterSessionNotification = transmute(addr);
        func(hwnd, 0) != 0
    }
}

pub fn unregister_session_notifications(hwnd: HWND) {
    if hwnd == 0 {
        return;
    }
    // SAFETY: Resolves `WTSUnRegisterSessionNotification` from cached `wtsapi32.dll`.
    unsafe {
        let hmod = cached_module(&WTSAPI32_MOD, "wtsapi32.dll");
        if hmod == 0 {
            return;
        }
        let addr = GetProcAddress(hmod, c"WTSUnRegisterSessionNotification".as_ptr());
        if !addr.is_null() {
            let func: FnWtsUnRegisterSessionNotification = transmute(addr);
            let _ = func(hwnd);
        }
    }
}

pub fn prompt_save_json_file(owner: HWND, default_filename: &str) -> Option<PathBuf> {
    open_or_save_json_dialog(owner, default_filename, true)
}

pub fn prompt_open_json_file(owner: HWND) -> Option<PathBuf> {
    open_or_save_json_dialog(owner, "", false)
}

fn open_or_save_json_dialog(owner: HWND, initial_name: &str, is_save: bool) -> Option<PathBuf> {
    // SAFETY: Loads `comdlg32.dll` transiently under `OwnedLib`, populates a valid zeroed `OpenFileNameW` struct, and frees the DLL on drop.
    unsafe {
        let dll = to_wide_null("comdlg32.dll");
        let hmod_raw = LoadLibraryW(dll.as_ptr());
        if hmod_raw == 0 {
            return None;
        }
        let lib = OwnedLib::new(hmod_raw);
        let hmod = lib.as_raw();
        let proc_name = if is_save {
            c"GetSaveFileNameW".as_ptr()
        } else {
            c"GetOpenFileNameW".as_ptr()
        };
        let addr = GetProcAddress(hmod, proc_name);
        if addr.is_null() {
            return None;
        }

        let mut filter: Vec<u16> = Vec::new();
        filter.extend("JSON Profile (*.json)".encode_utf16());
        filter.push(0);
        filter.extend("*.json".encode_utf16());
        filter.push(0);
        filter.extend("All Files (*.*)".encode_utf16());
        filter.push(0);
        filter.extend("*.*".encode_utf16());
        filter.push(0);
        filter.push(0);

        let mut file_buf = [0u16; 1024];
        for (i, u) in initial_name.encode_utf16().take(1000).enumerate() {
            file_buf[i] = u;
        }

        let title = if is_save {
            to_wide_null("Xuất hồ sơ cài đặt Vietnamese for Window (.json)")
        } else {
            to_wide_null("Nhập hồ sơ cài đặt Vietnamese for Window (.json)")
        };
        let def_ext = to_wide_null("json");

        let flags: DWORD = if is_save {
            0x0008_0000 | 0x0000_0800 | 0x0000_0002 | 0x0000_0008
        } else {
            0x0008_0000 | 0x0000_0800 | 0x0000_1000 | 0x0000_0008
        };

        let mut ofn: OpenFileNameW = std::mem::zeroed();
        ofn.l_struct_size = std::mem::size_of::<OpenFileNameW>() as DWORD;
        ofn.hwnd_owner = owner;
        ofn.lpstr_filter = filter.as_ptr();
        ofn.n_filter_index = 1;
        ofn.lpstr_file = file_buf.as_mut_ptr();
        ofn.n_max_file = file_buf.len() as DWORD;
        ofn.lpstr_title = title.as_ptr();
        ofn.flags = flags;
        ofn.lpstr_def_ext = def_ext.as_ptr();

        let ok = if is_save {
            let func: FnGetSaveFileNameW = transmute(addr);
            func(&mut ofn) != 0
        } else {
            let func: FnGetOpenFileNameW = transmute(addr);
            func(&mut ofn) != 0
        };

        if !ok {
            return None;
        }

        let end = file_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(file_buf.len());
        if end == 0 {
            return None;
        }
        Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..end])))
    }
}
