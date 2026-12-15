use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use crate::config::{AppConfig, ClickButtonPref};
use crate::platform::{
    InputUnion, PostMessageW, SendInput, SetCursorPos, INPUT, INPUT_MOUSE, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEINPUT, VFW_AUTOCLICK_MAGIC, WM_APP_REFRESH_UI,
};

pub const MIN_SAFE_INTERVAL_MS: u64 = 10;
pub const MAX_SAFE_INTERVAL_MS: u64 = 3_600_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AutoClickerJob {
    pub button: ClickButtonPref,
    pub double_click: bool,
    pub interval_ms: u64,
    pub repeat_count: u32,
    pub fixed_location: bool,
    pub target_x: i32,
    pub target_y: i32,
}

impl AutoClickerJob {
    pub fn from_config(cfg: &AppConfig) -> Self {
        Self {
            button: cfg.clicker_button,
            double_click: cfg.clicker_double,
            interval_ms: clamp_safe_interval_ms(cfg.clicker_interval_ms),
            repeat_count: cfg.clicker_repeat_count,
            fixed_location: cfg.clicker_fixed_location,
            target_x: cfg.clicker_x,
            target_y: cfg.clicker_y,
        }
    }
}

pub fn clamp_safe_interval_ms(ms: u64) -> u64 {
    ms.clamp(MIN_SAFE_INTERVAL_MS, MAX_SAFE_INTERVAL_MS)
}

pub fn should_continue_clicking(repeat_count: u32, completed_cycles: u64) -> bool {
    repeat_count == 0 || completed_cycles < (repeat_count as u64)
}

pub fn events_per_cycle(double_click: bool) -> usize {
    if double_click {
        4
    } else {
        2
    }
}

static CLICKER_RUNNING: AtomicBool = AtomicBool::new(false);
static CLICKER_SHUTDOWN: AtomicBool = AtomicBool::new(false);
static CLICKS_PERFORMED: AtomicU64 = AtomicU64::new(0);
static PICKING_POINT: AtomicBool = AtomicBool::new(false);
static PICKED_X: AtomicI32 = AtomicI32::new(0);
static PICKED_Y: AtomicI32 = AtomicI32::new(0);

struct WorkerSync {
    job: Mutex<Option<AutoClickerJob>>,
    wake: Condvar,
}

static WORKER_SYNC: OnceLock<WorkerSync> = OnceLock::new();

fn ensure_worker() -> &'static WorkerSync {
    WORKER_SYNC.get_or_init(|| {
        let sync = WorkerSync {
            job: Mutex::new(None),
            wake: Condvar::new(),
        };
        thread::spawn(worker_loop);
        sync
    })
}

pub fn is_auto_clicker_running() -> bool {
    CLICKER_RUNNING.load(Ordering::SeqCst)
}

pub fn auto_clicker_count() -> u64 {
    CLICKS_PERFORMED.load(Ordering::Relaxed)
}

pub fn arm_screen_point_picker() {
    PICKING_POINT.store(true, Ordering::SeqCst);
}

pub fn is_picking_screen_point() -> bool {
    PICKING_POINT.load(Ordering::SeqCst)
}

pub fn complete_screen_point_pick(x: i32, y: i32) -> bool {
    if PICKING_POINT.swap(false, Ordering::SeqCst) {
        PICKED_X.store(x, Ordering::SeqCst);
        PICKED_Y.store(y, Ordering::SeqCst);
        true
    } else {
        false
    }
}

pub fn latest_picked_point() -> (i32, i32) {
    (
        PICKED_X.load(Ordering::SeqCst),
        PICKED_Y.load(Ordering::SeqCst),
    )
}

pub fn start_auto_clicker(job: AutoClickerJob) {
    let sync = ensure_worker();
    let sanitized = AutoClickerJob {
        interval_ms: clamp_safe_interval_ms(job.interval_ms),
        ..job
    };
    CLICKS_PERFORMED.store(0, Ordering::SeqCst);
    CLICKER_RUNNING.store(true, Ordering::SeqCst);
    if let Ok(mut guard) = sync.job.lock() {
        *guard = Some(sanitized);
    }
    sync.wake.notify_all();
}

