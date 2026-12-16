use std::ffi::c_void;

use crate::config::ThemeMode;
use crate::platform::compat::is_system_dark_mode;
use crate::platform::raii::{OwnedGdiObj, OwnedMemDc, SelectedGdiObj};
use crate::platform::{
    rgb, to_wide_null, BeginPaint, BitBlt, CreateBitmap, CreateCompatibleBitmap, CreateDIBSection,
    CreateFontIndirectW, CreateIconIndirect, CreatePen, CreateSolidBrush, DrawTextW, Ellipse,
    EndPaint, FillRect, GetClientRect, GetStockObject, RoundRect, SetBkMode, SetTextColor,
    BITMAPINFO, BITMAPINFOHEADER, CLEARTYPE_QUALITY, COLORREF, DEFAULT_CHARSET, DT_CENTER,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, HDC, HFONT, HICON, HWND, ICONINFO, LOGFONTW, NULL_PEN,
    PAINTSTRUCT, PS_SOLID, RECT, SRCCOPY, TRANSPARENT, UINT,
};

#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    pub is_dark: bool,
    pub window_bg: COLORREF,
    pub sidebar_bg: COLORREF,
    pub card_bg: COLORREF,
    pub card_alt_bg: COLORREF,
    pub card_hover_bg: COLORREF,
    pub border: COLORREF,
    pub text_primary: COLORREF,
    pub text_secondary: COLORREF,
    pub text_muted: COLORREF,
    pub accent_vn: COLORREF,
    pub accent_vn_soft: COLORREF,
    pub accent_en: COLORREF,
    pub accent_en_soft: COLORREF,
    pub accent_gold: COLORREF,
    pub success: COLORREF,
    pub pill_off: COLORREF,
    pub key_bg: COLORREF,
    pub key_hover: COLORREF,
    pub key_special: COLORREF,
    pub white: COLORREF,
}

pub fn resolve_palette(mode: ThemeMode) -> ThemePalette {
    let dark = match mode {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::Auto => is_system_dark_mode(),
    };

    if dark {
        ThemePalette {
            is_dark: true,
            window_bg: rgb(15, 23, 42),
            sidebar_bg: rgb(11, 17, 32),
            card_bg: rgb(30, 41, 59),
            card_alt_bg: rgb(23, 33, 50),
            card_hover_bg: rgb(43, 58, 82),
            border: rgb(51, 65, 85),
            text_primary: rgb(248, 250, 252),
            text_secondary: rgb(203, 213, 225),
            text_muted: rgb(148, 163, 184),
            accent_vn: rgb(225, 29, 72),
            accent_vn_soft: rgb(76, 17, 36),
            accent_en: rgb(37, 99, 235),
            accent_en_soft: rgb(23, 45, 92),
            accent_gold: rgb(245, 158, 11),
            success: rgb(16, 185, 129),
            pill_off: rgb(71, 85, 105),
            key_bg: rgb(36, 49, 70),
            key_hover: rgb(56, 75, 106),
            key_special: rgb(24, 34, 52),
            white: rgb(255, 255, 255),
        }
    } else {
        ThemePalette {
            is_dark: false,
            window_bg: rgb(244, 247, 251),
            sidebar_bg: rgb(255, 255, 255),
            card_bg: rgb(255, 255, 255),
            card_alt_bg: rgb(248, 250, 252),
            card_hover_bg: rgb(238, 243, 250),
            border: rgb(219, 227, 238),
            text_primary: rgb(15, 23, 42),
            text_secondary: rgb(51, 65, 85),
            text_muted: rgb(100, 116, 139),
            accent_vn: rgb(217, 30, 42),
            accent_vn_soft: rgb(254, 226, 226),
            accent_en: rgb(37, 99, 235),
            accent_en_soft: rgb(219, 234, 254),
            accent_gold: rgb(217, 119, 6),
            success: rgb(5, 150, 105),
            pill_off: rgb(203, 213, 225),
            key_bg: rgb(255, 255, 255),
            key_hover: rgb(235, 242, 252),
            key_special: rgb(236, 241, 248),
            white: rgb(255, 255, 255),
        }
    }
}

