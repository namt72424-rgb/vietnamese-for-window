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
pub type HWINEVENTHOOK = isize;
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
pub type WINEVENTPROC =
    Option<unsafe extern "system" fn(HWINEVENTHOOK, DWORD, HWND, LONG, LONG, DWORD, DWORD)>;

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

#[cfg(feature = "auto-clicker")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MSLLHOOKSTRUCT {
    pub pt: POINT,
    pub mouse_data: DWORD,
    pub flags: DWORD,
    pub time: DWORD,
    pub dw_extra_info: usize,
}

#[cfg(feature = "auto-clicker")]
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

#[cfg(not(feature = "auto-clicker"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputAbiPad {
    pub _words: [DWORD; 5],
    pub _extra: usize,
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
    #[cfg(feature = "auto-clicker")]
    pub mi: MOUSEINPUT,
    #[cfg(not(feature = "auto-clicker"))]
    pub _abi_pad: InputAbiPad,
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
