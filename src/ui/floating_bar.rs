use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicU8, Ordering};

use crate::config::{OrbIdleOpacity, OrbSize};
#[cfg(feature = "auto-clicker")]
use crate::platform::auto_clicker::is_auto_clicker_running;
use crate::platform::compat::{get_window_dpi, scale_by_dpi};
use crate::platform::hardware::PerformanceProfile;
use crate::platform::hook::{controller_hwnd, with_state};
use crate::platform::raii::{OwnedGdiObj, OwnedMemDc, OwnedScreenDc, SelectedGdiObj};
use crate::platform::{
    to_wide_null, CreateDIBSection, CreateWindowExW, DefWindowProcW, GetCursorPos,
    GetModuleHandleW, GetWindowRect, KillTimer, LoadCursorW, RegisterClassExW, ReleaseCapture,
    SetCapture, SetCursor, SetForegroundWindow, SetTimer, SetWindowPos, ShowWindow,
    SystemParametersInfoW, TrackMouseEvent, UpdateLayeredWindow, AC_SRC_ALPHA, AC_SRC_OVER,
    BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, HWND, HWND_TOPMOST, IDC_HAND, LPARAM, LRESULT,
    MA_NOACTIVATE, POINT, RECT, SIZE, SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
    SW_HIDE, SW_SHOWNOACTIVATE, TME_LEAVE, TRACKMOUSEEVENT, UINT, ULW_ALPHA, WM_ERASEBKGND,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSELEAVE, WM_MOUSEMOVE, WM_RBUTTONUP,
    WM_TIMER, WNDCLASSEXW, WPARAM, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP,
};
use crate::ui::tray::show_tray_context_menu;

const CLASS_NAME: &str = "VFW_CircularOrb";
const TIMER_ORB_IDLE: usize = 8101;
const TIMER_ORB_FADE: usize = 8102;
pub const ORB_IDLE_DELAY_MS: u32 = 2200;
pub const ORB_TOGGLE_FLASH_MS: u32 = 1200;
pub const ORB_FADE_FRAME_MS: u32 = 25;
pub const ORB_FADE_FRAMES: u8 = 14;

static FLOATING_HWND: AtomicIsize = AtomicIsize::new(0);
static DRAGGING: AtomicBool = AtomicBool::new(false);
static DID_DRAG: AtomicBool = AtomicBool::new(false);
static HOVERED: AtomicBool = AtomicBool::new(false);
static MENU_OPEN: AtomicBool = AtomicBool::new(false);
static IS_IDLE_DIM: AtomicBool = AtomicBool::new(false);
static CURRENT_ALPHA: AtomicU8 = AtomicU8::new(255);
static DRAG_START_X: AtomicI32 = AtomicI32::new(0);
static DRAG_START_Y: AtomicI32 = AtomicI32::new(0);
static DRAG_OFFSET_X: AtomicI32 = AtomicI32::new(0);
static DRAG_OFFSET_Y: AtomicI32 = AtomicI32::new(0);

pub fn floating_hwnd() -> HWND {
    FLOATING_HWND.load(Ordering::SeqCst)
}

pub fn orb_diameter_px(size: OrbSize, dpi: u32) -> i32 {
    scale_by_dpi(size.diameter_base_px(), dpi)
}

pub fn is_drag_gesture(start_x: i32, start_y: i32, cur_x: i32, cur_y: i32) -> bool {
    (cur_x - start_x).abs() >= 4 || (cur_y - start_y).abs() >= 4
}

pub fn snap_orb_x_to_edge(
    x: i32,
    canvas_w: i32,
    work_left: i32,
    work_right: i32,
    threshold: i32,
    margin: i32,
) -> i32 {
    let min_x = work_left + margin;
    let max_x = (work_right - canvas_w - margin).max(min_x);
    if (x - work_left).abs() < threshold {
        return min_x;
    }
    if (work_right - (x + canvas_w)).abs() < threshold {
        return max_x;
    }
    x.clamp(
        work_left + 4,
        (work_right - canvas_w - 4).max(work_left + 4),
    )
}

pub fn idle_orb_alpha(
    opacity: OrbIdleOpacity,
    hovered: bool,
    dragging: bool,
    menu_open: bool,
    is_idle: bool,
) -> u8 {
    if hovered || dragging || menu_open || !is_idle {
        255
    } else {
        opacity.idle_alpha()
    }
}

