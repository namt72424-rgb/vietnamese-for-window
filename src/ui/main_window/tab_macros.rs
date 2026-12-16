use crate::config::AppConfig;
use crate::platform::compat::scale_by_dpi;
use crate::platform::{
    DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, HFONT, RECT,
};
use crate::ui::main_window::state::{macro_input_rects, HitZone, UiAction};
use crate::ui::theme::{
    draw_pill_button, draw_round_box, draw_text_box, draw_toggle_switch, ThemePalette,
};

pub fn push_hit_zones_macros(
    zones: &mut Vec<HitZone>,
    rc: RECT,
    c_left: i32,
    c_right: i32,
    pad: i32,
    dpi: u32,
    macro_count: usize,
) {
    let c_width = c_right - c_left;
    let opt_top = pad + scale_by_dpi(66, dpi);
    let col_gap = scale_by_dpi(12, dpi);
    let col_w = (c_width - col_gap) / 2;
    let opt_h = scale_by_dpi(54, dpi);
    zones.push(HitZone {
        rect: RECT::new(c_left, opt_top, c_left + col_w, opt_top + opt_h),
        action: UiAction::ToggleMacroEnabled,
    });
    zones.push(HitZone {
        rect: RECT::new(c_left + col_w + col_gap, opt_top, c_right, opt_top + opt_h),
        action: UiAction::ToggleMacroInEnglish,
    });

    let (_, _, r_add_btn) = macro_input_rects(rc, dpi);
    zones.push(HitZone {
        rect: r_add_btn,
        action: UiAction::AddMacroFromInputs,
    });

    let list_top = pad + scale_by_dpi(240, dpi);
    let row_h = scale_by_dpi(38, dpi);
    let row_gap = scale_by_dpi(6, dpi);
    let max_visible = ((rc.bottom - pad - list_top) / (row_h + row_gap)).max(1) as usize;
    for idx in 0..macro_count.min(max_visible) {
        let y = list_top + (idx as i32) * (row_h + row_gap);
        let del_r = RECT::new(
            c_right - scale_by_dpi(74, dpi),
            y + scale_by_dpi(5, dpi),
            c_right - scale_by_dpi(10, dpi),
            y + row_h - scale_by_dpi(5, dpi),
        );
        let tog_r = RECT::new(
            del_r.left - scale_by_dpi(88, dpi),
            y + scale_by_dpi(5, dpi),
            del_r.left - scale_by_dpi(8, dpi),
            y + row_h - scale_by_dpi(5, dpi),
        );
        zones.push(HitZone {
            rect: tog_r,
            action: UiAction::ToggleMacroItem(idx),
        });
        zones.push(HitZone {
            rect: del_r,
            action: UiAction::DeleteMacroItem(idx),
        });
    }
}

