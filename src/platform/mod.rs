pub mod app_detect;
pub mod auto_clicker;
pub mod autostart;
pub mod clipboard;
pub mod compat;
pub mod fullscreen;
pub mod hardware;
pub mod hook;
pub mod sender;
pub mod voice;

use std::ffi::c_void;

pub type HANDLE = isize;
pub type HWND = isize;
pub type HINSTANCE = isize;
pub type HMODULE = isize;
pub type HMONITOR = isize;
pub type HDC = isize;
pub type HGDIOBJ = isize;
pub type HBITMAP = isize;
pub type HBRUSH = isize;
pub type HPEN = isize;
pub type HFONT = isize;
pub type HICON = isize;
pub type HCURSOR = isize;
pub type HMENU = isize;
pub type HHOOK = isize;
pub type HKEY = isize;
pub type HGLOBAL = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type BOOL = i32;
pub type UINT = u32;
pub type DWORD = u32;
pub type WORD = u16;
pub type BYTE = u8;
pub type LONG = i32;
pub type ATOM = u16;
pub type COLORREF = u32;

pub type WNDPROC = Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>;
pub type HOOKPROC = Option<unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT>;

pub const VFW_SYNTHETIC_MAGIC: usize = 0x5646_5731;
pub const VFW_AUTOCLICK_MAGIC: usize = 0x5646_4143;

pub const WM_CREATE: UINT = 0x0001;
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_MOVE: UINT = 0x0003;
pub const WM_SIZE: UINT = 0x0005;
pub const WM_SETFOCUS: UINT = 0x0007;
pub const WM_KILLFOCUS: UINT = 0x0008;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_QUIT: UINT = 0x0012;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_SETTINGCHANGE: UINT = 0x001A;
pub const WM_ACTIVATE: UINT = 0x0006;
pub const WM_MOUSEACTIVATE: UINT = 0x0021;
pub const WM_GETMINMAXINFO: UINT = 0x0024;
pub const WM_SETFONT: UINT = 0x0030;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_KEYDOWN: UINT = 0x0100;
pub const WM_KEYUP: UINT = 0x0101;
pub const WM_CHAR: UINT = 0x0102;
pub const WM_SYSKEYDOWN: UINT = 0x0104;
pub const WM_SYSKEYUP: UINT = 0x0105;
pub const WM_MOUSEMOVE: UINT = 0x0200;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const WM_LBUTTONUP: UINT = 0x0202;
pub const WM_LBUTTONDBLCLK: UINT = 0x0203;
pub const WM_RBUTTONDOWN: UINT = 0x0204;
pub const WM_RBUTTONUP: UINT = 0x0205;
pub const WM_MBUTTONDOWN: UINT = 0x0207;
pub const WM_MBUTTONUP: UINT = 0x0208;
pub const WM_MOUSEWHEEL: UINT = 0x020A;
pub const WM_POWERBROADCAST: UINT = 0x0218;
pub const WM_MOUSELEAVE: UINT = 0x02A3;
pub const WM_WTSSESSION_CHANGE: UINT = 0x02B1;
pub const WM_DPICHANGED: UINT = 0x02E0;
pub const WM_DISPLAYCHANGE: UINT = 0x007E;
pub const WM_SYSCOMMAND: UINT = 0x0112;
pub const WM_CLIPBOARDUPDATE: UINT = 0x031D;
pub const WM_USER: UINT = 0x0400;
pub const WM_APP: UINT = 0x8000;

pub const SC_MINIMIZE: usize = 0xF020;
pub const PBT_APMRESUMECRITICAL: WPARAM = 0x0006;
pub const PBT_APMRESUMESUSPEND: WPARAM = 0x0007;
pub const PBT_APMPOWERSTATUSCHANGE: WPARAM = 0x000A;
pub const PBT_APMRESUMEAUTOMATIC: WPARAM = 0x0012;

pub const WTS_CONSOLE_CONNECT: WPARAM = 0x0001;
pub const WTS_REMOTE_CONNECT: WPARAM = 0x0003;
pub const WTS_SESSION_UNLOCK: WPARAM = 0x0008;

