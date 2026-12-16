use crate::platform::compat::scale_by_dpi;
use crate::platform::{
    DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, HFONT, RECT,
};
use crate::ui::main_window::state::{game_exclusion_input_rects, HitZone, PaintSnapshot, UiAction};
use crate::ui::theme::{
    draw_pill_button, draw_round_box, draw_text_box, draw_toggle_switch, ThemePalette,
};

pub fn push_hit_zones_game(
    zones: &mut Vec<HitZone>,
    rc: RECT,
    c_left: i32,
    c_right: i32,
    pad: i32,
    dpi: u32,
    exclusion_count: usize,
) {
    let c_width = c_right - c_left;
    let mut cur_y = pad + scale_by_dpi(44, dpi);
    let status_h = scale_by_dpi(82, dpi);
    let gap = scale_by_dpi(10, dpi);
    cur_y += status_h + gap;

    let opt_h = scale_by_dpi(66, dpi);
    let half_w = (c_width - gap) / 2;
    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_left + half_w, cur_y + opt_h),
        action: UiAction::ToggleSuspendHookInGames,
    });
    zones.push(HitZone {
        rect: RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + opt_h),
        action: UiAction::ToggleFullscreenAutoEnglish,
    });

    let (r_card, _, r_add_btn) = game_exclusion_input_rects(rc, dpi);
    zones.push(HitZone {
        rect: r_add_btn,
        action: UiAction::AddGameExclusionFromInput,
    });

    let list_top = r_card.bottom + scale_by_dpi(12, dpi);
    let row_h = scale_by_dpi(38, dpi);
    let row_gap = scale_by_dpi(6, dpi);
    let footer_h = scale_by_dpi(44, dpi);
    let max_visible = ((rc.bottom - pad - footer_h - list_top) / (row_h + row_gap)).max(1) as usize;
    for idx in 0..exclusion_count.min(max_visible) {
        let y = list_top + (idx as i32) * (row_h + row_gap);
        let del_r = RECT::new(
            c_right - scale_by_dpi(86, dpi),
            y + scale_by_dpi(5, dpi),
            c_right - scale_by_dpi(10, dpi),
            y + row_h - scale_by_dpi(5, dpi),
        );
        zones.push(HitZone {
            rect: del_r,
            action: UiAction::DeleteGameExclusion(idx),
        });
    }
}

