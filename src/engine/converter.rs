use crate::config::OutputCharset;
use crate::engine::rules::{
    compose_vietnamese_char, decompose_vietnamese_char, to_vietnamese_lowercase_char,
    to_vietnamese_uppercase_char,
};
use crate::engine::syllable::{ToneMark, VowelShape};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextEncoding {
    Auto,
    Unicode,
    UnicodeCompound,
    VniWindows,
    Tcvn3,
    Viqr,
    StripAccents,
}

impl TextEncoding {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Tự nhận diện",
            Self::Unicode => "Unicode",
            Self::UnicodeCompound => "Unicode Tổ hợp",
            Self::VniWindows => "VNI Windows",
            Self::Tcvn3 => "TCVN3 (ABC)",
            Self::Viqr => "VIQR",
            Self::StripAccents => "Bỏ dấu Tiếng Việt",
        }
    }

    pub fn next_source(self) -> Self {
        match self {
            Self::Auto => Self::Unicode,
            Self::Unicode => Self::UnicodeCompound,
            Self::UnicodeCompound => Self::VniWindows,
            Self::VniWindows => Self::Tcvn3,
            Self::Tcvn3 => Self::Viqr,
            Self::Viqr | Self::StripAccents => Self::Auto,
        }
    }

    pub fn next_target(self) -> Self {
        match self {
            Self::Unicode => Self::Tcvn3,
            Self::Tcvn3 => Self::VniWindows,
            Self::VniWindows => Self::UnicodeCompound,
            Self::UnicodeCompound => Self::Viqr,
            Self::Viqr => Self::StripAccents,
            Self::StripAccents | Self::Auto => Self::Unicode,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseTransform {
    Unchanged,
    Upper,
    Lower,
    TitleCase,
}

impl CaseTransform {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unchanged => "Giữ nguyên HOA/thường",
            Self::Upper => "CHỮ IN HOA",
            Self::Lower => "chữ thường",
            Self::TitleCase => "Viết Hoa Đầu Từ",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Unchanged => Self::Upper,
            Self::Upper => Self::Lower,
            Self::Lower => Self::TitleCase,
            Self::TitleCase => Self::Unchanged,
        }
    }
}

const TCVN3_TABLE: &[(char, char)] = &[
    ('Ă', '\u{00A1}'),
    ('Â', '\u{00A2}'),
    ('Ê', '\u{00A3}'),
    ('Ô', '\u{00A4}'),
    ('Ơ', '\u{00A5}'),
    ('Ư', '\u{00A6}'),
    ('Đ', '\u{00A7}'),
    ('ă', '\u{00A8}'),
    ('â', '\u{00A9}'),
    ('ê', '\u{00AA}'),
    ('ô', '\u{00AB}'),
    ('ơ', '\u{00AC}'),
    ('ư', '\u{00AD}'),
    ('đ', '\u{00AE}'),
    ('à', '\u{00B5}'),
    ('ả', '\u{00B6}'),
    ('ã', '\u{00B7}'),
    ('á', '\u{00B8}'),
    ('ạ', '\u{00B9}'),
    ('ằ', '\u{00BB}'),
    ('ẳ', '\u{00BC}'),
    ('ẵ', '\u{00BD}'),
    ('ắ', '\u{00BE}'),
    ('ặ', '\u{00C6}'),
    ('ầ', '\u{00C7}'),
    ('ẩ', '\u{00C8}'),
    ('ẫ', '\u{00C9}'),
    ('ấ', '\u{00CA}'),
    ('ậ', '\u{00CB}'),
    ('è', '\u{00CC}'),
    ('ẻ', '\u{00CE}'),
    ('ẽ', '\u{00CF}'),
    ('é', '\u{00D0}'),
    ('ẹ', '\u{00D1}'),
    ('ề', '\u{00D2}'),
    ('ể', '\u{00D3}'),
    ('ễ', '\u{00D4}'),
    ('ế', '\u{00D5}'),
    ('ệ', '\u{00D6}'),
    ('ì', '\u{00D7}'),
    ('ỉ', '\u{00D8}'),
    ('ĩ', '\u{00DC}'),
    ('í', '\u{00DD}'),
    ('ị', '\u{00DE}'),
    ('ò', '\u{00DF}'),
    ('ỏ', '\u{00E1}'),
    ('õ', '\u{00E2}'),
    ('ó', '\u{00E3}'),
    ('ọ', '\u{00E4}'),
    ('ồ', '\u{00E5}'),
    ('ổ', '\u{00E6}'),
    ('ỗ', '\u{00E7}'),
    ('ố', '\u{00E8}'),
    ('ộ', '\u{00E9}'),
    ('ờ', '\u{00EA}'),
    ('ở', '\u{00EB}'),
    ('ỡ', '\u{00EC}'),
    ('ớ', '\u{00ED}'),
    ('ợ', '\u{00EE}'),
    ('ù', '\u{00EF}'),
    ('ủ', '\u{00F1}'),
    ('ũ', '\u{00F2}'),
    ('ú', '\u{00F3}'),
    ('ụ', '\u{00F4}'),
    ('ừ', '\u{00F5}'),
    ('ử', '\u{00F6}'),
    ('ữ', '\u{00F7}'),
    ('ứ', '\u{00F8}'),
    ('ự', '\u{00F9}'),
    ('ỳ', '\u{00FA}'),
    ('ỷ', '\u{00FB}'),
    ('ỹ', '\u{00FC}'),
    ('ý', '\u{00FD}'),
    ('ỵ', '\u{00FE}'),
];

