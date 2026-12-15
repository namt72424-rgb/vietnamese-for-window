use crate::engine::syllable::{SyllableBuffer, ToneMark};
use crate::engine::telex::{apply_horn_or_breve_to_vowels, try_apply_tone, try_remove_tone};
use crate::engine::vni::{try_apply_vni_circumflex, try_apply_vni_d_stroke};

pub fn is_viqr_modifier_char(ch: char) -> bool {
    matches!(
        ch,
        '^' | '(' | '+' | '*' | '\'' | '`' | '?' | '~' | '.' | '-' | '\\'
    )
}

pub fn process_viqr_key(buf: &mut SyllableBuffer, ch: char, free_tone_marking: bool) {
    buf.save_snapshot();
    buf.raw_keys.push(ch);

    if buf.viqr_escape_next {
        buf.viqr_escape_next = false;
        buf.push_plain(ch);
        return;
    }

    if ch == '\\' {
        buf.viqr_escape_next = true;
        buf.any_transformation = true;
        return;
    }

    if buf.escaped || buf.force_raw {
        buf.push_plain(ch);
        return;
    }

    if buf.try_undo_double_key(ch) {
        return;
    }

    let lower = ch.to_ascii_lowercase();
    let applied = match lower {
        '^' => try_apply_vni_circumflex(buf, ch, '^'),
        '(' => apply_horn_or_breve_to_vowels(buf, ch, '(', true, false),
        '+' | '*' => apply_horn_or_breve_to_vowels(buf, ch, lower, false, true),
        '\'' => try_apply_tone(buf, ch, '\'', ToneMark::Acute, free_tone_marking),
        '`' => try_apply_tone(buf, ch, '`', ToneMark::Grave, free_tone_marking),
        '?' => try_apply_tone(buf, ch, '?', ToneMark::Hook, free_tone_marking),
        '~' => try_apply_tone(buf, ch, '~', ToneMark::Tilde, free_tone_marking),
        '.' => try_apply_tone(buf, ch, '.', ToneMark::Dot, free_tone_marking),
        '0' => try_remove_tone(buf, ch),
        'd' if buf.chars.len() == 1 && buf.chars[0].base == 'd' && !buf.chars[0].d_stroke => {
            try_apply_vni_d_stroke(buf, ch, 'd')
        }
        '-' if !buf.chars.is_empty() && buf.chars[0].base == 'd' && !buf.chars[0].d_stroke => {
            try_apply_vni_d_stroke(buf, ch, '-')
        }
        _ => false,
    };

    if !applied {
        buf.push_plain(ch);
    } else {
        buf.harmonize_uo_with_coda();
    }
}
