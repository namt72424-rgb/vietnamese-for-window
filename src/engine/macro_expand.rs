use crate::config::MacroEntry;
use crate::engine::converter::{transform_case, CaseTransform};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalDateTime {
    pub year: u16,
    pub month: u16,
    pub day: u16,
    pub day_of_week: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
}

#[cfg(windows)]
#[repr(C)]
struct Win32SystemTime {
    w_year: u16,
    w_month: u16,
    w_day_of_week: u16,
    w_day: u16,
    w_hour: u16,
    w_minute: u16,
    w_second: u16,
    w_milliseconds: u16,
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(lp_system_time: *mut Win32SystemTime);
}

pub fn current_local_datetime() -> LocalDateTime {
    #[cfg(windows)]
    unsafe {
        let mut st = Win32SystemTime {
            w_year: 2026,
            w_month: 12,
            w_day_of_week: 2,
            w_day: 15,
            w_hour: 12,
            w_minute: 0,
            w_second: 0,
            w_milliseconds: 0,
        };
        GetLocalTime(&mut st);
        LocalDateTime {
            year: st.w_year,
            month: st.w_month,
            day: st.w_day,
            day_of_week: st.w_day_of_week,
            hour: st.w_hour,
            minute: st.w_minute,
            second: st.w_second,
        }
    }

    #[cfg(not(windows))]
    {
        LocalDateTime {
            year: 2026,
            month: 12,
            day: 15,
            day_of_week: 2,
            hour: 12,
            minute: 0,
            second: 0,
        }
    }
}

pub fn vietnamese_weekday_name(day_of_week: u16) -> &'static str {
    match day_of_week % 7 {
        0 => "Chủ Nhật",
        1 => "Thứ Hai",
        2 => "Thứ Ba",
        3 => "Thứ Tư",
        4 => "Thứ Năm",
        5 => "Thứ Sáu",
        _ => "Thứ Bảy",
    }
}

pub fn expand_dynamic_placeholders(template: &str, dt: &LocalDateTime) -> String {
    if !template.contains('{') {
        return template.to_string();
    }
    let date_vn = format!("{:02}/{:02}/{:04}", dt.day, dt.month, dt.year);
    let iso_date = format!("{:04}-{:02}-{:02}", dt.year, dt.month, dt.day);
    let time_hm = format!("{:02}:{:02}", dt.hour, dt.minute);
    let datetime_vn = format!("{} {}", date_vn, time_hm);
    let weekday = vietnamese_weekday_name(dt.day_of_week);

    template
        .replace("{date}", &date_vn)
        .replace("{iso_date}", &iso_date)
        .replace("{time}", &time_hm)
        .replace("{datetime}", &datetime_vn)
        .replace("{weekday_vn}", weekday)
}

pub fn expand_macro(candidate: &str, macros: &[MacroEntry]) -> Option<String> {
    let now = current_local_datetime();
    expand_macro_at_time(candidate, macros, &now)
}

pub fn expand_macro_at_time(
    candidate: &str,
    macros: &[MacroEntry],
    dt: &LocalDateTime,
) -> Option<String> {
    if candidate.is_empty() {
        return None;
    }

    let matched = macros
        .iter()
        .find(|entry| entry.enabled && entry.trigger.eq_ignore_ascii_case(candidate))?;

    let resolved = expand_dynamic_placeholders(&matched.expansion, dt);

    let alpha_chars: Vec<char> = candidate.chars().filter(|c| c.is_alphabetic()).collect();
    if alpha_chars.len() >= 2 && alpha_chars.iter().all(|c| c.is_uppercase()) {
        return Some(transform_case(&resolved, CaseTransform::Upper));
    }

    if let Some(first_cand) = alpha_chars.first() {
        let trigger_first_alpha = matched.trigger.chars().find(|c| c.is_alphabetic());
        let trigger_was_lower = trigger_first_alpha
            .map(|c| !c.is_uppercase())
            .unwrap_or(true);
        if first_cand.is_uppercase() && trigger_was_lower {
            let mut chars = resolved.chars();
            if let Some(first_exp) = chars.next() {
                let upper_first = transform_case(&first_exp.to_string(), CaseTransform::Upper);
                let mut result = String::with_capacity(resolved.len() + 4);
                result.push_str(&upper_first);
                result.push_str(chars.as_str());
                return Some(result);
            }
        }
    }

    Some(resolved)
}
