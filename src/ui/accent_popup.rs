use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, Ordering};

use crate::config::{OutputCharset, ThemeMode};
use crate::engine::converter::{encode_from_unicode, transform_case, CaseTransform};
use crate::platform::compat::{apply_modern_window_chrome_ex, get_window_dpi, scale_by_dpi};
use crate::platform::hardware::PerformanceProfile;
use crate::platform::hook::with_state;
use crate::platform::raii::OwnedGdiObj;
use crate::platform::sender::{send_unicode_text, send_virtual_key_tap};
use crate::platform::{
    get_x_lparam, get_y_lparam, to_wide_null, CreateWindowExW, DefWindowProcW, GetClientRect,
    GetCursorPos, GetModuleHandleW, GetWindowRect, InvalidateRect, IsWindowVisible, LoadCursorW,
    RegisterClassExW, ReleaseCapture, SetCapture, SetCursor, SetWindowPos, ShowWindow,
    SystemParametersInfoW, CS_HREDRAW, CS_VREDRAW, DT_LEFT, DT_SINGLELINE, DT_VCENTER, HWND,
    HWND_TOPMOST, IDC_ARROW, IDC_HAND, LPARAM, LRESULT, MA_NOACTIVATE, POINT, RECT,
    SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_SHOWNOACTIVATE, UINT,
    VK_BACK, WM_ERASEBKGND, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_PAINT,
    WNDCLASSEXW, WPARAM, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use crate::ui::theme::{
    create_font, draw_pill_button, draw_round_box, draw_text_box, paint_double_buffered,
    resolve_palette,
};

static ACCENT_HWND: AtomicIsize = AtomicIsize::new(0);
static ACC_DRAGGING: AtomicBool = AtomicBool::new(false);
static ACC_DRAG_X: AtomicI32 = AtomicI32::new(0);
static ACC_DRAG_Y: AtomicI32 = AtomicI32::new(0);
static ACC_HOVER: AtomicI32 = AtomicI32::new(-1);

const CLASS_NAME: &str = "VFW_AccentPickerPopup";

const GRID_ROWS: &[[&str; 6]] = &[
    ["a", "á", "à", "ả", "ã", "ạ"],
    ["ă", "ắ", "ằ", "ẳ", "ẵ", "ặ"],
    ["â", "ấ", "ầ", "ẩ", "ẫ", "ậ"],
    ["e", "é", "è", "ẻ", "ẽ", "ẹ"],
    ["ê", "ế", "ề", "ể", "ễ", "ệ"],
    ["i", "í", "ì", "ỉ", "ĩ", "ị"],
    ["o", "ó", "ò", "ỏ", "õ", "ọ"],
    ["ô", "ố", "ồ", "ổ", "ỗ", "ộ"],
    ["ơ", "ớ", "ờ", "ở", "ỡ", "ợ"],
    ["u", "ú", "ù", "ủ", "ũ", "ụ"],
    ["ư", "ứ", "ừ", "ử", "ữ", "ự"],
    ["y", "ý", "ỳ", "ỷ", "ỹ", "ỵ"],
];

enum CellCmd {
    Close,
    ToggleCase,
    Backspace,
    Insert(String),
}

struct CellBox {
    rect: RECT,
    label: String,
    cmd: CellCmd,
    highlight: bool,
}

pub fn accent_popup_hwnd() -> HWND {
    ACCENT_HWND.load(Ordering::SeqCst)
}

fn popup_dimensions(dpi: u32, elder: bool) -> (i32, i32) {
    let w = if elder { 380 } else { 316 };
    let h = if elder { 520 } else { 442 };
    (scale_by_dpi(w, dpi), scale_by_dpi(h, dpi))
}

pub fn toggle_accent_popup() {
    let hwnd = ensure_accent_popup();
    if hwnd == 0 {
        return;
    }
    // SAFETY: Queries visibility and toggles our owned accent picker popup without activating it.
    unsafe {
        let visible = IsWindowVisible(hwnd) != 0;
        let _ = with_state(|st| {
            st.config.show_accent_popup = !visible;
            let _ = st.config.save_runtime();
        });
        if visible {
            ShowWindow(hwnd, SW_HIDE);
        } else {
            sync_accent_popup();
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
    }
    crate::ui::floating_bar::sync_floating_bar();
}

pub fn sync_accent_popup() {
    let hwnd = accent_popup_hwnd();
    if hwnd == 0 {
        return;
    }
    let Some((elder, theme_mode, profile, show, fullscreen)) = with_state(|st| {
        (
            st.config.elder_large_ui,
            st.config.theme_mode,
            st.effective_performance_profile(),
            st.config.show_accent_popup,
            st.fullscreen_active,
        )
    }) else {
        return;
    };
    let dpi = get_window_dpi(hwnd);
    let (w, h) = popup_dimensions(dpi, elder);
    let pal = resolve_palette(theme_mode);
    apply_modern_window_chrome_ex(hwnd, pal.is_dark, false, profile.allows_rounded_corners());
    // SAFETY: Updates size and visibility of our owned accent picker popup without stealing focus.
    unsafe {
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, w, h, SWP_NOACTIVATE | 0x0002);
        if show && !fullscreen {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        } else {
            ShowWindow(hwnd, SW_HIDE);
        }
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
}

fn ensure_accent_popup() -> HWND {
    let existing = accent_popup_hwnd();
    if existing != 0 {
        return existing;
    }

    // SAFETY: Registers accent popup class and creates an owned non-activating topmost tool window.
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls = to_wide_null(CLASS_NAME);
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: Some(accent_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: LoadCursorW(0, IDC_ARROW),
            hbr_background: 0,
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: cls.as_ptr(),
            h_icon_sm: 0,
        };
        RegisterClassExW(&wc);

        let dpi = get_window_dpi(0);
        let (elder, theme_mode, profile) = with_state(|st| {
            (
                st.config.elder_large_ui,
                st.config.theme_mode,
                st.effective_performance_profile(),
            )
        })
        .unwrap_or((false, ThemeMode::Auto, PerformanceProfile::Balanced));
        let (w, h) = popup_dimensions(dpi, elder);

        let mut work = RECT::new(0, 0, 1280, 720);
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut RECT as *mut c_void, 0);
        let x = (work.right - w - scale_by_dpi(28, dpi)).max(work.left + 12);
        let y = (work.bottom - h - scale_by_dpi(78, dpi)).max(work.top + 12);

        let title = to_wide_null("Bảng chọn dấu Tiếng Việt");
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            cls.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            x,
            y,
            w,
            h,
            0,
            0,
            hinst,
            std::ptr::null(),
        );
        if hwnd != 0 {
            ACCENT_HWND.store(hwnd, Ordering::SeqCst);
            let pal = resolve_palette(theme_mode);
            apply_modern_window_chrome_ex(
                hwnd,
                pal.is_dark,
                false,
                profile.allows_rounded_corners(),
            );
        }
        hwnd
    }
}

