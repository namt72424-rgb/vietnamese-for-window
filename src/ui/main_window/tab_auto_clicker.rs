#[cfg(feature = "auto-clicker")]
use crate::platform::auto_clicker::{auto_clicker_count, is_auto_clicker_running};
use crate::platform::compat::scale_by_dpi;
use crate::platform::{DT_LEFT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, HFONT, RECT};
use crate::ui::main_window::state::{HitZone, PaintSnapshot, UiAction};
use crate::ui::theme::{
    draw_pill_button, draw_round_box, draw_text_box, draw_toggle_switch, ThemePalette,
};

pub fn push_hit_zones_auto_clicker(
    zones: &mut Vec<HitZone>,
    c_left: i32,
    c_right: i32,
    c_width: i32,
    pad: i32,
    dpi: u32,
) {
    let mut cur_y = pad + scale_by_dpi(44, dpi);
    let row_h = scale_by_dpi(50, dpi);
    let gap = scale_by_dpi(8, dpi);
    let half_w = (c_width - gap) / 2;

    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h),
        action: UiAction::ToggleClickerHotkeyEnabled,
    });
    zones.push(HitZone {
        rect: RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h),
        action: UiAction::CycleClickerHotkey,
    });
    cur_y += row_h + gap;

    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h),
        action: UiAction::CycleClickerButton,
    });
    zones.push(HitZone {
        rect: RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h),
        action: UiAction::ToggleClickerDouble,
    });
    cur_y += row_h + gap;

    let interval_card_h = scale_by_dpi(74, dpi);
    let inner = scale_by_dpi(12, dpi);
    let btn_y = cur_y + scale_by_dpi(34, dpi);
    let btn_h = scale_by_dpi(30, dpi);
    let presets: [(UiAction, i32); 6] = [
        (UiAction::AdjustClickerInterval(-10), 56),
        (UiAction::SetClickerInterval(10), 56),
        (UiAction::SetClickerInterval(50), 56),
        (UiAction::SetClickerInterval(100), 62),
        (UiAction::SetClickerInterval(500), 62),
        (UiAction::AdjustClickerInterval(50), 62),
    ];
    let mut bx = c_right - inner;
    for (act, bw_base) in presets.iter().rev() {
        let bw = scale_by_dpi(*bw_base, dpi);
        let l = bx - bw;
        zones.push(HitZone {
            rect: RECT::new(l, btn_y, bx, btn_y + btn_h),
            action: *act,
        });
        bx = l - scale_by_dpi(6, dpi);
    }
    cur_y += interval_card_h + gap;

    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h),
        action: UiAction::CycleClickerRepeat,
    });
    zones.push(HitZone {
        rect: RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h),
        action: UiAction::ToggleClickerFixedLocation,
    });
    cur_y += row_h + gap;

    let pick_w = scale_by_dpi(210, dpi);
    let act_h = scale_by_dpi(46, dpi);
    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_left + pick_w, cur_y + act_h),
        action: UiAction::PickClickerPoint,
    });
    zones.push(HitZone {
        rect: RECT::new(c_left + pick_w + gap, cur_y, c_right, cur_y + act_h),
        action: UiAction::ToggleAutoClickerNow,
    });
    cur_y += act_h + gap;

    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h),
        action: UiAction::ToggleFullscreenAutoEnglish,
    });
    zones.push(HitZone {
        rect: RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h),
        action: UiAction::ToggleSuspendHookInGames,
    });
}

