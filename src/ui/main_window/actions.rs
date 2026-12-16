use std::sync::atomic::Ordering;

use crate::config::AppConfig;
#[cfg(feature = "auto-clicker")]
use crate::platform::auto_clicker::clamp_safe_interval_ms;
use crate::platform::autostart::set_autostart_enabled;
use crate::platform::fullscreen::{
    detect_foreground_protected_game, evaluate_game_mode_directive, probe_foreground_fullscreen,
    GameHookDirective,
};
use crate::platform::hook::{
    are_hooks_installed, is_hook_suspended_for_game, reinstall_global_hooks,
    resume_keyboard_hook_from_game, suspend_keyboard_hook_for_game, sync_fast_hook_flags,
    with_state,
};
use crate::platform::{InvalidateRect, HWND};

#[cfg(not(feature = "auto-clicker"))]
use super::state::EDIT_GAME_EXE_HWND;
use super::state::{
    clear_edit_text, layout_child_edits, read_edit_text, UiAction, ACTIVE_TAB, EDIT_EXPANSION_HWND,
    EDIT_SANDBOX_HWND, EDIT_TRIGGER_HWND, LAST_DISPLAYED_WPM,
};
use super::{hide_main_window_and_trim, main_hwnd};

pub(super) fn handle_foreground_and_watchdog_tick() {
    let Some((own_pid, exclusions, suspend_in_games)) = with_state(|st| {
        (
            st.own_pid,
            st.config.game_exclusions.clone(),
            st.config.suspend_hook_in_games,
        )
    }) else {
        return;
    };

    let fs_probe = probe_foreground_fullscreen(own_pid);
    let is_game_proc = detect_foreground_protected_game(own_pid, &exclusions);
    let directive =
        evaluate_game_mode_directive(fs_probe.game_fullscreen, is_game_proc, suspend_in_games);
    let overlay_obscured = fs_probe.overlay_fullscreen || is_game_proc;
    let game_mode_active = fs_probe.game_fullscreen || is_game_proc;

    let mut hook_transitioned = false;
    if directive == GameHookDirective::SuspendForGame && !is_hook_suspended_for_game() {
        suspend_keyboard_hook_for_game();
        hook_transitioned = true;
    } else if directive == GameHookDirective::KeepActive && is_hook_suspended_for_game() {
        let _ = resume_keyboard_hook_from_game();
        hook_transitioned = true;
    }

    if !are_hooks_installed() {
        let _ = reinstall_global_hooks();
    }

    let (need_refresh, entered_fs, show_caret, current_wpm) = with_state(|st| {
        let mut refresh = hook_transitioned;
        let mut caret = false;
        let mut just_entered_fs = false;

        if overlay_obscured != st.fullscreen_active || is_game_proc != st.protected_game_active {
            st.fullscreen_active = overlay_obscured;
            st.protected_game_active = is_game_proc;
            refresh = true;
            if overlay_obscured {
                just_entered_fs = true;
            }
        }

        if game_mode_active {
            if st.config.auto_english_in_fullscreen
                && st.config.vietnamese_enabled
                && st.pre_fullscreen_vn.is_none()
            {
                st.pre_fullscreen_vn = Some(true);
                st.config.vietnamese_enabled = false;
                st.engine.reset();
                refresh = true;
            }
        } else if let Some(prev) = st.pre_fullscreen_vn.take() {
            if st.config.vietnamese_enabled != prev {
                st.config.vietnamese_enabled = prev;
                st.engine.reset();
                refresh = true;
            }
        }

        if let Some(exe) = st.foreground.poll_foreground_change(st.own_pid) {
            st.engine.reset();
            if st.config.smart_per_app_memory && !st.fullscreen_active {
                if let Some(saved) = st.config.get_app_mode(&exe) {
                    if st.config.vietnamese_enabled != saved {
                        st.config.vietnamese_enabled = saved;
                        refresh = true;
                        caret = true;
                    }
                }
            }
        }

        sync_fast_hook_flags(
            st.config.vietnamese_enabled,
            st.config.macro_in_english_mode,
        );

        (
            refresh,
            just_entered_fs,
            caret,
            st.engine.stats.current_wpm(),
        )
    })
    .unwrap_or((false, false, false, 0));

    if entered_fs || is_hook_suspended_for_game() {
        crate::ui::caret_indicator::hide_caret_indicator();
    }
    if need_refresh {
        crate::ui::refresh_all_windows();
    }
    if show_caret && !is_hook_suspended_for_game() {
        crate::ui::floating_bar::flash_orb_on_mode_change();
        crate::ui::caret_indicator::trigger_caret_indicator();
    }
    if LAST_DISPLAYED_WPM.swap(current_wpm, Ordering::Relaxed) != current_wpm {
        let m_hwnd = main_hwnd();
        if m_hwnd != 0 && ACTIVE_TAB.load(Ordering::SeqCst) == 0 {
            // SAFETY: Triggers redraw for WPM badge in Overview tab.
            unsafe {
                InvalidateRect(m_hwnd, std::ptr::null(), 0);
            }
        }
    }
}

