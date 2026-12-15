use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, Default)]
struct SecondBucket {
    sec: u64,
    words: u32,
    chars: u32,
}

#[derive(Clone, Debug)]
pub struct TypingStats {
    buckets: [SecondBucket; 60],
    pub total_words: u64,
    pub vietnamese_words: u64,
    pub english_words: u64,
    pub macros_expanded: u64,
    pub retro_fixes: u64,
}

impl Default for TypingStats {
    fn default() -> Self {
        Self::new()
    }
}

impl TypingStats {
    pub fn new() -> Self {
        Self {
            buckets: [SecondBucket::default(); 60],
            total_words: 0,
            vietnamese_words: 0,
            english_words: 0,
            macros_expanded: 0,
            retro_fixes: 0,
        }
    }

    pub fn reset(&mut self) {
        self.buckets = [SecondBucket::default(); 60];
        self.total_words = 0;
        self.vietnamese_words = 0;
        self.english_words = 0;
        self.macros_expanded = 0;
        self.retro_fixes = 0;
    }

    pub fn current_epoch_sec() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    pub fn record_word(&mut self, char_count: usize, is_vietnamese: bool) {
        self.record_word_at(Self::current_epoch_sec(), char_count, is_vietnamese);
    }

    pub fn record_word_at(&mut self, now_sec: u64, char_count: usize, is_vietnamese: bool) {
        if char_count == 0 {
            return;
        }
        self.total_words = self.total_words.saturating_add(1);
        if is_vietnamese {
            self.vietnamese_words = self.vietnamese_words.saturating_add(1);
        } else {
            self.english_words = self.english_words.saturating_add(1);
        }

        let slot = (now_sec % 60) as usize;
        if self.buckets[slot].sec != now_sec {
            self.buckets[slot] = SecondBucket {
                sec: now_sec,
                words: 1,
                chars: char_count as u32,
            };
        } else {
            self.buckets[slot].words = self.buckets[slot].words.saturating_add(1);
            self.buckets[slot].chars = self.buckets[slot].chars.saturating_add(char_count as u32);
        }
    }

    pub fn record_macro_expansion(&mut self, expanded_char_count: usize) {
        self.macros_expanded = self.macros_expanded.saturating_add(1);
        self.record_word(expanded_char_count.max(1), true);
    }

    pub fn record_retro_fix(&mut self) {
        self.retro_fixes = self.retro_fixes.saturating_add(1);
    }

    pub fn current_wpm(&self) -> u32 {
        self.wpm_at(Self::current_epoch_sec())
    }

    pub fn wpm_at(&self, now_sec: u64) -> u32 {
        let min_sec = now_sec.saturating_sub(59);
        let mut window_words = 0u64;
        let mut earliest_sec = now_sec;
        let mut any_active = false;

        for b in &self.buckets {
            if b.words > 0 && b.sec >= min_sec && b.sec <= now_sec {
                window_words += b.words as u64;
                if !any_active || b.sec < earliest_sec {
                    earliest_sec = b.sec;
                }
                any_active = true;
            }
        }

        if !any_active || window_words == 0 {
            return 0;
        }

        let active_span = (now_sec.saturating_sub(earliest_sec) + 1).clamp(10, 60);
        ((window_words * 60 + (active_span / 2)) / active_span) as u32
    }

    pub fn vietnamese_percentage(&self) -> u32 {
        if self.total_words == 0 {
            return 100;
        }
        ((self.vietnamese_words * 100 + (self.total_words / 2)) / self.total_words) as u32
    }
}
