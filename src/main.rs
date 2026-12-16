#![cfg_attr(not(test), windows_subsystem = "windows")]

use std::env;

use vietnamese_for_window::config::AppConfig;
#[cfg(feature = "auto-clicker")]
use vietnamese_for_window::platform::auto_clicker::shutdown_auto_clicker;
use vietnamese_for_window::platform::autostart::is_autostart_enabled;
use vietnamese_for_window::platform::compat::init_dpi_awareness;
use vietnamese_for_window::platform::hardware::{probe_system_hardware, trim_process_working_set};
use vietnamese_for_window::platform::hook::{
    init_shared_state, install_global_hooks, uninstall_global_hooks, with_state,
};
use vietnamese_for_window::platform::raii::OwnedHandle;
use vietnamese_for_window::platform::{
    to_wide_null, CreateMutexW, DispatchMessageW, FindWindowW, GetLastError, GetMessageW,
    PostMessageW, TranslateMessage, ERROR_ALREADY_EXISTS, MSG, WM_APP_SHOW_MAIN,
};
use vietnamese_for_window::ui::accent_popup::sync_accent_popup;
use vietnamese_for_window::ui::floating_bar::create_floating_bar;
use vietnamese_for_window::ui::main_window::{create_main_window, MAIN_WINDOW_CLASS};
use vietnamese_for_window::ui::tray::{add_tray_icon, remove_tray_icon};

fn main() {
    init_dpi_awareness();

    let mutex_name = to_wide_null("Local\\VietnameseForWindow_SingleInstance_v1");
    // SAFETY: `mutex_name` is a null-terminated UTF-16 string valid for the `CreateMutexW` call.
    let _mutex_guard =
        OwnedHandle::new(unsafe { CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr()) });
    // SAFETY: `GetLastError` reads thread-local Win32 status immediately after `CreateMutexW`.
    if _mutex_guard.is_valid() && unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        let cls = to_wide_null(MAIN_WINDOW_CLASS);
        // SAFETY: `cls` is a null-terminated UTF-16 class name.
        let existing = unsafe { FindWindowW(cls.as_ptr(), std::ptr::null()) };
        if existing != 0 {
            // SAFETY: `existing` is a non-zero top-level window matching our class name.
            unsafe {
                PostMessageW(existing, WM_APP_SHOW_MAIN, 0, 0);
            }
        }
        return;
    }

    let start_minimized = env::args().any(|arg| {
        matches!(
            arg.as_str(),
            "--autostart" | "--minimized" | "--tray" | "/minimized" | "-m"
        )
    });

    let hardware = probe_system_hardware();

    let mut config = AppConfig::load_runtime();
    if !AppConfig::is_portable_runtime() {
        config.autostart_windows = is_autostart_enabled();
    }

    init_shared_state(config.clone(), hardware);

    let main_hwnd = create_main_window(!start_minimized);
    if main_hwnd == 0 {
        return;
    }

    add_tray_icon(main_hwnd, &config);
    create_floating_bar();
    if config.show_accent_popup {
        sync_accent_popup();
    }

    let _ = install_global_hooks();

    if start_minimized {
        trim_process_working_set();
    }

    // SAFETY: `msg` is stack-allocated and `GetMessageW` drains the current thread's message queue cleanly.
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    #[cfg(feature = "auto-clicker")]
    shutdown_auto_clicker();
    uninstall_global_hooks();
    remove_tray_icon(main_hwnd);

    let _ = with_state(|st| {
        st.wipe_sensitive_ram();
        let _ = st.config.save_runtime();
    });
}