pub const WM_APP_TRAY: UINT = WM_APP + 1;
pub const WM_APP_TOGGLE_VE: UINT = WM_APP + 2;
pub const WM_APP_SHOW_MAIN: UINT = WM_APP + 3;
pub const WM_APP_CONVERT_CLIPBOARD: UINT = WM_APP + 4;
pub const WM_APP_TOGGLE_OSK: UINT = WM_APP + 5;
pub const WM_APP_FOREGROUND_CHECK: UINT = WM_APP + 6;
pub const WM_APP_REFRESH_UI: UINT = WM_APP + 7;
pub const WM_APP_RETRO_FIX: UINT = WM_APP + 8;
pub const WM_APP_CAPS_FIX: UINT = WM_APP + 9;
pub const WM_APP_TOGGLE_PALETTE: UINT = WM_APP + 10;
pub const WM_APP_SHOW_CARET_BADGE: UINT = WM_APP + 11;
pub const WM_APP_TOGGLE_AUTOCLICK: UINT = WM_APP + 12;
pub const WM_APP_STOP_AUTOCLICK: UINT = WM_APP + 13;
pub const WM_APP_POINT_PICKED: UINT = WM_APP + 14;

pub const MA_NOACTIVATE: LRESULT = 3;
pub const MA_NOACTIVATEANDEAT: LRESULT = 4;

pub const WS_OVERLAPPED: DWORD = 0x0000_0000;
pub const WS_POPUP: DWORD = 0x8000_0000;
pub const WS_CHILD: DWORD = 0x4000_0000;
pub const WS_MINIMIZE: DWORD = 0x2000_0000;
pub const WS_VISIBLE: DWORD = 0x1000_0000;
pub const WS_CAPTION: DWORD = 0x00C0_0000;
pub const WS_BORDER: DWORD = 0x0080_0000;
pub const WS_SYSMENU: DWORD = 0x0008_0000;
pub const WS_THICKFRAME: DWORD = 0x0004_0000;
pub const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
pub const WS_MAXIMIZEBOX: DWORD = 0x0001_0000;
pub const WS_TABSTOP: DWORD = 0x0001_0000;
pub const WS_OVERLAPPEDWINDOW: DWORD =
    WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;

pub const ES_AUTOHSCROLL: DWORD = 0x0080;

pub const WS_EX_TOPMOST: DWORD = 0x0000_0008;
pub const WS_EX_TRANSPARENT: DWORD = 0x0000_0020;
pub const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;
pub const WS_EX_APPWINDOW: DWORD = 0x0004_0000;
pub const WS_EX_LAYERED: DWORD = 0x0008_0000;
pub const WS_EX_NOACTIVATE: DWORD = 0x0800_0000;

pub const ULW_ALPHA: DWORD = 0x0000_0002;
pub const AC_SRC_OVER: BYTE = 0x00;
pub const AC_SRC_ALPHA: BYTE = 0x01;

pub const GWL_STYLE: i32 = -16;
pub const MONITOR_DEFAULTTONEAREST: DWORD = 0x0000_0002;
pub const ENUM_CURRENT_SETTINGS: DWORD = 0xFFFF_FFFF;

pub const CS_VREDRAW: UINT = 0x0001;
pub const CS_HREDRAW: UINT = 0x0002;
pub const CS_DBLCLKS: UINT = 0x0008;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOWNOACTIVATE: i32 = 4;
pub const SW_SHOW: i32 = 5;
pub const SW_RESTORE: i32 = 9;

pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOZORDER: UINT = 0x0004;
pub const SWP_NOACTIVATE: UINT = 0x0010;
pub const SWP_SHOWWINDOW: UINT = 0x0040;
pub const HWND_TOPMOST: HWND = -1;

pub const IDC_ARROW: *const u16 = 32512 as *const u16;
pub const IDC_HAND: *const u16 = 32649 as *const u16;
pub const IDC_CROSS: *const u16 = 32515 as *const u16;
pub const IDI_APPLICATION: *const u16 = 32512 as *const u16;

pub const TRANSPARENT: i32 = 1;
pub const SRCCOPY: DWORD = 0x00CC_0020;
pub const PS_SOLID: i32 = 0;
pub const NULL_PEN: i32 = 8;
pub const NULL_BRUSH: i32 = 5;
pub const DEFAULT_CHARSET: DWORD = 1;
pub const CLEARTYPE_QUALITY: DWORD = 5;
pub const LOGPIXELSX: i32 = 88;

pub const DT_LEFT: UINT = 0x0000;
pub const DT_CENTER: UINT = 0x0001;
pub const DT_RIGHT: UINT = 0x0002;
pub const DT_VCENTER: UINT = 0x0004;
pub const DT_WORDBREAK: UINT = 0x0010;
pub const DT_SINGLELINE: UINT = 0x0020;
pub const DT_NOPREFIX: UINT = 0x0800;
pub const DT_END_ELLIPSIS: UINT = 0x8000;

