use crate::config::{OrbIdleOpacity, OrbSize, PerformancePreference};
use crate::platform::compat::scale_by_dpi;
use crate::platform::hook::hook_heal_count;
use crate::platform::{
    DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, HFONT, RECT,
};
use crate::ui::main_window::state::{HitZone, PaintSnapshot, UiAction};
use crate::ui::theme::{
    draw_pill_button, draw_round_box, draw_text_box, draw_toggle_switch, ThemePalette,
};

pub fn push_hit_zones_system(
    zones: &mut Vec<HitZone>,
    rc: RECT,
    c_left: i32,
    c_right: i32,
    c_width: i32,
    pad: i32,
    dpi: u32,
) {
    let mut cur_y = pad + scale_by_dpi(42, dpi);
    let gap = scale_by_dpi(10, dpi);
    let hw_h = scale_by_dpi(176, dpi);
    let inner = scale_by_dpi(12, dpi);

    let q_y = cur_y + scale_by_dpi(68, dpi);
    let q_h = scale_by_dpi(28, dpi);
    let q_lbl_w = scale_by_dpi(88, dpi);
    let q_gap = scale_by_dpi(6, dpi);
    let prefs = [
        PerformancePreference::Auto,
        PerformancePreference::HighQuality,
        PerformancePreference::Balanced,
        PerformancePreference::UltraLight,
    ];
    let mut qx = c_left + inner + q_lbl_w;
    let q_avail = (c_right - inner - qx - q_gap * 3).max(160);
    let q_widths = [
        (q_avail * 36) / 100,
        (q_avail * 18) / 100,
        (q_avail * 22) / 100,
        q_avail - (q_avail * 36) / 100 - (q_avail * 18) / 100 - (q_avail * 22) / 100,
    ];
    for (i, pref) in prefs.iter().enumerate() {
        zones.push(HitZone {
            rect: RECT::new(qx, q_y, qx + q_widths[i], q_y + q_h),
            action: UiAction::SetPerformancePref(*pref),
        });
        qx += q_widths[i] + q_gap;
    }

    let o_y = cur_y + scale_by_dpi(104, dpi);
    let o_lbl_w = scale_by_dpi(118, dpi);
    let ox_start = c_left + inner + o_lbl_w;
    let o_avail = (c_right - inner - ox_start - q_gap * 2).max(180);
    let o_w = o_avail / 3;
    let mut ox = ox_start;
    for sz in [OrbSize::Small, OrbSize::Medium, OrbSize::Large] {
        zones.push(HitZone {
            rect: RECT::new(ox, o_y, ox + o_w, o_y + q_h),
            action: UiAction::SetOrbSize(sz),
        });
        ox += o_w + q_gap;
    }

    let f_y = cur_y + scale_by_dpi(138, dpi);
    let mut fx = ox_start;
    for op in [
        OrbIdleOpacity::Ghost78,
        OrbIdleOpacity::Half50,
        OrbIdleOpacity::Full100,
    ] {
        zones.push(HitZone {
            rect: RECT::new(fx, f_y, fx + o_w, f_y + q_h),
            action: UiAction::SetOrbIdleOpacity(op),
        });
        fx += o_w + q_gap;
    }
    cur_y += hw_h + gap;

    let util_h = scale_by_dpi(46, dpi);
    let third_w = (c_width - gap * 2) / 3;
    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_left + third_w, cur_y + util_h),
        action: UiAction::ExportJsonProfile,
    });
    zones.push(HitZone {
        rect: RECT::new(
            c_left + third_w + gap,
            cur_y,
            c_left + third_w * 2 + gap,
            cur_y + util_h,
        ),
        action: UiAction::ImportJsonProfile,
    });
    zones.push(HitZone {
        rect: RECT::new(
            c_left + third_w * 2 + gap * 2,
            cur_y,
            c_right,
            cur_y + util_h,
        ),
        action: UiAction::ToggleAutostart,
    });
    cur_y += util_h + gap;

    let col_w = (c_width - gap) / 2;
    let avail_h = (rc.bottom - pad - scale_by_dpi(46, dpi) - cur_y - gap).max(140);
    let row_h = avail_h / 2;

    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_left + col_w, cur_y + row_h),
        action: UiAction::OpenOsk,
    });
    zones.push(HitZone {
        rect: RECT::new(c_left + col_w + gap, cur_y, c_right, cur_y + row_h),
        action: UiAction::OpenAccentPopup,
    });
    zones.push(HitZone {
        rect: RECT::new(
            c_left,
            cur_y + row_h + gap,
            c_left + col_w,
            cur_y + row_h * 2 + gap,
        ),
        action: UiAction::TriggerVoice,
    });
    zones.push(HitZone {
        rect: RECT::new(
            c_left + col_w + gap,
            cur_y + row_h + gap,
            c_right,
            cur_y + row_h * 2 + gap,
        ),
        action: UiAction::OpenCheatSheet,
    });
}

