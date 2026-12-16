pub mod accent_popup;
pub mod caret_indicator;
pub mod cheat_sheet;
pub mod floating_bar;
pub mod main_window;
pub mod osk;
pub mod palette;
pub mod theme;
pub mod tray;

use std::thread;
use std::time::Duration;

use crate::config::{
    AppConfig, InputMethod, OrbIdleOpacity, OrbSize, OutputCharset, PerformancePreference,
};
use crate::engine::converter::{convert_text, CaseTransform, TextEncoding};
use crate::engine::retro_fix::{fix_inverted_capslock, retro_fix_vietnamese};
use crate::engine::secure_mem::secure_zero_string;
#[cfg(feature = "auto-clicker")]
use crate::platform::auto_clicker::{
    arm_screen_point_picker, stop_auto_clicker, toggle_auto_clicker,
};
use crate::platform::clipboard::{
    clipboard_sequence_number, get_clipboard_text, set_clipboard_text, set_clipboard_text_internal,
    set_internal_clipboard_guard,
};
use crate::platform::compat::{prompt_open_json_file, prompt_save_json_file};
use crate::platform::hook::{sync_fast_hook_flags, with_state};
use crate::platform::sender::send_clean_ctrl_shortcut;
use crate::platform::voice::trigger_voice_typing;
use crate::platform::{
    DestroyWindow, GetForegroundWindow, SetForegroundWindow, SetTimer, VK_C, VK_V,
};

pub fn refresh_all_windows() {
    let hwnd = main_window::main_hwnd();
    if let Some(cfg) = with_state(|st| st.config.clone()) {
        sync_fast_hook_flags(cfg.vietnamese_enabled, cfg.macro_in_english_mode);
        if hwnd != 0 {
            tray::update_tray_icon(hwnd, &cfg);
        }
    }
    main_window::sync_main_window();
    floating_bar::sync_floating_bar();
    osk::sync_osk_window();
    accent_popup::sync_accent_popup();
    cheat_sheet::sync_cheat_sheet_window();
    palette::sync_spotlight_palette();
}

pub fn action_toggle_vietnamese() {
    let _ = with_state(|st| {
        st.engine.reset();
        st.config.vietnamese_enabled = !st.config.vietnamese_enabled;
        sync_fast_hook_flags(
            st.config.vietnamese_enabled,
            st.config.macro_in_english_mode,
        );
        if st.config.smart_per_app_memory {
            let exe = st.foreground.last_exe().to_string();
            if !exe.is_empty() {
                let mode = st.config.vietnamese_enabled;
                st.config.set_app_mode(&exe, mode);
            }
        }
        let _ = st.config.save_runtime();
    });
    refresh_all_windows();
    floating_bar::flash_orb_on_mode_change();
    caret_indicator::trigger_caret_indicator();
}

pub fn action_cycle_input_method() {
    let _ = with_state(|st| {
        st.engine.reset();
        st.config.input_method = st.config.input_method.next();
        let _ = st.config.save_runtime();
    });
    refresh_all_windows();
}

pub fn action_set_input_method(method: InputMethod) {
    let _ = with_state(|st| {
        st.engine.reset();
        st.config.input_method = method;
        let _ = st.config.save_runtime();
    });
    refresh_all_windows();
}

pub fn action_set_charset(charset: OutputCharset) {
    let _ = with_state(|st| {
        st.engine.reset();
        st.config.charset = charset;
        let _ = st.config.save_runtime();
    });
    refresh_all_windows();
}

pub fn action_toggle_floating_bar() {
    let _ = with_state(|st| {
        st.config.show_floating_bar = !st.config.show_floating_bar;
        let _ = st.config.save_runtime();
    });
    floating_bar::create_floating_bar();
    refresh_all_windows();
}

pub fn action_cycle_orb_size() {
    let _ = with_state(|st| {
        st.config.orb_size = st.config.orb_size.next();
        let _ = st.config.save_runtime();
    });
    refresh_all_windows();
}

pub fn action_set_orb_size(size: OrbSize) {
    let _ = with_state(|st| {
        st.config.orb_size = size;
        let _ = st.config.save_runtime();
    });
    refresh_all_windows();
}

pub fn action_set_orb_idle_opacity(opacity: OrbIdleOpacity) {
    let _ = with_state(|st| {
        st.config.orb_idle_opacity = opacity;
        let _ = st.config.save_runtime();
    });
    refresh_all_windows();
}

pub fn action_cycle_orb_idle_opacity() {
    let _ = with_state(|st| {
        st.config.orb_idle_opacity = st.config.orb_idle_opacity.next();
        let _ = st.config.save_runtime();
    });
    refresh_all_windows();
}

pub fn action_set_performance_pref(pref: PerformancePreference) {
    let _ = with_state(|st| {
        st.config.performance_preference = pref;
        let _ = st.config.save_runtime();
    });
    refresh_all_windows();
}

