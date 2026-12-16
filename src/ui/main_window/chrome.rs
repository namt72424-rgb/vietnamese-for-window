use std::sync::atomic::Ordering;

use crate::platform::compat::{get_window_dpi, scale_by_dpi};
use crate::platform::hook::{is_hook_suspended_for_game, with_state};
use crate::platform::raii::OwnedGdiObj;
use crate::platform::{GetClientRect, DT_LEFT, DT_SINGLELINE, DT_VCENTER, HWND, RECT};
use crate::ui::theme::{
    create_font, draw_pill_button, draw_round_box, draw_text_box, fill_solid_rect,
    paint_double_buffered, resolve_palette,
};
use crate::ui::tray::update_tray_icon;

use super::state::{HitZone, PaintSnapshot, UiAction, ACTIVE_TAB};
#[cfg(feature = "auto-clicker")]
use super::tab_auto_clicker;
#[cfg(not(feature = "auto-clicker"))]
use super::tab_game;
use super::{tab_converter, tab_general, tab_macros, tab_system};

fn build_hit_zones(
    rc: RECT,
    dpi: u32,
    tab: i32,
    macro_count: usize,
    exclusion_count: usize,
) -> Vec<HitZone> {
    let mut zones = Vec::with_capacity(56);
    let sidebar_w = scale_by_dpi(225, dpi);
    let s_pad = scale_by_dpi(12, dpi);

    zones.push(HitZone {
        rect: RECT::new(
            s_pad,
            scale_by_dpi(72, dpi),
            sidebar_w - s_pad,
            scale_by_dpi(114, dpi),
        ),
        action: UiAction::ToggleVietnamese,
    });

    let nav_start = scale_by_dpi(132, dpi);
    let nav_h = scale_by_dpi(38, dpi);
    let nav_gap = scale_by_dpi(6, dpi);
    for idx in 0..5 {
        let top = nav_start + idx * (nav_h + nav_gap);
        zones.push(HitZone {
            rect: RECT::new(s_pad, top, sidebar_w - s_pad, top + nav_h),
            action: UiAction::SelectTab(idx),
        });
    }

    let bot_h = scale_by_dpi(34, dpi);
    let quit_rc = RECT::new(
        s_pad,
        rc.bottom - s_pad - bot_h,
        sidebar_w - s_pad,
        rc.bottom - s_pad,
    );
    let hide_rc = RECT::new(
        s_pad,
        quit_rc.top - scale_by_dpi(8, dpi) - bot_h,
        sidebar_w - s_pad,
        quit_rc.top - scale_by_dpi(8, dpi),
    );
    zones.push(HitZone {
        rect: hide_rc,
        action: UiAction::HideToTray,
    });
    zones.push(HitZone {
        rect: quit_rc,
        action: UiAction::QuitApplication,
    });

    let pad = scale_by_dpi(18, dpi);
    let c_left = sidebar_w + pad;
    let c_right = (rc.right - pad).max(c_left + 320);
    let c_width = c_right - c_left;

    match tab {
        0 => {
            tab_general::push_hit_zones_general(&mut zones, rc, c_left, c_right, c_width, pad, dpi)
        }
        1 => tab_macros::push_hit_zones_macros(
            &mut zones,
            rc,
            c_left,
            c_right,
            pad,
            dpi,
            macro_count,
        ),
        2 => {
            tab_converter::push_hit_zones_converter(&mut zones, c_left, c_right, c_width, pad, dpi)
        }
        #[cfg(feature = "auto-clicker")]
        3 => tab_auto_clicker::push_hit_zones_auto_clicker(
            &mut zones, c_left, c_right, c_width, pad, dpi,
        ),
        #[cfg(not(feature = "auto-clicker"))]
        3 => tab_game::push_hit_zones_game(
            &mut zones,
            rc,
            c_left,
            c_right,
            pad,
            dpi,
            exclusion_count,
        ),
        _ => tab_system::push_hit_zones_system(&mut zones, rc, c_left, c_right, c_width, pad, dpi),
    }

    let _ = exclusion_count;
    zones
}