pub const WH_KEYBOARD_LL: i32 = 13;
pub const WH_MOUSE_LL: i32 = 14;
pub const HC_ACTION: i32 = 0;

pub const INPUT_MOUSE: DWORD = 0;
pub const INPUT_KEYBOARD: DWORD = 1;
pub const KEYEVENTF_KEYUP: DWORD = 0x0002;
pub const KEYEVENTF_UNICODE: DWORD = 0x0004;

pub const MOUSEEVENTF_MOVE: DWORD = 0x0001;
pub const MOUSEEVENTF_LEFTDOWN: DWORD = 0x0002;
pub const MOUSEEVENTF_LEFTUP: DWORD = 0x0004;
pub const MOUSEEVENTF_RIGHTDOWN: DWORD = 0x0008;
pub const MOUSEEVENTF_RIGHTUP: DWORD = 0x0010;
pub const MOUSEEVENTF_MIDDLEDOWN: DWORD = 0x0020;
pub const MOUSEEVENTF_MIDDLEUP: DWORD = 0x0040;
pub const MOUSEEVENTF_ABSOLUTE: DWORD = 0x8000;

pub const VK_BACK: u32 = 0x08;
pub const VK_TAB: u32 = 0x09;
pub const VK_RETURN: u32 = 0x0D;
pub const VK_SHIFT: u32 = 0x10;
pub const VK_CONTROL: u32 = 0x11;
pub const VK_MENU: u32 = 0x12;
pub const VK_PAUSE: u32 = 0x13;
pub const VK_CAPITAL: u32 = 0x14;
pub const VK_ESCAPE: u32 = 0x1B;
pub const VK_SPACE: u32 = 0x20;
pub const VK_PRIOR: u32 = 0x21;
pub const VK_NEXT: u32 = 0x22;
pub const VK_END: u32 = 0x23;
pub const VK_HOME: u32 = 0x24;
pub const VK_LEFT: u32 = 0x25;
pub const VK_UP: u32 = 0x26;
pub const VK_RIGHT: u32 = 0x27;
pub const VK_DOWN: u32 = 0x28;
pub const VK_INSERT: u32 = 0x2D;
pub const VK_DELETE: u32 = 0x2E;
pub const VK_C: u32 = 0x43;
pub const VK_H: u32 = 0x48;
pub const VK_K: u32 = 0x4B;
pub const VK_R: u32 = 0x52;
pub const VK_V: u32 = 0x56;
pub const VK_Z: u32 = 0x5A;
pub const VK_LWIN: u32 = 0x5B;
pub const VK_RWIN: u32 = 0x5C;
pub const VK_NUMPAD0: u32 = 0x60;
pub const VK_NUMPAD9: u32 = 0x69;
pub const VK_MULTIPLY: u32 = 0x6A;
pub const VK_ADD: u32 = 0x6B;
pub const VK_SUBTRACT: u32 = 0x6D;
pub const VK_DECIMAL: u32 = 0x6E;
pub const VK_DIVIDE: u32 = 0x6F;
pub const VK_F1: u32 = 0x70;
pub const VK_F5: u32 = 0x74;
pub const VK_F6: u32 = 0x75;
pub const VK_F7: u32 = 0x76;
pub const VK_F8: u32 = 0x77;
pub const VK_F9: u32 = 0x78;
pub const VK_F10: u32 = 0x79;
pub const VK_F24: u32 = 0x87;
pub const VK_LSHIFT: u32 = 0xA0;
pub const VK_RSHIFT: u32 = 0xA1;
pub const VK_LCONTROL: u32 = 0xA2;
pub const VK_RCONTROL: u32 = 0xA3;
pub const VK_LMENU: u32 = 0xA4;
pub const VK_RMENU: u32 = 0xA5;
pub const VK_OEM_1: u32 = 0xBA;
pub const VK_OEM_PLUS: u32 = 0xBB;
pub const VK_OEM_COMMA: u32 = 0xBC;
pub const VK_OEM_MINUS: u32 = 0xBD;
pub const VK_OEM_PERIOD: u32 = 0xBE;
pub const VK_OEM_2: u32 = 0xBF;
pub const VK_OEM_3: u32 = 0xC0;
pub const VK_OEM_4: u32 = 0xDB;
pub const VK_OEM_5: u32 = 0xDC;
pub const VK_OEM_6: u32 = 0xDD;
pub const VK_OEM_7: u32 = 0xDE;

