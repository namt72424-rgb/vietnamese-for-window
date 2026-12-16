use crate::engine::english;
use crate::engine::rules::split_syllable_parts;
use crate::engine::syllable::{
    AppliedModifier, ComposedChar, SyllableBuffer, ToneMark, VowelShape,
};

pub fn process_telex_key(
    buf: &mut SyllableBuffer,
    ch: char,
    free_tone_marking: bool,
    w_as_u_horn_shortcut: bool,
    auto_restore_english: bool,
) {
    buf.save_snapshot();
    buf.raw_keys.push(ch);

    if buf.escaped || buf.force_raw {
        buf.push_plain(ch);
        if auto_restore_english && english::should_force_raw_while_typing(buf) {
            buf.force_raw = true;
        }
        return;
    }

    if buf.try_undo_double_key(ch) {
        return;
    }

    let lower = ch.to_ascii_lowercase();
    let applied = match lower {
        'a' | 'e' | 'o' => try_apply_circumflex(buf, ch, lower),
        'd' => try_apply_d_stroke(buf, ch, free_tone_marking),
        'w' => try_apply_w(buf, ch, w_as_u_horn_shortcut),
        's' => try_apply_tone(buf, ch, 's', ToneMark::Acute, free_tone_marking),
        'f' => try_apply_tone(buf, ch, 'f', ToneMark::Grave, free_tone_marking),
        'r' => try_apply_tone(buf, ch, 'r', ToneMark::Hook, free_tone_marking),
        'x' => try_apply_tone(buf, ch, 'x', ToneMark::Tilde, free_tone_marking),
        'j' => try_apply_tone(buf, ch, 'j', ToneMark::Dot, free_tone_marking),
        'z' => try_remove_tone(buf, ch),
        _ => false,
    };

    if !applied {
        buf.push_plain(ch);
    }

    if auto_restore_english && english::should_force_raw_while_typing(buf) {
        buf.force_raw = true;
    }
}

fn try_apply_circumflex(buf: &mut SyllableBuffer, raw_ch: char, target_base: char) -> bool {
    if buf.chars.is_empty() {
        return false;
    }

    let last_idx = buf.chars.len() - 1;
    if buf.chars[last_idx].base == target_base && buf.chars[last_idx].shape == VowelShape::None {
        buf.chars[last_idx].shape = VowelShape::Circumflex;
        buf.last_modifier = AppliedModifier::Circumflex(target_base, last_idx);
        buf.last_trigger_char = Some(raw_ch);
        buf.any_transformation = true;
        return true;
    }

    let parts = split_syllable_parts(&buf.chars);
    if parts.coda.is_empty() && parts.vowel_start < parts.vowel_end {
        for idx in (parts.vowel_start..parts.vowel_end).rev() {
            if buf.chars[idx].base == target_base && buf.chars[idx].shape == VowelShape::None {
                buf.chars[idx].shape = VowelShape::Circumflex;
                buf.last_modifier = AppliedModifier::Circumflex(target_base, idx);
                buf.last_trigger_char = Some(raw_ch);
                buf.any_transformation = true;
                return true;
            }
        }
    }

    false
}

fn try_apply_d_stroke(buf: &mut SyllableBuffer, raw_ch: char, free_marking: bool) -> bool {
    if buf.chars.is_empty() {
        return false;
    }

    let last_idx = buf.chars.len() - 1;
    if last_idx == 0 && buf.chars[0].base == 'd' && !buf.chars[0].d_stroke {
        buf.chars[0].d_stroke = true;
        buf.last_modifier = AppliedModifier::DStroke('d', 0);
        buf.last_trigger_char = Some(raw_ch);
        buf.any_transformation = true;
        return true;
    }

    if free_marking
        && buf.chars[0].base == 'd'
        && !buf.chars[0].d_stroke
        && buf.has_vietnamese_marks()
    {
        buf.chars[0].d_stroke = true;
        buf.last_modifier = AppliedModifier::DStroke('d', 0);
        buf.last_trigger_char = Some(raw_ch);
        buf.any_transformation = true;
        return true;
    }

    false
}

