use crate::config::{InputMethod, OutputCharset};
use crate::platform::compat::scale_by_dpi;
use crate::platform::{
    DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, HFONT, RECT,
};
use crate::ui::main_window::state::{sandbox_rects, HitZone, PaintSnapshot, UiAction};
use crate::ui::theme::{
    draw_pill_button, draw_round_box, draw_text_box, draw_toggle_switch, ThemePalette,
};

pub fn push_hit_zones_general(
    zones: &mut Vec<HitZone>,
    rc: RECT,
    c_left: i32,
    c_right: i32,
    c_width: i32,
    pad: i32,
    dpi: u32,
) {
    let hero_top = pad;
    let inner = scale_by_dpi(14, dpi);

    let ve_btn = RECT::new(
        c_right - inner - scale_by_dpi(164, dpi),
        hero_top + inner,
        c_right - inner,
        hero_top + inner + scale_by_dpi(40, dpi),
    );
    zones.push(HitZone {
        rect: ve_btn,
        action: UiAction::ToggleVietnamese,
    });

    let row1_y = hero_top + scale_by_dpi(64, dpi);
    let pill_h = scale_by_dpi(30, dpi);
    let gap = scale_by_dpi(8, dpi);
    let m_start = c_left + scale_by_dpi(92, dpi);
    let mw = scale_by_dpi(72, dpi);
    for (i, m) in [InputMethod::Telex, InputMethod::Vni, InputMethod::Viqr]
        .iter()
        .enumerate()
    {
        let l = m_start + (i as i32) * (mw + gap);
        zones.push(HitZone {
            rect: RECT::new(l, row1_y, l + mw, row1_y + pill_h),
            action: UiAction::SetMethod(*m),
        });
    }

    let hk_w = scale_by_dpi(162, dpi);
    zones.push(HitZone {
        rect: RECT::new(
            c_right - inner - hk_w,
            row1_y,
            c_right - inner,
            row1_y + pill_h,
        ),
        action: UiAction::CycleShortcut,
    });

    let row2_y = row1_y + pill_h + scale_by_dpi(8, dpi);
    let cw = scale_by_dpi(80, dpi);
    for (i, cs) in [
        OutputCharset::Unicode,
        OutputCharset::UnicodeCompound,
        OutputCharset::VniWindows,
        OutputCharset::Tcvn3,
    ]
    .iter()
    .enumerate()
    {
        let l = m_start + (i as i32) * (cw + gap);
        zones.push(HitZone {
            rect: RECT::new(l, row2_y, l + cw, row2_y + pill_h),
            action: UiAction::SetCharset(*cs),
        });
    }

    let th_w = scale_by_dpi(114, dpi);
    zones.push(HitZone {
        rect: RECT::new(
            c_right - inner - th_w,
            row2_y,
            c_right - inner,
            row2_y + pill_h,
        ),
        action: UiAction::CycleTheme,
    });

    let (r_sandbox, _, r_clear) = sandbox_rects(rc, dpi);
    zones.push(HitZone {
        rect: r_clear,
        action: UiAction::ClearSandbox,
    });

    let stats_top = r_sandbox.bottom + scale_by_dpi(8, dpi);
    let stats_h = scale_by_dpi(40, dpi);

    let grid_top = stats_top + stats_h + scale_by_dpi(10, dpi);
    let col_gap = scale_by_dpi(12, dpi);
    let col_w = (c_width - col_gap) / 2;
    let avail_h = (rc.bottom - pad - grid_top).max(190);
    let row_gap = scale_by_dpi(8, dpi);
    let card_h = ((avail_h - row_gap * 3) / 4).clamp(scale_by_dpi(54, dpi), scale_by_dpi(78, dpi));

    let toggle_actions = [
        UiAction::ToggleFreeTone,
        UiAction::ToggleModernOrtho,
        UiAction::ToggleAutoRestoreEnglish,
        UiAction::ToggleWShortcut,
        UiAction::ToggleSmartPerApp,
        UiAction::ToggleCaretIndicator,
        UiAction::ToggleFloatingOrb,
        UiAction::ToggleElderLargeUi,
    ];

    for (idx, act) in toggle_actions.iter().enumerate() {
        let col = (idx % 2) as i32;
        let row = (idx / 2) as i32;
        let left = c_left + col * (col_w + col_gap);
        let top = grid_top + row * (card_h + row_gap);
        zones.push(HitZone {
            rect: RECT::new(left, top, left + col_w, top + card_h),
            action: *act,
        });
    }
}

