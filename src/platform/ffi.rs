use std::ffi::c_void;

use crate::platform::types::{
    ATOM, BITMAPINFO, BLENDFUNCTION, BOOL, BYTE, COLORREF, DEVMODEW, DISPLAY_DEVICEW, DWORD,
    GUITHREADINFO, HANDLE, HBITMAP, HBRUSH, HCURSOR, HDC, HFONT, HGDIOBJ, HGLOBAL, HHOOK, HICON,
    HINSTANCE, HKEY, HMENU, HMODULE, HMONITOR, HOOKPROC, HPEN, HWINEVENTHOOK, HWND, ICONINFO,
    INPUT, LOGFONTW, LONG, LPARAM, LRESULT, MEMORYSTATUSEX, MONITORINFO, MSG, NOTIFYICONDATAW,
    PAINTSTRUCT, POINT, RECT, SIZE, SYSTEM_INFO, SYSTEM_POWER_STATUS, TRACKMOUSEEVENT, UINT,
    WINEVENTPROC, WNDCLASSEXW, WPARAM,
};

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lp_module_name: *const u16) -> HMODULE;
    pub fn LoadLibraryW(lp_lib_file_name: *const u16) -> HMODULE;
    pub fn FreeLibrary(h_lib_module: HMODULE) -> BOOL;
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
    #[cfg(feature = "auto-clicker")]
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
    pub fn SetWinEventHook(
        event_min: DWORD,
        event_max: DWORD,
        hmod_win_event_proc: HMODULE,
        pfn_win_event_proc: WINEVENTPROC,
        id_process: DWORD,
        id_thread: DWORD,
        dw_flags: DWORD,
    ) -> HWINEVENTHOOK;
    pub fn UnhookWinEvent(h_win_event_hook: HWINEVENTHOOK) -> BOOL;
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