pub fn paint_double_buffered(hwnd: HWND, paint_fn: impl FnOnce(HDC, RECT)) {
    // SAFETY: Acquires `BeginPaint` DC, draws into an RAII memory DC/bitmap with null fallbacks, blits once, and restores/frees GDI objects before `EndPaint`.
    unsafe {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let screen_dc = BeginPaint(hwnd, &mut ps);
        if screen_dc == 0 {
            return;
        }

        let mut rc = RECT::default();
        GetClientRect(hwnd, &mut rc);
        let width = rc.width().max(1);
        let height = rc.height().max(1);

        if let Some(mem_dc) = OwnedMemDc::create_compatible(screen_dc) {
            if let Some(mem_bmp) =
                OwnedGdiObj::new(CreateCompatibleBitmap(screen_dc, width, height))
            {
                let _sel = SelectedGdiObj::select(mem_dc.as_raw(), mem_bmp.as_raw());
                SetBkMode(mem_dc.as_raw(), TRANSPARENT);
                paint_fn(mem_dc.as_raw(), rc);
                BitBlt(
                    screen_dc,
                    0,
                    0,
                    width,
                    height,
                    mem_dc.as_raw(),
                    0,
                    0,
                    SRCCOPY,
                );
            } else {
                SetBkMode(screen_dc, TRANSPARENT);
                paint_fn(screen_dc, rc);
            }
        } else {
            SetBkMode(screen_dc, TRANSPARENT);
            paint_fn(screen_dc, rc);
        }

        EndPaint(hwnd, &ps);
    }
}

pub fn create_font(px_height: i32, weight: i32) -> HFONT {
    let mut lf: LOGFONTW = unsafe { std::mem::zeroed() };
    lf.lf_height = -px_height.max(10);
    lf.lf_weight = weight;
    lf.lf_char_set = DEFAULT_CHARSET as u8;
    lf.lf_quality = CLEARTYPE_QUALITY as u8;
    let face = to_wide_null("Segoe UI");
    for (i, &ch) in face.iter().take(31).enumerate() {
        lf.lf_face_name[i] = ch;
    }
    // SAFETY: `lf` is fully initialized with a null-terminated `Segoe UI` face name.
    unsafe { CreateFontIndirectW(&lf) }
}

pub fn fill_solid_rect(hdc: HDC, rect: RECT, color: COLORREF) {
    // SAFETY: `OwnedGdiObj` deletes the created solid brush immediately after `FillRect`.
    unsafe {
        if let Some(brush) = OwnedGdiObj::new(CreateSolidBrush(color)) {
            FillRect(hdc, &rect, brush.as_raw());
        }
    }
}

pub fn draw_round_box(
    hdc: HDC,
    rect: RECT,
    radius: i32,
    fill_color: COLORREF,
    border_color: Option<COLORREF>,
) {
    // SAFETY: Selected brush and optional pen are unselected via `SelectedGdiObj` before their `OwnedGdiObj` owners drop.
    unsafe {
        let Some(brush) = OwnedGdiObj::new(CreateSolidBrush(fill_color)) else {
            return;
        };
        let custom_pen = border_color.and_then(|bc| OwnedGdiObj::new(CreatePen(PS_SOLID, 1, bc)));
        let pen_raw = custom_pen
            .as_ref()
            .map(OwnedGdiObj::as_raw)
            .unwrap_or_else(|| GetStockObject(NULL_PEN));
        let _sel_brush = SelectedGdiObj::select(hdc, brush.as_raw());
        let _sel_pen = SelectedGdiObj::select(hdc, pen_raw);
        RoundRect(
            hdc,
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            radius,
            radius,
        );
    }
}

