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
    VK_BACK, VK_RETURN, WM_ERASEBKGND, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE,
    WM_MOUSEMOVE, WM_PAINT, WNDCLASSEXW, WPARAM, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP,
};
use crate::ui::theme::{
    create_font, draw_pill_button, draw_round_box, draw_text_box, paint_double_buffered,
    resolve_palette,
};

static OSK_HWND: AtomicIsize = AtomicIsize::new(0);
static OSK_DRAGGING: AtomicBool = AtomicBool::new(false);
static OSK_DRAG_X: AtomicI32 = AtomicI32::new(0);
static OSK_DRAG_Y: AtomicI32 = AtomicI32::new(0);
static OSK_HOVER: AtomicI32 = AtomicI32::new(-1);

const CLASS_NAME: &str = "VFW_OneTouchOSK";

const VOWEL_FAMILIES: &[(&str, [&str; 6])] = &[
    ("a", ["a", "á", "à", "ả", "ã", "ạ"]),
    ("ă", ["ă", "ắ", "ằ", "ẳ", "ẵ", "ặ"]),
    ("â", ["â", "ấ", "ầ", "ẩ", "ẫ", "ậ"]),
    ("e", ["e", "é", "è", "ẻ", "ẽ", "ẹ"]),
    ("ê", ["ê", "ế", "ề", "ể", "ễ", "ệ"]),
    ("i", ["i", "í", "ì", "ỉ", "ĩ", "ị"]),
    ("o", ["o", "ó", "ò", "ỏ", "õ", "ọ"]),
    ("ô", ["ô", "ố", "ồ", "ổ", "ỗ", "ộ"]),
    ("ơ", ["ơ", "ớ", "ờ", "ở", "ỡ", "ợ"]),
    ("u", ["u", "ú", "ù", "ủ", "ũ", "ụ"]),
    ("ư", ["ư", "ứ", "ừ", "ử", "ữ", "ự"]),
    ("y", ["y", "ý", "ỳ", "ỷ", "ỹ", "ỵ"]),
    ("đ", ["đ", "đa", "đá", "đà", "đã", "đạ"]),
];

const TONE_NAMES: [&str; 6] = ["ngang", "sắc", "huyền", "hỏi", "ngã", "nặng"];

#[derive(Clone)]
enum OskAction {
    Close,
    SelectFamily(usize),
    ToggleShift,
    ToggleLargeUi,
    Backspace,
    Enter,
    Voice,
    InsertText(String),
}

struct OskHitBox {
    rect: RECT,
    label: String,
    action: OskAction,
    accented: bool,
    selected: bool,
}

pub fn osk_hwnd() -> HWND {
    OSK_HWND.load(Ordering::SeqCst)
}

fn osk_dimensions(dpi: u32, elder: bool) -> (i32, i32) {
    let bw = if elder { 880 } else { 760 };
    let bh = if elder { 430 } else { 368 };
    (scale_by_dpi(bw, dpi), scale_by_dpi(bh, dpi))
}