pub(super) fn dispatch_ui_action(hwnd: HWND, action: UiAction) {
    match action {
        UiAction::SelectTab(idx) => {
            ACTIVE_TAB.store(idx, Ordering::SeqCst);
            layout_child_edits(hwnd);
            // SAFETY: Repaints window for newly selected tab.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::ToggleVietnamese => crate::ui::action_toggle_vietnamese(),
        UiAction::SetMethod(m) => crate::ui::action_set_input_method(m),
        UiAction::SetCharset(c) => crate::ui::action_set_charset(c),
        UiAction::CycleShortcut => {
            let _ = with_state(|st| {
                st.config.toggle_shortcut = st.config.toggle_shortcut.next();
                let _ = st.config.save_runtime();
            });
            crate::ui::refresh_all_windows();
        }
        UiAction::CycleTheme => {
            let _ = with_state(|st| {
                st.config.theme_mode = st.config.theme_mode.next();
                let _ = st.config.save_runtime();
            });
            crate::ui::refresh_all_windows();
        }
        UiAction::ClearSandbox => {
            clear_edit_text(EDIT_SANDBOX_HWND.load(Ordering::SeqCst));
            let _ = with_state(|st| st.engine.reset());
        }
        UiAction::ToggleFreeTone => toggle_bool_setting(|c| &mut c.free_tone_marking),
        UiAction::ToggleModernOrtho => toggle_bool_setting(|c| &mut c.modern_orthography),
        UiAction::ToggleAutoRestoreEnglish => toggle_bool_setting(|c| &mut c.auto_restore_english),
        UiAction::ToggleWShortcut => toggle_bool_setting(|c| &mut c.w_as_u_horn_shortcut),
        UiAction::ToggleSmartPerApp => toggle_bool_setting(|c| &mut c.smart_per_app_memory),
        UiAction::ToggleCaretIndicator => toggle_bool_setting(|c| &mut c.show_caret_indicator),
        UiAction::ToggleFloatingOrb => crate::ui::action_toggle_floating_bar(),
        UiAction::ToggleElderLargeUi => toggle_bool_setting(|c| &mut c.elder_large_ui),
        UiAction::ToggleMacroEnabled => toggle_bool_setting(|c| &mut c.macro_enabled),
        UiAction::ToggleMacroInEnglish => toggle_bool_setting(|c| &mut c.macro_in_english_mode),
        UiAction::AddMacroFromInputs => {
            let trig = read_edit_text(EDIT_TRIGGER_HWND.load(Ordering::SeqCst));
            let exp = read_edit_text(EDIT_EXPANSION_HWND.load(Ordering::SeqCst));
            let added = with_state(|st| {
                if st.config.upsert_macro(&trig, &exp) {
                    let _ = st.config.save_runtime();
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
            if added {
                clear_edit_text(EDIT_TRIGGER_HWND.load(Ordering::SeqCst));
                clear_edit_text(EDIT_EXPANSION_HWND.load(Ordering::SeqCst));
                // SAFETY: Repaints macro list.
                unsafe {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
        }
        UiAction::ToggleMacroItem(idx) => {
            let _ = with_state(|st| {
                if st.config.toggle_macro(idx) {
                    let _ = st.config.save_runtime();
                }
            });
            // SAFETY: Repaints macro list.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::DeleteMacroItem(idx) => {
            let _ = with_state(|st| {
                if st.config.remove_macro(idx) {
                    let _ = st.config.save_runtime();
                }
            });
            // SAFETY: Repaints macro list.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::CycleConvSource => {
            let _ = with_state(|st| st.conv_source = st.conv_source.next_source());
            // SAFETY: Repaints converter card.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::CycleConvTarget => {
            let _ = with_state(|st| st.conv_target = st.conv_target.next_target());
            // SAFETY: Repaints converter card.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::CycleConvCase => {
            let _ = with_state(|st| st.conv_case = st.conv_case.next());
            // SAFETY: Repaints converter card.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::RunConvertClipboard => crate::ui::action_convert_clipboard(false),
        UiAction::RunQuickStripAccentsClipboard => crate::ui::action_convert_clipboard(true),
        UiAction::OpenSpotlightPalette => crate::ui::action_toggle_palette(),
        UiAction::RunRetroFixHint => {
            let _ = with_state(|st| {
                st.status_banner =
                    "Mẹo: Bôi đen chữ gõ nhầm (VD: tooi yeeu vieetj nam) rồi bấm Ctrl+Shift+R để cứu chữ tức thì!"
                        .to_string();
            });
            // SAFETY: Updates hint banner.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::RunCapsFixHint => {
            let _ = with_state(|st| {
                st.status_banner =
                    "Mẹo: Bôi đen đoạn bị ngược CapsLock (VD: xIN CHÀO) rồi bấm Ctrl+Shift+K để chuẩn hóa ngay!"
                        .to_string();
            });
            // SAFETY: Updates hint banner.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::ToggleClickerHotkeyEnabled => {
            toggle_bool_setting(|c| &mut c.clicker_hotkey_enabled)
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::CycleClickerHotkey => {
            let _ = with_state(|st| {
                st.config.cycle_clicker_hotkey();
                let _ = st.config.save_runtime();
            });
            // SAFETY: Repaints Auto Clicker hotkey selector.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::CycleClickerButton => {
            let _ = with_state(|st| {
                st.config.clicker_button = st.config.clicker_button.next();
                let _ = st.config.save_runtime();
            });
            // SAFETY: Repaints Auto Clicker mouse button selector.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::ToggleClickerDouble => toggle_bool_setting(|c| &mut c.clicker_double),
        #[cfg(feature = "auto-clicker")]
        UiAction::AdjustClickerInterval(delta) => {
            let _ = with_state(|st| {
                let current = st.config.clicker_interval_ms as i64;
                let next = (current + delta).max(10) as u64;
                st.config.clicker_interval_ms = clamp_safe_interval_ms(next);
                let _ = st.config.save_runtime();
            });
            // SAFETY: Repaints Auto Clicker interval display.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::SetClickerInterval(ms) => {
            let _ = with_state(|st| {
                st.config.clicker_interval_ms = clamp_safe_interval_ms(ms);
                let _ = st.config.save_runtime();
            });
            // SAFETY: Repaints Auto Clicker interval display.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::CycleClickerRepeat => {
            let _ = with_state(|st| {
                st.config.clicker_repeat_count = match st.config.clicker_repeat_count {
                    0 => 10,
                    10 => 50,
                    50 => 100,
                    100 => 500,
                    _ => 0,
                };
                let _ = st.config.save_runtime();
            });
            // SAFETY: Repaints Auto Clicker repeat count display.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::ToggleClickerFixedLocation => {
            toggle_bool_setting(|c| &mut c.clicker_fixed_location)
        }
        #[cfg(feature = "auto-clicker")]
        UiAction::PickClickerPoint => crate::ui::action_arm_clicker_point_picker(),
        #[cfg(feature = "auto-clicker")]
        UiAction::ToggleAutoClickerNow => crate::ui::action_toggle_auto_clicker(),
        UiAction::ToggleFullscreenAutoEnglish => {
            toggle_bool_setting(|c| &mut c.auto_english_in_fullscreen)
        }
        UiAction::ToggleSuspendHookInGames => toggle_bool_setting(|c| &mut c.suspend_hook_in_games),
        #[cfg(not(feature = "auto-clicker"))]
        UiAction::AddGameExclusionFromInput => {
            let exe = read_edit_text(EDIT_GAME_EXE_HWND.load(Ordering::SeqCst));
            let added = with_state(|st| {
                if st.config.add_game_exclusion(&exe) {
                    st.status_banner = format!("Đã thêm ngoại lệ Game: {}.", exe.trim());
                    let _ = st.config.save_runtime();
                    true
                } else {
                    st.status_banner =
                        "Tên tệp .exe không hợp lệ hoặc đã có trong danh sách ngoại lệ."
                            .to_string();
                    false
                }
            })
            .unwrap_or(false);
            if added {
                clear_edit_text(EDIT_GAME_EXE_HWND.load(Ordering::SeqCst));
            }
            // SAFETY: Repaints Game tab list & status banner.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        #[cfg(not(feature = "auto-clicker"))]
        UiAction::DeleteGameExclusion(idx) => {
            let _ = with_state(|st| {
                if st.config.remove_game_exclusion(idx) {
                    let _ = st.config.save_runtime();
                }
            });
            // SAFETY: Repaints Game tab exclusion list.
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UiAction::SetPerformancePref(pref) => crate::ui::action_set_performance_pref(pref),
        UiAction::SetOrbSize(size) => crate::ui::action_set_orb_size(size),
        UiAction::SetOrbIdleOpacity(opacity) => crate::ui::action_set_orb_idle_opacity(opacity),
        UiAction::ExportJsonProfile => crate::ui::action_export_json_profile(),
        UiAction::ImportJsonProfile => crate::ui::action_import_json_profile(),
        UiAction::ToggleAutostart => {
            let _ = with_state(|st| {
                let target = !st.config.autostart_windows;
                if set_autostart_enabled(target) {
                    st.config.autostart_windows = target;
                    let _ = st.config.save_runtime();
                }
            });
            crate::ui::refresh_all_windows();
        }
        UiAction::OpenOsk => crate::ui::action_toggle_osk(),
        UiAction::OpenAccentPopup => crate::ui::action_toggle_accent_popup(),
        UiAction::TriggerVoice => crate::ui::action_trigger_voice(),
        UiAction::OpenCheatSheet => crate::ui::cheat_sheet::show_cheat_sheet_window(),
        UiAction::HideToTray => hide_main_window_and_trim(hwnd),
        UiAction::QuitApplication => {
            // SAFETY: `hwnd` is our owned main control window.
            unsafe {
                crate::platform::DestroyWindow(hwnd);
            }
        }
    }
}

fn toggle_bool_setting(field_fn: impl FnOnce(&mut AppConfig) -> &mut bool) {
    let _ = with_state(|st| {
        st.engine.reset();
        let field = field_fn(&mut st.config);
        *field = !*field;
        sync_fast_hook_flags(
            st.config.vietnamese_enabled,
            st.config.macro_in_english_mode,
        );
        let _ = st.config.save_runtime();
    });
    crate::ui::refresh_all_windows();
}
