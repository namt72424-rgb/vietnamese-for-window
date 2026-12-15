use crate::engine::syllable::{ComposedChar, ToneMark, VowelShape};

pub struct SyllableParts {
    pub initial: String,
    pub vowel_start: usize,
    pub vowel_end: usize,
    pub coda: String,
    pub extra_trailing: bool,
}

pub fn split_syllable_parts(chars: &[ComposedChar]) -> SyllableParts {
    let len = chars.len();
    if len == 0 {
        return SyllableParts {
            initial: String::new(),
            vowel_start: 0,
            vowel_end: 0,
            coda: String::new(),
            extra_trailing: false,
        };
    }

    let mut idx = 0usize;
    while idx < len && !chars[idx].is_vowel() {
        idx += 1;
    }

    if idx == 1 && idx < len {
        let first = chars[0].base;
        let second = chars[1].base;
        if first == 'q' && second == 'u' && chars[1].shape == VowelShape::None {
            if len > 2 && chars[2].is_vowel() {
                idx = 2;
            }
        } else if first == 'g'
            && !chars[0].d_stroke
            && second == 'i'
            && chars[1].shape == VowelShape::None
            && len > 2
            && chars[2].is_vowel()
        {
            idx = 2;
        }
    }

    let mut initial = String::new();
    for item in &chars[0..idx] {
        if item.d_stroke && item.base == 'd' {
            initial.push('đ');
        } else {
            initial.push(item.base);
        }
    }

    let vowel_start = idx;
    while idx < len && chars[idx].is_vowel() {
        idx += 1;
    }
    let vowel_end = idx;

    let mut coda = String::new();
    let mut extra_trailing = false;
    while idx < len {
        if chars[idx].is_vowel() || chars[idx].d_stroke {
            extra_trailing = true;
        }
        coda.push(chars[idx].base);
        idx += 1;
    }

    SyllableParts {
        initial,
        vowel_start,
        vowel_end,
        coda,
        extra_trailing,
    }
}

pub fn find_tone_target_index(chars: &[ComposedChar], modern_orthography: bool) -> Option<usize> {
    let parts = split_syllable_parts(chars);
    if parts.vowel_start >= parts.vowel_end {
        return None;
    }
    let vowels = &chars[parts.vowel_start..parts.vowel_end];
    let count = vowels.len();
    if count == 1 {
        return Some(parts.vowel_start);
    }

    let mut shaped_indices = Vec::with_capacity(3);
    for (offset, v) in vowels.iter().enumerate() {
        if v.shape != VowelShape::None {
            shaped_indices.push(offset);
        }
    }

    if shaped_indices.len() >= 2 {
        for &offset in shaped_indices.iter().rev() {
            if vowels[offset].base == 'o' && vowels[offset].shape == VowelShape::Horn {
                return Some(parts.vowel_start + offset);
            }
        }
        return Some(parts.vowel_start + *shaped_indices.last().unwrap_or(&0));
    }

    if shaped_indices.len() == 1 {
        return Some(parts.vowel_start + shaped_indices[0]);
    }

    if count >= 3 {
        return Some(parts.vowel_start + 1);
    }

    let has_coda = !parts.coda.is_empty();
    if has_coda {
        return Some(parts.vowel_start + 1);
    }

    let pair = (vowels[0].base, vowels[1].base);
    if matches!(pair, ('o', 'a') | ('o', 'e') | ('u', 'y')) {
        if modern_orthography {
            return Some(parts.vowel_start + 1);
        } else {
            return Some(parts.vowel_start);
        }
    }

    Some(parts.vowel_start)
}