pub fn apply_horn_or_breve_to_vowels(
    buf: &mut SyllableBuffer,
    raw_ch: char,
    trig_lower: char,
    allow_breve: bool,
    allow_horn: bool,
) -> bool {
    let parts = split_syllable_parts(&buf.chars);
    if parts.vowel_start >= parts.vowel_end {
        return false;
    }

    let v_start = parts.vowel_start;
    let v_end = parts.vowel_end;
    let v_len = v_end - v_start;

    if allow_horn && v_len >= 2 {
        for i in v_start..(v_end - 1) {
            if buf.chars[i].base == 'u' && buf.chars[i + 1].base == 'o' {
                let prev_u = buf.chars[i].shape;
                let prev_o = buf.chars[i + 1].shape;
                if v_len == 2
                    && parts.coda.is_empty()
                    && prev_u == VowelShape::None
                    && prev_o == VowelShape::None
                {
                    buf.chars[i + 1].shape = VowelShape::Horn;
                    buf.last_modifier = AppliedModifier::HornSingle(trig_lower, i + 1, prev_o);
                    buf.last_trigger_char = Some(raw_ch);
                    buf.any_transformation = true;
                    return true;
                }
                if prev_u != VowelShape::Horn || prev_o != VowelShape::Horn {
                    buf.chars[i].shape = VowelShape::Horn;
                    buf.chars[i + 1].shape = VowelShape::Horn;
                    buf.last_modifier =
                        AppliedModifier::HornPair(trig_lower, i, i + 1, prev_u, prev_o);
                    buf.last_trigger_char = Some(raw_ch);
                    buf.any_transformation = true;
                    return true;
                }
            }
        }

        if v_len == 2 {
            let b0 = buf.chars[v_start].base;
            let b1 = buf.chars[v_start + 1].base;

            if b0 == 'u' && b1 == 'u' {
                let prev = buf.chars[v_start].shape;
                if prev != VowelShape::Horn {
                    buf.chars[v_start].shape = VowelShape::Horn;
                    buf.last_modifier = AppliedModifier::HornSingle(trig_lower, v_start, prev);
                    buf.last_trigger_char = Some(raw_ch);
                    buf.any_transformation = true;
                    return true;
                }
            }

            if b0 == 'u' && b1 == 'a' && parts.coda.is_empty() {
                let prev = buf.chars[v_start].shape;
                if prev != VowelShape::Horn {
                    buf.chars[v_start].shape = VowelShape::Horn;
                    buf.last_modifier = AppliedModifier::HornSingle(trig_lower, v_start, prev);
                    buf.last_trigger_char = Some(raw_ch);
                    buf.any_transformation = true;
                    return true;
                }
            }

            if allow_breve && b0 == 'o' && b1 == 'a' {
                let prev = buf.chars[v_start + 1].shape;
                if prev != VowelShape::Breve {
                    buf.chars[v_start + 1].shape = VowelShape::Breve;
                    buf.last_modifier = AppliedModifier::Breve(trig_lower, v_start + 1);
                    buf.last_trigger_char = Some(raw_ch);
                    buf.any_transformation = true;
                    return true;
                }
            }
        }
    }

    for idx in (v_start..v_end).rev() {
        let base = buf.chars[idx].base;
        let prev = buf.chars[idx].shape;
        if allow_breve && base == 'a' {
            if prev != VowelShape::Breve {
                buf.chars[idx].shape = VowelShape::Breve;
                buf.last_modifier = AppliedModifier::Breve(trig_lower, idx);
                buf.last_trigger_char = Some(raw_ch);
                buf.any_transformation = true;
                return true;
            }
        } else if allow_horn && (base == 'o' || base == 'u') && prev != VowelShape::Horn {
            buf.chars[idx].shape = VowelShape::Horn;
            buf.last_modifier = AppliedModifier::HornSingle(trig_lower, idx, prev);
            buf.last_trigger_char = Some(raw_ch);
            buf.any_transformation = true;
            return true;
        }
    }

    false
}

fn try_apply_w(buf: &mut SyllableBuffer, raw_ch: char, w_as_u_horn_shortcut: bool) -> bool {
    if apply_horn_or_breve_to_vowels(buf, raw_ch, 'w', true, true) {
        buf.harmonize_uo_with_coda();
        return true;
    }

    if w_as_u_horn_shortcut {
        let parts = split_syllable_parts(&buf.chars);
        let no_vowels_yet = parts.vowel_start >= parts.vowel_end;
        if no_vowels_yet && english::is_valid_initial_consonant(&parts.initial) {
            let idx = buf.chars.len();
            buf.chars.push(ComposedChar {
                base: 'u',
                uppercase: raw_ch.is_uppercase(),
                shape: VowelShape::Horn,
                d_stroke: false,
            });
            buf.last_modifier = AppliedModifier::StandaloneU('w', idx);
            buf.last_trigger_char = Some(raw_ch);
            buf.any_transformation = true;
            return true;
        }
    }

    false
}

pub fn try_apply_tone(
    buf: &mut SyllableBuffer,
    raw_ch: char,
    trig_lower: char,
    new_tone: ToneMark,
    free_tone_marking: bool,
) -> bool {
    let parts = split_syllable_parts(&buf.chars);
    if parts.vowel_start >= parts.vowel_end {
        return false;
    }
    if !free_tone_marking && !parts.coda.is_empty() {
        return false;
    }
    if buf.tone == new_tone {
        return false;
    }

    let prev = buf.tone;
    buf.tone = new_tone;
    buf.last_modifier = AppliedModifier::Tone(trig_lower, prev);
    buf.last_trigger_char = Some(raw_ch);
    buf.any_transformation = true;
    true
}

pub fn try_remove_tone(buf: &mut SyllableBuffer, raw_ch: char) -> bool {
    let trig = raw_ch.to_ascii_lowercase();
    if buf.tone != ToneMark::Flat {
        let prev = buf.tone;
        buf.tone = ToneMark::Flat;
        buf.last_modifier = AppliedModifier::ToneRemoved(trig, prev);
        buf.last_trigger_char = Some(raw_ch);
        buf.any_transformation = true;
        return true;
    }
    false
}