#[allow(clippy::too_many_arguments)]
pub fn paint_tab_system_and_accessibility(
    hdc: isize,
    rc: RECT,
    c_left: i32,
    c_right: i32,
    pad: i32,
    dpi: u32,
    snap: &PaintSnapshot,
    pal: &ThemePalette,
    f_h1: HFONT,
    f_card_title: HFONT,
    f_body: HFONT,
    f_sub: HFONT,
) {
    draw_text_box(
        hdc,
        "Tối ưu Phần cứng (GPU & RAM), Sao lưu Hồ sơ & Trợ năng 1 chạm",
        RECT::new(c_left, pad, c_right, pad + scale_by_dpi(30, dpi)),
        f_h1,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let mut cur_y = pad + scale_by_dpi(42, dpi);
    let gap = scale_by_dpi(10, dpi);
    let rad = scale_by_dpi(12, dpi);
    let inner = scale_by_dpi(12, dpi);

    let hw_h = scale_by_dpi(176, dpi);
    let hw_rc = RECT::new(c_left, cur_y, c_right, cur_y + hw_h);
    draw_round_box(hdc, hw_rc, rad, pal.card_bg, Some(pal.border));
    draw_text_box(
        hdc,
        &snap.hw_summary,
        RECT::new(
            c_left + inner,
            cur_y + scale_by_dpi(10, dpi),
            c_right - inner,
            cur_y + scale_by_dpi(34, dpi),
        ),
        f_card_title,
        pal.accent_vn,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );
    draw_text_box(
        hdc,
        &format!(
            "Hồ sơ đang áp dụng: {}  •  Watchdog tự phục hồi Hook: {} lần",
            snap.active_profile.label(),
            hook_heal_count()
        ),
        RECT::new(
            c_left + inner,
            cur_y + scale_by_dpi(36, dpi),
            c_right - inner,
            cur_y + scale_by_dpi(58, dpi),
        ),
        f_sub,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let q_y = cur_y + scale_by_dpi(68, dpi);
    let q_h = scale_by_dpi(28, dpi);
    let q_lbl_w = scale_by_dpi(88, dpi);
    let q_gap = scale_by_dpi(6, dpi);
    draw_text_box(
        hdc,
        "Chất lượng:",
        RECT::new(c_left + inner, q_y, c_left + inner + q_lbl_w, q_y + q_h),
        f_body,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    let prefs = [
        (PerformancePreference::Auto, "Tự động (GPU & RAM)"),
        (PerformancePreference::HighQuality, "Cao"),
        (PerformancePreference::Balanced, "Cân bằng"),
        (PerformancePreference::UltraLight, "Siêu nhẹ"),
    ];
    let mut qx = c_left + inner + q_lbl_w;
    let q_avail = (c_right - inner - qx - q_gap * 3).max(160);
    let q_widths = [
        (q_avail * 36) / 100,
        (q_avail * 18) / 100,
        (q_avail * 22) / 100,
        q_avail - (q_avail * 36) / 100 - (q_avail * 18) / 100 - (q_avail * 22) / 100,
    ];
    for (i, (pref, lbl)) in prefs.iter().enumerate() {
        let active = snap.cfg.performance_preference == *pref;
        draw_pill_button(
            hdc,
            RECT::new(qx, q_y, qx + q_widths[i], q_y + q_h),
            lbl,
            if active {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if active { None } else { Some(pal.border) },
            if active { pal.white } else { pal.text_primary },
            scale_by_dpi(7, dpi),
            f_sub,
        );
        qx += q_widths[i] + q_gap;
    }

    let o_y = cur_y + scale_by_dpi(104, dpi);
    let o_lbl_w = scale_by_dpi(118, dpi);
    draw_text_box(
        hdc,
        "Cỡ bong bóng V/E:",
        RECT::new(c_left + inner, o_y, c_left + inner + o_lbl_w, o_y + q_h),
        f_body,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    let ox_start = c_left + inner + o_lbl_w;
    let o_avail = (c_right - inner - ox_start - q_gap * 2).max(180);
    let o_w = o_avail / 3;
    let mut ox = ox_start;
    for sz in [OrbSize::Small, OrbSize::Medium, OrbSize::Large] {
        let active = snap.cfg.orb_size == sz;
        draw_pill_button(
            hdc,
            RECT::new(ox, o_y, ox + o_w, o_y + q_h),
            sz.label(),
            if active {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if active { None } else { Some(pal.border) },
            if active { pal.white } else { pal.text_primary },
            scale_by_dpi(7, dpi),
            f_sub,
        );
        ox += o_w + q_gap;
    }

    let f_y = cur_y + scale_by_dpi(138, dpi);
    draw_text_box(
        hdc,
        "Độ mờ khi nghỉ:",
        RECT::new(c_left + inner, f_y, c_left + inner + o_lbl_w, f_y + q_h),
        f_body,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    let mut fx = ox_start;
    for op in [
        OrbIdleOpacity::Ghost78,
        OrbIdleOpacity::Half50,
        OrbIdleOpacity::Full100,
    ] {
        let active = snap.cfg.orb_idle_opacity == op;
        draw_pill_button(
            hdc,
            RECT::new(fx, f_y, fx + o_w, f_y + q_h),
            op.label(),
            if active {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if active { None } else { Some(pal.border) },
            if active { pal.white } else { pal.text_primary },
            scale_by_dpi(7, dpi),
            f_sub,
        );
        fx += o_w + q_gap;
    }
    cur_y += hw_h + gap;

    let util_h = scale_by_dpi(46, dpi);
    let c_width = c_right - c_left;
    let third_w = (c_width - gap * 2) / 3;
    draw_pill_button(
        hdc,
        RECT::new(c_left, cur_y, c_left + third_w, cur_y + util_h),
        "Xuất cài đặt (.json)",
        pal.card_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(10, dpi),
        f_card_title,
    );
    draw_pill_button(
        hdc,
        RECT::new(
            c_left + third_w + gap,
            cur_y,
            c_left + third_w * 2 + gap,
            cur_y + util_h,
        ),
        "Nhập cài đặt (.json)",
        pal.card_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(10, dpi),
        f_card_title,
    );
    let auto_rc = RECT::new(
        c_left + third_w * 2 + gap * 2,
        cur_y,
        c_right,
        cur_y + util_h,
    );
    draw_round_box(
        hdc,
        auto_rc,
        scale_by_dpi(10, dpi),
        pal.card_bg,
        Some(pal.border),
    );
    let sw_w = scale_by_dpi(40, dpi);
    let sw_h = scale_by_dpi(22, dpi);
    let sw_rc = RECT::new(
        auto_rc.right - scale_by_dpi(10, dpi) - sw_w,
        cur_y + (util_h - sw_h) / 2,
        auto_rc.right - scale_by_dpi(10, dpi),
        cur_y + (util_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw_rc, snap.cfg.autostart_windows, pal);
    draw_text_box(
        hdc,
        "Khởi động Windows",
        RECT::new(
            auto_rc.left + scale_by_dpi(10, dpi),
            cur_y,
            sw_rc.left - 6,
            cur_y + util_h,
        ),
        f_body,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    cur_y += util_h + gap;

    let col_w = (c_width - gap) / 2;
    let avail_h = (rc.bottom - pad - scale_by_dpi(46, dpi) - cur_y - gap).max(140);
    let row_h = avail_h / 2;

    let cards = [
        (
            "Bàn phím ảo Tiếng Việt 1 chạm",
            "Chọn nguyên âm rồi bấm chuột trực tiếp vào chữ có sẵn dấu, giữ nguyên con trỏ đang soạn.",
            "Mở Bàn phím ảo (Ctrl+Shift+F7)",
            RECT::new(c_left, cur_y, c_left + col_w, cur_y + row_h),
        ),
        (
            "Bảng chọn dấu nhanh bằng chuột",
            "Khung nổi thu gọn gồm 12 hàng nguyên âm Tiếng Việt và chữ Đ để chèn chữ 1 chạm.",
            "Mở Bảng chọn dấu",
            RECT::new(c_left + col_w + gap, cur_y, c_right, cur_y + row_h),
        ),
        (
            "Nói ra chữ Tiếng Việt 1 chạm",
            "Kích hoạt ngay bộ nhập liệu giọng nói Windows (Win+H) tại vị trí đang gõ.",
            "Bắt đầu Nói ra chữ",
            RECT::new(c_left, cur_y + row_h + gap, c_left + col_w, cur_y + row_h * 2 + gap),
        ),
        (
            "Bảng hướng dẫn gõ dấu trực quan",
            "Tra cứu chữ to, rõ ràng cho Telex, VNI, VIQR và tất cả phím tắt v2.1.",
            "Xem Bảng hướng dẫn",
            RECT::new(
                c_left + col_w + gap,
                cur_y + row_h + gap,
                c_right,
                cur_y + row_h * 2 + gap,
            ),
        ),
    ];

    for (title, desc, btn_txt, box_rc) in cards {
        draw_round_box(hdc, box_rc, rad, pal.card_bg, Some(pal.border));
        draw_text_box(
            hdc,
            title,
            RECT::new(
                box_rc.left + inner,
                box_rc.top + scale_by_dpi(8, dpi),
                box_rc.right - inner,
                box_rc.top + scale_by_dpi(28, dpi),
            ),
            f_card_title,
            pal.text_primary,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        let btn_h = scale_by_dpi(30, dpi);
        let btn_rc = RECT::new(
            box_rc.left + inner,
            box_rc.bottom - scale_by_dpi(8, dpi) - btn_h,
            box_rc.right - inner,
            box_rc.bottom - scale_by_dpi(8, dpi),
        );
        draw_text_box(
            hdc,
            desc,
            RECT::new(
                box_rc.left + inner,
                box_rc.top + scale_by_dpi(30, dpi),
                box_rc.right - inner,
                btn_rc.top - scale_by_dpi(4, dpi),
            ),
            f_sub,
            pal.text_secondary,
            DT_LEFT | DT_WORDBREAK,
        );
        draw_pill_button(
            hdc,
            btn_rc,
            btn_txt,
            pal.accent_vn,
            None,
            pal.white,
            scale_by_dpi(8, dpi),
            f_card_title,
        );
    }

    let foot_rc = RECT::new(
        c_left,
        rc.bottom - pad - scale_by_dpi(36, dpi),
        c_right,
        rc.bottom - pad,
    );
    draw_round_box(
        hdc,
        foot_rc,
        scale_by_dpi(8, dpi),
        pal.card_alt_bg,
        Some(pal.border),
    );
    draw_text_box(
        hdc,
        &snap.status_msg,
        RECT::new(
            foot_rc.left + inner,
            foot_rc.top,
            foot_rc.right - inner,
            foot_rc.bottom,
        ),
        f_sub,
        pal.text_muted,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );
}
