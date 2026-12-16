#[cfg(feature = "auto-clicker")]
use crate::config::schema::ClickButtonPref;
use crate::config::schema::{
    AppConfig, InputMethod, MacroEntry, OrbIdleOpacity, OrbSize, OutputCharset,
    PerformancePreference, ThemeMode, ToggleShortcut,
};

impl AppConfig {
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
            "suspend_hook_in_games={}",
            self.suspend_hook_in_games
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
        #[cfg(feature = "auto-clicker")]
        {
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
        }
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

        lines.push("[GameExclusions]".to_string());
        for (idx, exe) in self.game_exclusions.iter().enumerate() {
            lines.push(format!("exe_{}={}", idx, escape_field(exe)));
        }
        lines.push(String::new());

        lines.join("\n")
    }

    pub fn from_ini_str(text: &str) -> Self {
        let mut cfg = Self::default();
        let mut saw_macros_section = false;
        let mut parsed_macros = Vec::new();
        let mut parsed_apps = Vec::new();
        let mut parsed_games = Vec::new();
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
                    "suspend_hook_in_games" => cfg.suspend_hook_in_games = parse_bool(val, true),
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
                    #[cfg(feature = "auto-clicker")]
                    "clicker_hotkey_enabled" => cfg.clicker_hotkey_enabled = parse_bool(val, false),
                    #[cfg(feature = "auto-clicker")]
                    "clicker_button" => cfg.clicker_button = ClickButtonPref::from_key(val),
                    #[cfg(feature = "auto-clicker")]
                    "clicker_double" => cfg.clicker_double = parse_bool(val, false),
                    #[cfg(feature = "auto-clicker")]
                    "clicker_interval_ms" => {
                        cfg.clicker_interval_ms = val.parse::<u64>().unwrap_or(100).max(10)
                    }
                    #[cfg(feature = "auto-clicker")]
                    "clicker_repeat_count" => cfg.clicker_repeat_count = val.parse().unwrap_or(0),
                    #[cfg(feature = "auto-clicker")]
                    "clicker_fixed_location" => cfg.clicker_fixed_location = parse_bool(val, false),
                    #[cfg(feature = "auto-clicker")]
                    "clicker_x" => cfg.clicker_x = val.parse().unwrap_or(500),
                    #[cfg(feature = "auto-clicker")]
                    "clicker_y" => cfg.clicker_y = val.parse().unwrap_or(500),
                    #[cfg(feature = "auto-clicker")]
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
                "gameexclusions" => {
                    let exe_name = unescape_field(val).trim().to_ascii_lowercase();
                    if !exe_name.is_empty() && !parsed_games.contains(&exe_name) {
                        parsed_games.push(exe_name);
                    }
                }
                _ => {}
            }
        }

        if saw_macros_section {
            cfg.macros = parsed_macros;
        }
        cfg.per_app_modes = parsed_apps;
        cfg.game_exclusions = parsed_games;
        cfg
    }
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
