use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, Ordering};

use crate::platform::compat::{get_window_dpi, scale_by_dpi};
use crate::platform::hardware::PerformanceProfile;
use crate::platform::hook::with_state;
use crate::platform::raii::{OwnedGdiObj, OwnedMemDc, OwnedScreenDc, SelectedGdiObj};
use crate::platform::{
    to_wide_null, ClientToScreen, CreateDIBSection, CreateWindowExW, DefWindowProcW, GetCursorPos,
    GetForegroundWindow, GetGUIThreadInfo, GetModuleHandleW, GetWindowThreadProcessId, KillTimer,
    RegisterClassExW, SetTimer, SetWindowPos, ShowWindow, SystemParametersInfoW,
    UpdateLayeredWindow, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    GUITHREADINFO, HWND, HWND_TOPMOST, LPARAM, LRESULT, MA_NOACTIVATE, POINT, RECT, SIZE,
    SPI_GETWORKAREA, SWP_NOACTIVATE, SW_HIDE, SW_SHOWNOACTIVATE, UINT, ULW_ALPHA, WM_MOUSEACTIVATE,
    WM_TIMER, WNDCLASSEXW, WPARAM, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const CLASS_NAME: &str = "VFW_CaretIndicatorPill";
const TIMER_HOLD: usize = 9101;
const TIMER_FADE: usize = 9102;

static CARET_HWND: AtomicIsize = AtomicIsize::new(0);
static CURRENT_ALPHA: AtomicI32 = AtomicI32::new(0);
static CURRENT_IS_VN: AtomicBool = AtomicBool::new(true);
static CURRENT_POS_X: AtomicI32 = AtomicI32::new(0);
static CURRENT_POS_Y: AtomicI32 = AtomicI32::new(0);

pub fn hide_caret_indicator() {
    let hwnd = CARET_HWND.load(Ordering::SeqCst);
    if hwnd != 0 {
        unsafe {
            KillTimer(hwnd, TIMER_HOLD);
            KillTimer(hwnd, TIMER_FADE);
            ShowWindow(hwnd, SW_HIDE);
        }
    }
    CURRENT_ALPHA.store(0, Ordering::SeqCst);
}

pub fn trigger_caret_indicator() {
    let Some((enabled, fullscreen, is_vn, elder)) = with_state(|st| {
        (
            st.config.show_caret_indicator,
            st.fullscreen_active,
            st.config.vietnamese_enabled,
            st.config.elder_large_ui,
        )
    }) else {
        return;
    };

    if !enabled || fullscreen {
        hide_caret_indicator();
        return;
    }

    let hwnd = ensure_caret_window();
    if hwnd == 0 {
        return;
    }

    let dpi = get_window_dpi(hwnd);
    let (w, h) = pill_size(dpi, elder);
    let (px, py) = locate_caret_or_cursor(w, h, dpi);

    CURRENT_IS_VN.store(is_vn, Ordering::SeqCst);
    CURRENT_POS_X.store(px, Ordering::SeqCst);
    CURRENT_POS_Y.store(py, Ordering::SeqCst);
    CURRENT_ALPHA.store(245, Ordering::SeqCst);

    unsafe {
        KillTimer(hwnd, TIMER_HOLD);
        KillTimer(hwnd, TIMER_FADE);
        render_layered_pill(hwnd, px, py, w, h, is_vn, 245);
        SetWindowPos(hwnd, HWND_TOPMOST, px, py, w, h, SWP_NOACTIVATE);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetTimer(hwnd, TIMER_HOLD, 700, std::ptr::null());
    }
}

fn pill_size(dpi: u32, elder: bool) -> (i32, i32) {
    let bw = if elder { 56 } else { 44 };
    let bh = if elder { 34 } else { 28 };
    (scale_by_dpi(bw, dpi), scale_by_dpi(bh, dpi))
}

fn ensure_caret_window() -> HWND {
    let existing = CARET_HWND.load(Ordering::SeqCst);
    if existing != 0 {
        return existing;
    }

    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls = to_wide_null(CLASS_NAME);
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfn_wnd_proc: Some(caret_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: 0,
            hbr_background: 0,
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: cls.as_ptr(),
            h_icon_sm: 0,
        };
        RegisterClassExW(&wc);

        let title = to_wide_null("");
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            cls.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            44,
            28,
            0,
            0,
            hinst,
            std::ptr::null(),
        );
        if hwnd != 0 {
            CARET_HWND.store(hwnd, Ordering::SeqCst);
        }
        hwnd
    }
}

