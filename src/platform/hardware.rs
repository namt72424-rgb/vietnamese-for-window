use std::ffi::c_void;
use std::mem::transmute;

use crate::config::PerformancePreference;
use crate::platform::compat::detect_windows_version;
use crate::platform::raii::OwnedLib;
use crate::platform::{
    to_wide_null, EnumDisplayDevicesW, EnumDisplaySettingsW, GetCurrentProcess, GetProcAddress,
    GetSystemInfo, GetSystemPowerStatus, GlobalMemoryStatusEx, LoadLibraryW,
    SetProcessWorkingSetSize, DEVMODEW, DISPLAY_DEVICEW, DWORD, ENUM_CURRENT_SETTINGS, GUID,
    MEMORYSTATUSEX, SYSTEM_INFO, SYSTEM_POWER_STATUS, UINT,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerformanceProfile {
    HighQuality,
    Balanced,
    UltraLight,
}

impl PerformanceProfile {
    pub fn label(self) -> &'static str {
        match self {
            Self::HighQuality => "HighQuality (4x4 Siêu mượt)",
            Self::Balanced => "Balanced (2x2 Tiết kiệm pin)",
            Self::UltraLight => "UltraLight (1x Siêu nhẹ)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::HighQuality => "HighQuality",
            Self::Balanced => "Balanced",
            Self::UltraLight => "UltraLight",
        }
    }

    pub fn vn_short_label(self) -> &'static str {
        match self {
            Self::HighQuality => "Cao",
            Self::Balanced => "Cân bằng",
            Self::UltraLight => "Siêu nhẹ",
        }
    }

    pub fn allows_fade_animation(self) -> bool {
        self != Self::UltraLight
    }

    pub fn allows_rounded_corners(self) -> bool {
        self != Self::UltraLight
    }

    pub fn orb_supersample_grid(self) -> u32 {
        match self {
            Self::HighQuality => 4,
            Self::Balanced => 2,
            Self::UltraLight => 1,
        }
    }

    pub fn allows_orb_shadow(self) -> bool {
        self == Self::HighQuality
    }

    pub fn fade_frame_interval_ms(self, monitor_hz: u32) -> u32 {
        match self {
            Self::HighQuality => {
                let hz = monitor_hz.clamp(60, 240);
                (1000 / hz).max(8)
            }
            Self::Balanced => 28,
            Self::UltraLight => 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HardwareSpecs {
    pub gpu_name: String,
    pub vram_mb: u64,
    pub shared_vram_mb: u64,
    pub has_dedicated_gpu: bool,
    pub is_basic_or_virtual_display: bool,
    pub cpu_logical_cores: u32,
    pub total_ram_mb: u64,
    pub avail_ram_mb: u64,
    pub display_refresh_hz: u32,
    pub on_battery: bool,
    pub battery_saver: bool,
    pub windows_major: u32,
    pub windows_minor: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HardwareReport {
    pub specs: HardwareSpecs,
    pub recommended_profile: PerformanceProfile,
}

impl HardwareReport {
    pub fn effective_profile(&self, preference: PerformancePreference) -> PerformanceProfile {
        resolve_effective_profile(preference, self.recommended_profile)
    }

    pub fn summary_line(&self, preference: PerformancePreference) -> String {
        let active = self.effective_profile(preference);
        let used_gb = (self
            .specs
            .total_ram_mb
            .saturating_sub(self.specs.avail_ram_mb) as f64)
            / 1024.0;
        let total_gb = (self.specs.total_ram_mb as f64) / 1024.0;
        let vram_str = if self.specs.vram_mb >= 1024 {
            format!("{:.1} GB VRAM", (self.specs.vram_mb as f64) / 1024.0)
        } else if self.specs.vram_mb > 0 {
            format!("{} MB VRAM", self.specs.vram_mb)
        } else if self.specs.shared_vram_mb > 0 {
            format!("{} MB Shared", self.specs.shared_vram_mb)
        } else {
            "Shared VRAM".to_string()
        };
        let qual_str = if preference == PerformancePreference::Auto {
            format!("Tự động: {}", active.vn_short_label())
        } else {
            active.vn_short_label().to_string()
        };
        format!(
            "GPU: {} ({}) • RAM: {:.1}/{:.1} GB • Chất lượng: {}",
            self.specs.gpu_name, vram_str, used_gb, total_gb, qual_str
        )
    }
}

pub fn trim_process_working_set() {
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

pub fn resolve_effective_profile(
    preference: PerformancePreference,
    recommended: PerformanceProfile,
) -> PerformanceProfile {
    match preference {
        PerformancePreference::Auto => recommended,
        PerformancePreference::HighQuality => PerformanceProfile::HighQuality,
        PerformancePreference::Balanced => PerformanceProfile::Balanced,
        PerformancePreference::UltraLight => PerformanceProfile::UltraLight,
    }
}

pub fn select_optimal_profile(specs: &HardwareSpecs) -> PerformanceProfile {
    let legacy_win7 = specs.windows_major < 6
        || (specs.windows_major == 6 && specs.windows_minor <= 1 && !specs.has_dedicated_gpu);

    let effective_vram_mb = if specs.has_dedicated_gpu {
        specs.vram_mb
    } else {
        specs.vram_mb.max(specs.shared_vram_mb)
    };

    if specs.is_basic_or_virtual_display
        || effective_vram_mb < 512
        || specs.total_ram_mb < 4096
        || specs.avail_ram_mb < 1229
        || specs.cpu_logical_cores <= 2
        || specs.battery_saver
        || legacy_win7
    {
        return PerformanceProfile::UltraLight;
    }

    if specs.has_dedicated_gpu
        && specs.vram_mb >= 2048
        && specs.total_ram_mb >= 8192
        && specs.avail_ram_mb >= 2560
        && !specs.on_battery
    {
        return PerformanceProfile::HighQuality;
    }

    PerformanceProfile::Balanced
}

pub fn classify_gpu_adapter(name: &str, vendor_id: u32, vram_mb: u64) -> (bool, bool) {
    let lower = name.to_ascii_lowercase();
    let is_basic_or_vm = vendor_id == 0x1414
        || lower.contains("basic render")
        || lower.contains("basic display")
        || lower.contains("standard vga")
        || lower.contains("vmware")
        || lower.contains("virtualbox")
        || lower.contains("vbox")
        || lower.contains("qemu")
        || lower.contains("hyper-v")
        || lower.contains("llvmpipe");

    if is_basic_or_vm {
        return (false, true);
    }

    let discrete_vendor = vendor_id == 0x10DE || vendor_id == 0x1002;
    let discrete_name = lower.contains("geforce")
        || lower.contains("rtx")
        || lower.contains("gtx")
        || lower.contains("quadro")
        || lower.contains("radeon rx")
        || lower.contains("arc a");
    let has_dedicated = (discrete_vendor && vram_mb >= 1024)
        || (discrete_name && vram_mb >= 1024)
        || vram_mb >= 2048;

    (has_dedicated, false)
}

pub fn probe_system_hardware() -> HardwareReport {
    let win_ver = detect_windows_version();
    let cpu_cores = probe_cpu_cores();
    let (total_ram_mb, avail_ram_mb) = probe_ram_mb();
    let refresh_hz = probe_display_refresh_hz();
    let (on_battery, battery_saver) = probe_power_status();
    let (gpu_name, vendor_id, vram_mb, shared_vram_mb, sw_flag) = probe_gpu_via_dxgi()
        .unwrap_or_else(|| {
            let (name, vid, vm) = probe_gpu_via_display_devices();
            (name, vid, vm, total_ram_mb / 2, false)
        });
    let (has_dedicated_gpu, name_basic_or_vm) = classify_gpu_adapter(&gpu_name, vendor_id, vram_mb);
    let is_basic_or_virtual_display = sw_flag || name_basic_or_vm;

    let specs = HardwareSpecs {
        gpu_name,
        vram_mb,
        shared_vram_mb,
        has_dedicated_gpu: has_dedicated_gpu && !sw_flag,
        is_basic_or_virtual_display,
        cpu_logical_cores: cpu_cores,
        total_ram_mb,
        avail_ram_mb,
        display_refresh_hz: refresh_hz,
        on_battery,
        battery_saver,
        windows_major: win_ver.major,
        windows_minor: win_ver.minor,
    };
    let recommended_profile = select_optimal_profile(&specs);
    HardwareReport {
        specs,
        recommended_profile,
    }
}

fn probe_cpu_cores() -> u32 {
    unsafe {
        let mut info: SYSTEM_INFO = std::mem::zeroed();
        GetSystemInfo(&mut info);
        info.dw_number_of_processors.max(1)
    }
}

fn probe_ram_mb() -> (u64, u64) {
    unsafe {
        let mut mem: MEMORYSTATUSEX = std::mem::zeroed();
        mem.dw_length = std::mem::size_of::<MEMORYSTATUSEX>() as DWORD;
        if GlobalMemoryStatusEx(&mut mem) != 0 && mem.ull_total_phys > 0 {
            let total_mb = mem.ull_total_phys / (1024 * 1024);
            let avail_mb = mem.ull_avail_phys / (1024 * 1024);
            (total_mb, avail_mb)
        } else {
            (4096, 2048)
        }
    }
}

fn probe_display_refresh_hz() -> u32 {
    unsafe {
        let mut dm: DEVMODEW = std::mem::zeroed();
        dm.dm_size = std::mem::size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm) != 0
            && dm.dm_display_frequency >= 24
        {
            dm.dm_display_frequency.clamp(30, 360)
        } else {
            60
        }
    }
}

fn probe_power_status() -> (bool, bool) {
    unsafe {
        let mut pwr: SYSTEM_POWER_STATUS = std::mem::zeroed();
        if GetSystemPowerStatus(&mut pwr) != 0 {
            let on_battery = pwr.ac_line_status == 0;
            let battery_saver = (pwr.system_status_flag & 1) != 0;
            (on_battery, battery_saver)
        } else {
            (false, false)
        }
    }
}

#[repr(C)]
struct Luid {
    low_part: u32,
    high_part: i32,
}

#[repr(C)]
struct DxgiAdapterDesc {
    description: [u16; 128],
    vendor_id: UINT,
    device_id: UINT,
    sub_sys_id: UINT,
    revision: UINT,
    dedicated_video_memory: usize,
    dedicated_system_memory: usize,
    shared_system_memory: usize,
    adapter_luid: Luid,
}

#[repr(C)]
struct DxgiAdapterDesc1 {
    description: [u16; 128],
    vendor_id: UINT,
    device_id: UINT,
    sub_sys_id: UINT,
    revision: UINT,
    dedicated_video_memory: usize,
    dedicated_system_memory: usize,
    shared_system_memory: usize,
    adapter_luid: Luid,
    flags: UINT,
}

type FnCreateDxgiFactory = unsafe extern "system" fn(*const GUID, *mut *mut c_void) -> i32;
type FnRelease = unsafe extern "system" fn(*mut c_void) -> u32;
type FnEnumAdapters = unsafe extern "system" fn(*mut c_void, UINT, *mut *mut c_void) -> i32;
type FnGetAdapterDesc = unsafe extern "system" fn(*mut c_void, *mut DxgiAdapterDesc) -> i32;
type FnGetAdapterDesc1 = unsafe extern "system" fn(*mut c_void, *mut DxgiAdapterDesc1) -> i32;

const DXGI_ADAPTER_FLAG_SOFTWARE: UINT = 2;

fn probe_gpu_via_dxgi() -> Option<(String, u32, u64, u64, bool)> {
    // SAFETY: Dynamically loads `dxgi.dll` (guarded by `OwnedLib`), calls COM vtable methods with null checks, and releases COM interfaces before unloading.
    unsafe {
        let dll = to_wide_null("dxgi.dll");
        let hmod_raw = LoadLibraryW(dll.as_ptr());
        if hmod_raw == 0 {
            return None;
        }
        let lib = OwnedLib::new(hmod_raw);
        let hmod = lib.as_raw();

        let a1 = GetProcAddress(hmod, c"CreateDXGIFactory1".as_ptr());
        if !a1.is_null() {
            let iid_factory1 = GUID {
                data1: 0x770A_AE78,
                data2: 0xF26F,
                data3: 0x4DBA,
                data4: [0xA8, 0x29, 0x25, 0x3C, 0x83, 0xD1, 0xB3, 0x87],
            };
            let create_fn: FnCreateDxgiFactory = transmute(a1);
            let mut factory: *mut c_void = std::ptr::null_mut();
            if create_fn(&iid_factory1, &mut factory) == 0 && !factory.is_null() {
                let factory_vtbl = *(factory as *const *const *const c_void);
                let enum_adapters1: FnEnumAdapters = transmute(*factory_vtbl.add(12));
                let factory_release: FnRelease = transmute(*factory_vtbl.add(2));

                let mut best: Option<(String, u32, u64, u64, bool)> = None;
                for idx in 0..4u32 {
                    let mut adapter: *mut c_void = std::ptr::null_mut();
                    if enum_adapters1(factory, idx, &mut adapter) != 0 || adapter.is_null() {
                        break;
                    }
                    let adapter_vtbl = *(adapter as *const *const *const c_void);
                    let get_desc1: FnGetAdapterDesc1 = transmute(*adapter_vtbl.add(10));
                    let adapter_release: FnRelease = transmute(*adapter_vtbl.add(2));

                    let mut desc: DxgiAdapterDesc1 = std::mem::zeroed();
                    if get_desc1(adapter, &mut desc) == 0 {
                        let end = desc
                            .description
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(desc.description.len());
                        let name = String::from_utf16_lossy(&desc.description[..end])
                            .trim()
                            .to_string();
                        let vram_mb = (desc.dedicated_video_memory as u64) / (1024 * 1024);
                        let shared_mb = (desc.shared_system_memory as u64) / (1024 * 1024);
                        let is_sw = (desc.flags & DXGI_ADAPTER_FLAG_SOFTWARE) != 0
                            || desc.vendor_id == 0x1414;

                        if !name.is_empty() && !is_sw {
                            let replace = match &best {
                                None => true,
                                Some((_, _, prev_vram, _, prev_sw)) => {
                                    *prev_sw || vram_mb > *prev_vram
                                }
                            };
                            if replace {
                                best = Some((name, desc.vendor_id, vram_mb, shared_mb, false));
                            }
                        } else if best.is_none() && !name.is_empty() {
                            best = Some((name, desc.vendor_id, vram_mb, shared_mb, is_sw));
                        }
                    }
                    adapter_release(adapter);
                }

                factory_release(factory);
                if best.is_some() {
                    return best;
                }
            }
        }

        let a0 = GetProcAddress(hmod, c"CreateDXGIFactory".as_ptr());
        if a0.is_null() {
            return None;
        }
        let iid_factory0 = GUID {
            data1: 0x7B71_66EC,
            data2: 0x21C7,
            data3: 0x44AE,
            data4: [0xB2, 0x1A, 0xC9, 0xAE, 0x32, 0x1A, 0xE3, 0x69],
        };
        let create_fn: FnCreateDxgiFactory = transmute(a0);
        let mut factory: *mut c_void = std::ptr::null_mut();
        if create_fn(&iid_factory0, &mut factory) != 0 || factory.is_null() {
            return None;
        }

        let factory_vtbl = *(factory as *const *const *const c_void);
        let enum_adapters: FnEnumAdapters = transmute(*factory_vtbl.add(7));
        let factory_release: FnRelease = transmute(*factory_vtbl.add(2));

        let mut best: Option<(String, u32, u64, u64, bool)> = None;
        for idx in 0..4u32 {
            let mut adapter: *mut c_void = std::ptr::null_mut();
            if enum_adapters(factory, idx, &mut adapter) != 0 || adapter.is_null() {
                break;
            }
            let adapter_vtbl = *(adapter as *const *const *const c_void);
            let get_desc: FnGetAdapterDesc = transmute(*adapter_vtbl.add(8));
            let adapter_release: FnRelease = transmute(*adapter_vtbl.add(2));

            let mut desc: DxgiAdapterDesc = std::mem::zeroed();
            if get_desc(adapter, &mut desc) == 0 {
                let end = desc
                    .description
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(desc.description.len());
                let name = String::from_utf16_lossy(&desc.description[..end])
                    .trim()
                    .to_string();
                let vram_mb = (desc.dedicated_video_memory as u64) / (1024 * 1024);
                let shared_mb = (desc.shared_system_memory as u64) / (1024 * 1024);
                let is_sw = desc.vendor_id == 0x1414;
                if !name.is_empty() && !is_sw {
                    let replace = match &best {
                        None => true,
                        Some((_, _, prev_vram, _, prev_sw)) => *prev_sw || vram_mb > *prev_vram,
                    };
                    if replace {
                        best = Some((name, desc.vendor_id, vram_mb, shared_mb, false));
                    }
                } else if best.is_none() && !name.is_empty() {
                    best = Some((name, desc.vendor_id, vram_mb, shared_mb, is_sw));
                }
            }
            adapter_release(adapter);
        }

        factory_release(factory);
        best
    }
}

fn probe_gpu_via_display_devices() -> (String, u32, u64) {
    unsafe {
        let mut dd: DISPLAY_DEVICEW = std::mem::zeroed();
        dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as DWORD;
        if EnumDisplayDevicesW(std::ptr::null(), 0, &mut dd, 0) != 0 {
            let end = dd
                .device_string
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(dd.device_string.len());
            let name = String::from_utf16_lossy(&dd.device_string[..end])
                .trim()
                .to_string();
            if !name.is_empty() {
                return (name, 0, 0);
            }
        }
    }
    ("Standard Display Adapter".to_string(), 0, 0)
}
