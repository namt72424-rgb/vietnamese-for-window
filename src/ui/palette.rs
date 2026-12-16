use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, AtomicIsize, Ordering};

use crate::config::{OutputCharset, ThemeMode};
use crate::engine::converter::{
    encode_from_unicode, remove_vietnamese_accents, transform_case, CaseTransform,
};
use crate::engine::secure_mem::secure_zero_string;
use crate::platform::clipboard::wipe_ram_clipboard_history;
use crate::platform::compat::{apply_modern_window_chrome_ex, get_window_dpi, scale_by_dpi};
use crate::platform::hardware::PerformanceProfile;
use crate::platform::hook::with_state;
use crate::platform::raii::OwnedGdiObj;
use crate::platform::sender::send_unicode_text;
use crate::platform::{
    get_x_lparam, get_y_lparam, loword, to_wide_null, CreateWindowExW, DefWindowProcW,
    GetClientRect, GetForegroundWindow, GetModuleHandleW, InvalidateRect, IsWindowVisible,
    LoadCursorW, RegisterClassExW, SetCursor, SetForegroundWindow, SetWindowPos, ShowWindow,
    SystemParametersInfoW, CS_HREDRAW, CS_VREDRAW, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE,
    DT_VCENTER, HWND, HWND_TOPMOST, IDC_ARROW, IDC_HAND, LPARAM, LRESULT, RECT, SPI_GETWORKAREA,
    SW_HIDE, SW_SHOW, UINT, VK_ESCAPE, VK_TAB, WM_ACTIVATE, WM_ERASEBKGND, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_PAINT, WNDCLASSEXW, WPARAM, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP,
};
use crate::ui::theme::{
    create_font, draw_pill_button, draw_round_box, draw_text_box, paint_double_buffered,
    resolve_palette,
};

const CLASS_NAME: &str = "VFW_SpotlightPalette";

static PALETTE_HWND: AtomicIsize = AtomicIsize::new(0);
static PALETTE_TAB: AtomicI32 = AtomicI32::new(0);
static PALETTE_HOVER: AtomicI32 = AtomicI32::new(-1);

const SYMBOL_GROUPS: &[(&str, &[&str])] = &[
    (
        "Mũi tên & Chỉ dẫn",
        &["→", "←", "↑", "↓", "↔", "⇒", "⇐", "⇔"],
    ),
    (
        "Toán học & Khoa học",
        &["±", "×", "÷", "≠", "≈", "≤", "≥", "∞", "√", "²", "³", "π"],
    ),
    (
        "Tiền tệ & Đơn vị",
        &["₫", "€", "£", "¥", "$", "°C", "°F", "%", "‰", "µ"],
    ),
    (
        "Văn bản & Đánh dấu",
        &["•", "—", "–", "…", "«", "»", "✓", "✗", "★", "©", "®", "™"],
    ),
];

#[derive(Clone)]
enum PaletteCmd {
    Close,
    SelectTab(i32),
    ClearClipboardRam,
    PasteClipPlain(usize),
    PasteClipUpper(usize),
    PasteClipStripped(usize),
    InsertSymbol(String),
}

struct PaletteZone {
    rect: RECT,
    cmd: PaletteCmd,
}

pub fn toggle_spotlight_palette() {
    let hwnd = ensure_palette_window();
    if hwnd == 0 {
        return;
    }
    // SAFETY: Toggles visibility of our owned Spotlight popup `hwnd` and restores focus when closing.
    unsafe {
        if IsWindowVisible(hwnd) != 0 {
            ShowWindow(hwnd, SW_HIDE);
            let _ = restore_previous_editor_focus();
        } else {
            sync_spotlight_palette();
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
    }
}

pub fn sync_spotlight_palette() {
    let hwnd = PALETTE_HWND.load(Ordering::SeqCst);
    if hwnd == 0 {
        return;
    }
    let (elder, theme_mode, profile) = with_state(|st| {
        (
            st.config.elder_large_ui,
            st.config.theme_mode,
            st.effective_performance_profile(),
        )
    })
    .unwrap_or((false, ThemeMode::Auto, PerformanceProfile::Balanced));

    let dpi = get_window_dpi(hwnd);
    let (w, h) = palette_size(dpi, elder);
    let mut work = RECT::new(0, 0, 1920, 1080);
    // SAFETY: Queries monitor work area and repositions our owned Spotlight popup `hwnd`.
    unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut RECT as *mut c_void, 0);
        let x = work.left + ((work.width() - w) / 2).max(12);
        let y = work.top + ((work.height() - h) / 3).max(12);
        let pal = resolve_palette(theme_mode);
        apply_modern_window_chrome_ex(hwnd, pal.is_dark, false, profile.allows_rounded_corners());
        SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, 0);
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
}

