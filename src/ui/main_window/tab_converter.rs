use crate::platform::compat::scale_by_dpi;
use crate::platform::{DT_LEFT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, HFONT, RECT};
use crate::ui::main_window::state::{HitZone, PaintSnapshot, UiAction};
use crate::ui::theme::{draw_pill_button, draw_round_box, draw_text_box, ThemePalette};

pub fn push_hit_zones_converter(
    zones: &mut Vec<HitZone>,
    c_left: i32,
    c_right: i32,
    c_width: i32,
    pad: i32,
    dpi: u32,
) {
    let mut cur_y = pad + scale_by_dpi(44, dpi);
    let card_h = scale_by_dpi(56, dpi);
    let gap = scale_by_dpi(10, dpi);

    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_right, cur_y + card_h),
        action: UiAction::CycleConvSource,
    });
    cur_y += card_h + gap;
    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_right, cur_y + card_h),
        action: UiAction::CycleConvTarget,
    });
    cur_y += card_h + gap;
    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_right, cur_y + card_h),
        action: UiAction::CycleConvCase,
    });
    cur_y += card_h + scale_by_dpi(12, dpi);

    let btn_h = scale_by_dpi(44, dpi);
    let strip_w = scale_by_dpi(190, dpi);
    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_right - strip_w - gap, cur_y + btn_h),
        action: UiAction::RunConvertClipboard,
    });
    zones.push(HitZone {
        rect: RECT::new(c_right - strip_w, cur_y, c_right, cur_y + btn_h),
        action: UiAction::RunQuickStripAccentsClipboard,
    });
    cur_y += btn_h + scale_by_dpi(14, dpi);

    let col_w = (c_width - gap * 2) / 3;
    let tool_h = scale_by_dpi(88, dpi);
    zones.push(HitZone {
        rect: RECT::new(c_left, cur_y, c_left + col_w, cur_y + tool_h),
        action: UiAction::OpenSpotlightPalette,
    });
    zones.push(HitZone {
        rect: RECT::new(
            c_left + col_w + gap,
            cur_y,
            c_left + col_w * 2 + gap,
            cur_y + tool_h,
        ),
        action: UiAction::RunRetroFixHint,
    });
    zones.push(HitZone {
        rect: RECT::new(c_left + col_w * 2 + gap * 2, cur_y, c_right, cur_y + tool_h),
        action: UiAction::RunCapsFixHint,
    });
}

