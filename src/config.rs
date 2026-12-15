use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputMethod {
    Telex,
    Vni,
    Viqr,
}

impl InputMethod {
    pub fn label(self) -> &'static str {
        match self {
            Self::Telex => "Telex",
            Self::Vni => "VNI",
            Self::Viqr => "VIQR",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Telex => Self::Vni,
            Self::Vni => Self::Viqr,
            Self::Viqr => Self::Telex,
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::Telex => "telex",
            Self::Vni => "vni",
            Self::Viqr => "viqr",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "vni" => Self::Vni,
            "viqr" => Self::Viqr,
            _ => Self::Telex,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputCharset {
    Unicode,
    UnicodeCompound,
    VniWindows,
    Tcvn3,
}

impl OutputCharset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unicode => "Unicode",
            Self::UnicodeCompound => "Unicode Tổ hợp",
            Self::VniWindows => "VNI Windows",
            Self::Tcvn3 => "TCVN3 (ABC)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Unicode => "Unicode",
            Self::UnicodeCompound => "Tổ hợp",
            Self::VniWindows => "VNI Win",
            Self::Tcvn3 => "TCVN3",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Unicode => Self::UnicodeCompound,
            Self::UnicodeCompound => Self::VniWindows,
            Self::VniWindows => Self::Tcvn3,
            Self::Tcvn3 => Self::Unicode,
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::Unicode => "unicode",
            Self::UnicodeCompound => "unicode_compound",
            Self::VniWindows => "vni_windows",
            Self::Tcvn3 => "tcvn3",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "unicode_compound" => Self::UnicodeCompound,
            "vni_windows" => Self::VniWindows,
            "tcvn3" => Self::Tcvn3,
            _ => Self::Unicode,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleShortcut {
    CtrlShift,
    AltZ,
}

impl ToggleShortcut {
    pub fn label(self) -> &'static str {
        match self {
            Self::CtrlShift => "Ctrl + Shift",
            Self::AltZ => "Alt + Z",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::CtrlShift => Self::AltZ,
            Self::AltZ => Self::CtrlShift,
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::CtrlShift => "ctrl_shift",
            Self::AltZ => "alt_z",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "alt_z" => Self::AltZ,
            _ => Self::CtrlShift,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Auto,
    Light,
    Dark,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Tự động",
            Self::Light => "Sáng",
            Self::Dark => "Tối",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::Auto,
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::Auto,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerformancePreference {
    Auto,
    HighQuality,
    Balanced,
    UltraLight,
}

impl PerformancePreference {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Tự động (GPU & RAM)",
            Self::HighQuality => "Cao (High Quality)",
            Self::Balanced => "Cân bằng (Balanced)",
            Self::UltraLight => "Siêu nhẹ (Ultra Light)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Auto => "Tự động",
            Self::HighQuality => "Cao",
            Self::Balanced => "Cân bằng",
            Self::UltraLight => "Siêu nhẹ",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::HighQuality,
            Self::HighQuality => Self::Balanced,
            Self::Balanced => Self::UltraLight,
            Self::UltraLight => Self::Auto,
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::HighQuality => "high_quality",
            Self::Balanced => "balanced",
            Self::UltraLight => "ultra_light",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "high_quality" => Self::HighQuality,
            "balanced" => Self::Balanced,
            "ultra_light" => Self::UltraLight,
            _ => Self::Auto,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrbSize {
    Small,
    Medium,
    Large,
}

impl OrbSize {
    pub fn diameter_base_px(self) -> i32 {
        match self {
            Self::Small => 24,
            Self::Medium => 30,
            Self::Large => 36,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Small => "Siêu nhỏ 24px",
            Self::Medium => "Nhỏ xinh 30px",
            Self::Large => "Vừa 36px",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Small => Self::Medium,
            Self::Medium => Self::Large,
            Self::Large => Self::Small,
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "small" => Self::Small,
            "large" => Self::Large,
            _ => Self::Medium,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrbIdleOpacity {
    Ghost78,
    Half50,
    Full100,
}

impl OrbIdleOpacity {
    pub fn idle_alpha(self) -> u8 {
        match self {
            Self::Ghost78 => 58,
            Self::Half50 => 128,
            Self::Full100 => 255,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ghost78 => "Mờ sâu 78%",
            Self::Half50 => "Mờ vừa 50%",
            Self::Full100 => "Luôn sáng 100%",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Ghost78 => Self::Half50,
            Self::Half50 => Self::Full100,
            Self::Full100 => Self::Ghost78,
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::Ghost78 => "ghost78",
            Self::Half50 => "half50",
            Self::Full100 => "full100",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "half50" => Self::Half50,
            "full100" => Self::Full100,
            _ => Self::Ghost78,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickButtonPref {
    Left,
    Right,
    Middle,
}

impl ClickButtonPref {
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Chuột Trái",
            Self::Right => "Chuột Phải",
            Self::Middle => "Chuột Giữa",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Middle,
            Self::Middle => Self::Left,
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Middle => "middle",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "right" => Self::Right,
            "middle" => Self::Middle,
            _ => Self::Left,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacroEntry {
    pub trigger: String,
    pub expansion: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppConfig {
    pub vietnamese_enabled: bool,
    pub input_method: InputMethod,
    pub charset: OutputCharset,
    pub toggle_shortcut: ToggleShortcut,
    pub modern_orthography: bool,
    pub free_tone_marking: bool,
    pub auto_restore_english: bool,
    pub w_as_u_horn_shortcut: bool,
    pub macro_enabled: bool,
    pub macro_in_english_mode: bool,
    pub smart_per_app_memory: bool,
    pub show_floating_bar: bool,
    pub show_accent_popup: bool,
    pub show_caret_indicator: bool,
    pub show_wpm_on_floating_bar: bool,
    pub auto_english_in_fullscreen: bool,
    pub performance_preference: PerformancePreference,
    pub orb_size: OrbSize,
    pub orb_idle_opacity: OrbIdleOpacity,
    pub elder_large_ui: bool,
    pub autostart_windows: bool,
    pub theme_mode: ThemeMode,
    pub floating_x: i32,
    pub floating_y: i32,
    pub clicker_hotkey_enabled: bool,
    pub clicker_button: ClickButtonPref,
    pub clicker_double: bool,
    pub clicker_interval_ms: u64,
    pub clicker_repeat_count: u32,
    pub clicker_fixed_location: bool,
    pub clicker_x: i32,
    pub clicker_y: i32,
    pub clicker_hotkey_vk: u32,
    pub macros: Vec<MacroEntry>,
    pub per_app_modes: Vec<(String, bool)>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            vietnamese_enabled: true,
            input_method: InputMethod::Telex,
            charset: OutputCharset::Unicode,
            toggle_shortcut: ToggleShortcut::CtrlShift,
            modern_orthography: false,
            free_tone_marking: true,
            auto_restore_english: true,
            w_as_u_horn_shortcut: true,
            macro_enabled: true,
            macro_in_english_mode: false,
            smart_per_app_memory: true,
            show_floating_bar: true,
            show_accent_popup: false,
            show_caret_indicator: true,
            show_wpm_on_floating_bar: true,
            auto_english_in_fullscreen: true,
            performance_preference: PerformancePreference::Auto,
            orb_size: OrbSize::Medium,
            orb_idle_opacity: OrbIdleOpacity::Ghost78,
            elder_large_ui: false,
            autostart_windows: true,
            theme_mode: ThemeMode::Auto,
            floating_x: -1,
            floating_y: -1,
            clicker_hotkey_enabled: false,
            clicker_button: ClickButtonPref::Left,
            clicker_double: false,
            clicker_interval_ms: 100,
            clicker_repeat_count: 0,
            clicker_fixed_location: false,
            clicker_x: 500,
            clicker_y: 500,
            clicker_hotkey_vk: 0x75,
            macros: Self::default_macros(),
            per_app_modes: Vec::new(),
        }
    }
}

impl AppConfig {
    pub fn default_macros() -> Vec<MacroEntry> {
        vec![
            MacroEntry {
                trigger: "vn".to_string(),
                expansion: "Việt Nam".to_string(),
                enabled: true,
            },
            MacroEntry {
                trigger: concat!("/", "/vn").to_string(),
                expansion: "Việt Nam".to_string(),
                enabled: true,
            },
            MacroEntry {
                trigger: concat!("/", "/date").to_string(),
                expansion: "{date}".to_string(),
                enabled: true,
            },
            MacroEntry {
                trigger: concat!("/", "/now").to_string(),
                expansion: "{datetime}".to_string(),
                enabled: true,
            },
            MacroEntry {
                trigger: concat!("/", "/time").to_string(),
                expansion: "{time}".to_string(),
                enabled: true,
            },
            MacroEntry {
                trigger: concat!("/", "/day").to_string(),
                expansion: "{weekday_vn}".to_string(),
                enabled: true,
            },
            MacroEntry {
                trigger: "hn".to_string(),
                expansion: "Hà Nội".to_string(),
                enabled: true,
            },
            MacroEntry {
                trigger: "tphcm".to_string(),
                expansion: "Thành phố Hồ Chí Minh".to_string(),
                enabled: true,
            },
            MacroEntry {
                trigger: "chxh".to_string(),
                expansion: "Cộng hòa Xã hội Chủ nghĩa Việt Nam".to_string(),
                enabled: true,
            },
        ]
    }

    pub fn clicker_hotkey_label(&self) -> &'static str {
        match self.clicker_hotkey_vk {
            0x75 => "F6",
            0x76 => "F7",
            0x77 => "F8",
            0x78 => "F9",
            0x79 => "F10",
            _ => "F6",
        }
    }

    pub fn cycle_clicker_hotkey(&mut self) {
        self.clicker_hotkey_vk = match self.clicker_hotkey_vk {
            0x75 => 0x76,
            0x76 => 0x77,
            0x77 => 0x78,
            0x78 => 0x79,
            _ => 0x75,
        };
    }

    pub fn is_portable_runtime() -> bool {
        if let Ok(exe_path) = env::current_exe() {
            if let Some(dir) = exe_path.parent() {
                if dir.join("portable.flag").exists() || dir.join("config.ini").exists() {
                    return true;
                }
            }
        }
        false
    }

    pub fn resolve_runtime_config_path() -> PathBuf {
        if let Ok(exe_path) = env::current_exe() {
            if let Some(dir) = exe_path.parent() {
                if dir.join("portable.flag").exists() || dir.join("config.ini").exists() {
                    return dir.join("config.ini");
                }
                if let Ok(appdata) = env::var("APPDATA") {
                    if !appdata.trim().is_empty() {
                        return PathBuf::from(appdata)
                            .join("VietnameseForWindow")
                            .join("config.ini");
                    }
                }
                return dir.join("config.ini");
            }
        }
        PathBuf::from("config.ini")
    }

    pub fn load_runtime() -> Self {
        let path = Self::resolve_runtime_config_path();
        Self::load_from_path(&path).unwrap_or_default()
    }

    pub fn save_runtime(&self) -> io::Result<()> {
        let path = Self::resolve_runtime_config_path();
        self.save_to_path(&path)
    }

    pub fn load_from_path(path: &Path) -> io::Result<Self> {
        let content = fs::read_to_string(path)?;
        Ok(Self::from_ini_str(&content))
    }

    pub fn save_to_path(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(path, self.to_ini_string())
    }

    pub fn export_json_to_path(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(path, self.to_json_string())
    }

    pub fn import_json_from_path(path: &Path) -> io::Result<Self> {
        let content = fs::read_to_string(path)?;
        Self::from_json_str(&content).map_err(|msg| io::Error::new(io::ErrorKind::InvalidData, msg))
    }

    pub fn get_app_mode(&self, app_exe: &str) -> Option<bool> {
        let key = app_exe.trim().to_ascii_lowercase();
        if key.is_empty() {
            return None;
        }
        self.per_app_modes
            .iter()
            .find(|(name, _)| name == &key)
            .map(|(_, mode)| *mode)
    }

    pub fn set_app_mode(&mut self, app_exe: &str, enabled: bool) {
        let key = app_exe.trim().to_ascii_lowercase();
        if key.is_empty() {
            return;
        }
        if let Some(existing) = self.per_app_modes.iter_mut().find(|(name, _)| name == &key) {
            existing.1 = enabled;
        } else {
            if self.per_app_modes.len() >= 128 {
                self.per_app_modes.remove(0);
            }
            self.per_app_modes.push((key, enabled));
        }
    }

    pub fn upsert_macro(&mut self, trigger: &str, expansion: &str) -> bool {
        let clean_trigger = trigger.trim();
        let clean_expansion = expansion.trim();
        if clean_trigger.is_empty()
            || clean_expansion.is_empty()
            || clean_trigger.chars().any(char::is_whitespace)
        {
            return false;
        }
        if let Some(entry) = self
            .macros
            .iter_mut()
            .find(|m| m.trigger.eq_ignore_ascii_case(clean_trigger))
        {
            entry.trigger = clean_trigger.to_string();
            entry.expansion = clean_expansion.to_string();
            entry.enabled = true;
        } else {
            self.macros.push(MacroEntry {
                trigger: clean_trigger.to_string(),
                expansion: clean_expansion.to_string(),
                enabled: true,
            });
        }
        true
    }

    pub fn remove_macro(&mut self, index: usize) -> bool {
        if index < self.macros.len() {
            self.macros.remove(index);
            true
        } else {
            false
        }
    }

    pub fn toggle_macro(&mut self, index: usize) -> bool {
        if let Some(item) = self.macros.get_mut(index) {
            item.enabled = !item.enabled;
            true
        } else {
            false
        }
    }

    pub fn to_ini_string(&self) -> String {
        let mut lines = Vec::new();
        lines.push("[General]".to_string());
        lines.push(format!("vietnamese_enabled={}", self.vietnamese_enabled));
        lines.push(format!("input_method={}", self.input_method.as_key()));
        lines.push(format!("charset={}", self.charset.as_key()));
        lines.push(format!("toggle_shortcut={}", self.toggle_shortcut.as_key()));
        lines.push(format!("modern_orthography={}", self.modern_orthography));
        lines.push(format!("free_tone_marking={}", self.free_tone_marking));
        lines.push(format!(
            "auto_restore_english={}",
            self.auto_restore_english
        ));
        lines.push(format!(
            "w_as_u_horn_shortcut={}",
            self.w_as_u_horn_shortcut
        ));
        lines.push(format!("macro_enabled={}", self.macro_enabled));
        lines.push(format!(
            "macro_in_english_mode={}",
            self.macro_in_english_mode
        ));
        lines.push(format!(
            "smart_per_app_memory={}",
            self.smart_per_app_memory
        ));
        lines.push(format!("show_floating_bar={}", self.show_floating_bar));
        lines.push(format!("show_accent_popup={}", self.show_accent_popup));
        lines.push(format!(
            "show_caret_indicator={}",
            self.show_caret_indicator
        ));
        lines.push(format!(
            "show_wpm_on_floating_bar={}",
            self.show_wpm_on_floating_bar
        ));
        lines.push(format!(
            "auto_english_in_fullscreen={}",
            self.auto_english_in_fullscreen
        ));
        lines.push(format!(
            "performance_preference={}",
            self.performance_preference.as_key()
        ));
        lines.push(format!("orb_size={}", self.orb_size.as_key()));
        lines.push(format!(
            "orb_idle_opacity={}",
            self.orb_idle_opacity.as_key()
        ));
        lines.push(format!("elder_large_ui={}", self.elder_large_ui));
        lines.push(format!("autostart_windows={}", self.autostart_windows));
        lines.push(format!("theme_mode={}", self.theme_mode.as_key()));
        lines.push(format!("floating_x={}", self.floating_x));
        lines.push(format!("floating_y={}", self.floating_y));
        lines.push(format!(
            "clicker_hotkey_enabled={}",
            self.clicker_hotkey_enabled
        ));
        lines.push(format!("clicker_button={}", self.clicker_button.as_key()));
        lines.push(format!("clicker_double={}", self.clicker_double));
        lines.push(format!("clicker_interval_ms={}", self.clicker_interval_ms));
        lines.push(format!(
            "clicker_repeat_count={}",
            self.clicker_repeat_count
        ));
        lines.push(format!(
            "clicker_fixed_location={}",
            self.clicker_fixed_location
        ));
        lines.push(format!("clicker_x={}", self.clicker_x));
        lines.push(format!("clicker_y={}", self.clicker_y));
        lines.push(format!("clicker_hotkey_vk={}", self.clicker_hotkey_vk));
        lines.push(String::new());

        lines.push("[Macros]".to_string());
        for (idx, item) in self.macros.iter().enumerate() {
            let state = if item.enabled { "1" } else { "0" };
            lines.push(format!(
                "item_{}={}|{}|{}",
                idx,
                state,
                escape_field(&item.trigger),
                escape_field(&item.expansion)
            ));
        }
        lines.push(String::new());

        lines.push("[PerApp]".to_string());
        for (app, mode) in &self.per_app_modes {
            lines.push(format!("{}={}", escape_field(app), mode));
        }
        lines.push(String::new());

        lines.join("\n")
    }

    pub fn from_ini_str(text: &str) -> Self {
        let mut cfg = Self::default();
        let mut saw_macros_section = false;
        let mut parsed_macros = Vec::new();
        let mut parsed_apps = Vec::new();
        let mut section = String::new();

        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_ascii_lowercase();
                if section == "macros" {
                    saw_macros_section = true;
                }
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();

            match section.as_str() {
                "general" | "" => match key {
                    "vietnamese_enabled" => cfg.vietnamese_enabled = parse_bool(val, true),
                    "input_method" => cfg.input_method = InputMethod::from_key(val),
                    "charset" => cfg.charset = OutputCharset::from_key(val),
                    "toggle_shortcut" => cfg.toggle_shortcut = ToggleShortcut::from_key(val),
                    "modern_orthography" => cfg.modern_orthography = parse_bool(val, false),
                    "free_tone_marking" => cfg.free_tone_marking = parse_bool(val, true),
                    "auto_restore_english" => cfg.auto_restore_english = parse_bool(val, true),
                    "w_as_u_horn_shortcut" => cfg.w_as_u_horn_shortcut = parse_bool(val, true),
                    "macro_enabled" => cfg.macro_enabled = parse_bool(val, true),
                    "macro_in_english_mode" => cfg.macro_in_english_mode = parse_bool(val, false),
                    "smart_per_app_memory" => cfg.smart_per_app_memory = parse_bool(val, true),
                    "show_floating_bar" => cfg.show_floating_bar = parse_bool(val, true),
                    "show_accent_popup" => cfg.show_accent_popup = parse_bool(val, false),
                    "show_caret_indicator" => cfg.show_caret_indicator = parse_bool(val, true),
                    "show_wpm_on_floating_bar" => {
                        cfg.show_wpm_on_floating_bar = parse_bool(val, true)
                    }
                    "auto_english_in_fullscreen" => {
                        cfg.auto_english_in_fullscreen = parse_bool(val, true)
                    }
                    "performance_preference" => {
                        cfg.performance_preference = PerformancePreference::from_key(val)
                    }
                    "orb_size" => cfg.orb_size = OrbSize::from_key(val),
                    "orb_idle_opacity" => cfg.orb_idle_opacity = OrbIdleOpacity::from_key(val),
                    "elder_large_ui" => cfg.elder_large_ui = parse_bool(val, false),
                    "autostart_windows" => cfg.autostart_windows = parse_bool(val, true),
                    "theme_mode" => cfg.theme_mode = ThemeMode::from_key(val),
                    "floating_x" => cfg.floating_x = val.parse().unwrap_or(-1),
                    "floating_y" => cfg.floating_y = val.parse().unwrap_or(-1),
                    "clicker_hotkey_enabled" => cfg.clicker_hotkey_enabled = parse_bool(val, false),
                    "clicker_button" => cfg.clicker_button = ClickButtonPref::from_key(val),
                    "clicker_double" => cfg.clicker_double = parse_bool(val, false),
                    "clicker_interval_ms" => {
                        cfg.clicker_interval_ms = val.parse::<u64>().unwrap_or(100).max(10)
                    }
                    "clicker_repeat_count" => cfg.clicker_repeat_count = val.parse().unwrap_or(0),
                    "clicker_fixed_location" => cfg.clicker_fixed_location = parse_bool(val, false),
                    "clicker_x" => cfg.clicker_x = val.parse().unwrap_or(500),
                    "clicker_y" => cfg.clicker_y = val.parse().unwrap_or(500),
                    "clicker_hotkey_vk" => {
                        let parsed = val.parse::<u32>().unwrap_or(0x75);
                        cfg.clicker_hotkey_vk = if (0x75..=0x79).contains(&parsed) {
                            parsed
                        } else {
                            0x75
                        };
                    }
                    _ => {}
                },
                "macros" => {
                    let mut parts = val.splitn(3, '|');
                    if let (Some(en), Some(trig), Some(exp)) =
                        (parts.next(), parts.next(), parts.next())
                    {
                        let trigger = unescape_field(trig);
                        let expansion = unescape_field(exp);
                        if !trigger.is_empty() && !expansion.is_empty() {
                            parsed_macros.push(MacroEntry {
                                trigger,
                                expansion,
                                enabled: en == "1" || en.eq_ignore_ascii_case("true"),
                            });
                        }
                    }
                }
                "perapp" => {
                    let app_name = unescape_field(key).to_ascii_lowercase();
                    if !app_name.is_empty() {
                        parsed_apps.push((app_name, parse_bool(val, true)));
                    }
                }
                _ => {}
            }
        }

        if saw_macros_section {
            cfg.macros = parsed_macros;
        }
        cfg.per_app_modes = parsed_apps;
        cfg
    }

    pub fn to_json_string(&self) -> String {
        let ini_payload = self.to_ini_string();
        let mut out = String::with_capacity(ini_payload.len() + 256);
        out.push_str("{\n");
        out.push_str("  \"app\": \"Vietnamese for Window\",\n");
        out.push_str("  \"version\": \"2.0.0\",\n");
        out.push_str(&format!(
            "  \"input_method\": \"{}\",\n",
            json_escape(self.input_method.as_key())
        ));
        out.push_str(&format!(
            "  \"charset\": \"{}\",\n",
            json_escape(self.charset.as_key())
        ));
        out.push_str(&format!("  \"macro_count\": {},\n", self.macros.len()));
        out.push_str(&format!(
            "  \"profile_payload\": \"{}\"\n",
            json_escape(&ini_payload)
        ));
        out.push_str("}\n");
        out
    }

    pub fn from_json_str(json: &str) -> Result<Self, String> {
        let trimmed = json.trim();
        if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
            return Err("Invalid JSON object delimiters".to_string());
        }
        let payload = extract_json_string_field(trimmed, "profile_payload")
            .ok_or_else(|| "Missing profile_payload in JSON backup".to_string())?;
        Ok(Self::from_ini_str(&payload))
    }
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

fn extract_json_string_field(json: &str, field: &str) -> Option<String> {
    let needle = format!("\"{}\"", field);
    let pos = json.find(&needle)?;
    let after_key = &json[pos + needle.len()..];
    let colon_pos = after_key.find(':')?;
    let after_colon = after_key[colon_pos + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = after_colon[1..].chars();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            return Some(out);
        }
        if ch == '\\' {
            match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' => {
                    let mut hex = String::with_capacity(4);
                    for _ in 0..4 {
                        hex.push(chars.next()?);
                    }
                    if let Ok(code) = u32::from_str_radix(&hex, 16) {
                        if let Some(decoded) = char::from_u32(code) {
                            out.push(decoded);
                        }
                    }
                }
                other => out.push(other),
            }
        } else {
            out.push(ch);
        }
    }
    None
}

fn parse_bool(val: &str, default: bool) -> bool {
    match val.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => true,
        "false" | "0" | "no" | "off" => false,
        _ => default,
    }
}

fn escape_field(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '|' => out.push_str("\\p"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '=' => out.push_str("\\e"),
            _ => out.push(ch),
        }
    }
    out
}

fn unescape_field(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('p') => out.push('|'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('e') => out.push('='),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}