fn build_cells(rc: RECT, dpi: u32, uppercase: bool) -> Vec<CellBox> {
    let mut cells = Vec::with_capacity(80);
    let pad = scale_by_dpi(10, dpi);
    let gap = scale_by_dpi(4, dpi);
    let header_h = scale_by_dpi(30, dpi);

    let close_w = scale_by_dpi(34, dpi);
    cells.push(CellBox {
        rect: RECT::new(
            rc.right - pad - close_w,
            pad,
            rc.right - pad,
            pad + header_h,
        ),
        label: "✕".to_string(),
        cmd: CellCmd::Close,
        highlight: false,
    });

    let mut cur_y = pad + header_h + scale_by_dpi(6, dpi);
    let usable_w = (rc.width() - pad * 2).max(160);
    let total_rows = (GRID_ROWS.len() + 1) as i32;
    let avail_h = (rc.bottom - pad - cur_y).max(180);
    let row_h = (avail_h - gap * (total_rows - 1)) / total_rows;
    let col_w = (usable_w - gap * 5) / 6;

    for row in GRID_ROWS {
        for (c_idx, ch_str) in row.iter().enumerate() {
            let left = pad + (c_idx as i32) * (col_w + gap);
            let right = if c_idx == 5 {
                rc.right - pad
            } else {
                left + col_w
            };
            let val = if uppercase {
                transform_case(ch_str, CaseTransform::Upper)
            } else {
                (*ch_str).to_string()
            };
            cells.push(CellBox {
                rect: RECT::new(left, cur_y, right, cur_y + row_h),
                label: val.clone(),
                cmd: CellCmd::Insert(val),
                highlight: c_idx == 0,
            });
        }
        cur_y += row_h + gap;
    }

    let d_char = if uppercase { "Đ" } else { "đ" };
    let r_d = RECT::new(pad, cur_y, pad + col_w * 2 + gap, cur_y + row_h);
    let r_case = RECT::new(
        r_d.right + gap,
        cur_y,
        r_d.right + gap + col_w * 2 + gap,
        cur_y + row_h,
    );
    let r_bs = RECT::new(r_case.right + gap, cur_y, rc.right - pad, cur_y + row_h);

    cells.push(CellBox {
        rect: r_d,
        label: d_char.to_string(),
        cmd: CellCmd::Insert(d_char.to_string()),
        highlight: true,
    });
    cells.push(CellBox {
        rect: r_case,
        label: if uppercase {
            "⇧ HOA"
        } else {
            "⇧ thường"
        }
        .to_string(),
        cmd: CellCmd::ToggleCase,
        highlight: uppercase,
    });
    cells.push(CellBox {
        rect: r_bs,
        label: "⌫ Xóa".to_string(),
        cmd: CellCmd::Backspace,
        highlight: false,
    });

    cells
}

