use crate::platform::app_detect::InjectionStrategy;
use crate::platform::{
    InputUnion, SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
    VFW_SYNTHETIC_MAGIC, VK_BACK, VK_CONTROL, VK_LMENU, VK_LSHIFT, VK_MENU, VK_RMENU, VK_RSHIFT,
    VK_SHIFT, WORD,
};

pub fn hardware_scan_code_for_vk(vk: u16) -> u16 {
    match vk {
        0x08 => 0x0E,
        0x09 => 0x0F,
        0x0D => 0x1C,
        0x10 | 0xA0 => 0x2A,
        0xA1 => 0x36,
        0x11 | 0xA2 => 0x1D,
        0x12 | 0xA4 => 0x38,
        0x43 => 0x2E,
        0x56 => 0x2F,
        0x48 => 0x23,
        0x5B => 0x5B,
        _ => 0,
    }
}

fn make_vk_input(vk: u16, key_up: bool) -> INPUT {
    let flags = if key_up { KEYEVENTF_KEYUP } else { 0 };
    INPUT {
        input_type: INPUT_KEYBOARD,
        u: InputUnion {
            ki: KEYBDINPUT {
                w_vk: vk,
                w_scan: hardware_scan_code_for_vk(vk),
                dw_flags: flags,
                time: 0,
                dw_extra_info: VFW_SYNTHETIC_MAGIC,
            },
        },
    }
}

fn make_unicode_input(unit: u16, key_up: bool) -> INPUT {
    let mut flags = KEYEVENTF_UNICODE;
    if key_up {
        flags |= KEYEVENTF_KEYUP;
    }
    INPUT {
        input_type: INPUT_KEYBOARD,
        u: InputUnion {
            ki: KEYBDINPUT {
                w_vk: 0,
                w_scan: unit,
                dw_flags: flags,
                time: 0,
                dw_extra_info: VFW_SYNTHETIC_MAGIC,
            },
        },
    }
}

pub fn build_replacement_inputs(
    backspaces: usize,
    text: &str,
    _strategy: InjectionStrategy,
) -> Vec<INPUT> {
    let utf16_units: Vec<u16> = text.encode_utf16().collect();
    let total_events = (backspaces * 2) + (utf16_units.len() * 2);
    if total_events == 0 {
        return Vec::new();
    }

    let mut events = Vec::with_capacity(total_events);
    for _ in 0..backspaces {
        events.push(make_vk_input(VK_BACK as WORD, false));
        events.push(make_vk_input(VK_BACK as WORD, true));
    }

    for unit in utf16_units {
        if unit == b'\n' as u16 {
            events.push(make_vk_input(0x0D, false));
            events.push(make_vk_input(0x0D, true));
        } else {
            events.push(make_unicode_input(unit, false));
            events.push(make_unicode_input(unit, true));
        }
    }

    events
}

pub fn send_replacement_with_strategy(backspaces: usize, text: &str, strategy: InjectionStrategy) {
    if strategy == InjectionStrategy::TerminalSafe {
        if backspaces > 0 {
            let bs_events = build_replacement_inputs(backspaces, "", strategy);
            dispatch_inputs(&bs_events);
        }
        if !text.is_empty() {
            let text_events = build_replacement_inputs(0, text, strategy);
            dispatch_inputs(&text_events);
        }
        return;
    }

    let events = build_replacement_inputs(backspaces, text, strategy);
    dispatch_inputs(&events);
}

pub fn send_replacement(backspaces: usize, text: &str) {
    send_replacement_with_strategy(backspaces, text, InjectionStrategy::StandardBatch);
}

pub fn send_unicode_text(text: &str) {
    send_replacement(0, text);
}

pub fn send_virtual_key_tap(vk: u16) {
    let events = [make_vk_input(vk, false), make_vk_input(vk, true)];
    dispatch_inputs(&events);
}

pub fn send_key_chord(keys: &[u16]) {
    if keys.is_empty() {
        return;
    }
    let mut events = Vec::with_capacity(keys.len() * 2);
    for &vk in keys {
        events.push(make_vk_input(vk, false));
    }
    for &vk in keys.iter().rev() {
        events.push(make_vk_input(vk, true));
    }
    dispatch_inputs(&events);
}

pub fn send_clean_ctrl_shortcut(vk_letter: u16) {
    let events = [
        make_vk_input(VK_LSHIFT as WORD, true),
        make_vk_input(VK_RSHIFT as WORD, true),
        make_vk_input(VK_SHIFT as WORD, true),
        make_vk_input(VK_LMENU as WORD, true),
        make_vk_input(VK_RMENU as WORD, true),
        make_vk_input(VK_MENU as WORD, true),
        make_vk_input(VK_CONTROL as WORD, false),
        make_vk_input(vk_letter, false),
        make_vk_input(vk_letter, true),
        make_vk_input(VK_CONTROL as WORD, true),
    ];
    dispatch_inputs(&events);
}

fn dispatch_inputs(events: &[INPUT]) {
    if events.is_empty() {
        return;
    }
    // SAFETY: `events` is a contiguous initialized slice of `INPUT` structs with exact `size_of::<INPUT>()` stride.
    unsafe {
        let _ = SendInput(
            events.len() as u32,
            events.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}