pub fn toggle_osk_window() {
    let hwnd = ensure_osk_window();
    if hwnd == 0 {
        return;
    }
    // SAFETY: Shows or hides our owned non-activating on-screen keyboard window.
    unsafe {
        if IsWindowVisible(hwnd) != 0 {
            ShowWindow(hwnd, SW_HIDE);
        } else {
            sync_osk_window();
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
    }
}

pub fn sync_osk_window() {
    let hwnd = osk_hwnd();
    if hwnd == 0 {
        return;
    }
    let Some((elder, theme_mode, profile)) = with_state(|st| {
        (
            st.config.elder_large_ui,
            st.config.theme_mode,
            st.effective_performance_profile(),
        )
    }) else {
        return;
    };
    let dpi = get_window_dpi(hwnd);
    let (w, h) = osk_dimensions(dpi, elder);
    let pal = resolve_palette(theme_mode);
    apply_modern_window_chrome_ex(hwnd, pal.is_dark, false, profile.allows_rounded_corners());
    // SAFETY: Resizes our owned OSK window without activating it and requests repaint.
    unsafe {
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, w, h, SWP_NOACTIVATE | 0x0002);
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
}

fn ensure_osk_window() -> HWND {
    let existing = osk_hwnd();
    if existing != 0 {
        return existing;
    }

    // SAFETY: Registers OSK window class and creates our owned topmost non-activating tool window.
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls = to_wide_null(CLASS_NAME);
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: Some(osk_wnd_proc),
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
        let (w, h) = osk_dimensions(dpi, elder);

        let mut work = RECT::new(0, 0, 1280, 720);
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut RECT as *mut c_void, 0);
        let x = work.left + ((work.width() - w) / 2).max(10);
        let y = (work.bottom - h - scale_by_dpi(72, dpi)).max(work.top + 10);

        let title = to_wide_null("Bàn phím ảo Tiếng Việt 1 chạm");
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
            OSK_HWND.store(hwnd, Ordering::SeqCst);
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

fn build_osk_layout(
    rc: RECT,
    dpi: u32,
    selected_family: usize,
    uppercase: bool,
    elder: bool,
) -> Vec<OskHitBox> {
    let mut boxes = Vec::with_capacity(72);
    let pad = scale_by_dpi(10, dpi);
    let gap = scale_by_dpi(5, dpi);
    let header_h = scale_by_dpi(34, dpi);

    let close_w = scale_by_dpi(66, dpi);
    let size_w = scale_by_dpi(96, dpi);
    boxes.push(OskHitBox {
        rect: RECT::new(
            rc.right - pad - close_w,
            pad,
            rc.right - pad,
            pad + header_h,
        ),
        label: "Đóng ✕".to_string(),
        action: OskAction::Close,
        accented: false,
        selected: false,
    });
    boxes.push(OskHitBox {
        rect: RECT::new(
            rc.right - pad - close_w - gap - size_w,
            pad,
            rc.right - pad - close_w - gap,
            pad + header_h,
        ),
        label: if elder { "Chữ vừa" } else { "Chữ TO" }.to_string(),
        action: OskAction::ToggleLargeUi,
        accented: false,
        selected: elder,
    });

    let mut cur_y = pad + header_h + gap + scale_by_dpi(2, dpi);
    let usable_w = (rc.width() - pad * 2).max(200);

    let fam_count = VOWEL_FAMILIES.len() as i32;
    let fam_h = scale_by_dpi(if elder { 40 } else { 34 }, dpi);
    let fam_w = (usable_w - gap * (fam_count - 1)) / fam_count;
    for (idx, (fam_lbl, _)) in VOWEL_FAMILIES.iter().enumerate() {
        let left = pad + (idx as i32) * (fam_w + gap);
        let right = if idx + 1 == VOWEL_FAMILIES.len() {
            rc.right - pad
        } else {
            left + fam_w
        };
        let disp = if uppercase {
            transform_case(fam_lbl, CaseTransform::Upper)
        } else {
            (*fam_lbl).to_string()
        };
        boxes.push(OskHitBox {
            rect: RECT::new(left, cur_y, right, cur_y + fam_h),
            label: disp,
            action: OskAction::SelectFamily(idx),
            accented: false,
            selected: idx == selected_family,
        });
    }
    cur_y += fam_h + gap;

    let fam_idx = selected_family.min(VOWEL_FAMILIES.len() - 1);
    let (_, variants) = &VOWEL_FAMILIES[fam_idx];
    let tone_h = scale_by_dpi(if elder { 48 } else { 42 }, dpi);
    let tone_w = (usable_w - gap * 5) / 6;
    for (t_idx, raw_v) in variants.iter().enumerate() {
        let left = pad + (t_idx as i32) * (tone_w + gap);
        let right = if t_idx == 5 {
            rc.right - pad
        } else {
            left + tone_w
        };
        let v_str = if uppercase {
            transform_case(raw_v, CaseTransform::Upper)
        } else {
            (*raw_v).to_string()
        };
        let label = if fam_idx == 12 && t_idx > 0 {
            v_str.clone()
        } else {
            format!("{} ({})", v_str, TONE_NAMES[t_idx])
        };
        boxes.push(OskHitBox {
            rect: RECT::new(left, cur_y, right, cur_y + tone_h),
            label,
            action: OskAction::InsertText(v_str),
            accented: true,
            selected: false,
        });
    }
    cur_y += tone_h + gap + scale_by_dpi(3, dpi);

    let remain_h = (rc.bottom - pad - cur_y).max(120);
    let row_h = (remain_h - gap * 4) / 5;

    let row1: &[&str] = &[
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", ",", ".", "?",
    ];
    add_key_row(
        &mut boxes,
        pad,
        rc.right - pad,
        cur_y,
        row_h,
        gap,
        row1,
        uppercase,
        Some(("⌫ Xóa", 2, OskAction::Backspace)),
        None,
    );
    cur_y += row_h + gap;

    let row2: &[&str] = &[
        "q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "ă", "â", "ê",
    ];
    add_key_row(
        &mut boxes,
        pad,
        rc.right - pad,
        cur_y,
        row_h,
        gap,
        row2,
        uppercase,
        None,
        None,
    );
    cur_y += row_h + gap;

    let row3: &[&str] = &[
        "a", "s", "d", "đ", "f", "g", "h", "j", "k", "l", "ô", "ơ", "ư",
    ];
    add_key_row(
        &mut boxes,
        pad,
        rc.right - pad,
        cur_y,
        row_h,
        gap,
        row3,
        uppercase,
        None,
        None,
    );
    cur_y += row_h + gap;

    let row4: &[&str] = &["z", "x", "c", "v", "b", "n", "m", "!", ":"];
    add_key_row(
        &mut boxes,
        pad,
        rc.right - pad,
        cur_y,
        row_h,
        gap,
        row4,
        uppercase,
        Some(("↵ Dòng mới", 2, OskAction::Enter)),
        Some(("⇧ CHỮ HOA", 2, OskAction::ToggleShift, uppercase)),
    );
    cur_y += row_h + gap;

    let quick_w = (usable_w - gap * 4) / 6;
    let p1 = RECT::new(pad, cur_y, pad + quick_w, cur_y + row_h);
    let p2 = RECT::new(
        p1.right + gap,
        cur_y,
        p1.right + gap + quick_w,
        cur_y + row_h,
    );
    let p3 = RECT::new(
        p2.right + gap,
        cur_y,
        p2.right + gap + quick_w,
        cur_y + row_h,
    );
    let voice_r = RECT::new(
        rc.right - pad - quick_w,
        cur_y,
        rc.right - pad,
        cur_y + row_h,
    );
    let space_r = RECT::new(p3.right + gap, cur_y, voice_r.left - gap, cur_y + row_h);

    boxes.push(OskHitBox {
        rect: p1,
        label: "Xin chào ".to_string(),
        action: OskAction::InsertText("Xin chào ".to_string()),
        accented: false,
        selected: false,
    });
    boxes.push(OskHitBox {
        rect: p2,
        label: "Cảm ơn ".to_string(),
        action: OskAction::InsertText("Cảm ơn ".to_string()),
        accented: false,
        selected: false,
    });
    boxes.push(OskHitBox {
        rect: p3,
        label: "Việt Nam ".to_string(),
        action: OskAction::InsertText("Việt Nam ".to_string()),
        accented: false,
        selected: false,
    });
    boxes.push(OskHitBox {
        rect: space_r,
        label: "Dấu cách (Space)".to_string(),
        action: OskAction::InsertText(" ".to_string()),
        accented: false,
        selected: false,
    });
    boxes.push(OskHitBox {
        rect: voice_r,
        label: "Nói ra chữ".to_string(),
        action: OskAction::Voice,
        accented: true,
        selected: false,
    });

    boxes
}

#[allow(clippy::too_many_arguments)]
fn add_key_row(
    boxes: &mut Vec<OskHitBox>,
    left: i32,
    right: i32,
    top: i32,
    height: i32,
    gap: i32,
    keys: &[&str],
    uppercase: bool,
    tail: Option<(&str, i32, OskAction)>,
    head: Option<(&str, i32, OskAction, bool)>,
) {
    let head_units = head.as_ref().map(|(_, u, _, _)| *u).unwrap_or(0);
    let tail_units = tail.as_ref().map(|(_, u, _)| *u).unwrap_or(0);
    let total_units = keys.len() as i32 + head_units + tail_units;
    let total_gaps = (keys.len() as i32
        + if head.is_some() { 1 } else { 0 }
        + if tail.is_some() { 1 } else { 0 })
        - 1;
    let unit_w = ((right - left) - gap * total_gaps.max(0)) / total_units.max(1);

    let mut cur_x = left;
    if let Some((lbl, units, act, sel)) = head {
        let w = unit_w * units + gap * (units - 1).max(0);
        boxes.push(OskHitBox {
            rect: RECT::new(cur_x, top, cur_x + w, top + height),
            label: lbl.to_string(),
            action: act,
            accented: false,
            selected: sel,
        });
        cur_x += w + gap;
    }

    for (idx, k) in keys.iter().enumerate() {
        let is_last_overall = idx + 1 == keys.len() && tail.is_none();
        let r_edge = if is_last_overall {
            right
        } else {
            cur_x + unit_w
        };
        let text = if uppercase {
            transform_case(k, CaseTransform::Upper)
        } else {
            (*k).to_string()
        };
        boxes.push(OskHitBox {
            rect: RECT::new(cur_x, top, r_edge, top + height),
            label: text.clone(),
            action: OskAction::InsertText(text),
            accented: false,
            selected: false,
        });
        cur_x = r_edge + gap;
    }

    if let Some((lbl, _, act)) = tail {
        boxes.push(OskHitBox {
            rect: RECT::new(cur_x, top, right, top + height),
            label: lbl.to_string(),
            action: act,
            accented: false,
            selected: false,
        });
    }
}

fn current_osk_boxes(hwnd: HWND) -> Vec<OskHitBox> {
    let mut rc = RECT::default();
    unsafe {
        GetClientRect(hwnd, &mut rc);
    }
    let dpi = get_window_dpi(hwnd);
    let (fam, upper, elder) = with_state(|st| {
        (
            st.osk_selected_vowel,
            st.osk_uppercase,
            st.config.elder_large_ui,
        )
    })
    .unwrap_or((0, false, false));
    build_osk_layout(rc, dpi, fam, upper, elder)
}

unsafe extern "system" fn osk_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE,
        WM_ERASEBKGND => 1,
        WM_MOUSEMOVE => {
            if OSK_DRAGGING.load(Ordering::SeqCst) {
                let mut pt = POINT::default();
                GetCursorPos(&mut pt);
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    pt.x - OSK_DRAG_X.load(Ordering::SeqCst),
                    pt.y - OSK_DRAG_Y.load(Ordering::SeqCst),
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
                return 0;
            }
            let x = get_x_lparam(l_param);
            let y = get_y_lparam(l_param);
            let boxes = current_osk_boxes(hwnd);
            let hit = boxes
                .iter()
                .position(|b| b.rect.contains(x, y))
                .map(|i| i as i32)
                .unwrap_or(-1);
            SetCursor(LoadCursorW(0, if hit >= 0 { IDC_HAND } else { IDC_ARROW }));
            if OSK_HOVER.swap(hit, Ordering::SeqCst) != hit {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let x = get_x_lparam(l_param);
            let y = get_y_lparam(l_param);
            let boxes = current_osk_boxes(hwnd);
            if let Some(hit_box) = boxes.into_iter().find(|b| b.rect.contains(x, y)) {
                handle_osk_action(hwnd, hit_box.action);
            } else {
                let mut pt = POINT::default();
                let mut wrc = RECT::default();
                GetCursorPos(&mut pt);
                GetWindowRect(hwnd, &mut wrc);
                OSK_DRAG_X.store(pt.x - wrc.left, Ordering::SeqCst);
                OSK_DRAG_Y.store(pt.y - wrc.top, Ordering::SeqCst);
                OSK_DRAGGING.store(true, Ordering::SeqCst);
                SetCapture(hwnd);
            }
            0
        }
        WM_LBUTTONUP => {
            if OSK_DRAGGING.swap(false, Ordering::SeqCst) {
                ReleaseCapture();
            }
            0
        }
        WM_PAINT => {
            paint_osk(hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

fn handle_osk_action(hwnd: HWND, action: OskAction) {
    match action {
        OskAction::Close => {
            // SAFETY: Hides our owned OSK window cleanly.
            unsafe {
                ShowWindow(hwnd, SW_HIDE);
            }
        }
        OskAction::SelectFamily(idx) => {
            let _ = with_state(|st| st.osk_selected_vowel = idx);
            // SAFETY: Repaints OSK vowel variants row.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        OskAction::ToggleShift => {
            let _ = with_state(|st| st.osk_uppercase = !st.osk_uppercase);
            // SAFETY: Repaints OSK key labels after case toggle.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        OskAction::ToggleLargeUi => {
            let _ = with_state(|st| {
                st.config.elder_large_ui = !st.config.elder_large_ui;
                let _ = st.config.save_runtime();
            });
            crate::ui::refresh_all_windows();
        }
        OskAction::Backspace => {
            let _ = with_state(|st| st.engine.reset());
            send_virtual_key_tap(VK_BACK as u16);
        }
        OskAction::Enter => {
            let _ = with_state(|st| st.engine.reset());
            send_virtual_key_tap(VK_RETURN as u16);
        }
        OskAction::Voice => {
            crate::ui::action_trigger_voice();
        }
        OskAction::InsertText(txt) => {
            let charset = with_state(|st| {
                st.engine.reset();
                st.config.charset
            })
            .unwrap_or(OutputCharset::Unicode);
            let encoded = encode_from_unicode(&txt, charset);
            send_unicode_text(&encoded);
        }
    }
}

fn paint_osk(hwnd: HWND) {
    let dpi = get_window_dpi(hwnd);
    let hover = OSK_HOVER.load(Ordering::SeqCst);
    let (fam, upper, elder, theme_mode) = with_state(|st| {
        (
            st.osk_selected_vowel,
            st.osk_uppercase,
            st.config.elder_large_ui,
            st.config.theme_mode,
        )
    })
    .unwrap_or((0, false, false, ThemeMode::Auto));
    let pal = resolve_palette(theme_mode);

    paint_double_buffered(hwnd, |hdc, rc| {
        draw_round_box(
            hdc,
            rc,
            scale_by_dpi(14, dpi),
            pal.window_bg,
            Some(pal.border),
        );

        let pad = scale_by_dpi(12, dpi);
        let title_rc = RECT::new(
            pad,
            scale_by_dpi(10, dpi),
            rc.right - scale_by_dpi(185, dpi),
            scale_by_dpi(44, dpi),
        );
        let _title_font = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 17 } else { 15 }, dpi),
            700,
        ));
        let _key_font = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 17 } else { 14 }, dpi),
            600,
        ));
        let _accent_font = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 18 } else { 15 }, dpi),
            700,
        ));
        let title_font = _title_font.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let key_font = _key_font.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let accent_font = _accent_font.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);

        draw_text_box(
            hdc,
            "Bàn phím Tiếng Việt 1 chạm — Chọn nguyên âm rồi bấm dấu trực tiếp",
            title_rc,
            title_font,
            pal.text_primary,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let boxes = build_osk_layout(rc, dpi, fam, upper, elder);
        let radius = scale_by_dpi(8, dpi);

        for (idx, item) in boxes.iter().enumerate() {
            let is_hov = hover == idx as i32;
            let (bg, fg, border_col, font) = if item.selected {
                (pal.accent_vn, pal.white, None, accent_font)
            } else if item.accented {
                let fill = if is_hov {
                    pal.accent_vn
                } else {
                    pal.accent_vn_soft
                };
                let text_c = if is_hov { pal.white } else { pal.text_primary };
                (fill, text_c, Some(pal.accent_vn), accent_font)
            } else {
                let fill = if is_hov { pal.key_hover } else { pal.key_bg };
                (fill, pal.text_primary, Some(pal.border), key_font)
            };

            draw_pill_button(
                hdc,
                item.rect,
                &item.label,
                bg,
                border_col,
                fg,
                radius,
                font,
            );
        }
    });
}
