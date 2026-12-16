use crate::engine::rules::split_syllable_parts;
use crate::engine::syllable::{SyllableBuffer, ToneMark, VowelShape};

pub fn is_valid_initial_consonant(initial: &str) -> bool {
    matches!(
        initial,
        "" | "b"
            | "c"
            | "ch"
            | "d"
            | "đ"
            | "g"
            | "gh"
            | "gi"
            | "h"
            | "k"
            | "kh"
            | "l"
            | "m"
            | "n"
            | "ng"
            | "ngh"
            | "nh"
            | "p"
            | "ph"
            | "qu"
            | "r"
            | "s"
            | "t"
            | "th"
            | "tr"
            | "v"
            | "x"
    )
}

pub fn is_valid_initial_prefix(initial: &str) -> bool {
    is_valid_initial_consonant(initial) || initial == "q"
}

pub fn is_valid_coda_prefix(coda: &str) -> bool {
    matches!(coda, "" | "c" | "ch" | "m" | "n" | "ng" | "nh" | "p" | "t")
}

fn is_valid_coda_for_vowel(coda: &str, vowel_sig: &str) -> bool {
    if is_valid_coda_prefix(coda) {
        return true;
    }
    coda == "k" && matches!(vowel_sig, "ă" | "â" | "ê" | "ô" | "ơ" | "ư")
}

pub fn is_stop_coda(coda: &str) -> bool {
    matches!(coda, "c" | "ch" | "k" | "p" | "t")
}

fn vowel_cluster_signature(buf: &SyllableBuffer, start: usize, end: usize) -> String {
    let mut sig = String::with_capacity(4);
    for v in &buf.chars[start..end] {
        let ch = match (v.base, v.shape) {
            ('a', VowelShape::None) => 'a',
            ('a', VowelShape::Breve) => 'ă',
            ('a', VowelShape::Circumflex) => 'â',
            ('e', VowelShape::None) => 'e',
            ('e', VowelShape::Circumflex) => 'ê',
            ('i', _) => 'i',
            ('o', VowelShape::None) => 'o',
            ('o', VowelShape::Circumflex) => 'ô',
            ('o', VowelShape::Horn) => 'ơ',
            ('u', VowelShape::None) => 'u',
            ('u', VowelShape::Horn) => 'ư',
            ('y', _) => 'y',
            (other, _) => other,
        };
        sig.push(ch);
    }
    sig
}

fn is_valid_vowel_cluster_while_typing(sig: &str, has_coda: bool) -> bool {
    if has_coda {
        matches!(
            sig,
            "a" | "ă"
                | "â"
                | "e"
                | "ê"
                | "i"
                | "o"
                | "ô"
                | "ơ"
                | "u"
                | "ư"
                | "y"
                | "ia"
                | "ie"
                | "iê"
                | "oa"
                | "oă"
                | "oe"
                | "oo"
                | "ua"
                | "uâ"
                | "ue"
                | "uê"
                | "uo"
                | "uô"
                | "uy"
                | "uyê"
                | "uye"
                | "ưo"
                | "ươ"
                | "yê"
                | "ye"
        )
    } else {
        matches!(
            sig,
            "a" | "ă"
                | "â"
                | "e"
                | "ê"
                | "i"
                | "o"
                | "ô"
                | "ơ"
                | "u"
                | "ư"
                | "y"
                | "ai"
                | "ao"
                | "au"
                | "ay"
                | "âu"
                | "ây"
                | "eo"
                | "êu"
                | "ia"
                | "ie"
                | "iê"
                | "iu"
                | "iêu"
                | "ieu"
                | "oa"
                | "oă"
                | "oai"
                | "oay"
                | "oe"
                | "oeo"
                | "oi"
                | "oo"
                | "ôi"
                | "ơi"
                | "ua"
                | "uâ"
                | "uây"
                | "uay"
                | "ue"
                | "uê"
                | "ui"
                | "uo"
                | "uô"
                | "uơ"
                | "uôi"
                | "uoi"
                | "uy"
                | "uya"
                | "uyê"
                | "uye"
                | "uyu"
                | "ưa"
                | "ưi"
                | "ưo"
                | "ươ"
                | "ươi"
                | "ươu"
                | "ưu"
                | "yê"
                | "ye"
                | "yêu"
                | "yeu"
        )
    }
}