pub fn compose_vietnamese_char(
    base: char,
    shape: VowelShape,
    tone: ToneMark,
    uppercase: bool,
) -> char {
    let lower = match (base, shape, tone) {
        ('a', VowelShape::None, ToneMark::Flat) => 'a',
        ('a', VowelShape::None, ToneMark::Acute) => 'á',
        ('a', VowelShape::None, ToneMark::Grave) => 'à',
        ('a', VowelShape::None, ToneMark::Hook) => 'ả',
        ('a', VowelShape::None, ToneMark::Tilde) => 'ã',
        ('a', VowelShape::None, ToneMark::Dot) => 'ạ',

        ('a', VowelShape::Breve, ToneMark::Flat) => 'ă',
        ('a', VowelShape::Breve, ToneMark::Acute) => 'ắ',
        ('a', VowelShape::Breve, ToneMark::Grave) => 'ằ',
        ('a', VowelShape::Breve, ToneMark::Hook) => 'ẳ',
        ('a', VowelShape::Breve, ToneMark::Tilde) => 'ẵ',
        ('a', VowelShape::Breve, ToneMark::Dot) => 'ặ',

        ('a', VowelShape::Circumflex, ToneMark::Flat) => 'â',
        ('a', VowelShape::Circumflex, ToneMark::Acute) => 'ấ',
        ('a', VowelShape::Circumflex, ToneMark::Grave) => 'ầ',
        ('a', VowelShape::Circumflex, ToneMark::Hook) => 'ẩ',
        ('a', VowelShape::Circumflex, ToneMark::Tilde) => 'ẫ',
        ('a', VowelShape::Circumflex, ToneMark::Dot) => 'ậ',

        ('e', VowelShape::None, ToneMark::Flat) => 'e',
        ('e', VowelShape::None, ToneMark::Acute) => 'é',
        ('e', VowelShape::None, ToneMark::Grave) => 'è',
        ('e', VowelShape::None, ToneMark::Hook) => 'ẻ',
        ('e', VowelShape::None, ToneMark::Tilde) => 'ẽ',
        ('e', VowelShape::None, ToneMark::Dot) => 'ẹ',

        ('e', VowelShape::Circumflex, ToneMark::Flat) => 'ê',
        ('e', VowelShape::Circumflex, ToneMark::Acute) => 'ế',
        ('e', VowelShape::Circumflex, ToneMark::Grave) => 'ề',
        ('e', VowelShape::Circumflex, ToneMark::Hook) => 'ể',
        ('e', VowelShape::Circumflex, ToneMark::Tilde) => 'ễ',
        ('e', VowelShape::Circumflex, ToneMark::Dot) => 'ệ',

        ('i', _, ToneMark::Flat) => 'i',
        ('i', _, ToneMark::Acute) => 'í',
        ('i', _, ToneMark::Grave) => 'ì',
        ('i', _, ToneMark::Hook) => 'ỉ',
        ('i', _, ToneMark::Tilde) => 'ĩ',
        ('i', _, ToneMark::Dot) => 'ị',

        ('o', VowelShape::None, ToneMark::Flat) => 'o',
        ('o', VowelShape::None, ToneMark::Acute) => 'ó',
        ('o', VowelShape::None, ToneMark::Grave) => 'ò',
        ('o', VowelShape::None, ToneMark::Hook) => 'ỏ',
        ('o', VowelShape::None, ToneMark::Tilde) => 'õ',
        ('o', VowelShape::None, ToneMark::Dot) => 'ọ',

        ('o', VowelShape::Circumflex, ToneMark::Flat) => 'ô',
        ('o', VowelShape::Circumflex, ToneMark::Acute) => 'ố',
        ('o', VowelShape::Circumflex, ToneMark::Grave) => 'ồ',
        ('o', VowelShape::Circumflex, ToneMark::Hook) => 'ổ',
        ('o', VowelShape::Circumflex, ToneMark::Tilde) => 'ỗ',
        ('o', VowelShape::Circumflex, ToneMark::Dot) => 'ộ',

        ('o', VowelShape::Horn, ToneMark::Flat) => 'ơ',
        ('o', VowelShape::Horn, ToneMark::Acute) => 'ớ',
        ('o', VowelShape::Horn, ToneMark::Grave) => 'ờ',
        ('o', VowelShape::Horn, ToneMark::Hook) => 'ở',
        ('o', VowelShape::Horn, ToneMark::Tilde) => 'ỡ',
        ('o', VowelShape::Horn, ToneMark::Dot) => 'ợ',

        ('u', VowelShape::None, ToneMark::Flat) => 'u',
        ('u', VowelShape::None, ToneMark::Acute) => 'ú',
        ('u', VowelShape::None, ToneMark::Grave) => 'ù',
        ('u', VowelShape::None, ToneMark::Hook) => 'ủ',
        ('u', VowelShape::None, ToneMark::Tilde) => 'ũ',
        ('u', VowelShape::None, ToneMark::Dot) => 'ụ',

        ('u', VowelShape::Horn, ToneMark::Flat) => 'ư',
        ('u', VowelShape::Horn, ToneMark::Acute) => 'ứ',
        ('u', VowelShape::Horn, ToneMark::Grave) => 'ừ',
        ('u', VowelShape::Horn, ToneMark::Hook) => 'ử',
        ('u', VowelShape::Horn, ToneMark::Tilde) => 'ữ',
        ('u', VowelShape::Horn, ToneMark::Dot) => 'ự',

        ('y', _, ToneMark::Flat) => 'y',
        ('y', _, ToneMark::Acute) => 'ý',
        ('y', _, ToneMark::Grave) => 'ỳ',
        ('y', _, ToneMark::Hook) => 'ỷ',
        ('y', _, ToneMark::Tilde) => 'ỹ',
        ('y', _, ToneMark::Dot) => 'ỵ',

        (other, _, _) => other,
    };

    if uppercase {
        to_vietnamese_uppercase_char(lower)
    } else {
        lower
    }
}