#[allow(clippy::too_many_arguments)]
pub fn paint_tab_general(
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
    let cfg = &snap.cfg;
    let hero_h = scale_by_dpi(140, dpi);
    let hero_rc = RECT::new(c_left, pad, c_right, pad + hero_h);
    let rad = scale_by_dpi(12, dpi);
    let inner = scale_by_dpi(14, dpi);
    draw_round_box(hdc, hero_rc, rad, pal.card_bg, Some(pal.border));

    let headline = if cfg.vietnamese_enabled {
        "Bộ gõ Tiếng Việt đang hoạt động"
    } else {
        "Đang tạm tắt dấu (Chế độ Tiếng Anh)"
    };
    draw_text_box(
        hdc,
        headline,
        RECT::new(
            c_left + inner,
            pad + scale_by_dpi(10, dpi),
            c_right - scale_by_dpi(186, dpi),
            pad + scale_by_dpi(34, dpi),
        ),
        f_h1,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_text_box(
        hdc,
        &snap.hw_summary,
        RECT::new(
            c_left + inner,
            pad + scale_by_dpi(34, dpi),
            c_right - scale_by_dpi(186, dpi),
            pad + scale_by_dpi(54, dpi),
        ),
        f_sub,
        pal.text_muted,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );

    let ve_btn = RECT::new(
        c_right - inner - scale_by_dpi(164, dpi),
        pad + inner,
        c_right - inner,
        pad + inner + scale_by_dpi(40, dpi),
    );
    let (ve_fill, ve_lbl) = if cfg.vietnamese_enabled {
        (pal.accent_vn, "Đang bật [V] • Tắt")
    } else {
        (pal.accent_en, "Đang [E] • Bật Việt")
    };
    draw_pill_button(
        hdc,
        ve_btn,
        ve_lbl,
        ve_fill,
        None,
        pal.white,
        scale_by_dpi(10, dpi),
        f_card_title,
    );

    let row1_y = pad + scale_by_dpi(64, dpi);
    let pill_h = scale_by_dpi(30, dpi);
    let gap = scale_by_dpi(8, dpi);
    draw_text_box(
        hdc,
        "Kiểu gõ:",
        RECT::new(
            c_left + inner,
            row1_y,
            c_left + scale_by_dpi(90, dpi),
            row1_y + pill_h,
        ),
        f_card_title,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let m_start = c_left + scale_by_dpi(92, dpi);
    let mw = scale_by_dpi(72, dpi);
    for (i, m) in [InputMethod::Telex, InputMethod::Vni, InputMethod::Viqr]
        .iter()
        .enumerate()
    {
        let l = m_start + (i as i32) * (mw + gap);
        let active = cfg.input_method == *m;
        draw_pill_button(
            hdc,
            RECT::new(l, row1_y, l + mw, row1_y + pill_h),
            m.label(),
            if active {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if active { None } else { Some(pal.border) },
            if active { pal.white } else { pal.text_primary },
            scale_by_dpi(8, dpi),
            f_card_title,
        );
    }

    let hk_w = scale_by_dpi(162, dpi);
    let hk_lbl = format!("Phím đổi: {}", cfg.toggle_shortcut.label());
    draw_pill_button(
        hdc,
        RECT::new(
            c_right - inner - hk_w,
            row1_y,
            c_right - inner,
            row1_y + pill_h,
        ),
        &hk_lbl,
        pal.card_alt_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(8, dpi),
        f_body,
    );

    let row2_y = row1_y + pill_h + scale_by_dpi(8, dpi);
    draw_text_box(
        hdc,
        "Bảng mã:",
        RECT::new(
            c_left + inner,
            row2_y,
            c_left + scale_by_dpi(90, dpi),
            row2_y + pill_h,
        ),
        f_card_title,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let cw = scale_by_dpi(80, dpi);
    for (i, cs) in [
        OutputCharset::Unicode,
        OutputCharset::UnicodeCompound,
        OutputCharset::VniWindows,
        OutputCharset::Tcvn3,
    ]
    .iter()
    .enumerate()
    {
        let l = m_start + (i as i32) * (cw + gap);
        let active = cfg.charset == *cs;
        draw_pill_button(
            hdc,
            RECT::new(l, row2_y, l + cw, row2_y + pill_h),
            cs.short_label(),
            if active {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if active { None } else { Some(pal.border) },
            if active { pal.white } else { pal.text_primary },
            scale_by_dpi(8, dpi),
            f_body,
        );
    }

    let th_w = scale_by_dpi(114, dpi);
    let th_lbl = format!("Màu: {}", cfg.theme_mode.label());
    draw_pill_button(
        hdc,
        RECT::new(
            c_right - inner - th_w,
            row2_y,
            c_right - inner,
            row2_y + pill_h,
        ),
        &th_lbl,
        pal.card_alt_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(8, dpi),
        f_body,
    );

    let (r_sandbox, _, r_clear) = sandbox_rects(rc, dpi);
    draw_round_box(
        hdc,
        r_sandbox,
        scale_by_dpi(10, dpi),
        pal.card_bg,
        Some(pal.border),
    );
    draw_text_box(
        hdc,
        "Ô Gõ Thử Trực Tiếp (Telex, VNI, Gõ tắt động, Cứu chữ Ctrl+Shift+R):",
        RECT::new(
            r_sandbox.left + scale_by_dpi(12, dpi),
            r_sandbox.top + scale_by_dpi(5, dpi),
            r_sandbox.right - scale_by_dpi(12, dpi),
            r_sandbox.top + scale_by_dpi(26, dpi),
        ),
        f_sub,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_pill_button(
        hdc,
        r_clear,
        "Xóa ô thử",
        pal.card_alt_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(7, dpi),
        f_sub,
    );

    let stats_top = r_sandbox.bottom + scale_by_dpi(8, dpi);
    let stats_h = scale_by_dpi(40, dpi);
    let stats_rc = RECT::new(c_left, stats_top, c_right, stats_top + stats_h);
    draw_round_box(
        hdc,
        stats_rc,
        scale_by_dpi(10, dpi),
        pal.card_alt_bg,
        Some(pal.border),
    );
    let stats_summary = format!(
        "Gõ Offline:  {} WPM  •  {} từ  •  {}% Việt  •  {} gõ tắt  •  {} cứu chữ",
        snap.wpm, snap.total_words, snap.vn_pct, snap.macros_used, snap.retro_fixes
    );
    draw_text_box(
        hdc,
        &stats_summary,
        RECT::new(
            stats_rc.left + scale_by_dpi(14, dpi),
            stats_rc.top,
            stats_rc.right - scale_by_dpi(14, dpi),
            stats_rc.bottom,
        ),
        f_body,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let grid_top = stats_rc.bottom + scale_by_dpi(10, dpi);
    let col_gap = scale_by_dpi(12, dpi);
    let col_w = ((c_right - c_left) - col_gap) / 2;
    let avail_h = (rc.bottom - pad - grid_top).max(190);
    let row_gap = scale_by_dpi(8, dpi);
    let card_h = ((avail_h - row_gap * 3) / 4).clamp(scale_by_dpi(54, dpi), scale_by_dpi(78, dpi));

    let items: [(&str, &str, bool); 8] = [
        (
            "Đặt dấu thanh tự do",
            "Gõ dấu cuối từ hoặc sau nguyên âm",
            cfg.free_tone_marking,
        ),
        (
            "Chính tả kiểu mới (hoà, thuỷ)",
            "Tắt để dùng chuẩn truyền thống (hòa, thủy)",
            cfg.modern_orthography,
        ),
        (
            "Tự khôi phục từ Tiếng Anh",
            "Giữ nguyên window, raw, text, rust",
            cfg.auto_restore_english,
        ),
        (
            "Phím W gõ nhanh chữ Ư",
            "Gõ nhanh w thành ư ở đầu âm tiết",
            cfg.w_as_u_horn_shortcut,
        ),
        (
            "Nhớ V/E theo từng phần mềm",
            "Tự đổi V/E riêng cho Word, Zalo, Code",
            cfg.smart_per_app_memory,
        ),
        (
            "Chỉ báo V/E cạnh con trỏ",
            "Hiện viên thuốc V/E mờ dần khi đổi chế độ",
            cfg.show_caret_indicator,
        ),
        (
            "Bong bóng tròn nổi (V / E)",
            "Hiện nút tròn V/E kéo thả trên màn hình",
            cfg.show_floating_bar,
        ),
        (
            "Chế độ chữ to dễ nhìn",
            "Phóng to chữ và nút cho người lớn tuổi",
            cfg.elder_large_ui,
        ),
    ];

    let sw_w = scale_by_dpi(42, dpi);
    let sw_h = scale_by_dpi(22, dpi);
    let c_pad = scale_by_dpi(12, dpi);

    for (idx, (title, sub, checked)) in items.iter().enumerate() {
        let col = (idx % 2) as i32;
        let row = (idx / 2) as i32;
        let left = c_left + col * (col_w + col_gap);
        let top = grid_top + row * (card_h + row_gap);
        let box_rc = RECT::new(left, top, left + col_w, top + card_h);
        draw_round_box(
            hdc,
            box_rc,
            scale_by_dpi(10, dpi),
            pal.card_bg,
            Some(pal.border),
        );

        let sw_top = top + (card_h - sw_h) / 2;
        let sw_rc = RECT::new(
            box_rc.right - c_pad - sw_w,
            sw_top,
            box_rc.right - c_pad,
            sw_top + sw_h,
        );
        draw_toggle_switch(hdc, sw_rc, *checked, pal);

        let text_right = sw_rc.left - scale_by_dpi(8, dpi);
        draw_text_box(
            hdc,
            title,
            RECT::new(
                left + c_pad,
                top + scale_by_dpi(6, dpi),
                text_right,
                top + scale_by_dpi(26, dpi),
            ),
            f_card_title,
            pal.text_primary,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        draw_text_box(
            hdc,
            sub,
            RECT::new(
                left + c_pad,
                top + scale_by_dpi(27, dpi),
                text_right,
                box_rc.bottom - scale_by_dpi(4, dpi),
            ),
            f_sub,
            pal.text_muted,
            DT_LEFT | DT_WORDBREAK,
        );
    }
}