fn locate_caret_or_cursor(w: i32, h: i32, dpi: u32) -> (i32, i32) {
    let mut target_pt: Option<POINT> = None;
    unsafe {
        let fg = GetForegroundWindow();
        if fg != 0 {
            let tid = GetWindowThreadProcessId(fg, std::ptr::null_mut());
            if tid != 0 {
                let mut gti: GUITHREADINFO = std::mem::zeroed();
                gti.cb_size = std::mem::size_of::<GUITHREADINFO>() as u32;
                if GetGUIThreadInfo(tid, &mut gti) != 0 && gti.hwnd_caret != 0 {
                    let has_rect = gti.rc_caret.right > 0
                        || gti.rc_caret.bottom > 0
                        || gti.rc_caret.left > 0
                        || gti.rc_caret.top > 0;
                    if has_rect {
                        let mut pt = POINT {
                            x: gti.rc_caret.right,
                            y: gti.rc_caret.top,
                        };
                        if ClientToScreen(gti.hwnd_caret, &mut pt) != 0 {
                            target_pt = Some(POINT {
                                x: pt.x + scale_by_dpi(8, dpi),
                                y: pt.y - h - scale_by_dpi(4, dpi),
                            });
                        }
                    }
                }
            }
        }

        let raw_pt = if let Some(p) = target_pt {
            p
        } else {
            let mut cur = POINT::default();
            GetCursorPos(&mut cur);
            POINT {
                x: cur.x + scale_by_dpi(14, dpi),
                y: cur.y - h - scale_by_dpi(6, dpi),
            }
        };

        let mut work = RECT::new(0, 0, 1920, 1080);
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut RECT as *mut c_void, 0);

        let clamped_x = raw_pt
            .x
            .clamp(work.left + 4, (work.right - w - 4).max(work.left + 4));
        let clamped_y = raw_pt
            .y
            .clamp(work.top + 4, (work.bottom - h - 4).max(work.top + 4));
        (clamped_x, clamped_y)
    }
}