const VNI_TABLE: &[(char, &str)] = &[
    ('đ', "\u{00F1}"),
    ('Đ', "\u{00D1}"),
    ('á', "a\u{00F9}"),
    ('à', "a\u{00F8}"),
    ('ả', "a\u{00FB}"),
    ('ã', "a\u{00F5}"),
    ('ạ', "a\u{00EF}"),
    ('Á', "A\u{00D9}"),
    ('À', "A\u{00D8}"),
    ('Ả', "A\u{00DB}"),
    ('Ã', "A\u{00D5}"),
    ('Ạ', "A\u{00CF}"),
    ('ă', "a\u{00EA}"),
    ('ắ', "a\u{00E9}"),
    ('ằ', "a\u{00E8}"),
    ('ẳ', "a\u{00FA}"),
    ('ẵ', "a\u{00FC}"),
    ('ặ', "a\u{00EB}"),
    ('Ă', "A\u{00CA}"),
    ('Ắ', "A\u{00C9}"),
    ('Ằ', "A\u{00C8}"),
    ('Ẳ', "A\u{00DA}"),
    ('Ẵ', "A\u{00DC}"),
    ('Ặ', "A\u{00CB}"),
    ('â', "a\u{00E2}"),
    ('ấ', "a\u{00E1}"),
    ('ầ', "a\u{00E0}"),
    ('ẩ', "a\u{00E5}"),
    ('ẫ', "a\u{00E3}"),
    ('ậ', "a\u{00E4}"),
    ('Â', "A\u{00C2}"),
    ('Ấ', "A\u{00C1}"),
    ('Ầ', "A\u{00C0}"),
    ('Ẩ', "A\u{00C5}"),
    ('Ẫ', "A\u{00C3}"),
    ('Ậ', "A\u{00C4}"),
    ('é', "e\u{00F9}"),
    ('è', "e\u{00F8}"),
    ('ẻ', "e\u{00FB}"),
    ('ẽ', "e\u{00F5}"),
    ('ẹ', "e\u{00EF}"),
    ('É', "E\u{00D9}"),
    ('È', "E\u{00D8}"),
    ('Ẻ', "E\u{00DB}"),
    ('Ẽ', "E\u{00D5}"),
    ('Ẹ', "E\u{00CF}"),
    ('ê', "e\u{00E2}"),
    ('ế', "e\u{00E1}"),
    ('ề', "e\u{00E0}"),
    ('ể', "e\u{00E5}"),
    ('ễ', "e\u{00E3}"),
    ('ệ', "e\u{00E4}"),
    ('Ê', "E\u{00C2}"),
    ('Ế', "E\u{00C1}"),
    ('Ề', "E\u{00C0}"),
    ('Ể', "E\u{00C5}"),
    ('Ễ', "E\u{00C3}"),
    ('Ệ', "E\u{00C4}"),
    ('í', "\u{00ED}"),
    ('ì', "\u{00EC}"),
    ('ỉ', "\u{00E6}"),
    ('ĩ', "\u{00F3}"),
    ('ị', "\u{00F2}"),
    ('Í', "\u{00CD}"),
    ('Ì', "\u{00CC}"),
    ('Ỉ', "\u{00C6}"),
    ('Ĩ', "\u{00D3}"),
    ('Ị', "\u{00D2}"),
    ('ó', "o\u{00F9}"),
    ('ò', "o\u{00F8}"),
    ('ỏ', "o\u{00FB}"),
    ('õ', "o\u{00F5}"),
    ('ọ', "o\u{00EF}"),
    ('Ó', "O\u{00D9}"),
    ('Ò', "O\u{00D8}"),
    ('Ỏ', "O\u{00DB}"),
    ('Õ', "O\u{00D5}"),
    ('Ọ', "O\u{00CF}"),
    ('ô', "o\u{00E2}"),
    ('ố', "o\u{00E1}"),
    ('ồ', "o\u{00E0}"),
    ('ổ', "o\u{00E5}"),
    ('ỗ', "o\u{00E3}"),
    ('ộ', "o\u{00E4}"),
    ('Ô', "O\u{00C2}"),
    ('Ố', "O\u{00C1}"),
    ('Ồ', "O\u{00C0}"),
    ('Ổ', "O\u{00C5}"),
    ('Ỗ', "O\u{00C3}"),
    ('Ộ', "O\u{00C4}"),
    ('ơ', "\u{00F4}"),
    ('ớ', "\u{00F4}\u{00F9}"),
    ('ờ', "\u{00F4}\u{00F8}"),
    ('ở', "\u{00F4}\u{00FB}"),
    ('ỡ', "\u{00F4}\u{00F5}"),
    ('ợ', "\u{00F4}\u{00EF}"),
    ('Ơ', "\u{00D4}"),
    ('Ớ', "\u{00D4}\u{00D9}"),
    ('Ờ', "\u{00D4}\u{00D8}"),
    ('Ở', "\u{00D4}\u{00DB}"),
    ('Ỡ', "\u{00D4}\u{00D5}"),
    ('Ợ', "\u{00D4}\u{00CF}"),
    ('ú', "u\u{00F9}"),
    ('ù', "u\u{00F8}"),
    ('ủ', "u\u{00FB}"),
    ('ũ', "u\u{00F5}"),
    ('ụ', "u\u{00EF}"),
    ('Ú', "U\u{00D9}"),
    ('Ù', "U\u{00D8}"),
    ('Ủ', "U\u{00DB}"),
    ('Ũ', "U\u{00D5}"),
    ('Ụ', "U\u{00CF}"),
    ('ư', "\u{00F6}"),
    ('ứ', "\u{00F6}\u{00F9}"),
    ('ừ', "\u{00F6}\u{00F8}"),
    ('ử', "\u{00F6}\u{00FB}"),
    ('ữ', "\u{00F6}\u{00F5}"),
    ('ự', "\u{00F6}\u{00EF}"),
    ('Ư', "\u{00D6}"),
    ('Ứ', "\u{00D6}\u{00D9}"),
    ('Ừ', "\u{00D6}\u{00D8}"),
    ('Ử', "\u{00D6}\u{00DB}"),
    ('Ữ', "\u{00D6}\u{00D5}"),
    ('Ự', "\u{00D6}\u{00CF}"),
    ('ý', "y\u{00F9}"),
    ('ỳ', "y\u{00F8}"),
    ('ỷ', "y\u{00FB}"),
    ('ỹ', "y\u{00F5}"),
    ('ỵ', "\u{00EE}"),
    ('Ý', "Y\u{00D9}"),
    ('Ỳ', "Y\u{00D8}"),
    ('Ỷ', "Y\u{00DB}"),
    ('Ỹ', "Y\u{00D5}"),
    ('Ỵ', "\u{00CE}"),
];

