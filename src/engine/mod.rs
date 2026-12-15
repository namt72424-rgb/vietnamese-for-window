pub mod converter;
pub mod english;
pub mod macro_expand;
pub mod retro_fix;
pub mod rules;
pub mod stats;
pub mod syllable;
pub mod telex;
pub mod viqr;
pub mod vni;

use crate::config::{AppConfig, InputMethod};
use crate::engine::stats::TypingStats;
use crate::engine::syllable::SyllableBuffer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineAction {
    PassThrough,
    Replace { backspaces: usize, text: String },
}

pub struct InputEngine {
    buffer: SyllableBuffer,
    displayed_text: String,
    displayed_history: Vec<String>,
    macro_prefix: String,
    english_macro_buf: String,
    pub stats: TypingStats,
}

impl Default for InputEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl InputEngine {
    pub fn new() -> Self {
        Self {
            buffer: SyllableBuffer::new(),
            displayed_text: String::with_capacity(32),
            displayed_history: Vec::with_capacity(32),
            macro_prefix: String::with_capacity(16),
            english_macro_buf: String::with_capacity(32),
            stats: TypingStats::new(),
        }
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        unsafe {
            self.displayed_text.as_bytes_mut().fill(0);
            for item in &mut self.displayed_history {
                item.as_bytes_mut().fill(0);
            }
            self.macro_prefix.as_bytes_mut().fill(0);
            self.english_macro_buf.as_bytes_mut().fill(0);
        }
        self.displayed_text.clear();
        self.displayed_history.clear();
        self.macro_prefix.clear();
        self.english_macro_buf.clear();
    }

    pub fn current_displayed(&self) -> &str {
        &self.displayed_text
    }

    pub fn is_composing(&self) -> bool {
        !self.buffer.is_empty()
            || !self.english_macro_buf.is_empty()
            || !self.macro_prefix.is_empty()
    }

    pub fn process_backspace(&mut self) -> EngineAction {
        if !self.english_macro_buf.is_empty() {
            self.english_macro_buf.pop();
            return EngineAction::PassThrough;
        }

        if self.buffer.is_empty() {
            if !self.macro_prefix.is_empty() {
                self.macro_prefix.pop();
            }
            return EngineAction::PassThrough;
        }

        let old_displayed = self.displayed_text.clone();
        self.buffer.pop_snapshot();
        let prev_displayed = self.displayed_history.pop().unwrap_or_default();
        self.displayed_text = prev_displayed.clone();

        if self.buffer.is_empty() && self.macro_prefix.is_empty() {
            self.reset();
        }

        let mut old_minus_one = old_displayed.clone();
        old_minus_one.pop();
        if old_minus_one == prev_displayed {
            return EngineAction::PassThrough;
        }

        diff_replacement(&old_displayed, &prev_displayed)
    }

    pub fn process_control_boundary(&mut self, config: &AppConfig) -> Option<(usize, String)> {
        if !config.vietnamese_enabled {
            if config.macro_enabled
                && config.macro_in_english_mode
                && !self.english_macro_buf.is_empty()
            {
                let trig = self.english_macro_buf.clone();
                self.reset();
                if let Some(exp) = macro_expand::expand_macro(&trig, &config.macros) {
                    self.stats.record_macro_expansion(exp.chars().count());
                    let encoded = converter::encode_from_unicode(&exp, config.charset);
                    return Some((trig.chars().count(), encoded));
                }
            } else if !self.english_macro_buf.is_empty() {
                let len = self.english_macro_buf.chars().count();
                self.reset();
                self.stats.record_word(len, false);
            } else {
                self.reset();
            }
            return None;
        }

        if self.buffer.is_empty() {
            self.reset();
            return None;
        }

        let (old_surface, final_surface, is_macro, is_vn_word, word_len) =
            self.resolve_final_surface(config);
        self.reset();

        if is_macro {
            self.stats.record_macro_expansion(word_len);
        } else {
            self.stats.record_word(word_len, is_vn_word);
        }

        if final_surface == old_surface {
            None
        } else {
            match diff_replacement(&old_surface, &final_surface) {
                EngineAction::PassThrough => None,
                EngineAction::Replace { backspaces, text } => Some((backspaces, text)),
            }
        }
    }