pub fn draw_text_box(
    hdc: HDC,
    text: &str,
    mut rect: RECT,
    font: HFONT,
    color: COLORREF,
    flags: UINT,
) {
    let wide: Vec<u16> = text.encode_utf16().collect();
    if wide.is_empty() {
        return;
    }
    // SAFETY: Restores the previous font automatically via `SelectedGdiObj` and draws a valid UTF-16 slice.
    unsafe {
        let _sel_font = SelectedGdiObj::select(hdc, font);
        SetTextColor(hdc, color);
        SetBkMode(hdc, TRANSPARENT);
        DrawTextW(
            hdc,
            wide.as_ptr(),
            wide.len() as i32,
            &mut rect,
            flags | DT_NOPREFIX,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_pill_button(
    hdc: HDC,
    rect: RECT,
    label: &str,
    fill: COLORREF,
    border: Option<COLORREF>,
    text_color: COLORREF,
    radius: i32,
    font: HFONT,
) {
    draw_round_box(hdc, rect, radius, fill, border);
    draw_text_box(
        hdc,
        label,
        rect,
        font,
        text_color,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
}

pub fn draw_toggle_switch(hdc: HDC, rect: RECT, checked: bool, palette: &ThemePalette) {
    let h = rect.height().max(16);
    let track_color = if checked {
        palette.accent_vn
    } else {
        palette.pill_off
    };
    draw_round_box(hdc, rect, h, track_color, None);

    let pad = (h / 7).max(2);
    let knob_d = h - pad * 2;
    let knob_left = if checked {
        rect.right - pad - knob_d
    } else {
        rect.left + pad
    };
    let knob_top = rect.top + pad;

    // SAFETY: `OwnedGdiObj` + `SelectedGdiObj` restore DC state and delete the brush after `Ellipse`.
    unsafe {
        if let Some(brush) = OwnedGdiObj::new(CreateSolidBrush(palette.white)) {
            let pen = GetStockObject(NULL_PEN);
            let _sel_b = SelectedGdiObj::select(hdc, brush.as_raw());
            let _sel_p = SelectedGdiObj::select(hdc, pen);
            Ellipse(
                hdc,
                knob_left,
                knob_top,
                knob_left + knob_d,
                knob_top + knob_d,
            );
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

fn sample_runtime_badge(nx: f32, ny: f32, is_vietnamese: bool) -> [f32; 4] {
    let qx = (nx - 0.5).abs() - 0.25;
    let qy = (ny - 0.5).abs() - 0.25;
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    let bg_dist = (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - 0.21;
    if bg_dist > 0.025 {
        return [0.0, 0.0, 0.0, 0.0];
    }

    let alpha = (0.5 - bg_dist / 0.03).clamp(0.0, 1.0);
    let grad = (nx * 0.3 + ny * 0.7).clamp(0.0, 1.0);

    let (mut r, mut g, mut b) = if is_vietnamese {
        (
            0.91 * (1.0 - grad) + 0.69 * grad,
            0.15 * (1.0 - grad) + 0.07 * grad,
            0.20 * (1.0 - grad) + 0.12 * grad,
        )
    } else {
        (
            0.20 * (1.0 - grad) + 0.11 * grad,
            0.47 * (1.0 - grad) + 0.30 * grad,
            0.96 * (1.0 - grad) + 0.78 * grad,
        )
    };

    let glyph_dist = if is_vietnamese {
        let d1 = seg_dist(nx, ny, 0.27, 0.29, 0.49, 0.75);
        let d2 = seg_dist(nx, ny, 0.49, 0.75, 0.71, 0.29);
        d1.min(d2)
    } else {
        let spine = seg_dist(nx, ny, 0.32, 0.27, 0.32, 0.73);
        let top = seg_dist(nx, ny, 0.32, 0.27, 0.67, 0.27);
        let mid = seg_dist(nx, ny, 0.32, 0.50, 0.62, 0.50);
        let bot = seg_dist(nx, ny, 0.32, 0.73, 0.67, 0.73);
        spine.min(top).min(mid).min(bot)
    };

    let stroke = 0.072;
    if glyph_dist < stroke + 0.025 {
        let cov = ((stroke + 0.012 - glyph_dist) / 0.028).clamp(0.0, 1.0);
        r = r * (1.0 - cov) + cov;
        g = g * (1.0 - cov) + cov;
        b = b * (1.0 - cov) + cov;
    }

    if is_vietnamese {
        let acc = seg_dist(nx, ny, 0.56, 0.20, 0.69, 0.13);
        if acc < 0.06 {
            let cov = ((0.045 - acc) / 0.025).clamp(0.0, 1.0);
            r = r * (1.0 - cov) + 0.99 * cov;
            g = g * (1.0 - cov) + 0.83 * cov;
            b = b * (1.0 - cov) + 0.24 * cov;
        }
    }

    [r, g, b, alpha]
}

pub fn create_runtime_badge_icon(size_px: i32, is_vietnamese: bool) -> HICON {
    let size = size_px.clamp(16, 128);
    let mut bmi: BITMAPINFO = unsafe { std::mem::zeroed() };
    bmi.bmi_header = BITMAPINFOHEADER {
        bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        bi_width: size,
        bi_height: -size,
        bi_planes: 1,
        bi_bit_count: 32,
        bi_compression: 0,
        bi_size_image: (size * size * 4) as u32,
        bi_x_pels_per_meter: 0,
        bi_y_pels_per_meter: 0,
        bi_clr_used: 0,
        bi_clr_important: 0,
    };

    // SAFETY: Allocates a 32-bit DIB section guarded by `OwnedGdiObj`, renders ARGB pixels within bounds, creates an `HICON`, and frees temporary bitmaps.
    unsafe {
        let mut bits_ptr: *mut c_void = std::ptr::null_mut();
        let Some(color_bmp) = OwnedGdiObj::new(CreateDIBSection(0, &bmi, 0, &mut bits_ptr, 0, 0))
        else {
            return 0;
        };
        if bits_ptr.is_null() {
            return 0;
        }

        let pixels =
            std::slice::from_raw_parts_mut(bits_ptr as *mut u8, (size * size * 4) as usize);
        let grid = 3;
        let inv_samples = 1.0 / ((grid * grid) as f32);
        let inv_size = 1.0 / (size as f32);

        for y in 0..size {
            for x in 0..size {
                let mut ar = 0.0f32;
                let mut ag = 0.0f32;
                let mut ab = 0.0f32;
                let mut aa = 0.0f32;
                for sy in 0..grid {
                    for sx in 0..grid {
                        let nx = (x as f32 + (sx as f32 + 0.5) / (grid as f32)) * inv_size;
                        let ny = (y as f32 + (sy as f32 + 0.5) / (grid as f32)) * inv_size;
                        let s = sample_runtime_badge(nx, ny, is_vietnamese);
                        ar += s[0] * s[3];
                        ag += s[1] * s[3];
                        ab += s[2] * s[3];
                        aa += s[3];
                    }
                }
                let idx = ((y * size + x) * 4) as usize;
                pixels[idx] = ((ab * inv_samples).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                pixels[idx + 1] = ((ag * inv_samples).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                pixels[idx + 2] = ((ar * inv_samples).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                pixels[idx + 3] = ((aa * inv_samples).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }

        let mask_stride = (((size + 15) / 16) * 2) as usize;
        let mask_buf = vec![0u8; mask_stride * (size as usize)];
        let mask_bmp = OwnedGdiObj::new(CreateBitmap(
            size,
            size,
            1,
            1,
            mask_buf.as_ptr() as *const c_void,
        ));

        let info = ICONINFO {
            f_icon: 1,
            x_hotspot: 0,
            y_hotspot: 0,
            hbm_mask: mask_bmp.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0),
            hbm_color: color_bmp.as_raw(),
        };
        CreateIconIndirect(&info)
    }
}