pub fn fade_step_delta(target_alpha: u8) -> u8 {
    if target_alpha == 255 {
        return 0;
    }
    (255u16 - target_alpha as u16)
        .div_ceil(ORB_FADE_FRAMES as u16)
        .max(1) as u8
}

fn orb_canvas_metrics(size: OrbSize, _profile: PerformanceProfile, dpi: u32) -> (i32, i32, i32) {
    let diameter = orb_diameter_px(size, dpi);
    let pad = scale_by_dpi(2, dpi);
    (diameter + pad * 2, diameter, pad)
}

pub fn create_floating_bar() -> HWND {
    let existing = floating_hwnd();
    if existing != 0 {
        return existing;
    }

    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls = to_wide_null(CLASS_NAME);
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfn_wnd_proc: Some(floating_wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: LoadCursorW(0, IDC_HAND),
            hbr_background: 0,
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: cls.as_ptr(),
            h_icon_sm: 0,
        };
        RegisterClassExW(&wc);

        let dpi = get_window_dpi(0);
        let (orb_size, saved_x, saved_y, show, fullscreen, vn_on, profile) = with_state(|st| {
            (
                st.config.orb_size,
                st.config.floating_x,
                st.config.floating_y,
                st.config.show_floating_bar,
                st.fullscreen_active,
                st.config.vietnamese_enabled,
                st.effective_performance_profile(),
            )
        })
        .unwrap_or((
            OrbSize::Medium,
            -1,
            -1,
            true,
            false,
            true,
            PerformanceProfile::Balanced,
        ));

        let (canvas_sz, _, _) = orb_canvas_metrics(orb_size, profile, dpi);
        let mut work = RECT::new(0, 0, 1280, 720);
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut RECT as *mut c_void, 0);

        let pos_x = if saved_x >= work.left && saved_x + 16 <= work.right {
            saved_x.clamp(
                work.left + 4,
                (work.right - canvas_sz - 4).max(work.left + 4),
            )
        } else {
            (work.right - canvas_sz - scale_by_dpi(20, dpi)).max(work.left + 8)
        };
        let pos_y = if saved_y >= work.top && saved_y + 16 <= work.bottom {
            saved_y.clamp(
                work.top + 4,
                (work.bottom - canvas_sz - 4).max(work.top + 4),
            )
        } else {
            (work.bottom - canvas_sz - scale_by_dpi(28, dpi)).max(work.top + 8)
        };

        let title = to_wide_null("Vietnamese for Window Orb");
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            cls.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            pos_x,
            pos_y,
            canvas_sz,
            canvas_sz,
            0,
            0,
            hinst,
            std::ptr::null(),
        );

        if hwnd != 0 {
            FLOATING_HWND.store(hwnd, Ordering::SeqCst);
            CURRENT_ALPHA.store(255, Ordering::SeqCst);
            IS_IDLE_DIM.store(false, Ordering::SeqCst);
            render_layered_orb(hwnd, vn_on, orb_size, profile, 255);
            if show && !fullscreen {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                arm_idle_timer(hwnd, ORB_IDLE_DELAY_MS);
            }
        }
        hwnd
    }
}

fn current_idle_target_alpha() -> u8 {
    with_state(|st| st.config.orb_idle_opacity.idle_alpha()).unwrap_or(58)
}

fn arm_idle_timer(hwnd: HWND, delay_ms: u32) {
    unsafe {
        KillTimer(hwnd, TIMER_ORB_IDLE);
        if current_idle_target_alpha() < 255
            && !HOVERED.load(Ordering::SeqCst)
            && !DRAGGING.load(Ordering::SeqCst)
            && !MENU_OPEN.load(Ordering::SeqCst)
        {
            SetTimer(hwnd, TIMER_ORB_IDLE, delay_ms, std::ptr::null());
        }
    }
}