fn current_cells(hwnd: HWND) -> Vec<CellBox> {
    let mut rc = RECT::default();
    // SAFETY: Queries client area bounds of our owned accent popup window.
    unsafe {
        GetClientRect(hwnd, &mut rc);
    }
    let dpi = get_window_dpi(hwnd);
    let upper = with_state(|st| st.accent_uppercase).unwrap_or(false);
    build_cells(rc, dpi, upper)
}

unsafe extern "system" fn accent_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE,
        WM_ERASEBKGND => 1,
        WM_MOUSEMOVE => {
            if ACC_DRAGGING.load(Ordering::SeqCst) {
                let mut pt = POINT::default();
                GetCursorPos(&mut pt);
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    pt.x - ACC_DRAG_X.load(Ordering::SeqCst),
                    pt.y - ACC_DRAG_Y.load(Ordering::SeqCst),
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
                return 0;
            }
            let x = get_x_lparam(l_param);
            let y = get_y_lparam(l_param);
            let cells = current_cells(hwnd);
            let hit = cells
                .iter()
                .position(|c| c.rect.contains(x, y))
                .map(|i| i as i32)
                .unwrap_or(-1);
            SetCursor(LoadCursorW(0, if hit >= 0 { IDC_HAND } else { IDC_ARROW }));
            if ACC_HOVER.swap(hit, Ordering::SeqCst) != hit {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let x = get_x_lparam(l_param);
            let y = get_y_lparam(l_param);
            let cells = current_cells(hwnd);
            if let Some(hit) = cells.into_iter().find(|c| c.rect.contains(x, y)) {
                match hit.cmd {
                    CellCmd::Close => {
                        let _ = with_state(|st| {
                            st.config.show_accent_popup = false;
                            let _ = st.config.save_runtime();
                        });
                        ShowWindow(hwnd, SW_HIDE);
                        crate::ui::floating_bar::sync_floating_bar();
                    }
                    CellCmd::ToggleCase => {
                        let _ = with_state(|st| st.accent_uppercase = !st.accent_uppercase);
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    CellCmd::Backspace => {
                        let _ = with_state(|st| st.engine.reset());
                        send_virtual_key_tap(VK_BACK as u16);
                    }
                    CellCmd::Insert(txt) => {
                        let cs = with_state(|st| {
                            st.engine.reset();
                            st.config.charset
                        })
                        .unwrap_or(OutputCharset::Unicode);
                        send_unicode_text(&encode_from_unicode(&txt, cs));
                    }
                }
            } else {
                let mut pt = POINT::default();
                let mut wrc = RECT::default();
                GetCursorPos(&mut pt);
                GetWindowRect(hwnd, &mut wrc);
                ACC_DRAG_X.store(pt.x - wrc.left, Ordering::SeqCst);
                ACC_DRAG_Y.store(pt.y - wrc.top, Ordering::SeqCst);
                ACC_DRAGGING.store(true, Ordering::SeqCst);
                SetCapture(hwnd);
            }
            0
        }
        WM_LBUTTONUP => {
            if ACC_DRAGGING.swap(false, Ordering::SeqCst) {
                ReleaseCapture();
            }
            0
        }
        WM_PAINT => {
            paint_accent_popup(hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

fn paint_accent_popup(hwnd: HWND) {
    let dpi = get_window_dpi(hwnd);
    let hover = ACC_HOVER.load(Ordering::SeqCst);
    let (upper, elder, theme_mode) = with_state(|st| {
        (
            st.accent_uppercase,
            st.config.elder_large_ui,
            st.config.theme_mode,
        )
    })
    .unwrap_or((false, false, ThemeMode::Auto));
    let pal = resolve_palette(theme_mode);

    paint_double_buffered(hwnd, |hdc, rc| {
        draw_round_box(
            hdc,
            rc,
            scale_by_dpi(12, dpi),
            pal.window_bg,
            Some(pal.border),
        );

        let _title_font = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 16 } else { 14 }, dpi),
            700,
        ));
        let _cell_font = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 17 } else { 15 }, dpi),
            600,
        ));
        let title_font = _title_font.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let cell_font = _cell_font.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let pad = scale_by_dpi(10, dpi);
        draw_text_box(
            hdc,
            "Chọn nhanh chữ có dấu (1 chạm)",
            RECT::new(
                pad,
                pad,
                rc.right - scale_by_dpi(48, dpi),
                pad + scale_by_dpi(30, dpi),
            ),
            title_font,
            pal.text_primary,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let cells = build_cells(rc, dpi, upper);
        let rad = scale_by_dpi(6, dpi);
        for (idx, cell) in cells.iter().enumerate() {
            let is_hov = hover == idx as i32;
            let (bg, fg) = if is_hov {
                (pal.accent_vn, pal.white)
            } else if cell.highlight {
                (pal.accent_vn_soft, pal.text_primary)
            } else {
                (pal.key_bg, pal.text_primary)
            };
            draw_pill_button(
                hdc,
                cell.rect,
                &cell.label,
                bg,
                Some(pal.border),
                fg,
                rad,
                cell_font,
            );
        }
    });
}
