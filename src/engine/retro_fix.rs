use crate::config::{AppConfig, InputMethod, OutputCharset};
use crate::engine::rules::{to_vietnamese_lowercase_char, to_vietnamese_uppercase_char};
use crate::engine::{EngineAction, InputEngine};

pub fn retro_fix_vietnamese(
    raw_text: &str,
    method: InputMethod,
    modern_orthography: bool,
) -> String {
    if raw_text.is_empty() {
        return String::new();
    }

    let cfg = AppConfig {
        vietnamese_enabled: true,
        input_method: method,
        charset: OutputCharset::Unicode,
        modern_orthography,
        free_tone_marking: true,
        auto_restore_english: true,
        w_as_u_horn_shortcut: true,
        macro_enabled: false,
        ..AppConfig::default()
    };

    let mut out = String::with_capacity(raw_text.len() + 16);
    let mut engine = InputEngine::new();
    let chars: Vec<char> = raw_text.chars().collect();
    let mut idx = 0usize;

    while idx < chars.len() {
        let ch = chars[idx];
        if is_word_token_char(ch, method) {
            let start = idx;
            let mut contains_non_ascii_alpha = false;
            while idx < chars.len() && is_word_token_char(chars[idx], method) {
                if (chars[idx] as u32) >= 0x80 && chars[idx].is_alphabetic() {
                    contains_non_ascii_alpha = true;
                }
                idx += 1;
            }

            if contains_non_ascii_alpha {
                for &c in &chars[start..idx] {
                    out.push(c);
                }
            } else {
                let token: String = chars[start..idx].iter().collect();
                out.push_str(&replay_single_token(&mut engine, &token, &cfg));
            }
        } else {
            out.push(ch);
            idx += 1;
        }
    }

    out
}

fn is_word_token_char(ch: char, method: InputMethod) -> bool {
    if ch.is_alphabetic() {
        return true;
    }
    match method {
        InputMethod::Telex => false,
        InputMethod::Vni => ch.is_ascii_digit(),
        InputMethod::Viqr => {
            matches!(
                ch,
                '^' | '(' | '+' | '*' | '\'' | '`' | '?' | '~' | '.' | '-' | '\\' | '0'
            )
        }
    }
}

fn replay_single_token(engine: &mut InputEngine, token: &str, cfg: &AppConfig) -> String {
    engine.reset();
    let mut screen = String::with_capacity(token.len() + 8);
    for ch in token.chars() {
        match engine.process_char(ch, cfg) {
            EngineAction::PassThrough => screen.push(ch),
            EngineAction::Replace { backspaces, text } => {
                for _ in 0..backspaces {
                    screen.pop();
                }
                screen.push_str(&text);
            }
        }
    }
    if let Some((backspaces, text)) = engine.process_control_boundary(cfg) {
        for _ in 0..backspaces {
            screen.pop();
        }
        screen.push_str(&text);
    }
    engine.reset();
    screen
}

pub fn fix_inverted_capslock(input: &str) -> String {
    if input.is_empty() {
        return String::new();
    }

    let mut has_inverted_word = false;
    let mut alpha_total = 0usize;
    let mut upper_total = 0usize;

    for word in input.split_whitespace() {
        let alphas: Vec<char> = word.chars().filter(|c| c.is_alphabetic()).collect();
        for &c in &alphas {
            alpha_total += 1;
            if c.is_uppercase() {
                upper_total += 1;
            }
        }
        if alphas.len() >= 2
            && alphas[0].is_lowercase()
            && alphas[1..].iter().all(|c| c.is_uppercase())
        {
            has_inverted_word = true;
        }
    }

    if alpha_total == 0 {
        return input.to_string();
    }

    let all_caps = upper_total == alpha_total;
    if has_inverted_word || (all_caps && input.chars().any(char::is_whitespace)) {
        return to_sentence_case(input);
    }

    if all_caps {
        return input.chars().map(to_vietnamese_lowercase_char).collect();
    }

    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch.is_uppercase() {
            out.push(to_vietnamese_lowercase_char(ch));
        } else if ch.is_lowercase() {
            out.push(to_vietnamese_uppercase_char(ch));
        } else {
            out.push(ch);
        }
    }
    out
}

fn to_sentence_case(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut cap_next = true;

    for ch in input.chars() {
        if matches!(ch, '.' | '!' | '?' | '\n' | '\r') {
            out.push(ch);
            cap_next = true;
        } else if ch.is_alphabetic() {
            if cap_next {
                out.push(to_vietnamese_uppercase_char(ch));
                cap_next = false;
            } else {
                out.push(to_vietnamese_lowercase_char(ch));
            }
        } else {
            out.push(ch);
        }
    }

    out
}