pub fn encode_from_unicode(input: &str, charset: OutputCharset) -> String {
    match charset {
        OutputCharset::Unicode => input.to_string(),
        OutputCharset::UnicodeCompound => unicode_to_compound(input),
        OutputCharset::VniWindows => unicode_to_vni(input),
        OutputCharset::Tcvn3 => unicode_to_tcvn3(input),
    }
}

pub fn convert_text(
    input: &str,
    source: TextEncoding,
    target: TextEncoding,
    case_mode: CaseTransform,
) -> String {
    let actual_source = if source == TextEncoding::Auto {
        auto_detect_encoding(input)
    } else {
        source
    };

    let unicode = match actual_source {
        TextEncoding::Unicode | TextEncoding::Auto | TextEncoding::StripAccents => {
            input.to_string()
        }
        TextEncoding::UnicodeCompound => compound_to_unicode(input),
        TextEncoding::VniWindows => vni_to_unicode(input),
        TextEncoding::Tcvn3 => tcvn3_to_unicode(input),
        TextEncoding::Viqr => viqr_to_unicode(input),
    };

    let cased = transform_case(&unicode, case_mode);

    match target {
        TextEncoding::Unicode | TextEncoding::Auto => cased,
        TextEncoding::UnicodeCompound => unicode_to_compound(&cased),
        TextEncoding::VniWindows => unicode_to_vni(&cased),
        TextEncoding::Tcvn3 => unicode_to_tcvn3(&cased),
        TextEncoding::Viqr => unicode_to_viqr(&cased),
        TextEncoding::StripAccents => remove_vietnamese_accents(&cased),
    }
}