pub fn decompose_vietnamese_char(ch: char) -> Option<(char, VowelShape, ToneMark, bool)> {
    let is_upper = ch.is_uppercase();
    let lower = to_vietnamese_lowercase_char(ch);
    let parsed = match lower {
        'a' => ('a', VowelShape::None, ToneMark::Flat),
        'á' => ('a', VowelShape::None, ToneMark::Acute),
        'à' => ('a', VowelShape::None, ToneMark::Grave),
        'ả' => ('a', VowelShape::None, ToneMark::Hook),
        'ã' => ('a', VowelShape::None, ToneMark::Tilde),
        'ạ' => ('a', VowelShape::None, ToneMark::Dot),
        'ă' => ('a', VowelShape::Breve, ToneMark::Flat),
        'ắ' => ('a', VowelShape::Breve, ToneMark::Acute),
        'ằ' => ('a', VowelShape::Breve, ToneMark::Grave),
        'ẳ' => ('a', VowelShape::Breve, ToneMark::Hook),
        'ẵ' => ('a', VowelShape::Breve, ToneMark::Tilde),
        'ặ' => ('a', VowelShape::Breve, ToneMark::Dot),
        'â' => ('a', VowelShape::Circumflex, ToneMark::Flat),
        'ấ' => ('a', VowelShape::Circumflex, ToneMark::Acute),
        'ầ' => ('a', VowelShape::Circumflex, ToneMark::Grave),
        'ẩ' => ('a', VowelShape::Circumflex, ToneMark::Hook),
        'ẫ' => ('a', VowelShape::Circumflex, ToneMark::Tilde),
        'ậ' => ('a', VowelShape::Circumflex, ToneMark::Dot),
        'e' => ('e', VowelShape::None, ToneMark::Flat),
        'é' => ('e', VowelShape::None, ToneMark::Acute),
        'è' => ('e', VowelShape::None, ToneMark::Grave),
        'ẻ' => ('e', VowelShape::None, ToneMark::Hook),
        'ẽ' => ('e', VowelShape::None, ToneMark::Tilde),
        'ẹ' => ('e', VowelShape::None, ToneMark::Dot),
        'ê' => ('e', VowelShape::Circumflex, ToneMark::Flat),
        'ế' => ('e', VowelShape::Circumflex, ToneMark::Acute),
        'ề' => ('e', VowelShape::Circumflex, ToneMark::Grave),
        'ể' => ('e', VowelShape::Circumflex, ToneMark::Hook),
        'ễ' => ('e', VowelShape::Circumflex, ToneMark::Tilde),
        'ệ' => ('e', VowelShape::Circumflex, ToneMark::Dot),
        'i' => ('i', VowelShape::None, ToneMark::Flat),
        'í' => ('i', VowelShape::None, ToneMark::Acute),
        'ì' => ('i', VowelShape::None, ToneMark::Grave),
        'ỉ' => ('i', VowelShape::None, ToneMark::Hook),
        'ĩ' => ('i', VowelShape::None, ToneMark::Tilde),
        'ị' => ('i', VowelShape::None, ToneMark::Dot),
        'o' => ('o', VowelShape::None, ToneMark::Flat),
        'ó' => ('o', VowelShape::None, ToneMark::Acute),
        'ò' => ('o', VowelShape::None, ToneMark::Grave),
        'ỏ' => ('o', VowelShape::None, ToneMark::Hook),
        'õ' => ('o', VowelShape::None, ToneMark::Tilde),
        'ọ' => ('o', VowelShape::None, ToneMark::Dot),
        'ô' => ('o', VowelShape::Circumflex, ToneMark::Flat),
        'ố' => ('o', VowelShape::Circumflex, ToneMark::Acute),
        'ồ' => ('o', VowelShape::Circumflex, ToneMark::Grave),
        'ổ' => ('o', VowelShape::Circumflex, ToneMark::Hook),
        'ỗ' => ('o', VowelShape::Circumflex, ToneMark::Tilde),
        'ộ' => ('o', VowelShape::Circumflex, ToneMark::Dot),
        'ơ' => ('o', VowelShape::Horn, ToneMark::Flat),
        'ớ' => ('o', VowelShape::Horn, ToneMark::Acute),
        'ờ' => ('o', VowelShape::Horn, ToneMark::Grave),
        'ở' => ('o', VowelShape::Horn, ToneMark::Hook),
        'ỡ' => ('o', VowelShape::Horn, ToneMark::Tilde),
        'ợ' => ('o', VowelShape::Horn, ToneMark::Dot),
        'u' => ('u', VowelShape::None, ToneMark::Flat),
        'ú' => ('u', VowelShape::None, ToneMark::Acute),
        'ù' => ('u', VowelShape::None, ToneMark::Grave),
        'ủ' => ('u', VowelShape::None, ToneMark::Hook),
        'ũ' => ('u', VowelShape::None, ToneMark::Tilde),
        'ụ' => ('u', VowelShape::None, ToneMark::Dot),
        'ư' => ('u', VowelShape::Horn, ToneMark::Flat),
        'ứ' => ('u', VowelShape::Horn, ToneMark::Acute),
        'ừ' => ('u', VowelShape::Horn, ToneMark::Grave),
        'ử' => ('u', VowelShape::Horn, ToneMark::Hook),
        'ữ' => ('u', VowelShape::Horn, ToneMark::Tilde),
        'ự' => ('u', VowelShape::Horn, ToneMark::Dot),
        'y' => ('y', VowelShape::None, ToneMark::Flat),
        'ý' => ('y', VowelShape::None, ToneMark::Acute),
        'ỳ' => ('y', VowelShape::None, ToneMark::Grave),
        'ỷ' => ('y', VowelShape::None, ToneMark::Hook),
        'ỹ' => ('y', VowelShape::None, ToneMark::Tilde),
        'ỵ' => ('y', VowelShape::None, ToneMark::Dot),
        _ => return None,
    };
    Some((parsed.0, parsed.1, parsed.2, is_upper))
}

pub fn to_vietnamese_uppercase_char(ch: char) -> char {
    match ch {
        'đ' => 'Đ',
        other => other.to_uppercase().next().unwrap_or(other),
    }
}

pub fn to_vietnamese_lowercase_char(ch: char) -> char {
    match ch {
        'Đ' => 'đ',
        other => other.to_lowercase().next().unwrap_or(other),
    }
}