pub(super) fn current_zones(hwnd: HWND) -> Vec<HitZone> {
    let mut rc = RECT::default();
    // SAFETY: Queries client bounds of valid `hwnd`.
    unsafe {
        GetClientRect(hwnd, &mut rc);
    }
    let dpi = get_window_dpi(hwnd);
    let tab = ACTIVE_TAB.load(Ordering::SeqCst);
    let (macro_count, exclusion_count) =
        with_state(|st| (st.config.macros.len(), st.config.game_exclusions.len()))
            .unwrap_or((0, 0));
    build_hit_zones(rc, dpi, tab, macro_count, exclusion_count)
}

pub(super) fn paint_main_window(hwnd: HWND) {
    let hook_suspended = is_hook_suspended_for_game();
    let Some(snap) = with_state(|st| {
        let active_profile = st.effective_performance_profile();
        let hw_summary = st.hardware.summary_line(st.config.performance_preference);
        PaintSnapshot {
            cfg: st.config.clone(),
            conv_src: st.conv_source,
            conv_dst: st.conv_target,
            conv_case: st.conv_case,
            status_msg: st.status_banner.clone(),
            hw_summary,
            active_profile,
            wpm: st.engine.stats.current_wpm(),
            total_words: st.engine.stats.total_words,
            vn_pct: st.engine.stats.vietnamese_percentage(),
            macros_used: st.engine.stats.macros_expanded,
            retro_fixes: st.engine.stats.retro_fixes,
            fullscreen: st.fullscreen_active,
            protected_game: st.protected_game_active,
            hook_suspended,
            current_fg_exe: st.foreground.last_exe().to_string(),
        }
    }) else {
        return;
    };

    update_tray_icon(hwnd, &snap.cfg);

    let dpi = get_window_dpi(hwnd);
    let tab = ACTIVE_TAB.load(Ordering::SeqCst);
    let pal = resolve_palette(snap.cfg.theme_mode);
    let elder = snap.cfg.elder_large_ui;

    paint_double_buffered(hwnd, |hdc, rc| {
        fill_solid_rect(hdc, rc, pal.window_bg);

        let sidebar_w = scale_by_dpi(225, dpi);
        let s_pad = scale_by_dpi(12, dpi);
        fill_solid_rect(hdc, RECT::new(0, 0, sidebar_w, rc.bottom), pal.sidebar_bg);
        fill_solid_rect(
            hdc,
            RECT::new(sidebar_w - 1, 0, sidebar_w, rc.bottom),
            pal.border,
        );

        let _f_brand = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 18 } else { 16 }, dpi),
            700,
        ));
        let _f_sub = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 13 } else { 12 }, dpi),
            400,
        ));
        let _f_h1 = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 20 } else { 18 }, dpi),
            700,
        ));
        let _f_card_title = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 15 } else { 14 }, dpi),
            700,
        ));
        let _f_body = OwnedGdiObj::new(create_font(
            scale_by_dpi(if elder { 14 } else { 13 }, dpi),
            500,
        ));

        let f_brand = _f_brand.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let f_sub = _f_sub.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let f_h1 = _f_h1.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let f_card_title = _f_card_title.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);
        let f_body = _f_body.as_ref().map(OwnedGdiObj::as_raw).unwrap_or(0);

        draw_text_box(
            hdc,
            "Vietnamese for Window",
            RECT::new(
                s_pad,
                scale_by_dpi(16, dpi),
                sidebar_w - s_pad,
                scale_by_dpi(42, dpi),
            ),
            f_brand,
            pal.text_primary,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        draw_text_box(
            hdc,
            "v2.0.0 • Flagship Pure Rust",
            RECT::new(
                s_pad,
                scale_by_dpi(42, dpi),
                sidebar_w - s_pad,
                scale_by_dpi(62, dpi),
            ),
            f_sub,
            pal.text_muted,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let status_pill = RECT::new(
            s_pad,
            scale_by_dpi(72, dpi),
            sidebar_w - s_pad,
            scale_by_dpi(114, dpi),
        );
        let (badge_bg, badge_txt) = if snap.cfg.vietnamese_enabled {
            (pal.accent_vn, "V  •  TIẾNG VIỆT")
        } else {
            (pal.accent_en, "E  •  ENGLISH")
        };
        draw_pill_button(
            hdc,
            status_pill,
            badge_txt,
            badge_bg,
            None,
            pal.white,
            scale_by_dpi(10, dpi),
            f_card_title,
        );

        #[cfg(feature = "auto-clicker")]
        let tab3_lbl = "Auto Clicker & Game";
        #[cfg(not(feature = "auto-clicker"))]
        let tab3_lbl = "Chế độ Game";

        let nav_labels = [
            "Bộ gõ & Gõ thử",
            "Gõ tắt Động",
            "Chuyển mã & Cứu chữ",
            tab3_lbl,
            "Hệ thống & Trợ năng",
        ];
        let nav_start = scale_by_dpi(132, dpi);
        let nav_h = scale_by_dpi(38, dpi);
        let nav_gap = scale_by_dpi(6, dpi);
        for (idx, lbl) in nav_labels.iter().enumerate() {
            let top = nav_start + (idx as i32) * (nav_h + nav_gap);
            let item_rc = RECT::new(s_pad, top, sidebar_w - s_pad, top + nav_h);
            let active = tab == idx as i32;
            let fill = if active {
                if snap.cfg.vietnamese_enabled {
                    pal.accent_vn_soft
                } else {
                    pal.accent_en_soft
                }
            } else {
                pal.sidebar_bg
            };
            let fg = if active {
                pal.text_primary
            } else {
                pal.text_secondary
            };
            draw_round_box(
                hdc,
                item_rc,
                scale_by_dpi(8, dpi),
                fill,
                if active { Some(pal.border) } else { None },
            );
            draw_text_box(
                hdc,
                lbl,
                RECT::new(
                    item_rc.left + scale_by_dpi(12, dpi),
                    item_rc.top,
                    item_rc.right - scale_by_dpi(8, dpi),
                    item_rc.bottom,
                ),
                if active { f_card_title } else { f_body },
                fg,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
        }

        let bot_h = scale_by_dpi(34, dpi);
        let quit_rc = RECT::new(
            s_pad,
            rc.bottom - s_pad - bot_h,
            sidebar_w - s_pad,
            rc.bottom - s_pad,
        );
        let hide_rc = RECT::new(
            s_pad,
            quit_rc.top - scale_by_dpi(8, dpi) - bot_h,
            sidebar_w - s_pad,
            quit_rc.top - scale_by_dpi(8, dpi),
        );
        draw_pill_button(
            hdc,
            hide_rc,
            "Ẩn xuống Khay hệ thống",
            pal.card_alt_bg,
            Some(pal.border),
            pal.text_secondary,
            scale_by_dpi(8, dpi),
            f_sub,
        );
        draw_pill_button(
            hdc,
            quit_rc,
            "Thoát hẳn phần mềm",
            pal.card_alt_bg,
            Some(pal.border),
            pal.accent_vn,
            scale_by_dpi(8, dpi),
            f_sub,
        );

        let pad = scale_by_dpi(18, dpi);
        let c_left = sidebar_w + pad;
        let c_right = (rc.right - pad).max(c_left + 320);

        match tab {
            0 => tab_general::paint_tab_general(
                hdc,
                rc,
                c_left,
                c_right,
                pad,
                dpi,
                &snap,
                &pal,
                f_h1,
                f_card_title,
                f_body,
                f_sub,
            ),
            1 => tab_macros::paint_tab_macros(
                hdc,
                rc,
                c_left,
                c_right,
                pad,
                dpi,
                &snap.cfg,
                &pal,
                f_h1,
                f_card_title,
                f_body,
                f_sub,
            ),
            2 => tab_converter::paint_tab_converter_and_rescue(
                hdc,
                c_left,
                c_right,
                pad,
                dpi,
                &snap,
                &pal,
                f_h1,
                f_card_title,
                f_body,
                f_sub,
            ),
            #[cfg(feature = "auto-clicker")]
            3 => tab_auto_clicker::paint_tab_auto_clicker(
                hdc,
                c_left,
                c_right,
                pad,
                dpi,
                &snap,
                &pal,
                f_h1,
                f_card_title,
                f_body,
                f_sub,
            ),
            #[cfg(not(feature = "auto-clicker"))]
            3 => tab_game::paint_tab_game(
                hdc,
                rc,
                c_left,
                c_right,
                pad,
                dpi,
                &snap,
                &pal,
                f_h1,
                f_card_title,
                f_body,
                f_sub,
            ),
            _ => tab_system::paint_tab_system_and_accessibility(
                hdc,
                rc,
                c_left,
                c_right,
                pad,
                dpi,
                &snap,
                &pal,
                f_h1,
                f_card_title,
                f_body,
                f_sub,
            ),
        }
    });
}
