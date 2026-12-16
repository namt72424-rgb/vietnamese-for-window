use std::sync::atomic::{AtomicIsize, Ordering};

use crate::config::ThemeMode;
use crate::platform::compat::{apply_modern_window_chrome_ex, get_window_dpi, scale_by_dpi};
use crate::platform::hardware::PerformanceProfile;
use crate::platform::hook::with_state;
use crate::platform::raii::OwnedGdiObj;
use crate::platform::{
    to_wide_null, CreateWindowExW, DefWindowProcW, GetModuleHandleW, InvalidateRect, LoadCursorW,
    RegisterClassExW, SetForegroundWindow, ShowWindow, CS_HREDRAW, CS_VREDRAW, DT_LEFT,
    DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, HWND, IDC_ARROW, LPARAM, LRESULT, RECT, SW_HIDE,
    SW_RESTORE, SW_SHOW, UINT, WM_CLOSE, WM_ERASEBKGND, WM_PAINT, WNDCLASSEXW, WPARAM, WS_CAPTION,
    WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU,
};
use crate::ui::main_window::hidden_owner_hwnd;
use crate::ui::theme::{
    create_font, draw_round_box, draw_text_box, fill_solid_rect, paint_double_buffered,
    resolve_palette,
};
use crate::ui::tray::get_mode_icon;

static CHEAT_HWND: AtomicIsize = AtomicIsize::new(0);
const CLASS_NAME: &str = "VFW_CheatSheetWindow";

pub fn show_cheat_sheet_window() {
    let existing = CHEAT_HWND.load(Ordering::SeqCst);
    if existing != 0 {
        sync_cheat_sheet_window();
        // SAFETY: Restores and focuses our existing Cheat Sheet `HWND`.
        unsafe {
            ShowWindow(existing, SW_RESTORE);
            ShowWindow(existing, SW_SHOW);
            SetForegroundWindow(existing);
        }
        return;
    }

    // SAFETY: Registers Cheat Sheet window class and creates our owned helper window parented to `hidden_owner_hwnd()`.
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls = to_wide_null(CLASS_NAME);
        let icon = get_mode_icon(0, true);
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: Some(cheat_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: icon,
            h_cursor: LoadCursorW(0, IDC_ARROW),
            hbr_background: 0,
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: cls.as_ptr(),
            h_icon_sm: icon,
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
        let w = scale_by_dpi(if elder { 780 } else { 700 }, dpi);
        let h = scale_by_dpi(if elder { 560 } else { 490 }, dpi);

        let title = to_wide_null("Bảng hướng dẫn gõ Tiếng Việt — Vietnamese for Window");
        let owner = hidden_owner_hwnd();
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            140,
            110,
            w,
            h,
            owner,
            0,
            hinst,
            std::ptr::null(),
        );
        if hwnd != 0 {
            CHEAT_HWND.store(hwnd, Ordering::SeqCst);
            let pal = resolve_palette(theme_mode);
            apply_modern_window_chrome_ex(
                hwnd,
                pal.is_dark,
                false,
                profile.allows_rounded_corners(),
            );
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
    }
}