pub fn sync_floating_bar() {
    let hwnd = floating_hwnd();
    if hwnd == 0 {
        return;
    }
    let Some((show, fullscreen, orb_size, vn_on, profile)) = with_state(|st| {
        (
            st.config.show_floating_bar,
            st.fullscreen_active,
            st.config.orb_size,
            st.config.vietnamese_enabled,
            st.effective_performance_profile(),
        )
    }) else {
        return;
    };

    unsafe {
        if !show || fullscreen {
            KillTimer(hwnd, TIMER_ORB_IDLE);
            KillTimer(hwnd, TIMER_ORB_FADE);
            ShowWindow(hwnd, SW_HIDE);
            return;
        }
        wake_orb_brightness(hwnd, Some(ORB_IDLE_DELAY_MS));
        render_layered_orb(
            hwnd,
            vn_on,
            orb_size,
            profile,
            CURRENT_ALPHA.load(Ordering::SeqCst),
        );
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
}

pub fn flash_orb_on_mode_change() {
    let hwnd = floating_hwnd();
    if hwnd == 0 {
        return;
    }
    let visible =
        with_state(|st| st.config.show_floating_bar && !st.fullscreen_active).unwrap_or(false);
    if !visible {
        return;
    }
    wake_orb_brightness(hwnd, Some(ORB_TOGGLE_FLASH_MS));
    redraw_orb_current(hwnd);
}

fn wake_orb_brightness(hwnd: HWND, arm_delay_ms: Option<u32>) {
    IS_IDLE_DIM.store(false, Ordering::SeqCst);
    CURRENT_ALPHA.store(255, Ordering::SeqCst);
    unsafe {
        KillTimer(hwnd, TIMER_ORB_FADE);
        KillTimer(hwnd, TIMER_ORB_IDLE);
    }
    if let Some(delay_ms) = arm_delay_ms {
        arm_idle_timer(hwnd, delay_ms);
    }
}

unsafe extern "system" fn floating_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE,
        WM_ERASEBKGND => 1,
        WM_MOUSEMOVE => {
            let mut tme = TRACKMOUSEEVENT {
                cb_size: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dw_flags: TME_LEAVE,
                hwnd_track: hwnd,
                dw_hover_time: 0,
            };
            TrackMouseEvent(&mut tme);

            if !HOVERED.swap(true, Ordering::SeqCst) || IS_IDLE_DIM.load(Ordering::SeqCst) {
                wake_orb_brightness(hwnd, None);
                redraw_orb_current(hwnd);
            }

            if DRAGGING.load(Ordering::SeqCst) {
                let mut pt = POINT::default();
                GetCursorPos(&mut pt);
                if is_drag_gesture(
                    DRAG_START_X.load(Ordering::SeqCst),
                    DRAG_START_Y.load(Ordering::SeqCst),
                    pt.x,
                    pt.y,
                ) {
                    DID_DRAG.store(true, Ordering::SeqCst);
                    let new_x = pt.x - DRAG_OFFSET_X.load(Ordering::SeqCst);
                    let new_y = pt.y - DRAG_OFFSET_Y.load(Ordering::SeqCst);
                    SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        new_x,
                        new_y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
                return 0;
            }

            SetCursor(LoadCursorW(0, IDC_HAND));
            0
        }
        WM_MOUSELEAVE => {
            HOVERED.store(false, Ordering::SeqCst);
            if !DRAGGING.load(Ordering::SeqCst) && !MENU_OPEN.load(Ordering::SeqCst) {
                arm_idle_timer(hwnd, ORB_IDLE_DELAY_MS);
            }
            0
        }
        WM_LBUTTONDOWN => {
            wake_orb_brightness(hwnd, None);
            redraw_orb_current(hwnd);
            let mut pt = POINT::default();
            let mut wrc = RECT::default();
            GetCursorPos(&mut pt);
            GetWindowRect(hwnd, &mut wrc);
            DRAG_START_X.store(pt.x, Ordering::SeqCst);
            DRAG_START_Y.store(pt.y, Ordering::SeqCst);
            DRAG_OFFSET_X.store(pt.x - wrc.left, Ordering::SeqCst);
            DRAG_OFFSET_Y.store(pt.y - wrc.top, Ordering::SeqCst);
            DID_DRAG.store(false, Ordering::SeqCst);
            DRAGGING.store(true, Ordering::SeqCst);
            SetCapture(hwnd);
            0
        }
        WM_LBUTTONUP => {
            if DRAGGING.swap(false, Ordering::SeqCst) {
                ReleaseCapture();
                if DID_DRAG.swap(false, Ordering::SeqCst) {
                    let dpi = get_window_dpi(hwnd);
                    let mut wrc = RECT::default();
                    GetWindowRect(hwnd, &mut wrc);
                    let mut work = RECT::new(0, 0, 1920, 1080);
                    SystemParametersInfoW(
                        SPI_GETWORKAREA,
                        0,
                        &mut work as *mut RECT as *mut c_void,
                        0,
                    );
                    let threshold = scale_by_dpi(24, dpi);
                    let margin = scale_by_dpi(8, dpi);
                    let snapped_x = snap_orb_x_to_edge(
                        wrc.left,
                        wrc.width(),
                        work.left,
                        work.right,
                        threshold,
                        margin,
                    );
                    let snapped_y = wrc.top.clamp(
                        work.top + 4,
                        (work.bottom - wrc.height() - 4).max(work.top + 4),
                    );
                    SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        snapped_x,
                        snapped_y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                    let _ = with_state(|st| {
                        st.config.floating_x = snapped_x;
                        st.config.floating_y = snapped_y;
                        let _ = st.config.save_runtime();
                    });
                    arm_idle_timer(hwnd, ORB_IDLE_DELAY_MS);
                } else {
                    crate::ui::action_toggle_vietnamese();
                }
            }
            0
        }
        WM_RBUTTONUP => {
            MENU_OPEN.store(true, Ordering::SeqCst);
            wake_orb_brightness(hwnd, None);
            redraw_orb_current(hwnd);
            let ctrl = controller_hwnd();
            let prev_ext = with_state(|st| st.foreground.last_external_hwnd()).unwrap_or(0);
            let mut invoked_cmd = 0u16;
            if ctrl != 0 {
                if let Some(cfg) = with_state(|st| st.config.clone()) {
                    let cmd = show_tray_context_menu(ctrl, &cfg);
                    invoked_cmd = cmd;
                    if cmd != 0 {
                        crate::ui::action_handle_tray_cmd(ctrl, cmd);
                    }
                    if prev_ext != 0
                        && !matches!(
                            cmd,
                            crate::ui::tray::CMD_TRAY_OPEN_MAIN
                                | crate::ui::tray::CMD_TRAY_CHEAT_SHEET
                                | crate::ui::tray::CMD_TRAY_PALETTE
                        )
                    {
                        SetForegroundWindow(prev_ext);
                    }
                }
            }
            MENU_OPEN.store(false, Ordering::SeqCst);
            if invoked_cmd != crate::ui::tray::CMD_TRAY_TOGGLE_VE {
                arm_idle_timer(hwnd, ORB_IDLE_DELAY_MS);
            }
            0
        }
        WM_TIMER => {
            if w_param == TIMER_ORB_IDLE {
                KillTimer(hwnd, TIMER_ORB_IDLE);
                if !HOVERED.load(Ordering::SeqCst)
                    && !DRAGGING.load(Ordering::SeqCst)
                    && !MENU_OPEN.load(Ordering::SeqCst)
                {
                    let (profile, opacity) = with_state(|st| {
                        (
                            st.effective_performance_profile(),
                            st.config.orb_idle_opacity,
                        )
                    })
                    .unwrap_or((PerformanceProfile::Balanced, OrbIdleOpacity::Ghost78));

                    let target = opacity.idle_alpha();
                    if target == 255 {
                        return 0;
                    }
                    IS_IDLE_DIM.store(true, Ordering::SeqCst);
                    if profile == PerformanceProfile::UltraLight {
                        CURRENT_ALPHA.store(target, Ordering::SeqCst);
                        redraw_orb_current(hwnd);
                    } else {
                        SetTimer(hwnd, TIMER_ORB_FADE, ORB_FADE_FRAME_MS, std::ptr::null());
                    }
                }
            } else if w_param == TIMER_ORB_FADE {
                if HOVERED.load(Ordering::SeqCst)
                    || DRAGGING.load(Ordering::SeqCst)
                    || MENU_OPEN.load(Ordering::SeqCst)
                {
                    KillTimer(hwnd, TIMER_ORB_FADE);
                    return 0;
                }
                let target = current_idle_target_alpha();
                if target == 255 {
                    IS_IDLE_DIM.store(false, Ordering::SeqCst);
                    CURRENT_ALPHA.store(255, Ordering::SeqCst);
                    redraw_orb_current(hwnd);
                    KillTimer(hwnd, TIMER_ORB_FADE);
                    return 0;
                }
                let prev = CURRENT_ALPHA.load(Ordering::SeqCst);
                if prev <= target {
                    KillTimer(hwnd, TIMER_ORB_FADE);
                } else {
                    let step = fade_step_delta(target).max(1);
                    let next = prev.saturating_sub(step).max(target);
                    CURRENT_ALPHA.store(next, Ordering::SeqCst);
                    redraw_orb_current(hwnd);
                    if next <= target {
                        KillTimer(hwnd, TIMER_ORB_FADE);
                    }
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

fn redraw_orb_current(hwnd: HWND) {
    if let Some((vn_on, orb_size, profile)) = with_state(|st| {
        (
            st.config.vietnamese_enabled,
            st.config.orb_size,
            st.effective_performance_profile(),
        )
    }) {
        let alpha = CURRENT_ALPHA.load(Ordering::SeqCst);
        unsafe {
            render_layered_orb(hwnd, vn_on, orb_size, profile, alpha);
        }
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

fn star_sdf(px: f32, py: f32, cx: f32, cy: f32, outer_r: f32) -> f32 {
    let x = px - cx;
    let y = py - cy;
    let dist = (x * x + y * y).sqrt();
    if dist > outer_r * 1.15 {
        return dist - outer_r * 0.65;
    }
    let angle = y.atan2(x) + std::f32::consts::FRAC_PI_2;
    let sector = (2.0 * std::f32::consts::PI) / 5.0;
    let a = ((angle % sector) + sector) % sector;
    let local = (a - sector * 0.5).abs();
    let t = (local / (sector * 0.5)).clamp(0.0, 1.0);
    let star_r = outer_r * (1.0 - 0.56 * t);
    dist - star_r
}

fn sample_orb_pixel(
    px: f32,
    py: f32,
    canvas_sz: f32,
    radius: f32,
    is_vn: bool,
    auto_clicker_on: bool,
    shadow_enabled: bool,
) -> [f32; 4] {
    let cx = canvas_sz * 0.5;
    let cy = canvas_sz * 0.5;
    let dx = px - cx;
    let dy = py - cy;
    let dist_center = (dx * dx + dy * dy).sqrt();
    let circle_dist = dist_center - radius;

    let mut out_r = 0.0f32;
    let mut out_g = 0.0f32;
    let mut out_b = 0.0f32;
    let mut out_a = 0.0f32;

    if shadow_enabled && circle_dist > -0.8 {
        let sdx = px - cx;
        let sdy = py - (cy + 0.65);
        let sdist = (sdx * sdx + sdy * sdy).sqrt() - radius;
        if sdist < 1.35 && sdist > -1.0 {
            let falloff = (1.0 - (sdist.max(0.0) / 1.35)).clamp(0.0, 1.0);
            out_a = falloff * falloff * 0.28;
        }
    }

    if auto_clicker_on {
        let halo_dist = (dist_center - (radius + 0.9)).abs();
        if halo_dist < 1.1 {
            let h_cov = (1.0 - halo_dist / 1.1).clamp(0.0, 1.0);
            out_r = out_r * (1.0 - h_cov) + (16.0 / 255.0) * h_cov;
            out_g = out_g * (1.0 - h_cov) + (185.0 / 255.0) * h_cov;
            out_b = out_b * (1.0 - h_cov) + (129.0 / 255.0) * h_cov;
            out_a = out_a.max(h_cov * 0.95);
        }
    }

    if circle_dist <= 0.65 {
        let body_cov = (0.52 - circle_dist * 0.80).clamp(0.0, 1.0);
        let t = ((dy / radius) * 0.5 + 0.5).clamp(0.0, 1.0);

        let (mut r, mut g, mut b) = if is_vn {
            (
                (239.0 * (1.0 - t) + 220.0 * t) / 255.0,
                (68.0 * (1.0 - t) + 38.0 * t) / 255.0,
                (68.0 * (1.0 - t) + 38.0 * t) / 255.0,
            )
        } else {
            (
                (59.0 * (1.0 - t) + 37.0 * t) / 255.0,
                (130.0 * (1.0 - t) + 99.0 * t) / 255.0,
                (246.0 * (1.0 - t) + 235.0 * t) / 255.0,
            )
        };

        if circle_dist > -1.0 {
            let rim = ((circle_dist + 1.0) / 1.0).clamp(0.0, 1.0) * 0.30;
            r = r * (1.0 - rim) + rim;
            g = g * (1.0 - rim) + rim;
            b = b * (1.0 - rim) + rim;
        }

        let nx = dx / radius;
        let ny = dy / radius;

        let glyph_d = if is_vn {
            let left_arm = seg_dist(nx, ny, -0.32, -0.25, -0.04, 0.34);
            let right_arm = seg_dist(nx, ny, -0.04, 0.34, 0.24, -0.25);
            left_arm.min(right_arm)
        } else {
            let spine = seg_dist(nx, ny, -0.24, -0.33, -0.24, 0.33);
            let top = seg_dist(nx, ny, -0.24, -0.33, 0.22, -0.33);
            let mid = seg_dist(nx, ny, -0.24, 0.0, 0.17, 0.0);
            let bot = seg_dist(nx, ny, -0.24, 0.33, 0.22, 0.33);
            spine.min(top).min(mid).min(bot)
        };

        let stroke = 0.145;
        if glyph_d < stroke + 0.07 {
            let g_cov = ((stroke + 0.035 - glyph_d) / 0.07).clamp(0.0, 1.0);
            r = r * (1.0 - g_cov) + g_cov;
            g = g * (1.0 - g_cov) + g_cov;
            b = b * (1.0 - g_cov) + g_cov;
        }

        if is_vn {
            let sd = star_sdf(nx, ny, 0.35, -0.33, 0.19);
            if sd < 0.055 {
                let s_cov = ((0.028 - sd) / 0.055).clamp(0.0, 1.0);
                r = r * (1.0 - s_cov) + (253.0 / 255.0) * s_cov;
                g = g * (1.0 - s_cov) + (224.0 / 255.0) * s_cov;
                b = b * (1.0 - s_cov) + (71.0 / 255.0) * s_cov;
            }
        }

        out_r = out_r * (1.0 - body_cov) + r * body_cov;
        out_g = out_g * (1.0 - body_cov) + g * body_cov;
        out_b = out_b * (1.0 - body_cov) + b * body_cov;
        out_a = out_a * (1.0 - body_cov) + body_cov;
    }

    [out_r, out_g, out_b, out_a]
}

unsafe fn render_layered_orb(
    hwnd: HWND,
    is_vn: bool,
    orb_size: OrbSize,
    profile: PerformanceProfile,
    master_alpha: u8,
) {
    let dpi = get_window_dpi(hwnd);
    let (canvas_sz, diameter, _) = orb_canvas_metrics(orb_size, profile, dpi);
    let radius = (diameter as f32) * 0.5;
    let grid = profile.orb_supersample_grid().max(1);
    let inv_samples = 1.0 / ((grid * grid) as f32);
    let shadow_on = profile.allows_orb_shadow();
    #[cfg(feature = "auto-clicker")]
    let clicker_on = is_auto_clicker_running();
    #[cfg(not(feature = "auto-clicker"))]
    let clicker_on = false;

    let Some(screen_dc) = OwnedScreenDc::get(0) else {
        return;
    };
    let Some(mem_dc) = OwnedMemDc::create_compatible(screen_dc.as_raw()) else {
        return;
    };

    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmi_header = BITMAPINFOHEADER {
        bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        bi_width: canvas_sz,
        bi_height: -canvas_sz,
        bi_planes: 1,
        bi_bit_count: 32,
        bi_compression: 0,
        bi_size_image: (canvas_sz * canvas_sz * 4) as u32,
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
        let pixels = std::slice::from_raw_parts_mut(
            bits_ptr as *mut u8,
            (canvas_sz * canvas_sz * 4) as usize,
        );
        let cf = canvas_sz as f32;

        for y in 0..canvas_sz {
            for x in 0..canvas_sz {
                let mut ar = 0.0f32;
                let mut ag = 0.0f32;
                let mut ab = 0.0f32;
                let mut aa = 0.0f32;
                for sy in 0..grid {
                    for sx in 0..grid {
                        let spx = x as f32 + (sx as f32 + 0.5) / (grid as f32);
                        let spy = y as f32 + (sy as f32 + 0.5) / (grid as f32);
                        let s =
                            sample_orb_pixel(spx, spy, cf, radius, is_vn, clicker_on, shadow_on);
                        ar += s[0] * s[3];
                        ag += s[1] * s[3];
                        ab += s[2] * s[3];
                        aa += s[3];
                    }
                }
                let idx = ((y * canvas_sz + x) * 4) as usize;
                pixels[idx] = ((ab * inv_samples).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                pixels[idx + 1] = ((ag * inv_samples).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                pixels[idx + 2] = ((ar * inv_samples).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                pixels[idx + 3] = ((aa * inv_samples).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }

        let mut wrc = RECT::default();
        GetWindowRect(hwnd, &mut wrc);
        let _sel_dib = SelectedGdiObj::select(mem_dc.as_raw(), dib.as_raw());
        let dst_pt = POINT {
            x: wrc.left,
            y: wrc.top,
        };
        let sz = SIZE {
            cx: canvas_sz,
            cy: canvas_sz,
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