#[allow(clippy::too_many_arguments)]
pub fn paint_tab_converter_and_rescue(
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
    draw_text_box(
        hdc,
        "Chuyển mã Clipboard, Spotlight & Cứu chữ gõ nhầm",
        RECT::new(c_left, pad, c_right, pad + scale_by_dpi(30, dpi)),
        f_h1,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let mut cur_y = pad + scale_by_dpi(44, dpi);
    let card_h = scale_by_dpi(56, dpi);
    let gap = scale_by_dpi(10, dpi);
    let inner = scale_by_dpi(14, dpi);
    let rad = scale_by_dpi(10, dpi);

    for (title, val) in [
        ("Bảng mã nguồn (Bấm để đổi):", snap.conv_src.label()),
        (
            "Bảng mã đích cần chuyển sang (Bấm để đổi):",
            snap.conv_dst.label(),
        ),
        (
            "Chuyển đổi HOA / thường (Bấm để đổi):",
            snap.conv_case.label(),
        ),
    ] {
        let box_rc = RECT::new(c_left, cur_y, c_right, cur_y + card_h);
        draw_round_box(hdc, box_rc, rad, pal.card_bg, Some(pal.border));
        draw_text_box(
            hdc,
            title,
            RECT::new(
                c_left + inner,
                cur_y,
                c_left + scale_by_dpi(340, dpi),
                cur_y + card_h,
            ),
            f_body,
            pal.text_secondary,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        let pill_rc = RECT::new(
            c_right - inner - scale_by_dpi(210, dpi),
            cur_y + scale_by_dpi(11, dpi),
            c_right - inner,
            cur_y + card_h - scale_by_dpi(11, dpi),
        );
        draw_pill_button(
            hdc,
            pill_rc,
            val,
            pal.accent_vn_soft,
            Some(pal.accent_vn),
            pal.text_primary,
            scale_by_dpi(8, dpi),
            f_card_title,
        );
        cur_y += card_h + gap;
    }

    cur_y += scale_by_dpi(2, dpi);
    let btn_h = scale_by_dpi(44, dpi);
    let strip_w = scale_by_dpi(190, dpi);
    draw_pill_button(
        hdc,
        RECT::new(c_left, cur_y, c_right - strip_w - gap, cur_y + btn_h),
        "Chuyển đổi Clipboard ngay (Ctrl+Shift+F6)",
        pal.accent_vn,
        None,
        pal.white,
        rad,
        f_card_title,
    );
    draw_pill_button(
        hdc,
        RECT::new(c_right - strip_w, cur_y, c_right, cur_y + btn_h),
        "Bỏ dấu Clipboard nhanh",
        pal.card_bg,
        Some(pal.border),
        pal.text_primary,
        rad,
        f_card_title,
    );

    cur_y += btn_h + scale_by_dpi(14, dpi);
    let col_w = ((c_right - c_left) - gap * 2) / 3;
    let tool_h = scale_by_dpi(88, dpi);
    let tool_cards = [
        (
            "Spotlight (Ctrl+Alt+Space)",
            "Lịch sử Clipboard RAM-Only & Kho ký tự đặc biệt",
            RECT::new(c_left, cur_y, c_left + col_w, cur_y + tool_h),
        ),
        (
            "Cứu chữ (Ctrl+Shift+R)",
            "Bôi đen chữ quên bật Việt để chuyển thành có dấu",
            RECT::new(
                c_left + col_w + gap,
                cur_y,
                c_left + col_w * 2 + gap,
                cur_y + tool_h,
            ),
        ),
        (
            "Sửa CapsLock (Ctrl+Shift+K)",
            "Đảo nhanh xIN CHÀO mỌI nGƯỜI về chuẩn câu",
            RECT::new(c_left + col_w * 2 + gap * 2, cur_y, c_right, cur_y + tool_h),
        ),
    ];

    for (title, sub, box_rc) in tool_cards {
        draw_round_box(hdc, box_rc, rad, pal.card_bg, Some(pal.border));
        draw_text_box(
            hdc,
            title,
            RECT::new(
                box_rc.left + scale_by_dpi(10, dpi),
                box_rc.top + scale_by_dpi(8, dpi),
                box_rc.right - scale_by_dpi(10, dpi),
                box_rc.top + scale_by_dpi(32, dpi),
            ),
            f_card_title,
            pal.accent_vn,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        draw_text_box(
            hdc,
            sub,
            RECT::new(
                box_rc.left + scale_by_dpi(10, dpi),
                box_rc.top + scale_by_dpi(34, dpi),
                box_rc.right - scale_by_dpi(10, dpi),
                box_rc.bottom - scale_by_dpi(8, dpi),
            ),
            f_sub,
            pal.text_secondary,
            DT_LEFT | DT_WORDBREAK,
        );
    }

    cur_y += tool_h + scale_by_dpi(14, dpi);
    let banner = RECT::new(c_left, cur_y, c_right, cur_y + scale_by_dpi(66, dpi));
    draw_round_box(hdc, banner, rad, pal.card_alt_bg, Some(pal.border));
    draw_text_box(
        hdc,
        &snap.status_msg,
        RECT::new(
            banner.left + inner,
            banner.top + scale_by_dpi(8, dpi),
            banner.right - inner,
            banner.bottom - scale_by_dpi(8, dpi),
        ),
        f_body,
        pal.text_primary,
        DT_LEFT | DT_VCENTER | DT_WORDBREAK,
    );
}
