use crate::engine::rules;
use crate::engine::secure_mem::secure_zero_vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToneMark {
    Flat,
    Acute,
    Grave,
    Hook,
    Tilde,
    Dot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VowelShape {
    None,
    Circumflex,
    Breve,
    Horn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComposedChar {
    pub base: char,
    pub uppercase: bool,
    pub shape: VowelShape,
    pub d_stroke: bool,
}

impl ComposedChar {
    pub fn plain(ch: char) -> Self {
        Self {
            base: ch.to_ascii_lowercase(),
            uppercase: ch.is_uppercase(),
            shape: VowelShape::None,
            d_stroke: false,
        }
    }

    pub fn is_vowel(&self) -> bool {
        matches!(self.base, 'a' | 'e' | 'i' | 'o' | 'u' | 'y') && !self.d_stroke
    }

    pub fn has_diacritic_shape(&self) -> bool {
        self.shape != VowelShape::None || self.d_stroke
    }

    pub fn render(&self, tone: ToneMark) -> char {
        if self.d_stroke && self.base == 'd' {
            return if self.uppercase { 'Đ' } else { 'đ' };
        }
        rules::compose_vietnamese_char(self.base, self.shape, tone, self.uppercase)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppliedModifier {
    None,
    Tone(char, ToneMark),
    Circumflex(char, usize),
    Breve(char, usize),
    HornSingle(char, usize, VowelShape),
    HornPair(char, usize, usize, VowelShape, VowelShape),
    StandaloneU(char, usize),
    DStroke(char, usize),
    ToneRemoved(char, ToneMark),
}

#[derive(Clone, Debug)]
struct SyllableSnapshot {
    chars: Vec<ComposedChar>,
    raw_keys: Vec<char>,
    tone: ToneMark,
    escaped: bool,
    escaped_at_len: Option<usize>,
    force_raw: bool,
    viqr_escape_next: bool,
    last_modifier: AppliedModifier,
    last_trigger_char: Option<char>,
    any_transformation: bool,
}

#[derive(Clone, Debug)]
pub struct SyllableBuffer {
    pub chars: Vec<ComposedChar>,
    pub raw_keys: Vec<char>,
    pub tone: ToneMark,
    pub escaped: bool,
    pub escaped_at_len: Option<usize>,
    pub force_raw: bool,
    pub viqr_escape_next: bool,
    pub last_modifier: AppliedModifier,
    pub last_trigger_char: Option<char>,
    pub any_transformation: bool,
    history: Vec<SyllableSnapshot>,
}

impl Default for SyllableBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl SyllableBuffer {
    pub fn new() -> Self {
        Self {
            chars: Vec::with_capacity(24),
            raw_keys: Vec::with_capacity(24),
            tone: ToneMark::Flat,
            escaped: false,
            escaped_at_len: None,
            force_raw: false,
            viqr_escape_next: false,
            last_modifier: AppliedModifier::None,
            last_trigger_char: None,
            any_transformation: false,
            history: Vec::with_capacity(24),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.raw_keys.is_empty()
    }

    pub fn save_snapshot(&mut self) {
        if self.history.len() >= 48 {
            self.history.remove(0);
        }
        self.history.push(SyllableSnapshot {
            chars: self.chars.clone(),
            raw_keys: self.raw_keys.clone(),
            tone: self.tone,
            escaped: self.escaped,
            escaped_at_len: self.escaped_at_len,
            force_raw: self.force_raw,
            viqr_escape_next: self.viqr_escape_next,
            last_modifier: self.last_modifier,
            last_trigger_char: self.last_trigger_char,
            any_transformation: self.any_transformation,
        });
    }

    pub fn pop_snapshot(&mut self) -> bool {
        if let Some(snap) = self.history.pop() {
            self.chars = snap.chars;
            self.raw_keys = snap.raw_keys;
            self.tone = snap.tone;
            self.escaped = snap.escaped;
            self.escaped_at_len = snap.escaped_at_len;
            self.force_raw = snap.force_raw;
            self.viqr_escape_next = snap.viqr_escape_next;
            self.last_modifier = snap.last_modifier;
            self.last_trigger_char = snap.last_trigger_char;
            self.any_transformation = snap.any_transformation;
            true
        } else {
            self.clear();
            false
        }
    }

    pub fn clear(&mut self) {
        let zero_char = ComposedChar::plain('\0');
        secure_zero_vec(&mut self.chars, zero_char);
        secure_zero_vec(&mut self.raw_keys, '\0');
        for snap in &mut self.history {
            secure_zero_vec(&mut snap.chars, zero_char);
            secure_zero_vec(&mut snap.raw_keys, '\0');
        }
        self.history.clear();
        self.tone = ToneMark::Flat;
        self.escaped = false;
        self.escaped_at_len = None;
        self.force_raw = false;
        self.viqr_escape_next = false;
        self.last_modifier = AppliedModifier::None;
        self.last_trigger_char = None;
        self.any_transformation = false;
    }

    pub fn raw_string(&self) -> String {
        self.raw_keys.iter().collect()
    }

    pub fn has_vietnamese_marks(&self) -> bool {
        self.tone != ToneMark::Flat || self.chars.iter().any(ComposedChar::has_diacritic_shape)
    }

    pub fn push_plain(&mut self, ch: char) {
        self.chars.push(ComposedChar::plain(ch));
        self.last_modifier = AppliedModifier::None;
        self.last_trigger_char = None;
        self.harmonize_uo_with_coda();
    }

    pub fn harmonize_uo_with_coda(&mut self) {
        let len = self.chars.len();
        if len < 3 {
            return;
        }
        for i in 0..(len - 2) {
            let is_qu = i > 0 && self.chars[i - 1].base == 'q' && self.chars[i].base == 'u';
            if !is_qu && self.chars[i].base == 'u' && self.chars[i + 1].base == 'o' {
                let next_base = self.chars[i + 2].base;
                if matches!(next_base, 'c' | 'm' | 'n' | 'p' | 't' | 'i' | 'u') {
                    if self.chars[i].shape == VowelShape::Horn
                        && self.chars[i + 1].shape == VowelShape::None
                    {
                        self.chars[i + 1].shape = VowelShape::Horn;
                        self.any_transformation = true;
                    } else if self.chars[i].shape == VowelShape::None
                        && self.chars[i + 1].shape == VowelShape::Horn
                    {
                        self.chars[i].shape = VowelShape::Horn;
                        self.any_transformation = true;
                    }
                }
            }
        }
    }

    pub fn try_undo_double_key(&mut self, ch: char) -> bool {
        let lower = ch.to_ascii_lowercase();
        let literal = self.last_trigger_char.unwrap_or(ch);
        match self.last_modifier {
            AppliedModifier::Tone(trig, prev_tone) if trig == lower => {
                self.tone = prev_tone;
                self.chars.push(ComposedChar::plain(literal));
                self.escaped = true;
                self.escaped_at_len = Some(self.chars.len());
                self.last_modifier = AppliedModifier::None;
                self.last_trigger_char = None;
                true
            }
            AppliedModifier::Circumflex(trig, idx) if trig == lower && idx < self.chars.len() => {
                self.chars[idx].shape = VowelShape::None;
                self.chars.push(ComposedChar::plain(literal));
                self.escaped = true;
                self.escaped_at_len = Some(self.chars.len());
                self.last_modifier = AppliedModifier::None;
                self.last_trigger_char = None;
                true
            }
            AppliedModifier::Breve(trig, idx) if trig == lower && idx < self.chars.len() => {
                self.chars[idx].shape = VowelShape::None;
                self.chars.push(ComposedChar::plain(literal));
                self.escaped = true;
                self.escaped_at_len = Some(self.chars.len());
                self.last_modifier = AppliedModifier::None;
                self.last_trigger_char = None;
                true
            }
            AppliedModifier::HornSingle(trig, idx, prev_shape)
                if trig == lower && idx < self.chars.len() =>
            {
                self.chars[idx].shape = prev_shape;
                self.chars.push(ComposedChar::plain(literal));
                self.escaped = true;
                self.escaped_at_len = Some(self.chars.len());
                self.last_modifier = AppliedModifier::None;
                self.last_trigger_char = None;
                true
            }
            AppliedModifier::HornPair(trig, u_idx, o_idx, prev_u, prev_o)
                if trig == lower && o_idx < self.chars.len() && u_idx < self.chars.len() =>
            {
                self.chars[u_idx].shape = prev_u;
                self.chars[o_idx].shape = prev_o;
                self.chars.push(ComposedChar::plain(literal));
                self.escaped = true;
                self.escaped_at_len = Some(self.chars.len());
                self.last_modifier = AppliedModifier::None;
                self.last_trigger_char = None;
                true
            }
            AppliedModifier::StandaloneU(trig, idx) if trig == lower && idx < self.chars.len() => {
                self.chars[idx] = ComposedChar::plain(literal);
                self.escaped = true;
                self.escaped_at_len = Some(self.chars.len());
                self.last_modifier = AppliedModifier::None;
                self.last_trigger_char = None;
                true
            }
            AppliedModifier::DStroke(trig, idx) if trig == lower && idx < self.chars.len() => {
                self.chars[idx].d_stroke = false;
                self.chars.push(ComposedChar::plain(literal));
                self.escaped = true;
                self.escaped_at_len = Some(self.chars.len());
                self.last_modifier = AppliedModifier::None;
                self.last_trigger_char = None;
                true
            }
            AppliedModifier::ToneRemoved(trig, _) if trig == lower => {
                self.chars.push(ComposedChar::plain(literal));
                self.escaped = true;
                self.escaped_at_len = Some(self.chars.len());
                self.last_modifier = AppliedModifier::None;
                self.last_trigger_char = None;
                true
            }
            _ => false,
        }
    }

    pub fn render_unicode(&self, modern_orthography: bool) -> String {
        if self.force_raw {
            return self.raw_string();
        }
        let tone_idx = if self.tone != ToneMark::Flat {
            rules::find_tone_target_index(&self.chars, modern_orthography)
        } else {
            None
        };

        let mut out = String::with_capacity(self.chars.len() * 2);
        for (idx, item) in self.chars.iter().enumerate() {
            let applied_tone = if Some(idx) == tone_idx {
                self.tone
            } else {
                ToneMark::Flat
            };
            out.push(item.render(applied_tone));
        }
        out
    }
}