fn palette_size(dpi: u32, elder: bool) -> (i32, i32) {
    let bw = if elder { 720 } else { 630 };
    let bh = if elder { 520 } else { 456 };
    (scale_by_dpi(bw, dpi), scale_by_dpi(bh, dpi))
}

fn ensure_palette_window() -> HWND {
    let existing = PALETTE_HWND.load(Ordering::SeqCst);
    if existing != 0 {
        return existing;
    }
    // SAFETY: Registers Spotlight popup window class and creates our owned topmost popup window.
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls = to_wide_null(CLASS_NAME);
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: Some(palette_wnd_proc),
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
        let (w, h) = palette_size(dpi, false);
        let title = to_wide_null("Vietnamese for Window Spotlight");
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            cls.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            240,
            180,
            w,
            h,
            0,
            0,
            hinst,
            std::ptr::null(),
        );
        if hwnd != 0 {
            PALETTE_HWND.store(hwnd, Ordering::SeqCst);
        }
        hwnd
    }
}

fn restore_previous_editor_focus() -> bool {
    let target = with_state(|st| st.foreground.last_external_hwnd()).unwrap_or(0);
    if target == 0 {
        return false;
    }
    // SAFETY: Checks current foreground handle and returns focus to the tracked external editor `HWND`.
    let switched = unsafe {
        if GetForegroundWindow() != target {
            SetForegroundWindow(target);
            true
        } else {
            false
        }
    };
    if switched {
        std::thread::sleep(std::time::Duration::from_millis(18));
    }
    switched
}