pub fn action_handle_tray_cmd(hwnd: isize, cmd: u16) {
    match cmd {
        tray::CMD_TRAY_TOGGLE_VE => action_toggle_vietnamese(),
        tray::CMD_TRAY_TELEX => action_set_input_method(InputMethod::Telex),
        tray::CMD_TRAY_VNI => action_set_input_method(InputMethod::Vni),
        tray::CMD_TRAY_VIQR => action_set_input_method(InputMethod::Viqr),
        tray::CMD_TRAY_UNICODE => action_set_charset(OutputCharset::Unicode),
        tray::CMD_TRAY_COMPOUND => action_set_charset(OutputCharset::UnicodeCompound),
        tray::CMD_TRAY_VNI_WIN => action_set_charset(OutputCharset::VniWindows),
        tray::CMD_TRAY_TCVN3 => action_set_charset(OutputCharset::Tcvn3),
        tray::CMD_TRAY_PALETTE => action_toggle_palette(),
        tray::CMD_TRAY_RETRO_FIX => action_retro_fix_selection(false),
        tray::CMD_TRAY_CAPS_FIX => action_retro_fix_selection(true),
        tray::CMD_TRAY_OSK => action_toggle_osk(),
        tray::CMD_TRAY_ACCENT_POPUP => action_toggle_accent_popup(),
        tray::CMD_TRAY_VOICE => action_trigger_voice(),
        tray::CMD_TRAY_CONVERT_CLIP => action_convert_clipboard(false),
        tray::CMD_TRAY_FLOATING_BAR => action_toggle_floating_bar(),
        tray::CMD_TRAY_ORB_SIZE => action_cycle_orb_size(),
        tray::CMD_TRAY_ORB_OPACITY => action_cycle_orb_idle_opacity(),
        tray::CMD_TRAY_CHEAT_SHEET => cheat_sheet::show_cheat_sheet_window(),
        tray::CMD_TRAY_OPEN_MAIN => action_show_main_window(),
        tray::CMD_TRAY_EXIT => {
            // SAFETY: `hwnd` is our owned main controller window; destroying it terminates the UI message loop cleanly.
            unsafe {
                DestroyWindow(hwnd);
            }
        }
        _ => {}
    }
}

pub fn action_toggle_osk() {
    osk::toggle_osk_window();
}

pub fn action_toggle_accent_popup() {
    accent_popup::toggle_accent_popup();
}

pub fn action_toggle_palette() {
    palette::toggle_spotlight_palette();
}

pub fn action_show_main_window() {
    main_window::show_and_focus_main_window();
}

pub fn action_trigger_voice() {
    let target_editor = with_state(|st| {
        st.engine.reset();
        st.foreground.last_external_hwnd()
    })
    .unwrap_or(0);
    trigger_voice_typing(target_editor, main_window::main_hwnd());
}

pub fn action_convert_clipboard(force_strip_accents: bool) {
    let owner = main_window::main_hwnd();
    let Some(mut raw) = get_clipboard_text(owner) else {
        let _ = with_state(|st| {
            st.status_banner =
                "Clipboard hiện chưa có văn bản để chuyển đổi. Hãy sao chép (Ctrl+C) đoạn văn bản trước.".to_string();
        });
        main_window::sync_main_window();
        return;
    };

    let Some((src, dst, case_mode)) =
        with_state(|st| (st.conv_source, st.conv_target, st.conv_case))
    else {
        secure_zero_string(&mut raw);
        return;
    };

    let effective_dst = if force_strip_accents {
        TextEncoding::StripAccents
    } else {
        dst
    };
    let effective_case = if force_strip_accents {
        CaseTransform::Unchanged
    } else {
        case_mode
    };

    let mut converted = convert_text(&raw, src, effective_dst, effective_case);
    let char_count = converted.chars().count();
    let ok = set_clipboard_text(owner, &converted);
    secure_zero_string(&mut raw);
    secure_zero_string(&mut converted);

    let _ = with_state(|st| {
        if ok {
            st.status_banner = format!(
                "Đã chuyển đổi thành công {} ký tự sang [{}] trong Clipboard! Bạn có thể dán (Ctrl+V) ngay.",
                char_count,
                effective_dst.label()
            );
        } else {
            st.status_banner =
                "Không thể ghi vào Clipboard lúc này (có ứng dụng khác đang khóa Clipboard)."
                    .to_string();
        }
    });
    main_window::sync_main_window();
}