unsafe extern "system" fn caret_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE,
        WM_TIMER => {
            if w_param == TIMER_HOLD {
                KillTimer(hwnd, TIMER_HOLD);
                let (profile, hz) = with_state(|st| {
                    (
                        st.effective_performance_profile(),
                        st.hardware.specs.display_refresh_hz,
                    )
                })
                .unwrap_or((PerformanceProfile::Balanced, 60));

                if !profile.allows_fade_animation() {
                    hide_caret_indicator();
                } else {
                    let step_ms = profile.fade_frame_interval_ms(hz).max(12);
                    SetTimer(hwnd, TIMER_FADE, step_ms, std::ptr::null());
                }
            } else if w_param == TIMER_FADE {
                let prev = CURRENT_ALPHA.load(Ordering::SeqCst);
                let next = prev - 28;
                if next <= 0 {
                    hide_caret_indicator();
                } else {
                    CURRENT_ALPHA.store(next, Ordering::SeqCst);
                    let dpi = get_window_dpi(hwnd);
                    let elder = with_state(|st| st.config.elder_large_ui).unwrap_or(false);
                    let (w, h) = pill_size(dpi, elder);
                    let px = CURRENT_POS_X.load(Ordering::SeqCst);
                    let py = CURRENT_POS_Y.load(Ordering::SeqCst);
                    let is_vn = CURRENT_IS_VN.load(Ordering::SeqCst);
                    render_layered_pill(hwnd, px, py, w, h, is_vn, next as u8);
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

fn seg_dist(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let len_sq = vx * vx + vy * vy;
    let t = if len_sq > 1e-6 {
        ((wx * vx + wy * vy) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = px - (ax + t * vx);
    let dy = py - (ay + t * vy);
    (dx * dx + dy * dy).sqrt()
}

fn sample_pill_pixel(px: f32, py: f32, w: f32, h: f32, is_vn: bool) -> [f32; 4] {
    let cx = w * 0.5;
    let cy = h * 0.5;
    let radius = (h * 0.44).min(w * 0.44);
    let half_w = w * 0.47 - radius;
    let half_h = h * 0.47 - radius;

    let qx = (px - cx).abs() - half_w.max(0.0);
    let qy = (py - cy).abs() - half_h.max(0.0);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    let dist = (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - radius;

    if dist > 1.0 {
        return [0.0, 0.0, 0.0, 0.0];
    }

    let alpha = (0.5 - dist * 0.7).clamp(0.0, 1.0);
    let ny = (py / h).clamp(0.0, 1.0);
    let (mut r, mut g, mut b) = if is_vn {
        (0.90 - 0.16 * ny, 0.13 - 0.05 * ny, 0.21 - 0.06 * ny)
    } else {
        (0.16 - 0.04 * ny, 0.44 - 0.10 * ny, 0.95 - 0.14 * ny)
    };

    if dist > -1.35 {
        let border_t = ((dist + 1.35) / 1.35).clamp(0.0, 1.0) * 0.35;
        r = r * (1.0 - border_t) + border_t;
        g = g * (1.0 - border_t) + border_t;
        b = b * (1.0 - border_t) + border_t;
    }

    let gx = (px - cx) / (h * 0.5);
    let gy = (py - cy) / (h * 0.5);
    let glyph_d = if is_vn {
        let l = seg_dist(gx, gy, -0.36, -0.40, 0.0, 0.44);
        let rr = seg_dist(gx, gy, 0.0, 0.44, 0.36, -0.40);
        l.min(rr)
    } else {
        let s = seg_dist(gx, gy, -0.28, -0.42, -0.28, 0.42);
        let t = seg_dist(gx, gy, -0.28, -0.42, 0.30, -0.42);
        let m = seg_dist(gx, gy, -0.28, 0.0, 0.22, 0.0);
        let bo = seg_dist(gx, gy, -0.28, 0.42, 0.30, 0.42);
        s.min(t).min(m).min(bo)
    };

    let stroke = 0.135;
    if glyph_d < stroke + 0.09 {
        let cov = ((stroke + 0.04 - glyph_d) / 0.09).clamp(0.0, 1.0);
        r = r * (1.0 - cov) + cov;
        g = g * (1.0 - cov) + cov;
        b = b * (1.0 - cov) + cov;
    }

    [r, g, b, alpha]
}

unsafe fn render_layered_pill(
    hwnd: HWND,
    pos_x: i32,
    pos_y: i32,
    width: i32,
    height: i32,
    is_vn: bool,
    master_alpha: u8,
) {
    let Some(screen_dc) = OwnedScreenDc::get(0) else {
        return;
    };
    let Some(mem_dc) = OwnedMemDc::create_compatible(screen_dc.as_raw()) else {
        return;
    };

    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmi_header = BITMAPINFOHEADER {
        bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        bi_width: width,
        bi_height: -height,
        bi_planes: 1,
        bi_bit_count: 32,
        bi_compression: 0,
        bi_size_image: (width * height * 4) as u32,
        bi_x_pels_per_meter: 0,
        bi_y_pels_per_meter: 0,
        bi_clr_used: 0,
        bi_clr_important: 0,
    };

    let mut bits_ptr: *mut c_void = std::ptr::null_mut();
    let Some(dib) = OwnedGdiObj::new(CreateDIBSection(
        mem_dc.as_raw(),
        &bmi,
        0,
        &mut bits_ptr,
        0,
        0,
    )) else {
        return;
    };
    if !bits_ptr.is_null() {
        let pixels =
            std::slice::from_raw_parts_mut(bits_ptr as *mut u8, (width * height * 4) as usize);
        let wf = width as f32;
        let hf = height as f32;

        for y in 0..height {
            for x in 0..width {
                let mut ar = 0.0f32;
                let mut ag = 0.0f32;
                let mut ab = 0.0f32;
                let mut aa = 0.0f32;
                for sy in 0..2 {
                    for sx in 0..2 {
                        let spx = x as f32 + (sx as f32 + 0.5) * 0.5;
                        let spy = y as f32 + (sy as f32 + 0.5) * 0.5;
                        let s = sample_pill_pixel(spx, spy, wf, hf, is_vn);
                        ar += s[0] * s[3];
                        ag += s[1] * s[3];
                        ab += s[2] * s[3];
                        aa += s[3];
                    }
                }
                let idx = ((y * width + x) * 4) as usize;
                pixels[idx] = ((ab * 0.25).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                pixels[idx + 1] = ((ag * 0.25).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                pixels[idx + 2] = ((ar * 0.25).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                pixels[idx + 3] = ((aa * 0.25).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }

        let _sel_dib = SelectedGdiObj::select(mem_dc.as_raw(), dib.as_raw());
        let dst_pt = POINT { x: pos_x, y: pos_y };
        let sz = SIZE {
            cx: width,
            cy: height,
        };
        let src_pt = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            blend_op: AC_SRC_OVER,
            blend_flags: 0,
            source_constant_alpha: master_alpha,
            alpha_format: AC_SRC_ALPHA,
        };

        UpdateLayeredWindow(
            hwnd,
            screen_dc.as_raw(),
            &dst_pt,
            &sz,
            mem_dc.as_raw(),
            &src_pt,
            0,
            &blend,
            ULW_ALPHA,
        );
    }
}