fn build_palette_zones(rc: RECT, dpi: u32, tab: i32, clip_len: usize) -> Vec<PaletteZone> {
    let mut zones = Vec::with_capacity(64);
    let pad = scale_by_dpi(14, dpi);
    let gap = scale_by_dpi(8, dpi);
    let top_h = scale_by_dpi(34, dpi);

    let tab0_w = scale_by_dpi(236, dpi);
    let tab1_w = scale_by_dpi(214, dpi);
    let close_w = scale_by_dpi(72, dpi);

    zones.push(PaletteZone {
        rect: RECT::new(pad, pad, pad + tab0_w, pad + top_h),
        cmd: PaletteCmd::SelectTab(0),
    });
    zones.push(PaletteZone {
        rect: RECT::new(
            pad + tab0_w + gap,
            pad,
            pad + tab0_w + gap + tab1_w,
            pad + top_h,
        ),
        cmd: PaletteCmd::SelectTab(1),
    });
    zones.push(PaletteZone {
        rect: RECT::new(rc.right - pad - close_w, pad, rc.right - pad, pad + top_h),
        cmd: PaletteCmd::Close,
    });

    let body_top = pad + top_h + scale_by_dpi(12, dpi);

    if tab == 0 {
        let clear_w = scale_by_dpi(134, dpi);
        let sub_h = scale_by_dpi(28, dpi);
        zones.push(PaletteZone {
            rect: RECT::new(
                rc.right - pad - clear_w,
                body_top,
                rc.right - pad,
                body_top + sub_h,
            ),
            cmd: PaletteCmd::ClearClipboardRam,
        });

        let list_top = body_top + sub_h + scale_by_dpi(8, dpi);
        let row_h = scale_by_dpi(36, dpi);
        let row_gap = scale_by_dpi(5, dpi);
        let max_rows = ((rc.bottom - pad - list_top) / (row_h + row_gap)).max(1) as usize;
        let visible = clip_len.min(max_rows).min(20);

        let btn_w = scale_by_dpi(66, dpi);
        for idx in 0..visible {
            let y = list_top + (idx as i32) * (row_h + row_gap);
            let r_strip = RECT::new(
                rc.right - pad - btn_w,
                y + scale_by_dpi(4, dpi),
                rc.right - pad - scale_by_dpi(4, dpi),
                y + row_h - scale_by_dpi(4, dpi),
            );
            let r_upper = RECT::new(
                r_strip.left - scale_by_dpi(4, dpi) - btn_w,
                y + scale_by_dpi(4, dpi),
                r_strip.left - scale_by_dpi(4, dpi),
                y + row_h - scale_by_dpi(4, dpi),
            );
            let r_plain = RECT::new(pad, y, r_upper.left - scale_by_dpi(6, dpi), y + row_h);

            zones.push(PaletteZone {
                rect: r_plain,
                cmd: PaletteCmd::PasteClipPlain(idx),
            });
            zones.push(PaletteZone {
                rect: r_upper,
                cmd: PaletteCmd::PasteClipUpper(idx),
            });
            zones.push(PaletteZone {
                rect: r_strip,
                cmd: PaletteCmd::PasteClipStripped(idx),
            });
        }
    } else {
        let mut cur_y = body_top;
        let lbl_h = scale_by_dpi(22, dpi);
        let cell_h = scale_by_dpi(40, dpi);
        let usable_w = (rc.width() - pad * 2).max(240);

        for (_, syms) in SYMBOL_GROUPS {
            cur_y += lbl_h + scale_by_dpi(4, dpi);
            let cols = syms.len().max(1) as i32;
            let cell_w = (usable_w - gap * (cols - 1)) / cols;
            for (i, s) in syms.iter().enumerate() {
                let left = pad + (i as i32) * (cell_w + gap);
                let right = if i + 1 == syms.len() {
                    rc.right - pad
                } else {
                    left + cell_w
                };
                zones.push(PaletteZone {
                    rect: RECT::new(left, cur_y, right, cur_y + cell_h),
                    cmd: PaletteCmd::InsertSymbol((*s).to_string()),
                });
            }
            cur_y += cell_h + scale_by_dpi(12, dpi);
        }
    }

    zones
}

fn current_zones(hwnd: HWND) -> Vec<PaletteZone> {
    let mut rc = RECT::default();
    // SAFETY: `hwnd` is our valid Spotlight popup window handle.
    unsafe {
        GetClientRect(hwnd, &mut rc);
    }
    let dpi = get_window_dpi(hwnd);
    let tab = PALETTE_TAB.load(Ordering::SeqCst);
    let clip_len = with_state(|st| st.clipboard_history.len()).unwrap_or(0);
    build_palette_zones(rc, dpi, tab, clip_len)
}