#[allow(clippy::too_many_arguments)]
pub fn paint_tab_macros(
    hdc: isize,
    rc: RECT,
    c_left: i32,
    c_right: i32,
    pad: i32,
    dpi: u32,
    cfg: &AppConfig,
    pal: &ThemePalette,
    f_h1: HFONT,
    f_card_title: HFONT,
    f_body: HFONT,
    f_sub: HFONT,
) {
    draw_text_box(
        hdc,
        "Bảng Gõ tắt Động (Hỗ trợ biến ngày giờ thời gian thực)",
        RECT::new(c_left, pad, c_right, pad + scale_by_dpi(28, dpi)),
        f_h1,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_text_box(
        hdc,
        "Biến động:  {date} (15/12/2026)  •  {iso_date}  •  {time}  •  {datetime}  •  {weekday_vn} (Thứ Ba)",
        RECT::new(
            c_left,
            pad + scale_by_dpi(30, dpi),
            c_right,
            pad + scale_by_dpi(54, dpi),
        ),
        f_sub,
        pal.accent_vn,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let col_gap = scale_by_dpi(12, dpi);
    let col_w = ((c_right - c_left) - col_gap) / 2;
    let opt_top = pad + scale_by_dpi(66, dpi);
    let opt_h = scale_by_dpi(54, dpi);
    let sw_w = scale_by_dpi(42, dpi);
    let sw_h = scale_by_dpi(22, dpi);
    let c_pad = scale_by_dpi(12, dpi);

    for (idx, (lbl, val)) in [
        ("Bật gõ tắt khi nhấn Phím cách / Dấu câu", cfg.macro_enabled),
        (
            "Gõ tắt cả khi ở chế độ Tiếng Anh (E)",
            cfg.macro_in_english_mode,
        ),
    ]
    .iter()
    .enumerate()
    {
        let left = c_left + (idx as i32) * (col_w + col_gap);
        let card = RECT::new(left, opt_top, left + col_w, opt_top + opt_h);
        draw_round_box(
            hdc,
            card,
            scale_by_dpi(10, dpi),
            pal.card_bg,
            Some(pal.border),
        );
        let sw_rc = RECT::new(
            card.right - c_pad - sw_w,
            opt_top + (opt_h - sw_h) / 2,
            card.right - c_pad,
            opt_top + (opt_h + sw_h) / 2,
        );
        draw_toggle_switch(hdc, sw_rc, *val, pal);
        draw_text_box(
            hdc,
            lbl,
            RECT::new(
                left + c_pad,
                opt_top + scale_by_dpi(6, dpi),
                sw_rc.left - 8,
                opt_top + opt_h - scale_by_dpi(6, dpi),
            ),
            f_card_title,
            pal.text_primary,
            DT_LEFT | DT_WORDBREAK,
        );
    }

    let add_top = pad + scale_by_dpi(142, dpi);
    let add_card = RECT::new(c_left, add_top, c_right, add_top + scale_by_dpi(84, dpi));
    draw_round_box(
        hdc,
        add_card,
        scale_by_dpi(10, dpi),
        pal.card_bg,
        Some(pal.border),
    );

    let (r_trig, r_exp, r_btn) = macro_input_rects(rc, dpi);
    let hint_trig = format!("Từ viết tắt (VD: vn, {})", concat!("/", "/date"));
    draw_text_box(
        hdc,
        &hint_trig,
        RECT::new(
            r_trig.left,
            add_top + scale_by_dpi(10, dpi),
            r_trig.right + 40,
            r_trig.top - 2,
        ),
        f_sub,
        pal.text_muted,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_text_box(
        hdc,
        "Nội dung mở rộng (VD: Việt Nam hoặc Hôm nay là {weekday_vn}, {date})",
        RECT::new(
            r_exp.left,
            add_top + scale_by_dpi(10, dpi),
            r_exp.right,
            r_exp.top - 2,
        ),
        f_sub,
        pal.text_muted,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_pill_button(
        hdc,
        r_btn,
        "+ Thêm / Lưu",
        pal.accent_vn,
        None,
        pal.white,
        scale_by_dpi(8, dpi),
        f_card_title,
    );

    let list_top = pad + scale_by_dpi(240, dpi);
    let row_h = scale_by_dpi(38, dpi);
    let row_gap = scale_by_dpi(6, dpi);
    let max_visible = ((rc.bottom - pad - list_top) / (row_h + row_gap)).max(1) as usize;

    for (idx, item) in cfg.macros.iter().take(max_visible).enumerate() {
        let y = list_top + (idx as i32) * (row_h + row_gap);
        let row_rc = RECT::new(c_left, y, c_right, y + row_h);
        draw_round_box(
            hdc,
            row_rc,
            scale_by_dpi(8, dpi),
            pal.card_bg,
            Some(pal.border),
        );

        let del_r = RECT::new(
            c_right - scale_by_dpi(74, dpi),
            y + scale_by_dpi(5, dpi),
            c_right - scale_by_dpi(10, dpi),
            y + row_h - scale_by_dpi(5, dpi),
        );
        let tog_r = RECT::new(
            del_r.left - scale_by_dpi(88, dpi),
            y + scale_by_dpi(5, dpi),
            del_r.left - scale_by_dpi(8, dpi),
            y + row_h - scale_by_dpi(5, dpi),
        );

        draw_text_box(
            hdc,
            &format!("{}   →   {}", item.trigger, item.expansion),
            RECT::new(
                c_left + c_pad,
                y,
                tog_r.left - scale_by_dpi(8, dpi),
                y + row_h,
            ),
            f_body,
            if item.enabled {
                pal.text_primary
            } else {
                pal.text_muted
            },
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        draw_pill_button(
            hdc,
            tog_r,
            if item.enabled {
                "Đang bật"
            } else {
                "Đã tắt"
            },
            if item.enabled {
                pal.accent_vn_soft
            } else {
                pal.card_alt_bg
            },
            Some(pal.border),
            pal.text_primary,
            scale_by_dpi(6, dpi),
            f_sub,
        );
        draw_pill_button(
            hdc,
            del_r,
            "Xóa",
            pal.card_alt_bg,
            Some(pal.border),
            pal.accent_vn,
            scale_by_dpi(6, dpi),
            f_sub,
        );
    }
}
