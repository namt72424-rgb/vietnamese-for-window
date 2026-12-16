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

#[cfg(feature = "auto-clicker")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickButtonPref {
    Left,
    Right,
    Middle,
}

#[cfg(feature = "auto-clicker")]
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
    pub suspend_hook_in_games: bool,
    pub performance_preference: PerformancePreference,
    pub orb_size: OrbSize,
    pub orb_idle_opacity: OrbIdleOpacity,
    pub elder_large_ui: bool,
    pub autostart_windows: bool,
    pub theme_mode: ThemeMode,
    pub floating_x: i32,
    pub floating_y: i32,
    #[cfg(feature = "auto-clicker")]
    pub clicker_hotkey_enabled: bool,
    #[cfg(feature = "auto-clicker")]
    pub clicker_button: ClickButtonPref,
    #[cfg(feature = "auto-clicker")]
    pub clicker_double: bool,
    #[cfg(feature = "auto-clicker")]
    pub clicker_interval_ms: u64,
    #[cfg(feature = "auto-clicker")]
    pub clicker_repeat_count: u32,
    #[cfg(feature = "auto-clicker")]
    pub clicker_fixed_location: bool,
    #[cfg(feature = "auto-clicker")]
    pub clicker_x: i32,
    #[cfg(feature = "auto-clicker")]
    pub clicker_y: i32,
    #[cfg(feature = "auto-clicker")]
    pub clicker_hotkey_vk: u32,
    pub macros: Vec<MacroEntry>,
    pub per_app_modes: Vec<(String, bool)>,
    pub game_exclusions: Vec<String>,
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
            suspend_hook_in_games: true,
            performance_preference: PerformancePreference::Auto,
            orb_size: OrbSize::Medium,
            orb_idle_opacity: OrbIdleOpacity::Ghost78,
            elder_large_ui: false,
            autostart_windows: true,
            theme_mode: ThemeMode::Auto,
            floating_x: -1,
            floating_y: -1,
            #[cfg(feature = "auto-clicker")]
            clicker_hotkey_enabled: false,
            #[cfg(feature = "auto-clicker")]
            clicker_button: ClickButtonPref::Left,
            #[cfg(feature = "auto-clicker")]
            clicker_double: false,
            #[cfg(feature = "auto-clicker")]
            clicker_interval_ms: 100,
            #[cfg(feature = "auto-clicker")]
            clicker_repeat_count: 0,
            #[cfg(feature = "auto-clicker")]
            clicker_fixed_location: false,
            #[cfg(feature = "auto-clicker")]
            clicker_x: 500,
            #[cfg(feature = "auto-clicker")]
            clicker_y: 500,
            #[cfg(feature = "auto-clicker")]
            clicker_hotkey_vk: 0x75,
            macros: Self::default_macros(),
            per_app_modes: Vec::new(),
            game_exclusions: Vec::new(),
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

    #[cfg(feature = "auto-clicker")]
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

    #[cfg(feature = "auto-clicker")]
    pub fn cycle_clicker_hotkey(&mut self) {
        self.clicker_hotkey_vk = match self.clicker_hotkey_vk {
            0x75 => 0x76,
            0x76 => 0x77,
            0x77 => 0x78,
            0x78 => 0x79,
            _ => 0x75,
        };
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

    pub fn add_game_exclusion(&mut self, exe_name: &str) -> bool {
        let clean = exe_name.trim().to_ascii_lowercase();
        if clean.is_empty() || clean.chars().any(char::is_whitespace) {
            return false;
        }
        if self.game_exclusions.iter().any(|item| item == &clean) {
            return false;
        }
        if self.game_exclusions.len() >= 128 {
            self.game_exclusions.remove(0);
        }
        self.game_exclusions.push(clean);
        true
    }

    pub fn remove_game_exclusion(&mut self, index: usize) -> bool {
        if index < self.game_exclusions.len() {
            self.game_exclusions.remove(index);
            true
        } else {
            false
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
}
