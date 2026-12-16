use crate::platform::types::{BYTE, DWORD, HWND, LRESULT, UINT, WPARAM};

pub const VFW_SYNTHETIC_MAGIC: usize = 0x5646_5731;
#[cfg(feature = "auto-clicker")]
pub const VFW_AUTOCLICK_MAGIC: usize = 0x5646_4143;

pub const WM_CREATE: UINT = 0x0001;
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_MOVE: UINT = 0x0003;
pub const WM_SIZE: UINT = 0x0005;
pub const WM_ACTIVATE: UINT = 0x0006;
pub const WM_SETFOCUS: UINT = 0x0007;
pub const WM_KILLFOCUS: UINT = 0x0008;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_QUIT: UINT = 0x0012;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_SETTINGCHANGE: UINT = 0x001A;
pub const WM_MOUSEACTIVATE: UINT = 0x0021;
pub const WM_GETMINMAXINFO: UINT = 0x0024;
pub const WM_SETFONT: UINT = 0x0030;
pub const WM_DISPLAYCHANGE: UINT = 0x007E;
pub const WM_KEYDOWN: UINT = 0x0100;
pub const WM_KEYUP: UINT = 0x0101;
pub const WM_CHAR: UINT = 0x0102;
pub const WM_SYSKEYDOWN: UINT = 0x0104;
pub const WM_SYSKEYUP: UINT = 0x0105;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_SYSCOMMAND: UINT = 0x0112;
pub const WM_TIMER: UINT = 0x0113;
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

pub const EVENT_SYSTEM_FOREGROUND: DWORD = 0x0003;
pub const EVENT_SYSTEM_CAPTURESTART: DWORD = 0x0008;
pub const EVENT_OBJECT_FOCUS: DWORD = 0x8005;
pub const WINEVENT_OUTOFCONTEXT: DWORD = 0x0000;
pub const WINEVENT_SKIPOWNPROCESS: DWORD = 0x0002;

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
#[cfg(feature = "auto-clicker")]
pub const WM_APP_TOGGLE_AUTOCLICK: UINT = WM_APP + 12;
#[cfg(feature = "auto-clicker")]
pub const WM_APP_STOP_AUTOCLICK: UINT = WM_APP + 13;
#[cfg(feature = "auto-clicker")]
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
#[cfg(feature = "auto-clicker")]
pub const WH_MOUSE_LL: i32 = 14;
pub const HC_ACTION: i32 = 0;

#[cfg(feature = "auto-clicker")]
pub const INPUT_MOUSE: DWORD = 0;
pub const INPUT_KEYBOARD: DWORD = 1;
pub const KEYEVENTF_KEYUP: DWORD = 0x0002;
pub const KEYEVENTF_UNICODE: DWORD = 0x0004;

#[cfg(feature = "auto-clicker")]
pub const MOUSEEVENTF_MOVE: DWORD = 0x0001;
#[cfg(feature = "auto-clicker")]
pub const MOUSEEVENTF_LEFTDOWN: DWORD = 0x0002;
#[cfg(feature = "auto-clicker")]
pub const MOUSEEVENTF_LEFTUP: DWORD = 0x0004;
#[cfg(feature = "auto-clicker")]
pub const MOUSEEVENTF_RIGHTDOWN: DWORD = 0x0008;
#[cfg(feature = "auto-clicker")]
pub const MOUSEEVENTF_RIGHTUP: DWORD = 0x0010;
#[cfg(feature = "auto-clicker")]
pub const MOUSEEVENTF_MIDDLEDOWN: DWORD = 0x0020;
#[cfg(feature = "auto-clicker")]
pub const MOUSEEVENTF_MIDDLEUP: DWORD = 0x0040;
#[cfg(feature = "auto-clicker")]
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

pub const HKEY_CURRENT_USER: crate::platform::types::HKEY = -2147483647i32 as isize;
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