pub fn auto_detect_encoding(text: &str) -> TextEncoding {
    let mut has_combining_tone = false;
    let mut vni_score = 0usize;
    let mut tcvn_score = 0usize;
    let mut unicode_vn_score = 0usize;

    let chars: Vec<char> = text.chars().collect();
    for (idx, &ch) in chars.iter().enumerate() {
        if matches!(
            ch,
            '\u{0300}' | '\u{0301}' | '\u{0309}' | '\u{0303}' | '\u{0323}'
        ) {
            has_combining_tone = true;
        }
        if ch as u32 >= 0x0102 && decompose_vietnamese_char(ch).is_some() {
            unicode_vn_score += 2;
        }
        if matches!(ch, 'đ' | 'Đ') {
            unicode_vn_score += 2;
        }
        if idx + 1 < chars.len() {
            let pair: String = [ch, chars[idx + 1]].iter().collect();
            if VNI_TABLE.iter().any(|(_, v)| v.len() > 1 && *v == pair) {
                vni_score += 3;
            }
        }
        if matches!(
            ch,
            '\u{00A8}'..='\u{00AE}' | '\u{00B5}'..='\u{00BE}' | '\u{00C6}'..='\u{00CB}'
        ) {
            tcvn_score += 2;
        }
    }

    if has_combining_tone {
        return TextEncoding::UnicodeCompound;
    }
    if vni_score > unicode_vn_score && vni_score >= tcvn_score && vni_score >= 3 {
        return TextEncoding::VniWindows;
    }
    if tcvn_score > unicode_vn_score && tcvn_score >= 2 {
        return TextEncoding::Tcvn3;
    }
    TextEncoding::Unicode
}