fn is_valid_vowel_cluster_complete(sig: &str, has_coda: bool, has_initial: bool) -> bool {
    if has_coda {
        matches!(
            sig,
            "a" | "ă"
                | "â"
                | "e"
                | "ê"
                | "i"
                | "o"
                | "ô"
                | "ơ"
                | "u"
                | "ư"
                | "y"
                | "iê"
                | "oa"
                | "oă"
                | "oe"
                | "oo"
                | "uâ"
                | "uê"
                | "uô"
                | "uy"
                | "uyê"
                | "ươ"
                | "yê"
        )
    } else {
        if (sig == "ă" || sig == "â") && has_initial {
            return false;
        }
        matches!(
            sig,
            "a" | "ă"
                | "â"
                | "e"
                | "ê"
                | "i"
                | "o"
                | "ô"
                | "ơ"
                | "u"
                | "ư"
                | "y"
                | "ai"
                | "ao"
                | "au"
                | "ay"
                | "âu"
                | "ây"
                | "eo"
                | "êu"
                | "ia"
                | "iu"
                | "iêu"
                | "oa"
                | "oai"
                | "oay"
                | "oe"
                | "oeo"
                | "oi"
                | "ôi"
                | "ơi"
                | "ua"
                | "uây"
                | "uê"
                | "ui"
                | "uơ"
                | "uôi"
                | "uy"
                | "uya"
                | "uyu"
                | "ưa"
                | "ưi"
                | "ươi"
                | "ươu"
                | "ưu"
                | "yêu"
        )
    }
}

fn violates_c_k_orthography(initial: &str, vowel_sig: &str) -> bool {
    if initial == "c" {
        if let Some(first) = vowel_sig.chars().next() {
            if matches!(first, 'e' | 'ê' | 'i' | 'y') {
                return true;
            }
        }
    }
    false
}

pub fn should_force_raw_while_typing(buf: &SyllableBuffer) -> bool {
    if !buf.any_transformation || buf.chars.is_empty() {
        return false;
    }
    if buf.escaped {
        let grew_after_escape = buf
            .escaped_at_len
            .map(|len| buf.chars.len() > len)
            .unwrap_or(false);
        if !grew_after_escape {
            return false;
        }
    }

    let raw_lower: String = buf
        .raw_keys
        .iter()
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if raw_lower.starts_with("dd") {
        return false;
    }

    let parts = split_syllable_parts(&buf.chars);
    if parts.extra_trailing {
        return true;
    }
    if !is_valid_initial_prefix(&parts.initial) {
        return true;
    }

    if parts.vowel_start < parts.vowel_end {
        let sig = vowel_cluster_signature(buf, parts.vowel_start, parts.vowel_end);
        if !is_valid_coda_for_vowel(&parts.coda, &sig) {
            return true;
        }
        if violates_c_k_orthography(&parts.initial, &sig) {
            return true;
        }
        if !is_valid_vowel_cluster_while_typing(&sig, !parts.coda.is_empty()) {
            return true;
        }
    } else if !is_valid_coda_prefix(&parts.coda) {
        return true;
    }

    false
}

pub fn should_restore_english_on_boundary(buf: &SyllableBuffer) -> bool {
    if !buf.any_transformation || buf.chars.is_empty() {
        return false;
    }
    if buf.escaped {
        let grew_after_escape = buf
            .escaped_at_len
            .map(|len| buf.chars.len() > len)
            .unwrap_or(false);
        if !grew_after_escape {
            return false;
        }
    }
    if buf.force_raw {
        return true;
    }

    let raw_lower: String = buf
        .raw_keys
        .iter()
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if raw_lower.starts_with("dd") {
        return false;
    }
    if is_known_english_telex_collision(&raw_lower) {
        return true;
    }

    let parts = split_syllable_parts(&buf.chars);
    if parts.extra_trailing {
        return true;
    }
    if !is_valid_initial_consonant(&parts.initial) {
        return true;
    }
    if parts.vowel_start >= parts.vowel_end {
        if parts.initial == "đ" && buf.chars.len() == 1 {
            return false;
        }
        return true;
    }

    let sig = vowel_cluster_signature(buf, parts.vowel_start, parts.vowel_end);
    if !is_valid_coda_for_vowel(&parts.coda, &sig) {
        return true;
    }
    if violates_c_k_orthography(&parts.initial, &sig) {
        return true;
    }
    if !is_valid_vowel_cluster_complete(&sig, !parts.coda.is_empty(), !parts.initial.is_empty()) {
        return true;
    }

    if is_stop_coda(&parts.coda) && !matches!(buf.tone, ToneMark::Acute | ToneMark::Dot) {
        return true;
    }

    false
}

fn is_known_english_telex_collision(word: &str) -> bool {
    matches!(
        word,
        "dad"
            | "did"
            | "dead"
            | "died"
            | "deed"
            | "raw"
            | "law"
            | "saw"
            | "paw"
            | "new"
            | "dew"
            | "our"
            | "war"
            | "rust"
            | "xml"
            | "sql"
            | "css"
            | "rss"
            | "aws"
            | "ios"
            | "usb"
            | "url"
            | "api"
            | "cpu"
            | "gpu"
    )
}