pub fn action_retro_fix_selection(capslock_mode: bool) {
    let owner = main_window::main_hwnd();
    let saved_clip = get_clipboard_text(owner);

    let Some((method, modern_ortho, target_hwnd)) = with_state(|st| {
        st.engine.reset();
        st.pending_clipboard_restore = saved_clip;
        (
            st.config.input_method,
            st.config.modern_orthography,
            st.foreground.last_external_hwnd(),
        )
    }) else {
        return;
    };

    set_internal_clipboard_guard(true);
    let seq0 = clipboard_sequence_number();

    // SAFETY: Non-zero external `target_hwnd` receives foreground focus prior to synthetic `Ctrl+C` capture.
    unsafe {
        if target_hwnd != 0 && GetForegroundWindow() != target_hwnd {
            SetForegroundWindow(target_hwnd);
        }
    }

    send_clean_ctrl_shortcut(VK_C as u16);

    let mut copied = false;
    for _ in 0..9 {
        thread::sleep(Duration::from_millis(10));
        if clipboard_sequence_number() != seq0 {
            copied = true;
            break;
        }
    }

    if copied {
        if let Some(mut selected) = get_clipboard_text(owner) {
            let mut fixed = if capslock_mode {
                fix_inverted_capslock(&selected)
            } else {
                retro_fix_vietnamese(&selected, method, modern_ortho)
            };

            let _ = with_state(|st| {
                st.engine.stats.record_retro_fix();
                st.status_banner = if capslock_mode {
                    "Đã sửa lỗi bật nhầm CapsLock cho đoạn văn bản vừa chọn!".to_string()
                } else {
                    format!(
                        "Đã cứu chữ gõ nhầm sang Tiếng Việt ({}) thành công!",
                        method.label()
                    )
                };
            });

            if set_clipboard_text_internal(owner, &fixed) {
                set_internal_clipboard_guard(true);
                send_clean_ctrl_shortcut(VK_V as u16);
            }
            secure_zero_string(&mut selected);
            secure_zero_string(&mut fixed);
        }
    } else {
        let _ = with_state(|st| {
            st.status_banner =
                "Hãy bôi đen đoạn văn bản bị gõ nhầm trước khi nhấn Ctrl+Shift+R hoặc Ctrl+Shift+K."
                    .to_string();
        });
    }

    if owner != 0 {
        // SAFETY: Schedules timer `702` on valid `owner` controller window to restore original clipboard after paste settles.
        unsafe {
            SetTimer(owner, 702, 85, std::ptr::null());
        }
    } else {
        set_internal_clipboard_guard(false);
    }
    main_window::sync_main_window();
}

pub fn action_export_json_profile() {
    let owner = main_window::main_hwnd();
    let Some(path) = prompt_save_json_file(owner, "vietnamese-for-window-v2.1.json") else {
        return;
    };
    let result = with_state(|st| st.config.export_json_to_path(&path));
    let _ = with_state(|st| {
        st.status_banner = match result {
            Some(Ok(())) => format!("Đã xuất hồ sơ cài đặt (.json) tại: {}", path.display()),
            _ => "Không thể xuất tệp cấu hình (.json).".to_string(),
        };
    });
    main_window::sync_main_window();
}

pub fn action_import_json_profile() {
    let owner = main_window::main_hwnd();
    let Some(path) = prompt_open_json_file(owner) else {
        return;
    };
    match AppConfig::import_json_from_path(&path) {
        Ok(imported) => {
            let _ = with_state(|st| {
                st.engine.reset();
                st.config = imported;
                let _ = st.config.save_runtime();
                st.status_banner =
                    format!("Đã nhập thành công hồ sơ cài đặt từ: {}", path.display());
            });
            refresh_all_windows();
        }
        Err(_) => {
            let _ = with_state(|st| {
                st.status_banner =
                    "Tệp .json không hợp lệ hoặc bị hỏng, giữ nguyên cấu hình hiện tại."
                        .to_string();
            });
            main_window::sync_main_window();
        }
    }
}

#[cfg(feature = "auto-clicker")]
pub fn action_toggle_auto_clicker() {
    let Some(cfg) = with_state(|st| st.config.clone()) else {
        return;
    };
    let running = toggle_auto_clicker(&cfg);
    let _ = with_state(|st| {
        st.status_banner = if running {
            format!(
                "Auto Clicker đang chạy ({} • {} ms). Nhấn Shift+Esc để dừng khẩn cấp.",
                cfg.clicker_button.label(),
                cfg.clicker_interval_ms
            )
        } else {
            "Auto Clicker đã dừng an toàn.".to_string()
        };
    });
    main_window::sync_main_window();
    floating_bar::sync_floating_bar();
}

#[cfg(feature = "auto-clicker")]
pub fn action_stop_auto_clicker() {
    if stop_auto_clicker() {
        let _ = with_state(|st| {
            st.status_banner = "Đã dừng khẩn cấp Auto Clicker (Shift+Esc).".to_string();
        });
        main_window::sync_main_window();
        floating_bar::sync_floating_bar();
    }
}

#[cfg(feature = "auto-clicker")]
pub fn action_arm_clicker_point_picker() {
    arm_screen_point_picker();
    let _ = with_state(|st| {
        st.status_banner =
            "Hãy nhấp chuột trái vào bất kỳ vị trí nào trên màn hình để lưu tọa độ Auto Clicker..."
                .to_string();
    });
    main_window::sync_main_window();
}