    pub fn process_char(&mut self, ch: char, config: &AppConfig) -> EngineAction {
        if !config.vietnamese_enabled {
            return self.process_english_mode_char(ch, config);
        }

        if self.is_syllable_char(ch, config.input_method) {
            let prev_displayed = self.displayed_text.clone();
            if self.displayed_history.len() >= 48 {
                self.displayed_history.remove(0);
            }
            self.displayed_history.push(prev_displayed.clone());

            match config.input_method {
                InputMethod::Telex => telex::process_telex_key(
                    &mut self.buffer,
                    ch,
                    config.free_tone_marking,
                    config.w_as_u_horn_shortcut,
                    config.auto_restore_english,
                ),
                InputMethod::Vni => vni::process_vni_key(
                    &mut self.buffer,
                    ch,
                    config.free_tone_marking,
                    config.auto_restore_english,
                ),
                InputMethod::Viqr => {
                    viqr::process_viqr_key(&mut self.buffer, ch, config.free_tone_marking)
                }
            }

            let unicode = self.buffer.render_unicode(config.modern_orthography);
            let new_displayed = converter::encode_from_unicode(&unicode, config.charset);
            self.displayed_text = new_displayed.clone();

            let mut direct_append = prev_displayed.clone();
            direct_append.push(ch);
            if new_displayed == direct_append {
                return EngineAction::PassThrough;
            }

            return diff_replacement(&prev_displayed, &new_displayed);
        }

        if self.buffer.is_empty() {
            if is_macro_prefix_symbol(ch) && self.macro_prefix.len() < 8 {
                self.macro_prefix.push(ch);
            } else {
                self.macro_prefix.clear();
            }
            return EngineAction::PassThrough;
        }

        let (old_surface, final_surface, is_macro, is_vn_word, word_len) =
            self.resolve_final_surface(config);
        self.reset();

        if is_macro {
            self.stats.record_macro_expansion(word_len);
        } else {
            self.stats.record_word(word_len, is_vn_word);
        }

        if is_macro_prefix_symbol(ch) && !is_macro {
            self.macro_prefix.push(ch);
        }

        if final_surface == old_surface {
            return EngineAction::PassThrough;
        }

        let mut final_with_boundary = final_surface;
        final_with_boundary.push(ch);
        diff_replacement(&old_surface, &final_with_boundary)
    }

    pub fn simulate_typing(&mut self, sequence: &str, config: &AppConfig) -> String {
        self.reset();
        let mut screen = String::new();
        for ch in sequence.chars() {
            if ch == '\u{0008}' {
                match self.process_backspace() {
                    EngineAction::PassThrough => {
                        screen.pop();
                    }
                    EngineAction::Replace { backspaces, text } => {
                        for _ in 0..backspaces {
                            screen.pop();
                        }
                        screen.push_str(&text);
                    }
                }
            } else {
                match self.process_char(ch, config) {
                    EngineAction::PassThrough => screen.push(ch),
                    EngineAction::Replace { backspaces, text } => {
                        for _ in 0..backspaces {
                            screen.pop();
                        }
                        screen.push_str(&text);
                    }
                }
            }
        }
        screen
    }