pub fn sync_cheat_sheet_window() {
    let hwnd = CHEAT_HWND.load(Ordering::SeqCst);
    if hwnd == 0 {
        return;
    }
    let (theme_mode, profile) =
        with_state(|st| (st.config.theme_mode, st.effective_performance_profile()))
            .unwrap_or((ThemeMode::Auto, PerformanceProfile::Balanced));
    let pal = resolve_palette(theme_mode);
    apply_modern_window_chrome_ex(hwnd, pal.is_dark, false, profile.allows_rounded_corners());
    // SAFETY: Requests repaint of Cheat Sheet client area.
    unsafe {
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
}

unsafe extern "system" fn cheat_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_PAINT => {
            paint_cheat_sheet(hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

fn paint_cheat_sheet(hwnd: HWND) {
    let dpi = get_window_dpi(hwnd);
    let (elder, theme_mode) = with_state(|st| (st.config.elder_large_ui, st.config.theme_mode))
        .unwrap_or((false, ThemeMode::Auto));
    let pal = resolve_palette(theme_mode);

    paint_double_buffered(hwnd, |hdc, rc| {
        fill_solid_rect(hdc, rc, pal.window_bg);

        let pad = scale_by_dpi(18, dpi);
        let gap = scale_by_dpi(14, dpi);
        let _h_font = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 21 } else { 19 }, dpi),
            700,
        ));
        let _c_title = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 17 } else { 15 }, dpi),
            700,
        ));
        let _body_font = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 15 } else { 13 }, dpi),
            400,
        ));
        let h_font = _h_font.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let c_title = _c_title.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let body_font = _body_font.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);

        draw_text_box(
            hdc,
            "Hướng dẫn gõ Tiếng Việt & Trợ năng 1 chạm",
            RECT::new(pad, pad, rc.right - pad, pad + scale_by_dpi(30, dpi)),
            h_font,
            pal.text_primary,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let grid_top = pad + scale_by_dpi(42, dpi);
        let col_w = (rc.width() - pad * 2 - gap) / 2;
        let row_h = (rc.bottom - pad - grid_top - gap) / 2;

        let cards: [(&str, &str, RECT); 4] = [
            (
                "1. Kiểu gõ TELEX (Phổ biến nhất)",
                "• Chữ cái có mũ/râu:  aa = â   ee = ê   oo = ô\n• Dấu trăng & móc:  aw = ă   ow = ơ   uw = ư   dd = đ\n• Cụm ươ thông minh:  uow = ươ  (VD: duowcj = được)\n• 5 Thanh điệu:  s = sắc   f = huyền   r = hỏi   x = ngã   j = nặng\n• Xóa dấu thanh:  z     (Gõ lặp 2 lần phím dấu để giữ tiếng Anh)",
                RECT::new(pad, grid_top, pad + col_w, grid_top + row_h),
            ),
            (
                "2. Kiểu gõ VNI (Dùng hàng phím số)",
                "• Chữ cái có mũ:  a6 = â   e6 = ê   o6 = ô\n• Dấu móc & trăng:  o7 = ơ   u7 = ư   a8 = ă   d9 = đ\n• 5 Thanh điệu:\n   1 = sắc (á)    2 = huyền (à)    3 = hỏi (ả)\n   4 = ngã (ã)    5 = nặng (ạ)     0 = xóa dấu thanh",
                RECT::new(pad + col_w + gap, grid_top, rc.right - pad, grid_top + row_h),
            ),
            (
                "3. Kiểu gõ VIQR (Chuẩn quy ước quốc tế)",
                "• Dấu mũ / trăng / móc:  a^ = â   a( = ă   o+ = ơ   u+ = ư   dd = đ\n• 5 Thanh điệu:\n   ' = sắc    ` = huyền    ? = hỏi    ~ = ngã    . = nặng\n• Thoát dấu câu cuối từ: dùng phím \\ trước dấu chấm hoặc hỏi (VD: Vie^.t\\.)",
                RECT::new(pad, grid_top + row_h + gap, pad + col_w, rc.bottom - pad),
            ),
            (
                "4. Phím tắt v2.1 & Trợ năng 1 chạm",
                "• Đổi Việt (V) / Anh (E): Ctrl + Shift hoặc Alt + Z\n• Cứu chữ quên bật Việt: Ctrl + Shift + R   |   Sửa CapsLock: Ctrl + Shift + K\n• Spotlight Clipboard & Ký tự: Ctrl + Alt + Space   |   Chuyển mã: Ctrl + Shift + F6\n• Bàn phím ảo 1 chạm: Ctrl + Shift + F7   |   Nói ra chữ (Win+H): Menu Bong bóng tròn",
                RECT::new(
                    pad + col_w + gap,
                    grid_top + row_h + gap,
                    rc.right - pad,
                    rc.bottom - pad,
                ),
            ),
        ];

        let rad = scale_by_dpi(12, dpi);
        let inner = scale_by_dpi(14, dpi);
        for (title, content, card_rc) in cards {
            draw_round_box(hdc, card_rc, rad, pal.card_bg, Some(pal.border));
            draw_text_box(
                hdc,
                title,
                RECT::new(
                    card_rc.left + inner,
                    card_rc.top + inner,
                    card_rc.right - inner,
                    card_rc.top + inner + scale_by_dpi(24, dpi),
                ),
                c_title,
                pal.accent_vn,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
            draw_text_box(
                hdc,
                content,
                RECT::new(
                    card_rc.left + inner,
                    card_rc.top + inner + scale_by_dpi(30, dpi),
                    card_rc.right - inner,
                    card_rc.bottom - inner,
                ),
                body_font,
                pal.text_secondary,
                DT_LEFT | DT_WORDBREAK,
            );
        }
    });
}
