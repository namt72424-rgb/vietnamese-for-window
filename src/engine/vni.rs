use crate::engine::english;
use crate::engine::rules::split_syllable_parts;
use crate::engine::syllable::{AppliedModifier, SyllableBuffer, ToneMark, VowelShape};
use crate::engine::telex::{apply_horn_or_breve_to_vowels, try_apply_tone, try_remove_tone};

pub fn process_vni_key(
    buf: &mut SyllableBuffer,
    ch: char,
    free_tone_marking: bool,
    auto_restore_english: bool,
) {
    buf.save_snapshot();
    buf.raw_keys.push(ch);

    if buf.escaped || buf.force_raw {
        buf.push_plain(ch);
        return;
    }

    if buf.try_undo_double_key(ch) {
        return;
    }

    let applied = match ch {
        '1' => try_apply_tone(buf, ch, '1', ToneMark::Acute, free_tone_marking),
        '2' => try_apply_tone(buf, ch, '2', ToneMark::Grave, free_tone_marking),
        '3' => try_apply_tone(buf, ch, '3', ToneMark::Hook, free_tone_marking),
        '4' => try_apply_tone(buf, ch, '4', ToneMark::Tilde, free_tone_marking),
        '5' => try_apply_tone(buf, ch, '5', ToneMark::Dot, free_tone_marking),
        '6' => try_apply_vni_circumflex(buf, ch, '6'),
        '7' => apply_horn_or_breve_to_vowels(buf, ch, '7', false, true),
        '8' => apply_horn_or_breve_to_vowels(buf, ch, '8', true, false),
        '9' => try_apply_vni_d_stroke(buf, ch, '9'),
        '0' => try_remove_tone(buf, ch),
        _ => false,
    };

    if !applied {
        buf.push_plain(ch);
    } else {
        buf.harmonize_uo_with_coda();
    }

    if auto_restore_english && !ch.is_ascii_digit() && english::should_force_raw_while_typing(buf) {
        buf.force_raw = true;
    }
}

pub fn try_apply_vni_circumflex(buf: &mut SyllableBuffer, raw_ch: char, trig_lower: char) -> bool {
    let parts = split_syllable_parts(&buf.chars);
    if parts.vowel_start >= parts.vowel_end {
        return false;
    }

    for idx in (parts.vowel_start..parts.vowel_end).rev() {
        let base = buf.chars[idx].base;
        if matches!(base, 'a' | 'e' | 'o') && buf.chars[idx].shape != VowelShape::Circumflex {
            buf.chars[idx].shape = VowelShape::Circumflex;
            buf.last_modifier = AppliedModifier::Circumflex(trig_lower, idx);
            buf.last_trigger_char = Some(raw_ch);
            buf.any_transformation = true;
            return true;
        }
    }

    false
}

pub fn try_apply_vni_d_stroke(buf: &mut SyllableBuffer, raw_ch: char, trig_lower: char) -> bool {
    if !buf.chars.is_empty() && buf.chars[0].base == 'd' && !buf.chars[0].d_stroke {
        buf.chars[0].d_stroke = true;
        buf.last_modifier = AppliedModifier::DStroke(trig_lower, 0);
        buf.last_trigger_char = Some(raw_ch);
        buf.any_transformation = true;
        return true;
    }
    false
}