    fn resolve_final_surface(&self, config: &AppConfig) -> (String, String, bool, bool, usize) {
        let rendered_unicode = self.buffer.render_unicode(config.modern_orthography);
        let raw_word = self.buffer.raw_string();

        if config.macro_enabled {
            if !self.macro_prefix.is_empty() {
                let prefixed_raw = format!("{}{}", self.macro_prefix, raw_word);
                if let Some(exp) = macro_expand::expand_macro(&prefixed_raw, &config.macros) {
                    let old_full = format!("{}{}", self.macro_prefix, self.displayed_text);
                    let encoded = converter::encode_from_unicode(&exp, config.charset);
                    let len = exp.chars().count();
                    return (old_full, encoded, true, true, len);
                }
                let prefixed_uni = format!("{}{}", self.macro_prefix, rendered_unicode);
                if let Some(exp) = macro_expand::expand_macro(&prefixed_uni, &config.macros) {
                    let old_full = format!("{}{}", self.macro_prefix, self.displayed_text);
                    let encoded = converter::encode_from_unicode(&exp, config.charset);
                    let len = exp.chars().count();
                    return (old_full, encoded, true, true, len);
                }
            }

            if let Some(exp) = macro_expand::expand_macro(&raw_word, &config.macros) {
                let encoded = converter::encode_from_unicode(&exp, config.charset);
                let len = exp.chars().count();
                return (self.displayed_text.clone(), encoded, true, true, len);
            }
            if let Some(exp) = macro_expand::expand_macro(&rendered_unicode, &config.macros) {
                let encoded = converter::encode_from_unicode(&exp, config.charset);
                let len = exp.chars().count();
                return (self.displayed_text.clone(), encoded, true, true, len);
            }
        }

        let restored_to_english = config.auto_restore_english
            && config.input_method == InputMethod::Telex
            && english::should_restore_english_on_boundary(&self.buffer);

        let final_unicode = if restored_to_english {
            raw_word
        } else {
            rendered_unicode
        };

        let is_vn = !restored_to_english;
        let word_len = final_unicode.chars().count();
        let encoded = converter::encode_from_unicode(&final_unicode, config.charset);
        (self.displayed_text.clone(), encoded, false, is_vn, word_len)
    }

    fn is_syllable_char(&self, ch: char, method: InputMethod) -> bool {
        if ch.is_ascii_alphabetic() {
            return true;
        }
        match method {
            InputMethod::Telex => false,
            InputMethod::Vni => !self.buffer.is_empty() && ch.is_ascii_digit(),
            InputMethod::Viqr => {
                if self.buffer.viqr_escape_next {
                    return true;
                }
                if self.buffer.is_empty() {
                    return false;
                }
                if ch == '0' || viqr::is_viqr_modifier_char(ch) {
                    let has_vowel_or_d = self
                        .buffer
                        .chars
                        .iter()
                        .any(|c| c.is_vowel() || c.base == 'd');
                    return has_vowel_or_d;
                }
                false
            }
        }
    }

    fn process_english_mode_char(&mut self, ch: char, config: &AppConfig) -> EngineAction {
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '/' | ':' | '#' | '@') {
            if self.english_macro_buf.len() < 32 {
                self.english_macro_buf.push(ch);
            }
            return EngineAction::PassThrough;
        }

        if self.english_macro_buf.is_empty() {
            return EngineAction::PassThrough;
        }

        let candidate = self.english_macro_buf.clone();
        let cand_len = candidate.chars().count();
        self.reset();

        if config.macro_enabled && config.macro_in_english_mode {
            if let Some(exp) = macro_expand::expand_macro(&candidate, &config.macros) {
                self.stats.record_macro_expansion(exp.chars().count());
                let mut out = converter::encode_from_unicode(&exp, config.charset);
                out.push(ch);
                return EngineAction::Replace {
                    backspaces: cand_len,
                    text: out,
                };
            }
        }

        self.stats.record_word(cand_len, false);
        EngineAction::PassThrough
    }
}

fn is_macro_prefix_symbol(ch: char) -> bool {
    matches!(ch, '/' | ':' | '#' | '@')
}

fn diff_replacement(old_text: &str, new_text: &str) -> EngineAction {
    let old_chars: Vec<char> = old_text.chars().collect();
    let new_chars: Vec<char> = new_text.chars().collect();

    let mut common = 0usize;
    let max_common = old_chars.len().min(new_chars.len());
    while common < max_common && old_chars[common] == new_chars[common] {
        common += 1;
    }

    let backspaces = old_chars.len() - common;
    let suffix: String = new_chars[common..].iter().collect();
    EngineAction::Replace {
        backspaces,
        text: suffix,
    }
}