#[allow(clippy::too_many_arguments)]
pub fn paint_tab_game(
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
    let rad = scale_by_dpi(10, dpi);
    let inner = scale_by_dpi(12, dpi);
    let gap = scale_by_dpi(10, dpi);

    draw_text_box(
        hdc,
        "Chế độ Game Thông Minh & Thân Thiện Anti-Cheat (0 Mouse Hook)",
        RECT::new(c_left, pad, c_right, pad + scale_by_dpi(30, dpi)),
        f_h1,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let mut cur_y = pad + scale_by_dpi(44, dpi);
    let status_h = scale_by_dpi(82, dpi);
    let status_rc = RECT::new(c_left, cur_y, c_right, cur_y + status_h);
    draw_round_box(hdc, status_rc, rad, pal.card_bg, Some(pal.border));

    let state_title = if snap.hook_suspended {
        "Trạng thái Hook: ĐÃ TẠM GỠ WH_KEYBOARD_LL (Đang bảo vệ Game / Toàn màn hình)"
    } else if snap.cfg.vietnamese_enabled {
        "Trạng thái Hook: Đang hoạt động — Chỉ dùng WH_KEYBOARD_LL + SetWinEventHook (0 Mouse Hook)"
    } else {
        "Trạng thái Hook: Chế độ Tiếng Anh [E] — Zero-Lock Fast Pass-Through (0 Mouse Hook)"
    };
    let state_color = if snap.hook_suspended {
        pal.success
    } else {
        pal.accent_vn
    };
    draw_text_box(
        hdc,
        state_title,
        RECT::new(
            c_left + inner,
            cur_y + scale_by_dpi(10, dpi),
            c_right - inner,
            cur_y + scale_by_dpi(34, dpi),
        ),
        f_card_title,
        state_color,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );

    let fg_label = if snap.current_fg_exe.is_empty() {
        "Nền Desktop".to_string()
    } else {
        snap.current_fg_exe.clone()
    };
    let sub_info = format!(
        "Ứng dụng gần nhất: {}  •  Tự động nhận diện Vanguard, EasyAntiCheat, BattlEye, Ricochet, CS2, Genshin, Roblox...",
        fg_label
    );
    draw_text_box(
        hdc,
        &sub_info,
        RECT::new(
            c_left + inner,
            cur_y + scale_by_dpi(36, dpi),
            c_right - inner,
            cur_y + status_h - scale_by_dpi(8, dpi),
        ),
        f_sub,
        pal.text_secondary,
        DT_LEFT | DT_WORDBREAK,
    );
    cur_y += status_h + gap;

    let opt_h = scale_by_dpi(66, dpi);
    let half_w = ((c_right - c_left) - gap) / 2;
    let sw_w = scale_by_dpi(42, dpi);
    let sw_h = scale_by_dpi(22, dpi);

    let left_rc = RECT::new(c_left, cur_y, c_left + half_w, cur_y + opt_h);
    draw_round_box(hdc, left_rc, rad, pal.card_bg, Some(pal.border));
    let sw_sus = RECT::new(
        left_rc.right - inner - sw_w,
        cur_y + (opt_h - sw_h) / 2,
        left_rc.right - inner,
        cur_y + (opt_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw_sus, cfg.suspend_hook_in_games, pal);
    draw_text_box(
        hdc,
        "Tạm gỡ hoàn toàn Hook bàn phím khi vào Game (Khuyên dùng)",
        RECT::new(
            left_rc.left + inner,
            cur_y + scale_by_dpi(6, dpi),
            sw_sus.left - 8,
            cur_y + opt_h - scale_by_dpi(6, dpi),
        ),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_WORDBREAK,
    );

    let right_rc = RECT::new(c_left + half_w + gap, cur_y, c_right, cur_y + opt_h);
    draw_round_box(hdc, right_rc, rad, pal.card_bg, Some(pal.border));
    let sw_fs = RECT::new(
        right_rc.right - inner - sw_w,
        cur_y + (opt_h - sw_h) / 2,
        right_rc.right - inner,
        cur_y + (opt_h + sw_h) / 2,
    );
    draw_toggle_switch(hdc, sw_fs, cfg.auto_english_in_fullscreen, pal);
    draw_text_box(
        hdc,
        "Tự chuyển về Tiếng Anh [E] & ẩn Bong bóng khi Fullscreen",
        RECT::new(
            right_rc.left + inner,
            cur_y + scale_by_dpi(6, dpi),
            sw_fs.left - 8,
            cur_y + opt_h - scale_by_dpi(6, dpi),
        ),
        f_card_title,
        pal.text_primary,
        DT_LEFT | DT_WORDBREAK,
    );

    let (r_card, r_edit, r_btn) = game_exclusion_input_rects(rc, dpi);
    draw_round_box(hdc, r_card, rad, pal.card_bg, Some(pal.border));
    draw_text_box(
        hdc,
        "Thêm tệp .exe game cần tự động tạm gỡ Hook (VD: mygame.exe, launcher.exe):",
        RECT::new(
            r_edit.left,
            r_card.top + scale_by_dpi(8, dpi),
            r_btn.right,
            r_edit.top - 2,
        ),
        f_sub,
        pal.text_muted,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_pill_button(
        hdc,
        r_btn,
        "+ Thêm vào ngoại lệ",
        pal.accent_vn,
        None,
        pal.white,
        scale_by_dpi(8, dpi),
        f_card_title,
    );

    let list_top = r_card.bottom + scale_by_dpi(12, dpi);
    let row_h = scale_by_dpi(38, dpi);
    let row_gap = scale_by_dpi(6, dpi);
    let footer_h = scale_by_dpi(44, dpi);
    let max_visible = ((rc.bottom - pad - footer_h - list_top) / (row_h + row_gap)).max(1) as usize;

    if cfg.game_exclusions.is_empty() {
        let empty_rc = RECT::new(c_left, list_top, c_right, list_top + scale_by_dpi(72, dpi));
        draw_round_box(hdc, empty_rc, rad, pal.card_alt_bg, Some(pal.border));
        draw_text_box(
            hdc,
            "Chưa có ngoại lệ tùy chỉnh nào. Phần mềm đã tích hợp sẵn >30 game Anti-Cheat phổ biến & tự phát hiện mọi cửa sổ Toàn màn hình.",
            RECT::new(
                empty_rc.left + inner,
                empty_rc.top + scale_by_dpi(8, dpi),
                empty_rc.right - inner,
                empty_rc.bottom - scale_by_dpi(8, dpi),
            ),
            f_sub,
            pal.text_secondary,
            DT_LEFT | DT_VCENTER | DT_WORDBREAK,
        );
    } else {
        for (idx, exe) in cfg.game_exclusions.iter().take(max_visible).enumerate() {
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
                c_right - scale_by_dpi(86, dpi),
                y + scale_by_dpi(5, dpi),
                c_right - scale_by_dpi(10, dpi),
                y + row_h - scale_by_dpi(5, dpi),
            );
            draw_text_box(
                hdc,
                &format!("Tiến trình ngoại lệ Game:  {}", exe),
                RECT::new(c_left + inner, y, del_r.left - 8, y + row_h),
                f_body,
                pal.text_primary,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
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
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );
}