pub fn stop_auto_clicker() -> bool {
    let was_running = CLICKER_RUNNING.swap(false, Ordering::SeqCst);
    if let Some(sync) = WORKER_SYNC.get() {
        if let Ok(mut guard) = sync.job.lock() {
            *guard = None;
        }
        sync.wake.notify_all();
    }
    was_running
}

pub fn toggle_auto_clicker(cfg: &AppConfig) -> bool {
    if is_auto_clicker_running() {
        stop_auto_clicker();
        false
    } else {
        start_auto_clicker(AutoClickerJob::from_config(cfg));
        true
    }
}

pub fn shutdown_auto_clicker() {
    CLICKER_SHUTDOWN.store(true, Ordering::SeqCst);
    stop_auto_clicker();
}

fn worker_loop() {
    let Some(sync) = WORKER_SYNC.get() else {
        return;
    };

    loop {
        if CLICKER_SHUTDOWN.load(Ordering::SeqCst) {
            break;
        }

        let active_job = {
            let Ok(mut guard) = sync.job.lock() else {
                break;
            };
            while guard.is_none() && !CLICKER_SHUTDOWN.load(Ordering::SeqCst) {
                let Ok(next_guard) = sync.wake.wait(guard) else {
                    return;
                };
                guard = next_guard;
            }
            if CLICKER_SHUTDOWN.load(Ordering::SeqCst) {
                break;
            }
            *guard
        };

        let Some(job) = active_job else {
            continue;
        };

        let mut completed = 0u64;
        let wait_dur = Duration::from_millis(clamp_safe_interval_ms(job.interval_ms));

        while CLICKER_RUNNING.load(Ordering::SeqCst)
            && !CLICKER_SHUTDOWN.load(Ordering::SeqCst)
            && should_continue_clicking(job.repeat_count, completed)
        {
            emit_mouse_cycle(&job);
            completed += 1;
            CLICKS_PERFORMED.store(completed, Ordering::Relaxed);

            if !should_continue_clicking(job.repeat_count, completed) {
                break;
            }

            let Ok(guard) = sync.job.lock() else {
                break;
            };
            if !CLICKER_RUNNING.load(Ordering::SeqCst) || guard.is_none() {
                break;
            }
            let _ = sync.wake.wait_timeout(guard, wait_dur);
        }

        CLICKER_RUNNING.store(false, Ordering::SeqCst);
        if let Ok(mut guard) = sync.job.lock() {
            *guard = None;
        }
        let ctrl = crate::platform::hook::controller_hwnd();
        if ctrl != 0 {
            unsafe {
                PostMessageW(ctrl, WM_APP_REFRESH_UI, 0, 0);
            }
        }
    }
}

fn make_mouse_input(flags: u32) -> INPUT {
    INPUT {
        input_type: INPUT_MOUSE,
        u: InputUnion {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouse_data: 0,
                dw_flags: flags,
                time: 0,
                dw_extra_info: VFW_AUTOCLICK_MAGIC,
            },
        },
    }
}

fn emit_mouse_cycle(job: &AutoClickerJob) {
    unsafe {
        if job.fixed_location {
            SetCursorPos(job.target_x, job.target_y);
        }

        let (down_flag, up_flag) = match job.button {
            ClickButtonPref::Left => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
            ClickButtonPref::Right => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
            ClickButtonPref::Middle => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
        };

        if job.double_click {
            let events = [
                make_mouse_input(down_flag),
                make_mouse_input(up_flag),
                make_mouse_input(down_flag),
                make_mouse_input(up_flag),
            ];
            let _ = SendInput(
                events.len() as u32,
                events.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            );
        } else {
            let events = [make_mouse_input(down_flag), make_mouse_input(up_flag)];
            let _ = SendInput(
                events.len() as u32,
                events.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            );
        }
    }
}