unsafe extern "system" fn palette_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_ACTIVATE => {
            if loword(w_param) == 0 {
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_KEYDOWN => {
            let vk = w_param as u32;
            if vk == VK_ESCAPE {
                ShowWindow(hwnd, SW_HIDE);
                restore_previous_editor_focus();
                return 0;
            }
            if vk == VK_TAB {
                let next = if PALETTE_TAB.load(Ordering::SeqCst) == 0 {
                    1
                } else {
                    0
                };
                PALETTE_TAB.store(next, Ordering::SeqCst);
                InvalidateRect(hwnd, std::ptr::null(), 0);
                return 0;
            }
            if (0x31..=0x39).contains(&vk) {
                let slot = (vk - 0x31) as usize;
                let tab = PALETTE_TAB.load(Ordering::SeqCst);
                if tab == 0 {
                    execute_palette_cmd(hwnd, PaletteCmd::PasteClipPlain(slot));
                } else {
                    let flat_syms: Vec<&str> = SYMBOL_GROUPS
                        .iter()
                        .flat_map(|(_, arr)| arr.iter().copied())
                        .collect();
                    if let Some(&sym) = flat_syms.get(slot) {
                        execute_palette_cmd(hwnd, PaletteCmd::InsertSymbol(sym.to_string()));
                    }
                }
                return 0;
            }
            0
        }
        WM_MOUSEMOVE => {
            let x = get_x_lparam(l_param);
            let y = get_y_lparam(l_param);
            let zones = current_zones(hwnd);
            let hit = zones
                .iter()
                .position(|z| z.rect.contains(x, y))
                .map(|i| i as i32)
                .unwrap_or(-1);
            SetCursor(LoadCursorW(0, if hit >= 0 { IDC_HAND } else { IDC_ARROW }));
            if PALETTE_HOVER.swap(hit, Ordering::SeqCst) != hit {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let x = get_x_lparam(l_param);
            let y = get_y_lparam(l_param);
            let zones = current_zones(hwnd);
            if let Some(hit) = zones.into_iter().find(|z| z.rect.contains(x, y)) {
                execute_palette_cmd(hwnd, hit.cmd);
            }
            0
        }
        WM_PAINT => {
            paint_palette(hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

fn execute_palette_cmd(hwnd: HWND, cmd: PaletteCmd) {
    match cmd {
        PaletteCmd::Close => {
            // SAFETY: `hwnd` is our owned Spotlight popup window.
            unsafe {
                ShowWindow(hwnd, SW_HIDE);
            }
            let _ = restore_previous_editor_focus();
        }
        PaletteCmd::SelectTab(t) => {
            PALETTE_TAB.store(t, Ordering::SeqCst);
            // SAFETY: Repaints Spotlight tab body cleanly.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        PaletteCmd::ClearClipboardRam => {
            let _ = with_state(|st| wipe_ram_clipboard_history(&mut st.clipboard_history));
            // SAFETY: Repaints emptied clipboard history panel.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        PaletteCmd::PasteClipPlain(idx) => paste_history_slot(hwnd, idx, 0),
        PaletteCmd::PasteClipUpper(idx) => paste_history_slot(hwnd, idx, 1),
        PaletteCmd::PasteClipStripped(idx) => paste_history_slot(hwnd, idx, 2),
        PaletteCmd::InsertSymbol(sym) => {
            // SAFETY: Hides Spotlight popup before returning focus to target editor.
            unsafe {
                ShowWindow(hwnd, SW_HIDE);
            }
            let _ = restore_previous_editor_focus();
            let _ = with_state(|st| st.engine.reset());
            send_unicode_text(&sym);
        }
    }
}

fn paste_history_slot(hwnd: HWND, idx: usize, transform_kind: u8) {
    let maybe_payload = with_state(|st| {
        st.engine.reset();
        let item = st.clipboard_history.get(idx)?.clone();
        Some((item, st.config.charset))
    })
    .flatten();

    let Some((mut raw_item, charset)) = maybe_payload else {
        return;
    };

    // SAFETY: Hides Spotlight popup prior to pasting selected RAM-only clipboard item.
    unsafe {
        ShowWindow(hwnd, SW_HIDE);
    }
    let _ = restore_previous_editor_focus();

    let mut transformed = match transform_kind {
        1 => encode_from_unicode(&transform_case(&raw_item, CaseTransform::Upper), charset),
        2 => remove_vietnamese_accents(&raw_item),
        _ => encode_from_unicode(&raw_item, OutputCharset::Unicode),
    };
    send_unicode_text(&transformed);
    secure_zero_string(&mut raw_item);
    secure_zero_string(&mut transformed);
}

fn paint_palette(hwnd: HWND) {
    let dpi = get_window_dpi(hwnd);
    let tab = PALETTE_TAB.load(Ordering::SeqCst);
    let (elder, theme_mode, mut clips) = with_state(|st| {
        (
            st.config.elder_large_ui,
            st.config.theme_mode,
            st.clipboard_history.clone(),
        )
    })
    .unwrap_or((false, ThemeMode::Auto, Vec::new()));
    let pal = resolve_palette(theme_mode);

    paint_double_buffered(hwnd, |hdc, rc| {
        draw_round_box(
            hdc,
            rc,
            scale_by_dpi(14, dpi),
            pal.window_bg,
            Some(pal.border),
        );

        let pad = scale_by_dpi(14, dpi);
        let gap = scale_by_dpi(8, dpi);
        let top_h = scale_by_dpi(34, dpi);
        let tab0_w = scale_by_dpi(236, dpi);
        let tab1_w = scale_by_dpi(214, dpi);
        let close_w = scale_by_dpi(72, dpi);

        let _f_tab = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 15 } else { 13 }, dpi),
            700,
        ));
        let _f_body = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 15 } else { 13 }, dpi),
            500,
        ));
        let _f_sub = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 13 } else { 12 }, dpi),
            400,
        ));
        let _f_sym = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 19 } else { 17 }, dpi),
            600,
        ));
        let f_tab = _f_tab.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let f_body = _f_body.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let f_sub = _f_sub.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let f_sym = _f_sym.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let rad = scale_by_dpi(8, dpi);

        draw_pill_button(
            hdc,
            RECT::new(pad, pad, pad + tab0_w, pad + top_h),
            "1. Lịch sử Clipboard (RAM-Only)",
            if tab == 0 {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if tab == 0 { None } else { Some(pal.border) },
            if tab == 0 {
                pal.white
            } else {
                pal.text_primary
            },
            rad,
            f_tab,
        );
        draw_pill_button(
            hdc,
            RECT::new(
                pad + tab0_w + gap,
                pad,
                pad + tab0_w + gap + tab1_w,
                pad + top_h,
            ),
            "2. Ký tự đặc biệt & Biểu tượng",
            if tab == 1 {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if tab == 1 { None } else { Some(pal.border) },
            if tab == 1 {
                pal.white
            } else {
                pal.text_primary
            },
            rad,
            f_tab,
        );
        draw_pill_button(
            hdc,
            RECT::new(rc.right - pad - close_w, pad, rc.right - pad, pad + top_h),
            "Esc ✕",
            pal.card_alt_bg,
            Some(pal.border),
            pal.text_secondary,
            rad,
            f_sub,
        );

        let body_top = pad + top_h + scale_by_dpi(12, dpi);

        if tab == 0 {
            let clear_w = scale_by_dpi(134, dpi);
            let sub_h = scale_by_dpi(28, dpi);
            draw_text_box(
                hdc,
                "Bảo mật: Chỉ lưu trong RAM (tối đa 20 mục), tự bỏ qua mật khẩu. Nhấn phím 1–9 để dán ngay.",
                RECT::new(pad, body_top, rc.right - pad - clear_w - gap, body_top + sub_h),
                f_sub,
                pal.text_muted,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            draw_pill_button(
                hdc,
                RECT::new(
                    rc.right - pad - clear_w,
                    body_top,
                    rc.right - pad,
                    body_top + sub_h,
                ),
                "Xóa sạch RAM",
                pal.card_alt_bg,
                Some(pal.border),
                pal.accent_vn,
                scale_by_dpi(6, dpi),
                f_sub,
            );

            let list_top = body_top + sub_h + scale_by_dpi(8, dpi);
            if clips.is_empty() {
                let empty_box = RECT::new(pad, list_top, rc.right - pad, rc.bottom - pad);
                draw_round_box(hdc, empty_box, rad, pal.card_bg, Some(pal.border));
                draw_text_box(
                    hdc,
                    "Chưa có mục văn bản nào được sao chép trong phiên làm việc này (bấm Tab để chuyển sang Kho ký tự đặc biệt).",
                    RECT::new(
                        empty_box.left + scale_by_dpi(20, dpi),
                        empty_box.top,
                        empty_box.right - scale_by_dpi(20, dpi),
                        empty_box.bottom,
                    ),
                    f_body,
                    pal.text_muted,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
            } else {
                let row_h = scale_by_dpi(36, dpi);
                let row_gap = scale_by_dpi(5, dpi);
                let max_rows = ((rc.bottom - pad - list_top) / (row_h + row_gap)).max(1) as usize;
                let btn_w = scale_by_dpi(66, dpi);

                for (idx, item) in clips.iter().take(max_rows).take(20).enumerate() {
                    let y = list_top + (idx as i32) * (row_h + row_gap);
                    let row_rc = RECT::new(pad, y, rc.right - pad, y + row_h);
                    draw_round_box(
                        hdc,
                        row_rc,
                        scale_by_dpi(7, dpi),
                        pal.card_bg,
                        Some(pal.border),
                    );

                    let r_strip = RECT::new(
                        rc.right - pad - btn_w,
                        y + scale_by_dpi(4, dpi),
                        rc.right - pad - scale_by_dpi(4, dpi),
                        y + row_h - scale_by_dpi(4, dpi),
                    );
                    let r_upper = RECT::new(
                        r_strip.left - scale_by_dpi(4, dpi) - btn_w,
                        y + scale_by_dpi(4, dpi),
                        r_strip.left - scale_by_dpi(4, dpi),
                        y + row_h - scale_by_dpi(4, dpi),
                    );

                    let single_line: String = item
                        .chars()
                        .map(|c| {
                            if matches!(c, '\r' | '\n' | '\t') {
                                ' '
                            } else {
                                c
                            }
                        })
                        .take(90)
                        .collect();
                    let label = if idx < 9 {
                        format!("[{}]  {}", idx + 1, single_line)
                    } else {
                        format!(" •   {}", single_line)
                    };

                    draw_text_box(
                        hdc,
                        &label,
                        RECT::new(
                            pad + scale_by_dpi(10, dpi),
                            y,
                            r_upper.left - scale_by_dpi(8, dpi),
                            y + row_h,
                        ),
                        f_body,
                        pal.text_primary,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                    );
                    draw_pill_button(
                        hdc,
                        r_upper,
                        "IN HOA",
                        pal.card_alt_bg,
                        Some(pal.border),
                        pal.text_secondary,
                        scale_by_dpi(6, dpi),
                        f_sub,
                    );
                    draw_pill_button(
                        hdc,
                        r_strip,
                        "Bỏ dấu",
                        pal.card_alt_bg,
                        Some(pal.border),
                        pal.text_secondary,
                        scale_by_dpi(6, dpi),
                        f_sub,
                    );
                }
            }
        } else {
            let mut cur_y = body_top;
            let lbl_h = scale_by_dpi(22, dpi);
            let cell_h = scale_by_dpi(40, dpi);
            let usable_w = (rc.width() - pad * 2).max(240);

            for (group_title, syms) in SYMBOL_GROUPS {
                draw_text_box(
                    hdc,
                    group_title,
                    RECT::new(pad, cur_y, rc.right - pad, cur_y + lbl_h),
                    f_tab,
                    pal.text_secondary,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
                cur_y += lbl_h + scale_by_dpi(4, dpi);

                let cols = syms.len().max(1) as i32;
                let cell_w = (usable_w - gap * (cols - 1)) / cols;
                for (i, s) in syms.iter().enumerate() {
                    let left = pad + (i as i32) * (cell_w + gap);
                    let right = if i + 1 == syms.len() {
                        rc.right - pad
                    } else {
                        left + cell_w
                    };
                    draw_pill_button(
                        hdc,
                        RECT::new(left, cur_y, right, cur_y + cell_h),
                        s,
                        pal.key_bg,
                        Some(pal.border),
                        pal.text_primary,
                        scale_by_dpi(7, dpi),
                        f_sym,
                    );
                }
                cur_y += cell_h + scale_by_dpi(12, dpi);
            }
        }
    });
    wipe_ram_clipboard_history(&mut clips);
}