pub const NIM_ADD: DWORD = 0x0000_0000;
pub const NIM_MODIFY: DWORD = 0x0000_0001;
pub const NIM_DELETE: DWORD = 0x0000_0002;
pub const NIF_MESSAGE: UINT = 0x0000_0001;
pub const NIF_ICON: UINT = 0x0000_0002;
pub const NIF_TIP: UINT = 0x0000_0004;
pub const NIF_INFO: UINT = 0x0000_0010;

pub const MF_STRING: UINT = 0x0000;
pub const MF_CHECKED: UINT = 0x0008;
pub const MF_POPUP: UINT = 0x0010;
pub const MF_SEPARATOR: UINT = 0x0800;
pub const TPM_RIGHTBUTTON: UINT = 0x0002;
pub const TPM_BOTTOMALIGN: UINT = 0x0020;
pub const TPM_RETURNCMD: UINT = 0x0100;

pub const CF_UNICODETEXT: UINT = 13;
pub const GMEM_MOVEABLE: UINT = 0x0002;

pub const HKEY_CURRENT_USER: HKEY = -2147483647i32 as isize;
pub const KEY_READ: DWORD = 0x20019;
pub const KEY_SET_VALUE: DWORD = 0x0002;
pub const KEY_QUERY_VALUE: DWORD = 0x0001;
pub const REG_SZ: DWORD = 1;
pub const REG_DWORD: DWORD = 4;

pub const ERROR_ALREADY_EXISTS: DWORD = 183;
pub const PROCESS_QUERY_LIMITED_INFORMATION: DWORD = 0x1000;

pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SPI_GETWORKAREA: UINT = 0x0030;

pub const TME_LEAVE: DWORD = 0x0000_0002;
pub const MB_OK: UINT = 0x0000_0000;
pub const MB_ICONINFORMATION: UINT = 0x0000_0040;

pub const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

pub fn to_wide_null(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    v
}

pub fn loword(val: usize) -> u16 {
    (val & 0xFFFF) as u16
}

pub fn hiword(val: usize) -> u16 {
    ((val >> 16) & 0xFFFF) as u16
}

pub fn get_x_lparam(lp: LPARAM) -> i32 {
    (lp as i16) as i32
}

