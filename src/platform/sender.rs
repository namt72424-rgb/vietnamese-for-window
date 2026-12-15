use crate::platform::{
    InputUnion, SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
    VFW_SYNTHETIC_MAGIC, VK_BACK, VK_CONTROL, VK_LMENU, VK_LSHIFT, VK_MENU, VK_RMENU, VK_RSHIFT,
    VK_SHIFT, WORD,
};

fn make_vk_input(vk: u16, key_up: bool) -> INPUT {
    let flags = if key_up { KEYEVENTF_KEYUP } else { 0 };
    INPUT {
        input_type: INPUT_KEYBOARD,
        u: InputUnion {
            ki: KEYBDINPUT {
                w_vk: vk,
                w_scan: 0,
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

pub fn send_replacement(backspaces: usize, text: &str) {
    let utf16_units: Vec<u16> = text.encode_utf16().collect();
    let total_events = (backspaces * 2) + (utf16_units.len() * 2);
    if total_events == 0 {
        return;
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

    dispatch_inputs(&events);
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
    unsafe {
        let _ = SendInput(
            events.len() as u32,
            events.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}