#[allow(clippy::too_many_arguments)]
pub fn paint_tab_auto_clicker(
    hdc: isize,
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
    let running = is_auto_clicker_running();
    let count = auto_clicker_count();

    draw_text_box(
        hdc,
        "Auto Clicker thuần Rust (0% CPU khi nghỉ) & Chế độ Game Fullscreen",
        RECT::new(c_left, pad, c_right, pad + scale_by_dpi(30, dpi)),
        f_h1,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let mut cur_y = pad + scale_by_dpi(44, dpi);
    let row_h = scale_by_dpi(50, dpi);
    let gap = scale_by_dpi(8, dpi);
    let half_w = ((c_right - c_left) - gap) / 2;
    let rad = scale_by_dpi(10, dpi);
    let inner = scale_by_dpi(12, dpi);
    let sw_w = scale_by_dpi(42, dpi);
    let sw_h = scale_by_dpi(22, dpi);

    let r1_l = RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h);
    draw_round_box(hdc, r1_l, rad, pal.card_bg, Some(pal.border));
    let sw1 = RECT::new(
        r1_l.right - inner - sw_w,
        cur_y + (row_h - sw_h) / 2,
        r1_l.right - inner,
        cur_y + (row_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw1, cfg.clicker_hotkey_enabled, pal);
    draw_text_box(
        hdc,
        "Cho phép phím tắt Auto Clicker (Tắt mặc định)",
        RECT::new(
            r1_l.left + inner,
            cur_y + scale_by_dpi(4, dpi),
            sw1.left - 8,
            cur_y + row_h - scale_by_dpi(4, dpi),
        ),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_WORDBREAK,
    );

    let r1_r = RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h);
    draw_round_box(hdc, r1_r, rad, pal.card_bg, Some(pal.border));
    draw_text_box(
        hdc,
        "Phím tắt bật/tắt (Bấm để đổi):",
        RECT::new(
            r1_r.left + inner,
            cur_y,
            r1_r.right - scale_by_dpi(110, dpi),
            cur_y + row_h,
        ),
        f_body,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_pill_button(
        hdc,
        RECT::new(
            r1_r.right - inner - scale_by_dpi(88, dpi),
            cur_y + scale_by_dpi(9, dpi),
            r1_r.right - inner,
            cur_y + row_h - scale_by_dpi(9, dpi),
        ),
        cfg.clicker_hotkey_label(),
        pal.accent_vn_soft,
        Some(pal.accent_vn),
        pal.text_primary,
        scale_by_dpi(8, dpi),
        f_card_title,
    );
    cur_y += row_h + gap;

    let r2_l = RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h);
    draw_round_box(hdc, r2_l, rad, pal.card_bg, Some(pal.border));
    draw_text_box(
        hdc,
        "Nút chuột bấm:",
        RECT::new(
            r2_l.left + inner,
            cur_y,
            r2_l.right - scale_by_dpi(125, dpi),
            cur_y + row_h,
        ),
        f_body,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_pill_button(
        hdc,
        RECT::new(
            r2_l.right - inner - scale_by_dpi(116, dpi),
            cur_y + scale_by_dpi(9, dpi),
            r2_l.right - inner,
            cur_y + row_h - scale_by_dpi(9, dpi),
        ),
        cfg.clicker_button.label(),
        pal.card_alt_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(8, dpi),
        f_card_title,
    );

    let r2_r = RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h);
    draw_round_box(hdc, r2_r, rad, pal.card_bg, Some(pal.border));
    let sw2 = RECT::new(
        r2_r.right - inner - sw_w,
        cur_y + (row_h - sw_h) / 2,
        r2_r.right - inner,
        cur_y + (row_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw2, cfg.clicker_double, pal);
    draw_text_box(
        hdc,
        if cfg.clicker_double {
            "Kiểu bấm: Nhấp đúp (Double Click)"
        } else {
            "Kiểu bấm: Nhấp đơn (Single Click)"
        },
        RECT::new(r2_r.left + inner, cur_y, sw2.left - 8, cur_y + row_h),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    cur_y += row_h + gap;

    let interval_card_h = scale_by_dpi(74, dpi);
    let r3 = RECT::new(c_left, cur_y, c_right, cur_y + interval_card_h);
    draw_round_box(hdc, r3, rad, pal.card_bg, Some(pal.border));
    let int_lbl = format!(
        "Chu kỳ giữa mỗi lần bấm:  {} ms   (Ngưỡng an toàn tối thiểu >= 10 ms)",
        cfg.clicker_interval_ms
    );
    draw_text_box(
        hdc,
        &int_lbl,
        RECT::new(
            r3.left + inner,
            cur_y + scale_by_dpi(6, dpi),
            r3.right - inner,
            cur_y + scale_by_dpi(28, dpi),
        ),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let btn_y = cur_y + scale_by_dpi(34, dpi);
    let btn_h = scale_by_dpi(30, dpi);
    let presets: [(&str, i32, bool); 6] = [
        ("-10ms", 56, false),
        ("10ms", 56, cfg.clicker_interval_ms == 10),
        ("50ms", 56, cfg.clicker_interval_ms == 50),
        ("100ms", 62, cfg.clicker_interval_ms == 100),
        ("500ms", 62, cfg.clicker_interval_ms == 500),
        ("+50ms", 62, false),
    ];
    let mut bx = c_right - inner;
    for (lbl, bw_base, active) in presets.iter().rev() {
        let bw = scale_by_dpi(*bw_base, dpi);
        let l = bx - bw;
        draw_pill_button(
            hdc,
            RECT::new(l, btn_y, bx, btn_y + btn_h),
            lbl,
            if *active {
                pal.accent_vn
            } else {
                pal.card_alt_bg
            },
            if *active { None } else { Some(pal.border) },
            if *active { pal.white } else { pal.text_primary },
            scale_by_dpi(7, dpi),
            f_sub,
        );
        bx = l - scale_by_dpi(6, dpi);
    }
    cur_y += interval_card_h + gap;

    let r4_l = RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h);
    draw_round_box(hdc, r4_l, rad, pal.card_bg, Some(pal.border));
    let rep_lbl = if cfg.clicker_repeat_count == 0 {
        "Vô hạn".to_string()
    } else {
        format!("{} lần", cfg.clicker_repeat_count)
    };
    draw_text_box(
        hdc,
        "Số lần lặp:",
        RECT::new(
            r4_l.left + inner,
            cur_y,
            r4_l.right - scale_by_dpi(110, dpi),
            cur_y + row_h,
        ),
        f_body,
        pal.text_secondary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_pill_button(
        hdc,
        RECT::new(
            r4_l.right - inner - scale_by_dpi(98, dpi),
            cur_y + scale_by_dpi(9, dpi),
            r4_l.right - inner,
            cur_y + row_h - scale_by_dpi(9, dpi),
        ),
        &rep_lbl,
        pal.card_alt_bg,
        Some(pal.border),
        pal.text_primary,
        scale_by_dpi(8, dpi),
        f_card_title,
    );

    let r4_r = RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h);
    draw_round_box(hdc, r4_r, rad, pal.card_bg, Some(pal.border));
    let loc_txt = if cfg.clicker_fixed_location {
        format!("Cố định tại ({}, {})", cfg.clicker_x, cfg.clicker_y)
    } else {
        "Theo vị trí con trỏ chuột".to_string()
    };
    draw_text_box(
        hdc,
        &loc_txt,
        RECT::new(
            r4_r.left + inner,
            cur_y,
            r4_r.right - scale_by_dpi(54, dpi),
            cur_y + row_h,
        ),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    let sw3 = RECT::new(
        r4_r.right - inner - sw_w,
        cur_y + (row_h - sw_h) / 2,
        r4_r.right - inner,
        cur_y + (row_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw3, cfg.clicker_fixed_location, pal);
    cur_y += row_h + gap;

    let pick_w = scale_by_dpi(210, dpi);
    let act_h = scale_by_dpi(46, dpi);
    draw_pill_button(
        hdc,
        RECT::new(c_left, cur_y, c_left + pick_w, cur_y + act_h),
        "Chọn điểm (X, Y) trên màn hình",
        pal.card_bg,
        Some(pal.border),
        pal.text_primary,
        rad,
        f_body,
    );
    let run_lbl = if running {
        format!("ĐANG CHẠY ({} lần) • Bấm để DỪNG (Shift+Esc)", count)
    } else {
        format!(
            "Bắt đầu Auto Clicker ({}) • Dừng khẩn cấp: Shift+Esc",
            cfg.clicker_hotkey_label()
        )
    };
    draw_pill_button(
        hdc,
        RECT::new(c_left + pick_w + gap, cur_y, c_right, cur_y + act_h),
        &run_lbl,
        if running {
            pal.accent_vn
        } else {
            pal.accent_en
        },
        None,
        pal.white,
        rad,
        f_card_title,
    );
    cur_y += act_h + gap;

    let fs_rc = RECT::new(c_left, cur_y, c_left + half_w, cur_y + row_h);
    draw_round_box(hdc, fs_rc, rad, pal.card_bg, Some(pal.border));
    let sw_fs = RECT::new(
        fs_rc.right - inner - sw_w,
        cur_y + (row_h - sw_h) / 2,
        fs_rc.right - inner,
        cur_y + (row_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw_fs, cfg.auto_english_in_fullscreen, pal);
    draw_text_box(
        hdc,
        "Tự đổi [E] & ẩn Bong bóng khi Fullscreen",
        RECT::new(
            fs_rc.left + inner,
            cur_y + scale_by_dpi(4, dpi),
            sw_fs.left - 8,
            cur_y + row_h - scale_by_dpi(4, dpi),
        ),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_WORDBREAK,
    );

    let sus_rc = RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + row_h);
    draw_round_box(hdc, sus_rc, rad, pal.card_bg, Some(pal.border));
    let sw_sus = RECT::new(
        sus_rc.right - inner - sw_w,
        cur_y + (row_h - sw_h) / 2,
        sus_rc.right - inner,
        cur_y + (row_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw_sus, cfg.suspend_hook_in_games, pal);
    draw_text_box(
        hdc,
        "Tạm gỡ Hook bàn phím trong Game",
        RECT::new(
            sus_rc.left + inner,
            cur_y + scale_by_dpi(4, dpi),
            sw_sus.left - 8,
            cur_y + row_h - scale_by_dpi(4, dpi),
        ),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_WORDBREAK,
    );

    cur_y += row_h + gap;
    draw_text_box(
        hdc,
        &snap.status_msg,
        RECT::new(c_left, cur_y, c_right, cur_y + scale_by_dpi(34, dpi)),
        f_sub,
        pal.text_muted,
        DT_LEFT | DT_WORDBREAK,
    );
}