pub fn unicode_to_compound(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for ch in input.chars() {
        if let Some((base, shape, tone, upper)) = decompose_vietnamese_char(ch) {
            let unaccented = compose_vietnamese_char(base, shape, ToneMark::Flat, upper);
            out.push(unaccented);
            match tone {
                ToneMark::Flat => {}
                ToneMark::Acute => out.push('\u{0301}'),
                ToneMark::Grave => out.push('\u{0300}'),
                ToneMark::Hook => out.push('\u{0309}'),
                ToneMark::Tilde => out.push('\u{0303}'),
                ToneMark::Dot => out.push('\u{0323}'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn compound_to_unicode(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if i + 1 < chars.len() {
            let maybe_tone = match chars[i + 1] {
                '\u{0301}' => Some(ToneMark::Acute),
                '\u{0300}' => Some(ToneMark::Grave),
                '\u{0309}' => Some(ToneMark::Hook),
                '\u{0303}' => Some(ToneMark::Tilde),
                '\u{0323}' => Some(ToneMark::Dot),
                _ => None,
            };
            if let Some(tone) = maybe_tone {
                if let Some((base, shape, _, upper)) = decompose_vietnamese_char(ch) {
                    out.push(compose_vietnamese_char(base, shape, tone, upper));
                    i += 2;
                    continue;
                }
            }
        }
        out.push(ch);
        i += 1;
    }
    out
}

pub fn unicode_to_vni(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for ch in input.chars() {
        if let Some((_, encoded)) = VNI_TABLE.iter().find(|(u, _)| *u == ch) {
            out.push_str(encoded);
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn vni_to_unicode(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    while i < chars.len() {
        if i + 1 < chars.len() {
            let mut two_buf = [0u8; 16];
            let mut len = 0usize;
            len += chars[i].encode_utf8(&mut two_buf[len..]).len();
            len += chars[i + 1].encode_utf8(&mut two_buf[len..]).len();
            if let Ok(two_str) = std::str::from_utf8(&two_buf[..len]) {
                if let Some((u, _)) = VNI_TABLE.iter().find(|(_, v)| *v == two_str) {
                    out.push(*u);
                    i += 2;
                    continue;
                }
                let mixed_upper = normalize_vni_mixed_case(chars[i], chars[i + 1]);
                if let Some(u) = mixed_upper {
                    out.push(u);
                    i += 2;
                    continue;
                }
            }
        }

        let mut one_buf = [0u8; 8];
        let one_str = chars[i].encode_utf8(&mut one_buf);
        if let Some((u, _)) = VNI_TABLE.iter().find(|(_, v)| *v == one_str) {
            out.push(*u);
        } else {
            out.push(chars[i]);
        }
        i += 1;
    }
    out
}

fn normalize_vni_mixed_case(first: char, second: char) -> Option<char> {
    if first.is_uppercase() || first == '\u{00D4}' || first == '\u{00D6}' {
        let up_second = second.to_uppercase().next().unwrap_or(second);
        let pair: String = [first, up_second].iter().collect();
        if let Some((u, _)) = VNI_TABLE.iter().find(|(_, v)| *v == pair) {
            return Some(*u);
        }
    }
    None
}

pub fn unicode_to_tcvn3(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if let Some((_, tcvn)) = TCVN3_TABLE.iter().find(|(u, _)| *u == ch) {
            out.push(*tcvn);
        } else if ch.is_uppercase() {
            let lower = to_vietnamese_lowercase_char(ch);
            if let Some((_, tcvn)) = TCVN3_TABLE.iter().find(|(u, _)| *u == lower) {
                out.push(*tcvn);
            } else {
                out.push(ch);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn tcvn3_to_unicode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if let Some((u, _)) = TCVN3_TABLE.iter().find(|(_, t)| *t == ch) {
            out.push(*u);
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn unicode_to_viqr(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for ch in input.chars() {
        match ch {
            'đ' => out.push_str("dd"),
            'Đ' => out.push_str("DD"),
            _ => {
                if let Some((base, shape, tone, upper)) = decompose_vietnamese_char(ch) {
                    let b = if upper {
                        base.to_ascii_uppercase()
                    } else {
                        base
                    };
                    out.push(b);
                    match shape {
                        VowelShape::None => {}
                        VowelShape::Circumflex => out.push('^'),
                        VowelShape::Breve => out.push('('),
                        VowelShape::Horn => out.push('+'),
                    }
                    match tone {
                        ToneMark::Flat => {}
                        ToneMark::Acute => out.push('\''),
                        ToneMark::Grave => out.push('`'),
                        ToneMark::Hook => out.push('?'),
                        ToneMark::Tilde => out.push('~'),
                        ToneMark::Dot => out.push('.'),
                    }
                } else {
                    out.push(ch);
                }
            }
        }
    }
    out
}

pub fn viqr_to_unicode(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\\' && i + 1 < chars.len() {
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if (ch == 'd' || ch == 'D')
            && i + 1 < chars.len()
            && matches!(chars[i + 1], 'd' | 'D' | '-')
        {
            out.push(if ch == 'D' { 'Đ' } else { 'đ' });
            i += 2;
            continue;
        }

        let lower = ch.to_ascii_lowercase();
        if matches!(lower, 'a' | 'e' | 'i' | 'o' | 'u' | 'y') {
            let upper = ch.is_uppercase();
            let mut shape = VowelShape::None;
            let mut tone = ToneMark::Flat;
            let mut consumed = 1usize;

            if i + consumed < chars.len() {
                let maybe_shape = match (lower, chars[i + consumed]) {
                    ('a' | 'e' | 'o', '^') => Some(VowelShape::Circumflex),
                    ('a', '(') => Some(VowelShape::Breve),
                    ('o' | 'u', '+' | '*') => Some(VowelShape::Horn),
                    _ => None,
                };
                if let Some(s) = maybe_shape {
                    shape = s;
                    consumed += 1;
                }
            }

            if i + consumed < chars.len() {
                let maybe_tone = match chars[i + consumed] {
                    '\'' => Some(ToneMark::Acute),
                    '`' => Some(ToneMark::Grave),
                    '?' => Some(ToneMark::Hook),
                    '~' => Some(ToneMark::Tilde),
                    '.' => {
                        let followed_by_space_or_end = i + consumed + 1 >= chars.len()
                            || chars[i + consumed + 1].is_whitespace();
                        if followed_by_space_or_end && shape == VowelShape::None {
                            None
                        } else {
                            Some(ToneMark::Dot)
                        }
                    }
                    _ => None,
                };
                if let Some(t) = maybe_tone {
                    tone = t;
                    consumed += 1;
                }
            }

            out.push(compose_vietnamese_char(lower, shape, tone, upper));
            i += consumed;
            continue;
        }

        out.push(ch);
        i += 1;
    }
    out
}

pub fn remove_vietnamese_accents(input: &str) -> String {
    let normalized = compound_to_unicode(input);
    let mut out = String::with_capacity(normalized.len());
    for ch in normalized.chars() {
        match ch {
            'đ' => out.push('d'),
            'Đ' => out.push('D'),
            _ => {
                if let Some((base, _, _, upper)) = decompose_vietnamese_char(ch) {
                    out.push(if upper {
                        base.to_ascii_uppercase()
                    } else {
                        base
                    });
                } else {
                    out.push(ch);
                }
            }
        }
    }
    out
}

pub fn transform_case(input: &str, mode: CaseTransform) -> String {
    match mode {
        CaseTransform::Unchanged => input.to_string(),
        CaseTransform::Upper => input.chars().map(to_vietnamese_uppercase_char).collect(),
        CaseTransform::Lower => input.chars().map(to_vietnamese_lowercase_char).collect(),
        CaseTransform::TitleCase => {
            let mut out = String::with_capacity(input.len());
            let mut new_word = true;
            for ch in input.chars() {
                if ch.is_whitespace()
                    || matches!(ch, '-' | '_' | '/' | '(' | '[' | '{' | '"' | '\'')
                {
                    out.push(ch);
                    new_word = true;
                } else if new_word {
                    out.push(to_vietnamese_uppercase_char(ch));
                    new_word = false;
                } else {
                    out.push(to_vietnamese_lowercase_char(ch));
                }
            }
            out
        }
    }
}