pub fn get_y_lparam(lp: LPARAM) -> i32 {
    ((lp >> 16) as i16) as i32
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct POINT {
    pub x: LONG,
    pub y: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct SIZE {
    pub cx: LONG,
    pub cy: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RECT {
    pub left: LONG,
    pub top: LONG,
    pub right: LONG,
    pub bottom: LONG,
}

impl RECT {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }

    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BLENDFUNCTION {
    pub blend_op: BYTE,
    pub blend_flags: BYTE,
    pub source_constant_alpha: BYTE,
    pub alpha_format: BYTE,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GUITHREADINFO {
    pub cb_size: DWORD,
    pub flags: DWORD,
    pub hwnd_active: HWND,
    pub hwnd_focus: HWND,
    pub hwnd_capture: HWND,
    pub hwnd_menu_owner: HWND,
    pub hwnd_move_size: HWND,
    pub hwnd_caret: HWND,
    pub rc_caret: RECT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MONITORINFO {
    pub cb_size: DWORD,
    pub rc_monitor: RECT,
    pub rc_work: RECT,
    pub dw_flags: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WNDCLASSEXW {
    pub cb_size: UINT,
    pub style: UINT,
    pub lpfn_wnd_proc: WNDPROC,
    pub cb_cls_extra: i32,
    pub cb_wnd_extra: i32,
    pub h_instance: HINSTANCE,
    pub h_icon: HICON,
    pub h_cursor: HCURSOR,
    pub hbr_background: HBRUSH,
    pub lpsz_menu_name: *const u16,
    pub lpsz_class_name: *const u16,
    pub h_icon_sm: HICON,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub w_param: WPARAM,
    pub l_param: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub f_erase: BOOL,
    pub rc_paint: RECT,
    pub f_restore: BOOL,
    pub f_inc_update: BOOL,
    pub rgb_reserved: [BYTE; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LOGFONTW {
    pub lf_height: LONG,
    pub lf_width: LONG,
    pub lf_escapement: LONG,
    pub lf_orientation: LONG,
    pub lf_weight: LONG,
    pub lf_italic: BYTE,
    pub lf_underline: BYTE,
    pub lf_strike_out: BYTE,
    pub lf_char_set: BYTE,
    pub lf_out_precision: BYTE,
    pub lf_clip_precision: BYTE,
    pub lf_quality: BYTE,
    pub lf_pitch_and_family: BYTE,
    pub lf_face_name: [u16; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BITMAPINFOHEADER {
    pub bi_size: DWORD,
    pub bi_width: LONG,
    pub bi_height: LONG,
    pub bi_planes: WORD,
    pub bi_bit_count: WORD,
    pub bi_compression: DWORD,
    pub bi_size_image: DWORD,
    pub bi_x_pels_per_meter: LONG,
    pub bi_y_pels_per_meter: LONG,
    pub bi_clr_used: DWORD,
    pub bi_clr_important: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BITMAPINFO {
    pub bmi_header: BITMAPINFOHEADER,
    pub bmi_colors: [u32; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICONINFO {
    pub f_icon: BOOL,
    pub x_hotspot: DWORD,
    pub y_hotspot: DWORD,
    pub hbm_mask: HBITMAP,
    pub hbm_color: HBITMAP,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KBDLLHOOKSTRUCT {
    pub vk_code: DWORD,
    pub scan_code: DWORD,
    pub flags: DWORD,
    pub time: DWORD,
    pub dw_extra_info: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MSLLHOOKSTRUCT {
    pub pt: POINT,
    pub mouse_data: DWORD,
    pub flags: DWORD,
    pub time: DWORD,
    pub dw_extra_info: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MOUSEINPUT {
    pub dx: LONG,
    pub dy: LONG,
    pub mouse_data: DWORD,
    pub dw_flags: DWORD,
    pub time: DWORD,
    pub dw_extra_info: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KEYBDINPUT {
    pub w_vk: WORD,
    pub w_scan: WORD,
    pub dw_flags: DWORD,
    pub time: DWORD,
    pub dw_extra_info: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union InputUnion {
    pub mi: MOUSEINPUT,
    pub ki: KEYBDINPUT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct INPUT {
    pub input_type: DWORD,
    pub u: InputUnion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NOTIFYICONDATAW {
    pub cb_size: DWORD,
    pub h_wnd: HWND,
    pub u_id: UINT,
    pub u_flags: UINT,
    pub u_callback_message: UINT,
    pub h_icon: HICON,
    pub sz_tip: [u16; 128],
    pub dw_state: DWORD,
    pub dw_state_mask: DWORD,
    pub sz_info: [u16; 256],
    pub u_timeout_or_version: UINT,
    pub sz_info_title: [u16; 64],
    pub dw_info_flags: DWORD,
    pub guid_item: GUID,
    pub h_balloon_icon: HICON,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TRACKMOUSEEVENT {
    pub cb_size: DWORD,
    pub dw_flags: DWORD,
    pub hwnd_track: HWND,
    pub dw_hover_time: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MINMAXINFO {
    pub pt_reserved: POINT,
    pub pt_max_size: POINT,
    pub pt_max_position: POINT,
    pub pt_min_track_size: POINT,
    pub pt_max_track_size: POINT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MEMORYSTATUSEX {
    pub dw_length: DWORD,
    pub dw_memory_load: DWORD,
    pub ull_total_phys: u64,
    pub ull_avail_phys: u64,
    pub ull_total_page_file: u64,
    pub ull_avail_page_file: u64,
    pub ull_total_virtual: u64,
    pub ull_avail_virtual: u64,
    pub ull_avail_extended_virtual: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SYSTEM_INFO {
    pub w_processor_architecture: WORD,
    pub w_reserved: WORD,
    pub dw_page_size: DWORD,
    pub lp_minimum_application_address: *mut c_void,
    pub lp_maximum_application_address: *mut c_void,
    pub dw_active_processor_mask: usize,
    pub dw_number_of_processors: DWORD,
    pub dw_processor_type: DWORD,
    pub dw_allocation_granularity: DWORD,
    pub w_processor_level: WORD,
    pub w_processor_revision: WORD,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SYSTEM_POWER_STATUS {
    pub ac_line_status: BYTE,
    pub battery_flag: BYTE,
    pub battery_life_percent: BYTE,
    pub system_status_flag: BYTE,
    pub battery_life_time: DWORD,
    pub battery_full_life_time: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DISPLAY_DEVICEW {
    pub cb: DWORD,
    pub device_name: [u16; 32],
    pub device_string: [u16; 128],
    pub state_flags: DWORD,
    pub device_id: [u16; 128],
    pub device_key: [u16; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DEVMODEW {
    pub dm_device_name: [u16; 32],
    pub dm_spec_version: WORD,
    pub dm_driver_version: WORD,
    pub dm_size: WORD,
    pub dm_driver_extra: WORD,
    pub dm_fields: DWORD,
    pub dm_union_bytes: [u8; 16],
    pub dm_color: i16,
    pub dm_duplex: i16,
    pub dm_y_resolution: i16,
    pub dm_tt_option: i16,
    pub dm_collate: i16,
    pub dm_form_name: [u16; 32],
    pub dm_log_pixels: WORD,
    pub dm_bits_per_pel: DWORD,
    pub dm_pels_width: DWORD,
    pub dm_pels_height: DWORD,
    pub dm_display_flags: DWORD,
    pub dm_display_frequency: DWORD,
    pub dm_icm_method: DWORD,
    pub dm_icm_intent: DWORD,
    pub dm_media_type: DWORD,
    pub dm_dither_type: DWORD,
    pub dm_reserved1: DWORD,
    pub dm_reserved2: DWORD,
    pub dm_panning_width: DWORD,
    pub dm_panning_height: DWORD,
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lp_module_name: *const u16) -> HMODULE;
    pub fn LoadLibraryW(lp_lib_file_name: *const u16) -> HMODULE;
    pub fn GetProcAddress(h_module: HMODULE, lp_proc_name: *const i8) -> *const c_void;
    pub fn CreateMutexW(
        lp_mutex_attributes: *const c_void,
        b_initial_owner: BOOL,
        lp_name: *const u16,
    ) -> HANDLE;
    pub fn GetLastError() -> DWORD;
    pub fn CloseHandle(h_object: HANDLE) -> BOOL;
    pub fn OpenProcess(
        dw_desired_access: DWORD,
        b_inherit_handle: BOOL,
        dw_process_id: DWORD,
    ) -> HANDLE;
    pub fn QueryFullProcessImageNameW(
        h_process: HANDLE,
        dw_flags: DWORD,
        lp_exe_name: *mut u16,
        lpdw_size: *mut DWORD,
    ) -> BOOL;
    pub fn GetModuleFileNameW(h_module: HMODULE, lp_filename: *mut u16, n_size: DWORD) -> DWORD;
    pub fn GlobalAlloc(u_flags: UINT, dw_bytes: usize) -> HGLOBAL;
    pub fn GlobalLock(h_mem: HGLOBAL) -> *mut c_void;
    pub fn GlobalUnlock(h_mem: HGLOBAL) -> BOOL;
    pub fn GlobalFree(h_mem: HGLOBAL) -> HGLOBAL;
    pub fn GlobalMemoryStatusEx(lp_buffer: *mut MEMORYSTATUSEX) -> BOOL;
    pub fn GetSystemInfo(lp_system_info: *mut SYSTEM_INFO);
    pub fn GetSystemPowerStatus(lp_system_power_status: *mut SYSTEM_POWER_STATUS) -> BOOL;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn SetProcessWorkingSetSize(
        h_process: HANDLE,
        dw_minimum_working_set_size: usize,
        dw_maximum_working_set_size: usize,
    ) -> BOOL;
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> ATOM;
    pub fn CreateWindowExW(
        dw_ex_style: DWORD,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: DWORD,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: HWND,
        h_menu: HMENU,
        h_instance: HINSTANCE,
        lp_param: *const c_void,
    ) -> HWND;
    pub fn DefWindowProcW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    pub fn ShowWindow(h_wnd: HWND, n_cmd_show: i32) -> BOOL;
    pub fn UpdateWindow(h_wnd: HWND) -> BOOL;
    pub fn DestroyWindow(h_wnd: HWND) -> BOOL;
    pub fn IsWindowVisible(h_wnd: HWND) -> BOOL;
    pub fn PostQuitMessage(n_exit_code: i32);
    pub fn PostMessageW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> BOOL;
    pub fn SendMessageW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    pub fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> HWND;
    pub fn GetMessageW(
        lp_msg: *mut MSG,
        h_wnd: HWND,
        w_msg_filter_min: UINT,
        w_msg_filter_max: UINT,
    ) -> BOOL;
    pub fn TranslateMessage(lp_msg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
    pub fn InvalidateRect(h_wnd: HWND, lp_rect: *const RECT, b_erase: BOOL) -> BOOL;
    pub fn BeginPaint(h_wnd: HWND, lp_paint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(h_wnd: HWND, lp_paint: *const PAINTSTRUCT) -> BOOL;
    pub fn GetDC(h_wnd: HWND) -> HDC;
    pub fn ReleaseDC(h_wnd: HWND, h_dc: HDC) -> i32;
    pub fn GetClientRect(h_wnd: HWND, lp_rect: *mut RECT) -> BOOL;
    pub fn GetWindowRect(h_wnd: HWND, lp_rect: *mut RECT) -> BOOL;
    pub fn SetWindowPos(
        h_wnd: HWND,
        h_wnd_insert_after: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        u_flags: UINT,
    ) -> BOOL;
    pub fn MoveWindow(
        h_wnd: HWND,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        b_repaint: BOOL,
    ) -> BOOL;
    pub fn GetCursorPos(lp_point: *mut POINT) -> BOOL;
    pub fn SetCursorPos(x: i32, y: i32) -> BOOL;
    pub fn ScreenToClient(h_wnd: HWND, lp_point: *mut POINT) -> BOOL;
    pub fn ClientToScreen(h_wnd: HWND, lp_point: *mut POINT) -> BOOL;
    pub fn SetCapture(h_wnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn TrackMouseEvent(lp_event_track: *mut TRACKMOUSEEVENT) -> BOOL;
    pub fn SetCursor(h_cursor: HCURSOR) -> HCURSOR;
    pub fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    pub fn LoadIconW(h_instance: HINSTANCE, lp_icon_name: *const u16) -> HICON;
    pub fn CreateIconIndirect(piconinfo: *const ICONINFO) -> HICON;
    pub fn DestroyIcon(h_icon: HICON) -> BOOL;
    pub fn FillRect(h_dc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn DrawTextW(
        hdc: HDC,
        lpch_text: *const u16,
        cch_text: i32,
        lprc: *mut RECT,
        format: UINT,
    ) -> i32;
    pub fn SetWindowsHookExW(
        id_hook: i32,
        lpfn: HOOKPROC,
        hmod: HINSTANCE,
        dw_thread_id: DWORD,
    ) -> HHOOK;
    pub fn UnhookWindowsHookEx(hhk: HHOOK) -> BOOL;
    pub fn CallNextHookEx(hhk: HHOOK, n_code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    pub fn SendInput(c_inputs: UINT, p_inputs: *const INPUT, cb_size: i32) -> UINT;
    pub fn GetKeyState(n_virt_key: i32) -> i16;
    pub fn GetAsyncKeyState(v_key: i32) -> i16;
    pub fn GetForegroundWindow() -> HWND;
    pub fn SetForegroundWindow(h_wnd: HWND) -> BOOL;
    pub fn GetWindowThreadProcessId(h_wnd: HWND, lpdw_process_id: *mut DWORD) -> DWORD;
    pub fn GetGUIThreadInfo(id_thread: DWORD, pgui: *mut GUITHREADINFO) -> BOOL;
    pub fn UpdateLayeredWindow(
        h_wnd: HWND,
        hdc_dst: HDC,
        ppt_dst: *const POINT,
        psize: *const SIZE,
        hdc_src: HDC,
        ppt_src: *const POINT,
        cr_key: COLORREF,
        pblend: *const BLENDFUNCTION,
        dw_flags: DWORD,
    ) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(
        h_menu: HMENU,
        u_flags: UINT,
        u_id_new_item: usize,
        lp_new_item: *const u16,
    ) -> BOOL;
    pub fn TrackPopupMenu(
        h_menu: HMENU,
        u_flags: UINT,
        x: i32,
        y: i32,
        n_reserved: i32,
        h_wnd: HWND,
        prc_rect: *const RECT,
    ) -> BOOL;
    pub fn DestroyMenu(h_menu: HMENU) -> BOOL;
    pub fn OpenClipboard(h_wnd_new_owner: HWND) -> BOOL;
    pub fn CloseClipboard() -> BOOL;
    pub fn EmptyClipboard() -> BOOL;
    pub fn GetClipboardData(u_format: UINT) -> HANDLE;
    pub fn SetClipboardData(u_format: UINT, h_mem: HANDLE) -> HANDLE;
    pub fn IsClipboardFormatAvailable(format: UINT) -> BOOL;
    pub fn RegisterClipboardFormatW(lpsz_format: *const u16) -> UINT;
    pub fn RegisterWindowMessageW(lp_string: *const u16) -> UINT;
    pub fn GetClipboardSequenceNumber() -> DWORD;
    pub fn MessageBoxW(
        h_wnd: HWND,
        lp_text: *const u16,
        lp_caption: *const u16,
        u_type: UINT,
    ) -> i32;
    pub fn SetWindowTextW(h_wnd: HWND, lp_string: *const u16) -> BOOL;
    pub fn GetWindowTextW(h_wnd: HWND, lp_string: *mut u16, n_max_count: i32) -> i32;
    pub fn GetWindowTextLengthW(h_wnd: HWND) -> i32;
    pub fn GetSystemMetrics(n_index: i32) -> i32;
    pub fn SystemParametersInfoW(
        ui_action: UINT,
        ui_param: UINT,
        pv_param: *mut c_void,
        f_win_ini: UINT,
    ) -> BOOL;
    pub fn SetTimer(
        h_wnd: HWND,
        n_id_event: usize,
        u_elapse: UINT,
        lp_timer_func: *const c_void,
    ) -> usize;
    pub fn KillTimer(h_wnd: HWND, u_id_event: usize) -> BOOL;
    pub fn MonitorFromWindow(hwnd: HWND, dw_flags: DWORD) -> HMONITOR;
    pub fn GetMonitorInfoW(h_monitor: HMONITOR, lpmi: *mut MONITORINFO) -> BOOL;
    pub fn GetDesktopWindow() -> HWND;
    pub fn GetShellWindow() -> HWND;
    pub fn GetClassNameW(h_wnd: HWND, lp_class_name: *mut u16, n_max_count: i32) -> i32;
    pub fn GetWindowLongW(h_wnd: HWND, n_index: i32) -> LONG;
    pub fn EnumDisplayDevicesW(
        lp_device: *const u16,
        i_dev_num: DWORD,
        lp_display_device: *mut DISPLAY_DEVICEW,
        dw_flags: DWORD,
    ) -> BOOL;
    pub fn EnumDisplaySettingsW(
        lpsz_device_name: *const u16,
        i_mode_num: DWORD,
        lp_dev_mode: *mut DEVMODEW,
    ) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HBITMAP;
    pub fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: UINT,
        ppv_bits: *mut *mut c_void,
        h_section: HANDLE,
        offset: DWORD,
    ) -> HBITMAP;
    pub fn CreateBitmap(
        n_width: i32,
        n_height: i32,
        n_planes: UINT,
        n_bit_count: UINT,
        lp_bits: *const c_void,
    ) -> HBITMAP;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn BitBlt(
        hdc: HDC,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdc_src: HDC,
        x1: i32,
        y1: i32,
        rop: DWORD,
    ) -> BOOL;
    pub fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    pub fn CreatePen(i_style: i32, c_width: i32, color: COLORREF) -> HPEN;
    pub fn RoundRect(
        hdc: HDC,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        width: i32,
        height: i32,
    ) -> BOOL;
    pub fn Ellipse(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn CreateFontIndirectW(lplf: *const LOGFONTW) -> HFONT;
    pub fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
    pub fn GetStockObject(i: i32) -> HGDIOBJ;
    pub fn MoveToEx(hdc: HDC, x: i32, y: i32, lppt: *mut POINT) -> BOOL;
    pub fn LineTo(hdc: HDC, x: i32, y: i32) -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(dw_message: DWORD, lp_data: *const NOTIFYICONDATAW) -> BOOL;
    pub fn ShellExecuteW(
        hwnd: HWND,
        lp_operation: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show_cmd: i32,
    ) -> HINSTANCE;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegOpenKeyExW(
        h_key: HKEY,
        lp_sub_key: *const u16,
        ul_options: DWORD,
        sam_desired: DWORD,
        phk_result: *mut HKEY,
    ) -> LONG;
    pub fn RegQueryValueExW(
        h_key: HKEY,
        lp_value_name: *const u16,
        lp_reserved: *const DWORD,
        lp_type: *mut DWORD,
        lp_data: *mut BYTE,
        lpcb_data: *mut DWORD,
    ) -> LONG;
    pub fn RegSetValueExW(
        h_key: HKEY,
        lp_value_name: *const u16,
        reserved: DWORD,
        dw_type: DWORD,
        lp_data: *const BYTE,
        cb_data: DWORD,
    ) -> LONG;
    pub fn RegDeleteValueW(h_key: HKEY, lp_value_name: *const u16) -> LONG;
    pub fn RegCloseKey(h_key: HKEY) -> LONG;
}
