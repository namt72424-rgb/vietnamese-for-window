use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[cfg(feature = "auto-clicker")]
use vietnamese_for_window::config::ClickButtonPref;
use vietnamese_for_window::config::{
    AppConfig, InputMethod, MacroEntry, OrbIdleOpacity, OrbSize, OutputCharset,
    PerformancePreference, ThemeMode, ToggleShortcut,
};
use vietnamese_for_window::engine::converter::{
    auto_detect_encoding, compound_to_unicode, convert_text, remove_vietnamese_accents,
    tcvn3_to_unicode, transform_case, unicode_to_compound, unicode_to_tcvn3, unicode_to_viqr,
    unicode_to_vni, viqr_to_unicode, vni_to_unicode, CaseTransform, TextEncoding,
};
use vietnamese_for_window::engine::macro_expand::{
    expand_dynamic_placeholders, expand_macro_at_time, vietnamese_weekday_name, LocalDateTime,
};
use vietnamese_for_window::engine::retro_fix::{fix_inverted_capslock, retro_fix_vietnamese};
use vietnamese_for_window::engine::rules::{compose_vietnamese_char, decompose_vietnamese_char};
use vietnamese_for_window::engine::secure_mem::{
    secure_zero_bytes, secure_zero_string, secure_zero_vec,
};
use vietnamese_for_window::engine::stats::TypingStats;
use vietnamese_for_window::engine::syllable::{ToneMark, VowelShape};
use vietnamese_for_window::engine::InputEngine;
use vietnamese_for_window::platform::app_detect::{classify_injection_strategy, InjectionStrategy};
#[cfg(feature = "auto-clicker")]
use vietnamese_for_window::platform::auto_clicker::{
    clamp_safe_interval_ms, events_per_cycle, should_continue_clicking, AutoClickerJob,
    MAX_SAFE_INTERVAL_MS, MIN_SAFE_INTERVAL_MS,
};
use vietnamese_for_window::platform::clipboard::{
    push_ram_clipboard_item, wipe_ram_clipboard_history, MAX_CLIPBOARD_HISTORY,
};
use vietnamese_for_window::platform::fullscreen::{
    evaluate_game_mode_directive, is_known_desktop_productivity_app, is_protected_game_process,
    GameHookDirective,
};
use vietnamese_for_window::platform::hardware::{
    classify_gpu_adapter, resolve_effective_profile, select_optimal_profile, HardwareReport,
    HardwareSpecs, PerformanceProfile,
};
use vietnamese_for_window::platform::sender::{
    build_replacement_inputs, hardware_scan_code_for_vk,
};
use vietnamese_for_window::ui::floating_bar::{
    fade_step_delta, idle_orb_alpha, is_drag_gesture, orb_diameter_px, snap_orb_x_to_edge,
    ORB_IDLE_DELAY_MS, ORB_TOGGLE_FLASH_MS,
};

fn type_with(method: InputMethod, seq: &str) -> String {
    let cfg = AppConfig {
        input_method: method,
        macro_enabled: false,
        modern_orthography: false,
        ..AppConfig::default()
    };
    let mut engine = InputEngine::new();
    engine.simulate_typing(seq, &cfg)
}

fn type_with_modern(seq: &str) -> String {
    let cfg = AppConfig {
        input_method: InputMethod::Telex,
        macro_enabled: false,
        modern_orthography: true,
        ..AppConfig::default()
    };
    let mut engine = InputEngine::new();
    engine.simulate_typing(seq, &cfg)
}

fn sample_dt(day_of_week: u16) -> LocalDateTime {
    LocalDateTime {
        year: 2026,
        month: 12,
        day: 15,
        day_of_week,
        hour: 9,
        minute: 5,
        second: 30,
    }
}

#[allow(clippy::too_many_arguments)]
fn make_hw_specs(
    gpu_name: &str,
    vram_mb: u64,
    has_dedicated: bool,
    is_basic: bool,
    cores: u32,
    ram_mb: u64,
    on_battery: bool,
    win_major: u32,
    win_minor: u32,
) -> HardwareSpecs {
    HardwareSpecs {
        gpu_name: gpu_name.to_string(),
        vram_mb,
        shared_vram_mb: if has_dedicated { 4096 } else { ram_mb / 2 },
        has_dedicated_gpu: has_dedicated,
        is_basic_or_virtual_display: is_basic,
        cpu_logical_cores: cores,
        total_ram_mb: ram_mb,
        avail_ram_mb: ram_mb / 2,
        display_refresh_hz: 60,
        on_battery,
        battery_saver: false,
        windows_major: win_major,
        windows_minor: win_minor,
    }
}

macro_rules! telex_cases {
    ($($name:ident => $input:expr => $expected:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(type_with(InputMethod::Telex, $input), $expected);
            }
        )*
    };
}

macro_rules! vni_cases {
    ($($name:ident => $input:expr => $expected:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(type_with(InputMethod::Vni, $input), $expected);
            }
        )*
    };
}

macro_rules! viqr_cases {
    ($($name:ident => $input:expr => $expected:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(type_with(InputMethod::Viqr, $input), $expected);
            }
        )*
    };
}

macro_rules! english_restore_cases {
    ($($name:ident => $word:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                let seq = format!("{} ", $word);
                assert_eq!(type_with(InputMethod::Telex, &seq), seq);
            }
        )*
    };
}

telex_cases! {
    telex_01_a_acute => "as " => "á ",
    telex_02_a_grave => "af " => "à ",
    telex_03_a_hook => "ar " => "ả ",
    telex_04_a_tilde => "ax " => "ã ",
    telex_05_a_dot => "aj " => "ạ ",
    telex_06_a_breve => "aw " => "ă ",
    telex_07_a_breve_acute => "nawsng " => "nắng ",
    telex_08_a_circumflex => "aa " => "â ",
    telex_09_a_circumflex_dot => "aaj " => "ậ ",
    telex_10_e_circumflex => "ee " => "ê ",
    telex_11_e_circumflex_acute => "ees " => "ế ",
    telex_12_o_circumflex => "oo " => "ô ",
    telex_13_o_circumflex_tilde => "oox " => "ỗ ",
    telex_14_o_horn => "ow " => "ơ ",
    telex_15_o_horn_grave => "owf " => "ờ ",
    telex_16_u_horn => "uw " => "ư ",
    telex_17_u_horn_hook => "uwr " => "ử ",
    telex_18_d_stroke_lower => "ddi " => "đi ",
    telex_19_d_stroke_upper => "DDi " => "Đi ",
    telex_20_uo_duoc_standard => "dduowcj " => "được ",
    telex_21_uo_duoc_w_first => "dduwowcj " => "được ",
    telex_22_uo_duoc_w_late => "dduocwj " => "được ",
    telex_23_uo_duoc_single_w => "dduwocj " => "được ",
    telex_24_uo_thuong_1 => "thuowng " => "thương ",
    telex_25_uo_thuong_2 => "thuwowng " => "thương ",
    telex_26_uo_thuong_3 => "thuongw " => "thương ",
    telex_27_uo_thuong_4 => "thuwong " => "thương ",
    telex_28_uo_ruou_1 => "ruowuj " => "rượu ",
    telex_29_uo_ruou_2 => "ruouwj " => "rượu ",
    telex_30_uo_buoi_1 => "buowir " => "bưởi ",
    telex_31_uo_buoi_2 => "buoiwr " => "bưởi ",
    telex_32_uo_uoc => "uowcs " => "ước ",
    telex_33_uo_giuong => "giuowngf " => "giường ",
    telex_34_uo_muoi => "muowif " => "mười ",
    telex_35_uo_cuoi => "cuowif " => "cười ",
    telex_36_uo_luoi => "luowij " => "lượi ",
    telex_37_gi_plain => "gia " => "gia ",
    telex_38_gi_acute => "gias " => "giá ",
    telex_39_gi_what => "gif " => "gì ",
    telex_40_gi_keep => "gifn " => "gìn ",
    telex_41_gi_kill => "gieets " => "giết ",
    telex_42_gi_kill_early_tone => "giseet " => "giết ",
    telex_43_gi_hold => "giuwx " => "giữ ",
    telex_44_gi_middle => "giuwax " => "giữa ",
    telex_45_gi_deliver => "giao " => "giao ",
    telex_46_gi_teach => "giaos " => "giáo ",
    telex_47_qu_too => "quas " => "quá ",
    telex_48_qu_precious => "quys " => "quý ",
    telex_49_qu_quynh => "quyfnh " => "quỳnh ",
    telex_50_qu_power => "quyeenf " => "quyền ",
    telex_51_qu_nation => "quoocs " => "quốc ",
    telex_52_qu_quo => "quowr " => "quở ",
    telex_53_qu_ore => "quawngj " => "quặng ",
    telex_54_diphthong_mua_1 => "muwa " => "mưa ",
    telex_55_diphthong_mua_2 => "muaw " => "mưa ",
    telex_56_diphthong_lua_1 => "luwar " => "lửa ",
    telex_57_diphthong_lua_2 => "luawr " => "lửa ",
    telex_58_diphthong_huu => "huuwx " => "hữu ",
    telex_59_diphthong_gui_1 => "guwir " => "gửi ",
    telex_60_diphthong_gui_2 => "guiwr " => "gửi ",
    telex_61_diphthong_moi => "moiws " => "mới ",
    telex_62_diphthong_hoac => "hoawcj " => "hoặc ",
    telex_63_diphthong_ngoai => "ngoaif " => "ngoài ",
    telex_64_diphthong_xoay => "xoays " => "xoáy ",
    telex_65_free_tone_1 => "toanf " => "toàn ",
    telex_66_free_tone_2 => "toafn " => "toàn ",
    telex_67_tone_override => "toanfs " => "toán ",
    telex_68_tone_remove_z => "toanfz " => "toan ",
    telex_69_undo_aaa => "aaa " => "aa ",
    telex_70_undo_eee => "eee " => "ee ",
    telex_71_undo_ooo => "ooo " => "oo ",
    telex_72_undo_ddd => "ddd " => "dd ",
    telex_73_undo_ww => "ww " => "w ",
    telex_74_undo_aww => "aww " => "aw ",
    telex_75_undo_ass => "ass " => "as ",
    telex_76_undo_uoww => "uoww " => "uow ",
    telex_77_standalone_w_nhu => "nhw " => "như ",
    telex_78_abbr_dc => "ddc " => "đc ",
    telex_79_abbr_dt => "ddt " => "đt ",
    telex_80_uppercase_viet => "VIEETJ " => "VIỆT ",
    telex_81_triphthong_khuya => "khuya " => "khuya ",
    telex_82_triphthong_nhieu => "nhieeuf " => "nhiều ",
    telex_83_triphthong_yeu => "yeeu " => "yêu ",
    telex_84_triphthong_uyen => "uyeenr " => "uyển ",
    telex_85_triphthong_oai => "khoais " => "khoái ",
    telex_86_triphthong_oay => "loay " => "loay ",
    telex_87_triphthong_uay => "khuay " => "khuay ",
    telex_88_triphthong_uoi => "cuoois " => "cuối ",
    telex_89_triphthong_uou => "huwowu " => "hươu ",
    telex_90_tone_shift_hoan => "hoafn " => "hoàn ",
    telex_91_tone_shift_giau => "giauf " => "giàu ",
    telex_92_tone_shift_quynh => "quyfnh " => "quỳnh ",
    telex_93_coda_ch => "sachs " => "sách ",
    telex_94_coda_nh => "xanhs " => "xánh ",
    telex_95_coda_ng => "trangf " => "tràng ",
    telex_96_all_caps_doc_lap => "DDOOCJ LAAPJ " => "ĐỘC LẬP ",
    telex_97_all_caps_tu_do => "TUWJ DO " => "TỰ DO ",
    telex_98_all_caps_hanh_phuc => "HANHJ PHUCS " => "HẠNH PHÚC ",
    telex_99_i_acute => "is " => "í ",
    telex_100_y_dot => "yj " => "ỵ ",
}

vni_cases! {
    vni_01_a_acute => "a1 " => "á ",
    vni_02_a_grave => "a2 " => "à ",
    vni_03_a_hook => "a3 " => "ả ",
    vni_04_a_tilde => "a4 " => "ã ",
    vni_05_a_dot => "a5 " => "ạ ",
    vni_06_a_circ => "a6 " => "â ",
    vni_07_e_circ => "e6 " => "ê ",
    vni_08_o_circ => "o6 " => "ô ",
    vni_09_o_horn => "o7 " => "ơ ",
    vni_10_u_horn => "u7 " => "ư ",
    vni_11_a_breve => "a8 " => "ă ",
    vni_12_d_stroke => "d9i " => "đi ",
    vni_13_d_stroke_upper => "D9i " => "Đi ",
    vni_14_remove_tone_0 => "toan20 " => "toan ",
    vni_15_viet_nam => "Vie65t Nam " => "Việt Nam ",
    vni_16_duoc => "d9u7o75c " => "được ",
    vni_17_duoc_late_9 => "du7o75c9 " => "được ",
    vni_18_doc_lap => "D9o65c la65p " => "Độc lập ",
    vni_19_tu_do => "Tu75 do " => "Tự do ",
    vni_20_hanh_phuc => "Ha5nh phu1c " => "Hạnh phúc ",
    vni_21_undo_11 => "a11 " => "a1 ",
    vni_22_undo_99 => "d99 " => "d9 ",
    vni_23_undo_66 => "a66 " => "a6 ",
    vni_24_undo_77 => "o77 " => "o7 ",
    vni_25_undo_88 => "a88 " => "a8 ",
    vni_26_leading_numbers => "2026 " => "2026 ",
}

viqr_cases! {
    viqr_01_a_acute => "a' " => "á ",
    viqr_02_a_grave => "a` " => "à ",
    viqr_03_a_hook => "a? " => "ả ",
    viqr_04_a_tilde => "a~ " => "ã ",
    viqr_05_a_dot => "a. " => "ạ ",
    viqr_06_a_circ => "a^ " => "â ",
    viqr_07_a_breve => "a( " => "ă ",
    viqr_08_o_horn_plus => "o+ " => "ơ ",
    viqr_09_u_horn_star => "u* " => "ư ",
    viqr_10_d_stroke_dd => "ddi " => "đi ",
    viqr_11_d_stroke_dash => "d-i " => "đi ",
    viqr_12_d_upper => "DDo^.c " => "Độc ",
    viqr_13_viet_nam => "Vie^.t Nam " => "Việt Nam ",
    viqr_14_tu_do => "Tu+. do " => "Tự do ",
    viqr_15_hanh_phuc => "Ha.nh phu'c " => "Hạnh phúc ",
    viqr_16_escape_period => "Vie^.t\\. " => "Việt. ",
    viqr_17_escape_question => "Gi`\\? " => "Gì? ",
    viqr_18_remove_tone_0 => "toan`0 " => "toan ",
    viqr_19_duoc => "ddu+o+.c " => "được ",
    viqr_20_nguoi => "ngu+o+`i " => "người ",
}

english_restore_cases! {
    en_01_window => "window",
    en_02_windows => "windows",
    en_03_raw => "raw",
    en_04_law => "law",
    en_05_saw => "saw",
    en_06_paw => "paw",
    en_07_new => "new",
    en_08_dew => "dew",
    en_09_our => "our",
    en_10_war => "war",
    en_11_view => "view",
    en_12_show => "show",
    en_13_flow => "flow",
    en_14_draw => "draw",
    en_15_text => "text",
    en_16_next => "next",
    en_17_port => "port",
    en_18_sort => "sort",
    en_19_part => "part",
    en_20_word => "word",
    en_21_work => "work",
    en_22_world => "world",
    en_23_password => "password",
    en_24_software => "software",
    en_25_framework => "framework",
    en_26_github => "github",
    en_27_setup => "setup",
    en_28_system => "system",
    en_29_switch => "switch",
    en_30_swim => "swim",
    en_31_swap => "swap",
    en_32_sweet => "sweet",
    en_33_dead => "dead",
    en_34_did => "did",
    en_35_deed => "deed",
    en_36_xml => "xml",
    en_37_sql => "sql",
    en_38_css => "css",
    en_39_aws => "aws",
    en_40_windows_cap => "Windows",
    en_41_docker => "docker",
    en_42_server => "server",
    en_43_buffer => "buffer",
    en_44_struct => "struct",
    en_45_browser => "browser",
    en_46_display => "display",
    en_47_power => "power",
    en_48_keyboard => "keyboard",
    en_49_software_cap => "Software",
    en_50_framework_cap => "Framework",
    en_51_rust => "rust",
    en_52_screen => "screen",
    en_53_driver => "driver",
    en_54_typescript => "typescript",
    en_55_error => "error",
    en_56_task => "task",
    en_57_desk => "desk",
    en_58_risk => "risk",
}

#[test]
fn telex_uo_open_vs_closed_and_tricky_clusters() {
    assert_eq!(type_with(InputMethod::Telex, "thuowr "), "thuở ");
    assert_eq!(type_with(InputMethod::Telex, "huow "), "huơ ");
    assert_eq!(type_with(InputMethod::Telex, "thuowng "), "thương ");
    assert_eq!(type_with(InputMethod::Telex, "dduowcj "), "được ");
    assert_eq!(type_with(InputMethod::Telex, "xooong "), "xoong ");
    assert_eq!(type_with(InputMethod::Telex, "quys "), "quý ");
    assert_eq!(type_with(InputMethod::Telex, "gifn "), "gìn ");
    assert_eq!(type_with(InputMethod::Telex, "ruts "), "rút ");
    assert_eq!(type_with(InputMethod::Telex, "TRUWOWNGF "), "TRƯỜNG ");
    assert_eq!(type_with(InputMethod::Telex, "Truwowngf "), "Trường ");
    assert_eq!(type_with(InputMethod::Telex, "DDAWSK LAWSK "), "ĐẮK LẮK ");
}

#[test]
fn telex_classic_full_sentence_and_kieu() {
    let s1 = type_with(
        InputMethod::Telex,
        "Coongj hofa Xax hooij Chur nghiax Vieetj Nam ",
    );
    assert_eq!(s1, "Cộng hòa Xã hội Chủ nghĩa Việt Nam ");

    let s2 = type_with(
        InputMethod::Telex,
        "Trawm nawm trong coix nguowif ta, chuwx taif chuwx meenhj kheos laf ghets nhau. ",
    );
    assert_eq!(
        s2,
        "Trăm năm trong cõi người ta, chữ tài chữ mệnh khéo là ghét nhau. "
    );
}

#[test]
fn ortho_traditional_hoa_khoe_thuy_tuy() {
    assert_eq!(
        type_with(InputMethod::Telex, "hofa khoer thuyr tuys "),
        "hòa khỏe thủy túy "
    );
}

#[test]
fn ortho_modern_hoa_khoe_thuy_tuy() {
    assert_eq!(
        type_with_modern("hofa khoer thuyr tuys "),
        "hoà khoẻ thuỷ tuý "
    );
}

#[test]
fn ortho_both_agree_with_coda() {
    assert_eq!(
        type_with(InputMethod::Telex, "hoafn quys huyfnh "),
        "hoàn quý huỳnh "
    );
    assert_eq!(type_with_modern("hoafn quys huyfnh "), "hoàn quý huỳnh ");
}

#[test]
fn backspace_rollback_tone_to_plain() {
    assert_eq!(type_with(InputMethod::Telex, "toanf\u{0008} "), "toan ");
}

#[test]
fn backspace_rollback_single_vowel_tone() {
    assert_eq!(type_with(InputMethod::Telex, "as\u{0008} "), "a ");
}

#[test]
fn backspace_rollback_d_stroke() {
    assert_eq!(type_with(InputMethod::Telex, "dd\u{0008}i "), "di ");
}

#[test]
fn backspace_rollback_replace_tone() {
    assert_eq!(type_with(InputMethod::Telex, "vieetj\u{0008}s "), "viết ");
}

#[test]
fn backspace_rollback_uo_horn() {
    assert_eq!(
        type_with(InputMethod::Telex, "duwoc\u{0008}\u{0008}a "),
        "dưa "
    );
}

#[test]
fn backspace_rollback_empty_safe() {
    assert_eq!(type_with(InputMethod::Telex, "\u{0008}\u{0008}an "), "an ");
}

#[test]
fn backspace_rollback_vni_tone() {
    assert_eq!(type_with(InputMethod::Vni, "ta1\u{0008}2 "), "tà ");
}

#[test]
fn backspace_rollback_viqr_tone() {
    assert_eq!(type_with(InputMethod::Viqr, "ta'\u{0008}` "), "tà ");
}

#[test]
fn converter_all_134_vietnamese_chars_roundtrip() {
    let bases = [
        ('a', VowelShape::None),
        ('a', VowelShape::Breve),
        ('a', VowelShape::Circumflex),
        ('e', VowelShape::None),
        ('e', VowelShape::Circumflex),
        ('i', VowelShape::None),
        ('o', VowelShape::None),
        ('o', VowelShape::Circumflex),
        ('o', VowelShape::Horn),
        ('u', VowelShape::None),
        ('u', VowelShape::Horn),
        ('y', VowelShape::None),
    ];
    let tones = [
        ToneMark::Flat,
        ToneMark::Acute,
        ToneMark::Grave,
        ToneMark::Hook,
        ToneMark::Tilde,
        ToneMark::Dot,
    ];

    let mut all_unicode = String::from("đĐ ");
    let mut lower_tcvn_sample = String::from("đ Ă Â Ê Ô Ơ Ư Đ ");

    for &(base, shape) in &bases {
        for &tone in &tones {
            let lower = compose_vietnamese_char(base, shape, tone, false);
            let upper = compose_vietnamese_char(base, shape, tone, true);
            assert!(decompose_vietnamese_char(lower).is_some());
            assert!(decompose_vietnamese_char(upper).is_some());
            all_unicode.push(lower);
            all_unicode.push(upper);
            lower_tcvn_sample.push(lower);
        }
    }

    let compound = unicode_to_compound(&all_unicode);
    assert_eq!(compound_to_unicode(&compound), all_unicode);
    assert_eq!(
        auto_detect_encoding(&compound),
        TextEncoding::UnicodeCompound
    );

    let vni = unicode_to_vni(&all_unicode);
    assert_eq!(vni_to_unicode(&vni), all_unicode);
    assert_eq!(auto_detect_encoding(&vni), TextEncoding::VniWindows);

    let tcvn = unicode_to_tcvn3(&lower_tcvn_sample);
    assert_eq!(tcvn3_to_unicode(&tcvn), lower_tcvn_sample);
    assert_eq!(auto_detect_encoding(&tcvn), TextEncoding::Tcvn3);
}

#[test]
fn converter_viqr_roundtrip_phrase() {
    let phrase = "Tiếng Việt thân yêu — Độc lập, Tự do, Hạnh phúc";
    let viqr = unicode_to_viqr(phrase);
    assert_eq!(viqr_to_unicode(&viqr), phrase);
}

#[test]
fn converter_strip_accents_full() {
    let phrase = "Tiếng Việt thân yêu — Độc lập, Tự do, Hạnh phúc";
    assert_eq!(
        remove_vietnamese_accents(phrase),
        "Tieng Viet than yeu — Doc lap, Tu do, Hanh phuc"
    );
}

#[test]
fn converter_case_upper() {
    assert_eq!(
        transform_case("việt nam đệ nhất", CaseTransform::Upper),
        "VIỆT NAM ĐỆ NHẤT"
    );
}

#[test]
fn converter_case_lower() {
    assert_eq!(
        transform_case("VIỆT NAM ĐỆ NHẤT", CaseTransform::Lower),
        "việt nam đệ nhất"
    );
}

#[test]
fn converter_case_title() {
    assert_eq!(
        transform_case("cộng hòa xã hội", CaseTransform::TitleCase),
        "Cộng Hòa Xã Hội"
    );
}

#[test]
fn converter_case_unchanged() {
    assert_eq!(
        transform_case("Giữ Nguyên Hoa Thường", CaseTransform::Unchanged),
        "Giữ Nguyên Hoa Thường"
    );
}

#[test]
fn converter_auto_vni_to_unicode() {
    let sample = "Vieät Nam ñaát nöôùc";
    let vni = unicode_to_vni("Việt Nam đất nước");
    let _ = sample;
    assert_eq!(
        convert_text(
            &vni,
            TextEncoding::Auto,
            TextEncoding::Unicode,
            CaseTransform::Unchanged
        ),
        "Việt Nam đất nước"
    );
}

#[test]
fn converter_unicode_to_strip_and_upper() {
    assert_eq!(
        convert_text(
            "Hà Nội mùa thu",
            TextEncoding::Unicode,
            TextEncoding::StripAccents,
            CaseTransform::Upper
        ),
        "HA NOI MUA THU"
    );
}

#[test]
fn converter_compound_to_vni_and_back() {
    let uni = "Quốc gia Việt Nam — Đường phố Hà Nội";
    let comp = unicode_to_compound(uni);
    let vni = convert_text(
        &comp,
        TextEncoding::UnicodeCompound,
        TextEncoding::VniWindows,
        CaseTransform::Unchanged,
    );
    let back = convert_text(
        &vni,
        TextEncoding::VniWindows,
        TextEncoding::Unicode,
        CaseTransform::Unchanged,
    );
    assert_eq!(back, uni);
}

#[test]
fn retro_fix_01_telex_simple_sentence() {
    assert_eq!(
        retro_fix_vietnamese("tooi yeeu vieetj nam", InputMethod::Telex, false),
        "tôi yêu việt nam"
    );
}

#[test]
fn retro_fix_02_telex_title_and_punctuation() {
    assert_eq!(
        retro_fix_vietnamese("Chaof buoori sangs, Vieetj Nam!", InputMethod::Telex, false),
        "Chào buổi sáng, Việt Nam!"
    );
}

#[test]
fn retro_fix_03_telex_preserves_english_words() {
    assert_eq!(
        retro_fix_vietnamese(
            "tooi dungf Windows vaf GitHub treen laptop",
            InputMethod::Telex,
            false
        ),
        "tôi dùng Windows và GitHub trên laptop"
    );
}

#[test]
fn retro_fix_04_telex_uo_variants() {
    assert_eq!(
        retro_fix_vietnamese("dduowcj thuowng ruowuj", InputMethod::Telex, false),
        "được thương rượu"
    );
}

#[test]
fn retro_fix_05_telex_gi_and_qu() {
    assert_eq!(
        retro_fix_vietnamese("gias gif quyeenf quoocs", InputMethod::Telex, false),
        "giá gì quyền quốc"
    );
}

#[test]
fn retro_fix_06_telex_modern_orthography() {
    assert_eq!(
        retro_fix_vietnamese("hofa khoer thuyr", InputMethod::Telex, true),
        "hoà khoẻ thuỷ"
    );
}

#[test]
fn retro_fix_07_telex_traditional_orthography() {
    assert_eq!(
        retro_fix_vietnamese("hofa khoer thuyr", InputMethod::Telex, false),
        "hòa khỏe thủy"
    );
}

#[test]
fn retro_fix_08_telex_preserves_newlines_and_tabs() {
    assert_eq!(
        retro_fix_vietnamese("Ddoocj\tlaapj\nTuwj\tdo", InputMethod::Telex, false),
        "Độc\tlập\nTự\tdo"
    );
}

#[test]
fn retro_fix_09_telex_preserves_already_vietnamese() {
    assert_eq!(
        retro_fix_vietnamese("Tiếng Việt đã có dấu sẵn", InputMethod::Telex, false),
        "Tiếng Việt đã có dấu sẵn"
    );
}

#[test]
fn retro_fix_10_vni_sentence() {
    assert_eq!(
        retro_fix_vietnamese("toi6 yeu6 Vie65t Nam", InputMethod::Vni, false),
        "tôi yêu Việt Nam"
    );
}

#[test]
fn retro_fix_11_vni_d_stroke_and_horn() {
    assert_eq!(
        retro_fix_vietnamese("d9u7o75c d9o65c la65p", InputMethod::Vni, false),
        "được độc lập"
    );
}

#[test]
fn retro_fix_12_vni_preserves_standalone_numbers() {
    assert_eq!(
        retro_fix_vietnamese("Na8m 2026 Vie65t Nam", InputMethod::Vni, false),
        "Năm 2026 Việt Nam"
    );
}

#[test]
fn retro_fix_13_viqr_sentence() {
    assert_eq!(
        retro_fix_vietnamese("Vie^.t Nam - Tu+. do", InputMethod::Viqr, false),
        "Việt Nam - Tự do"
    );
}

#[test]
fn retro_fix_14_empty_string() {
    assert_eq!(retro_fix_vietnamese("", InputMethod::Telex, false), "");
}

#[test]
fn capslock_01_inverted_vietnamese_phrase() {
    assert_eq!(
        fix_inverted_capslock("xIN CHÀO mỌI nGƯỜI"),
        "Xin chào mọi người"
    );
}

#[test]
fn capslock_02_inverted_english_word() {
    assert_eq!(fix_inverted_capslock("hELLO wORLD"), "Hello world");
}

#[test]
fn capslock_03_multi_sentence_inverted() {
    assert_eq!(
        fix_inverted_capslock("xIN CHÀO. hÔM NAY TRỜI ĐẸP!"),
        "Xin chào. Hôm nay trời đẹp!"
    );
}

#[test]
fn capslock_04_all_caps_sentence_to_sentence_case() {
    assert_eq!(
        fix_inverted_capslock("CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM"),
        "Cộng hòa xã hội chủ nghĩa việt nam"
    );
}

#[test]
fn capslock_05_single_all_caps_word_to_lower() {
    assert_eq!(fix_inverted_capslock("VIỆT"), "việt");
}

#[test]
fn capslock_06_single_lower_word_toggles_to_upper() {
    assert_eq!(fix_inverted_capslock("việt"), "VIỆT");
}

#[test]
fn capslock_07_empty_string() {
    assert_eq!(fix_inverted_capslock(""), "");
}

#[test]
fn capslock_08_digits_and_punctuation_only() {
    assert_eq!(fix_inverted_capslock("2026-12-15!"), "2026-12-15!");
}

#[test]
fn macro_01_dynamic_date_placeholder() {
    let dt = sample_dt(2);
    assert_eq!(
        expand_dynamic_placeholders("Ngày {date}", &dt),
        "Ngày 15/12/2026"
    );
}

#[test]
fn macro_02_dynamic_iso_date_placeholder() {
    let dt = sample_dt(2);
    assert_eq!(expand_dynamic_placeholders("{iso_date}", &dt), "2026-12-15");
}

#[test]
fn macro_03_dynamic_time_placeholder() {
    let dt = sample_dt(2);
    assert_eq!(expand_dynamic_placeholders("{time}", &dt), "09:05");
}

#[test]
fn macro_04_dynamic_datetime_placeholder() {
    let dt = sample_dt(2);
    assert_eq!(
        expand_dynamic_placeholders("{datetime}", &dt),
        "15/12/2026 09:05"
    );
}

#[test]
fn macro_05_weekdays_all_seven_days() {
    assert_eq!(vietnamese_weekday_name(0), "Chủ Nhật");
    assert_eq!(vietnamese_weekday_name(1), "Thứ Hai");
    assert_eq!(vietnamese_weekday_name(2), "Thứ Ba");
    assert_eq!(vietnamese_weekday_name(3), "Thứ Tư");
    assert_eq!(vietnamese_weekday_name(4), "Thứ Năm");
    assert_eq!(vietnamese_weekday_name(5), "Thứ Sáu");
    assert_eq!(vietnamese_weekday_name(6), "Thứ Bảy");
}

#[test]
fn macro_06_combined_weekday_and_date() {
    let dt = sample_dt(5);
    assert_eq!(
        expand_dynamic_placeholders("Hà Nội, {weekday_vn} ngày {date} lúc {time}", &dt),
        "Hà Nội, Thứ Sáu ngày 15/12/2026 lúc 09:05"
    );
}

#[test]
fn macro_07_default_slash_date_trigger() {
    let cfg = AppConfig::default();
    let dt = sample_dt(2);
    let trig = concat!("/", "/date");
    assert_eq!(
        expand_macro_at_time(trig, &cfg.macros, &dt),
        Some("15/12/2026".to_string())
    );
}

#[test]
fn macro_08_default_slash_now_trigger() {
    let cfg = AppConfig::default();
    let dt = sample_dt(2);
    let trig = concat!("/", "/now");
    assert_eq!(
        expand_macro_at_time(trig, &cfg.macros, &dt),
        Some("15/12/2026 09:05".to_string())
    );
}

#[test]
fn macro_09_default_slash_day_trigger() {
    let cfg = AppConfig::default();
    let dt = sample_dt(0);
    let trig = concat!("/", "/day");
    assert_eq!(
        expand_macro_at_time(trig, &cfg.macros, &dt),
        Some("Chủ Nhật".to_string())
    );
}

#[test]
fn macro_10_default_slash_vn_via_input_engine() {
    let cfg = AppConfig::default();
    let mut eng = InputEngine::new();
    let seq = format!("{} ", concat!("/", "/vn"));
    assert_eq!(eng.simulate_typing(&seq, &cfg), "Việt Nam ");
}

#[test]
fn macro_11_smart_casing_and_english_mode() {
    let mut cfg = AppConfig::default();
    cfg.upsert_macro("wfh", "work from home");

    let mut eng = InputEngine::new();
    assert_eq!(
        eng.simulate_typing("vn VN tphcm, wfh! ", &cfg),
        "Việt Nam VIỆT NAM Thành phố Hồ Chí Minh, work from home! "
    );

    cfg.vietnamese_enabled = false;
    cfg.macro_in_english_mode = false;
    assert_eq!(eng.simulate_typing("vn ", &cfg), "vn ");

    cfg.macro_in_english_mode = true;
    assert_eq!(eng.simulate_typing("vn ", &cfg), "Việt Nam ");
}

#[test]
fn macro_12_disabled_entry_ignored() {
    let macros = vec![MacroEntry {
        trigger: "abc".to_string(),
        expansion: "Alpha Beta".to_string(),
        enabled: false,
    }];
    let dt = sample_dt(1);
    assert_eq!(expand_macro_at_time("abc", &macros, &dt), None);
}

#[test]
fn macro_13_empty_candidate_returns_none() {
    let cfg = AppConfig::default();
    let dt = sample_dt(1);
    assert_eq!(expand_macro_at_time("", &cfg.macros, &dt), None);
}

#[test]
fn macro_14_symbolic_prefix_resets_when_not_matched() {
    let cfg = AppConfig::default();
    let mut eng = InputEngine::new();
    let seq = format!("{} ", concat!("/", "/unknown"));
    assert_eq!(eng.simulate_typing(&seq, &cfg), seq);
}

#[test]
fn hw_01_discrete_gpu_ac_high_ram_selects_high_quality() {
    let specs = make_hw_specs(
        "NVIDIA GeForce RTX 4060",
        8192,
        true,
        false,
        16,
        16384,
        false,
        10,
        0,
    );
    assert_eq!(
        select_optimal_profile(&specs),
        PerformanceProfile::HighQuality
    );
}

#[test]
fn hw_02_discrete_gpu_on_battery_selects_balanced() {
    let specs = make_hw_specs(
        "NVIDIA GeForce RTX 4060",
        8192,
        true,
        false,
        16,
        16384,
        true,
        10,
        0,
    );
    assert_eq!(select_optimal_profile(&specs), PerformanceProfile::Balanced);
}

#[test]
fn hw_03_discrete_gpu_under_8gb_ram_selects_balanced() {
    let specs = make_hw_specs(
        "AMD Radeon RX 570",
        4096,
        true,
        false,
        8,
        6144,
        false,
        10,
        0,
    );
    assert_eq!(select_optimal_profile(&specs), PerformanceProfile::Balanced);
}

#[test]
fn hw_04_igpu_mid_ram_selects_balanced() {
    let specs = make_hw_specs(
        "Intel Iris Xe Graphics",
        128,
        false,
        false,
        8,
        8192,
        false,
        10,
        0,
    );
    assert_eq!(select_optimal_profile(&specs), PerformanceProfile::Balanced);
}

#[test]
fn hw_05_low_ram_under_4gb_selects_ultra_light() {
    let specs = make_hw_specs(
        "Intel HD Graphics",
        128,
        false,
        false,
        4,
        2048,
        false,
        10,
        0,
    );
    assert_eq!(
        select_optimal_profile(&specs),
        PerformanceProfile::UltraLight
    );
}

#[test]
fn hw_06_dual_core_cpu_selects_ultra_light() {
    let specs = make_hw_specs(
        "Intel HD Graphics",
        128,
        false,
        false,
        2,
        8192,
        false,
        10,
        0,
    );
    assert_eq!(
        select_optimal_profile(&specs),
        PerformanceProfile::UltraLight
    );
}

#[test]
fn hw_07_basic_display_driver_selects_ultra_light() {
    let specs = make_hw_specs(
        "Microsoft Basic Display Driver",
        0,
        false,
        true,
        8,
        16384,
        false,
        10,
        0,
    );
    assert_eq!(
        select_optimal_profile(&specs),
        PerformanceProfile::UltraLight
    );
}

#[test]
fn hw_08_legacy_win7_igpu_selects_ultra_light() {
    let specs = make_hw_specs("Intel HD 3000", 64, false, false, 4, 8192, false, 6, 1);
    assert_eq!(
        select_optimal_profile(&specs),
        PerformanceProfile::UltraLight
    );
}

#[test]
fn hw_09_classify_nvidia_discrete() {
    assert_eq!(
        classify_gpu_adapter("NVIDIA GeForce GTX 1650", 0x10DE, 4096),
        (true, false)
    );
}

#[test]
fn hw_10_classify_amd_discrete() {
    assert_eq!(
        classify_gpu_adapter("AMD Radeon RX 6600", 0x1002, 8192),
        (true, false)
    );
}

#[test]
fn hw_11_classify_vmware_virtual() {
    assert_eq!(
        classify_gpu_adapter("VMware SVGA 3D", 0x15AD, 128),
        (false, true)
    );
}

#[test]
fn hw_12_classify_microsoft_basic_vendor() {
    assert_eq!(
        classify_gpu_adapter("Microsoft Basic Render Driver", 0x1414, 0),
        (false, true)
    );
}

#[test]
fn hw_13_classify_intel_igpu() {
    assert_eq!(
        classify_gpu_adapter("Intel(R) UHD Graphics 620", 0x8086, 128),
        (false, false)
    );
}

#[test]
fn hw_14_preference_overrides_auto() {
    assert_eq!(
        resolve_effective_profile(PerformancePreference::Auto, PerformanceProfile::UltraLight),
        PerformanceProfile::UltraLight
    );
    assert_eq!(
        resolve_effective_profile(
            PerformancePreference::HighQuality,
            PerformanceProfile::UltraLight
        ),
        PerformanceProfile::HighQuality
    );
    assert_eq!(
        resolve_effective_profile(
            PerformancePreference::Balanced,
            PerformanceProfile::HighQuality
        ),
        PerformanceProfile::Balanced
    );
    assert_eq!(
        resolve_effective_profile(
            PerformancePreference::UltraLight,
            PerformanceProfile::HighQuality
        ),
        PerformanceProfile::UltraLight
    );
}

#[test]
fn hw_15_profile_animation_and_corner_flags() {
    assert!(PerformanceProfile::HighQuality.allows_fade_animation());
    assert!(PerformanceProfile::HighQuality.allows_rounded_corners());
    assert!(PerformanceProfile::Balanced.allows_fade_animation());
    assert!(!PerformanceProfile::UltraLight.allows_fade_animation());
    assert!(!PerformanceProfile::UltraLight.allows_rounded_corners());
}

#[test]
fn hw_16_fade_frame_interval_matches_hz() {
    assert_eq!(
        PerformanceProfile::HighQuality.fade_frame_interval_ms(60),
        16
    );
    assert_eq!(
        PerformanceProfile::HighQuality.fade_frame_interval_ms(144),
        8
    );
    assert_eq!(PerformanceProfile::Balanced.fade_frame_interval_ms(144), 28);
    assert_eq!(PerformanceProfile::UltraLight.fade_frame_interval_ms(60), 0);
}

#[test]
fn hw_17_report_summary_line_contains_profile_and_ram() {
    let specs = make_hw_specs("Intel Iris Xe", 128, false, false, 8, 8192, false, 10, 0);
    let report = HardwareReport {
        recommended_profile: select_optimal_profile(&specs),
        specs,
    };
    let line = report.summary_line(PerformancePreference::Auto);
    assert!(line.contains("GPU: Intel Iris Xe"));
    assert!(line.contains("RAM: 4.0/8.0 GB"));
    assert!(line.contains("Chất lượng: Tự động: Cân bằng"));
}

#[test]
fn hw_18_low_available_ram_under_1200mb_selects_ultra_light() {
    let mut specs = make_hw_specs(
        "NVIDIA GeForce RTX 4060",
        8192,
        true,
        false,
        16,
        16384,
        false,
        10,
        0,
    );
    specs.avail_ram_mb = 900;
    assert_eq!(
        select_optimal_profile(&specs),
        PerformanceProfile::UltraLight
    );
}

#[test]
fn hw_19_battery_saver_forces_ultra_light() {
    let mut specs = make_hw_specs(
        "NVIDIA GeForce RTX 4060",
        8192,
        true,
        false,
        16,
        16384,
        true,
        10,
        0,
    );
    specs.battery_saver = true;
    assert_eq!(
        select_optimal_profile(&specs),
        PerformanceProfile::UltraLight
    );
}

#[test]
fn hw_20_low_vram_under_512mb_selects_ultra_light() {
    let mut specs = make_hw_specs("Legacy GPU", 256, false, false, 8, 8192, false, 10, 0);
    specs.shared_vram_mb = 256;
    assert_eq!(
        select_optimal_profile(&specs),
        PerformanceProfile::UltraLight
    );
}

#[test]
fn hw_21_dgpu_mid_avail_ram_between_1200_and_2560_selects_balanced() {
    let mut specs = make_hw_specs(
        "NVIDIA GeForce RTX 3060",
        6144,
        true,
        false,
        12,
        8192,
        false,
        10,
        0,
    );
    specs.avail_ram_mb = 2000;
    assert_eq!(select_optimal_profile(&specs), PerformanceProfile::Balanced);
}

#[test]
fn hw_22_orb_supersample_and_shadow_match_profile() {
    assert_eq!(PerformanceProfile::HighQuality.orb_supersample_grid(), 4);
    assert_eq!(PerformanceProfile::Balanced.orb_supersample_grid(), 2);
    assert_eq!(PerformanceProfile::UltraLight.orb_supersample_grid(), 1);
    assert!(PerformanceProfile::HighQuality.allows_orb_shadow());
    assert!(!PerformanceProfile::Balanced.allows_orb_shadow());
    assert!(!PerformanceProfile::UltraLight.allows_orb_shadow());
}

#[test]
fn orb_01_diameters_at_96_and_144_dpi() {
    assert_eq!(orb_diameter_px(OrbSize::Small, 96), 24);
    assert_eq!(orb_diameter_px(OrbSize::Medium, 96), 30);
    assert_eq!(orb_diameter_px(OrbSize::Large, 96), 36);
    assert_eq!(orb_diameter_px(OrbSize::Medium, 144), 45);
}

#[test]
fn orb_02_click_vs_drag_threshold_4px() {
    assert!(!is_drag_gesture(100, 100, 103, 102));
    assert!(is_drag_gesture(100, 100, 104, 100));
    assert!(is_drag_gesture(100, 100, 100, 96));
}

#[test]
fn orb_03_magnetic_edge_snap() {
    assert_eq!(snap_orb_x_to_edge(12, 54, 0, 1920, 24, 8), 8);
    assert_eq!(snap_orb_x_to_edge(1855, 54, 0, 1920, 24, 8), 1858);
    assert_eq!(snap_orb_x_to_edge(500, 54, 0, 1920, 24, 8), 500);
}

#[test]
fn orb_04_idle_alpha_dim_and_wake() {
    let ghost_alpha = idle_orb_alpha(OrbIdleOpacity::Ghost78, false, false, false, true);
    assert_eq!(ghost_alpha, 58);
    assert!(ghost_alpha <= 64);
    assert_eq!(
        idle_orb_alpha(OrbIdleOpacity::Half50, false, false, false, true),
        128
    );
    assert_eq!(
        idle_orb_alpha(OrbIdleOpacity::Full100, false, false, false, true),
        255
    );
    assert_eq!(
        idle_orb_alpha(OrbIdleOpacity::Ghost78, true, false, false, true),
        255
    );
    assert_eq!(
        idle_orb_alpha(OrbIdleOpacity::Ghost78, false, true, false, true),
        255
    );
    assert_eq!(
        idle_orb_alpha(OrbIdleOpacity::Ghost78, false, false, true, true),
        255
    );
    assert_eq!(
        idle_orb_alpha(OrbIdleOpacity::Ghost78, false, false, false, false),
        255
    );
    assert_eq!(ORB_IDLE_DELAY_MS, 2200);
    assert_eq!(ORB_TOGGLE_FLASH_MS, 1200);
    assert!(fade_step_delta(58) > 0);
    assert_eq!(fade_step_delta(255), 0);
}

#[test]
fn orb_05_size_enum_cycle_and_default_autostart() {
    let cfg = AppConfig::default();
    assert!(cfg.autostart_windows);
    assert_eq!(cfg.orb_size, OrbSize::Medium);
    assert_eq!(cfg.orb_idle_opacity, OrbIdleOpacity::Ghost78);
    assert_eq!(OrbSize::Small.next(), OrbSize::Medium);
    assert_eq!(OrbSize::Medium.next(), OrbSize::Large);
    assert_eq!(OrbSize::Large.next(), OrbSize::Small);
    assert_eq!(OrbIdleOpacity::Ghost78.next(), OrbIdleOpacity::Half50);
    assert_eq!(OrbIdleOpacity::Half50.next(), OrbIdleOpacity::Full100);
    assert_eq!(OrbIdleOpacity::Full100.next(), OrbIdleOpacity::Ghost78);
}

#[cfg(feature = "auto-clicker")]
#[test]
fn clicker_01_interval_safety_floor_10ms() {
    assert_eq!(clamp_safe_interval_ms(0), MIN_SAFE_INTERVAL_MS);
    assert_eq!(clamp_safe_interval_ms(5), MIN_SAFE_INTERVAL_MS);
    assert_eq!(clamp_safe_interval_ms(10), 10);
    assert_eq!(clamp_safe_interval_ms(250), 250);
    assert_eq!(clamp_safe_interval_ms(99_999_999), MAX_SAFE_INTERVAL_MS);
}

#[cfg(feature = "auto-clicker")]
#[test]
fn clicker_02_repeat_count_boundaries() {
    assert!(should_continue_clicking(0, 0));
    assert!(should_continue_clicking(0, 10_000));
    assert!(should_continue_clicking(3, 0));
    assert!(should_continue_clicking(3, 2));
    assert!(!should_continue_clicking(3, 3));
}

#[cfg(feature = "auto-clicker")]
#[test]
fn clicker_03_events_per_cycle() {
    assert_eq!(events_per_cycle(false), 2);
    assert_eq!(events_per_cycle(true), 4);
}

#[cfg(feature = "auto-clicker")]
#[test]
fn clicker_04_job_from_config_clamps_unsafe_interval() {
    let cfg = AppConfig {
        clicker_button: ClickButtonPref::Right,
        clicker_double: true,
        clicker_interval_ms: 1,
        clicker_repeat_count: 50,
        clicker_fixed_location: true,
        clicker_x: 320,
        clicker_y: 240,
        ..AppConfig::default()
    };
    let job = AutoClickerJob::from_config(&cfg);
    assert_eq!(job.interval_ms, MIN_SAFE_INTERVAL_MS);
    assert_eq!(job.button, ClickButtonPref::Right);
    assert!(job.double_click);
    assert_eq!(job.repeat_count, 50);
    assert!(job.fixed_location);
    assert_eq!((job.target_x, job.target_y), (320, 240));
}

#[cfg(feature = "auto-clicker")]
#[test]
fn clicker_05_hotkey_cycles_f6_to_f10() {
    let mut cfg = AppConfig::default();
    assert!(!cfg.clicker_hotkey_enabled);
    assert_eq!(cfg.clicker_hotkey_label(), "F6");
    cfg.cycle_clicker_hotkey();
    assert_eq!(cfg.clicker_hotkey_label(), "F7");
    cfg.cycle_clicker_hotkey();
    assert_eq!(cfg.clicker_hotkey_label(), "F8");
    cfg.cycle_clicker_hotkey();
    assert_eq!(cfg.clicker_hotkey_label(), "F9");
    cfg.cycle_clicker_hotkey();
    assert_eq!(cfg.clicker_hotkey_label(), "F10");
    cfg.cycle_clicker_hotkey();
    assert_eq!(cfg.clicker_hotkey_label(), "F6");
}

#[cfg(feature = "auto-clicker")]
#[test]
fn clicker_06_button_pref_cycles() {
    assert_eq!(ClickButtonPref::Left.next(), ClickButtonPref::Right);
    assert_eq!(ClickButtonPref::Right.next(), ClickButtonPref::Middle);
    assert_eq!(ClickButtonPref::Middle.next(), ClickButtonPref::Left);
}

#[test]
fn clipboard_01_rejects_sensitive_password_manager_items() {
    let mut hist = Vec::new();
    assert!(!push_ram_clipboard_item(
        &mut hist,
        "MySecretPass123!",
        true
    ));
    assert!(hist.is_empty());
}

#[test]
fn clipboard_02_rejects_empty_and_oversized() {
    let mut hist = Vec::new();
    assert!(!push_ram_clipboard_item(&mut hist, "   \t\n  ", false));
    let huge = "a".repeat(40_000);
    assert!(!push_ram_clipboard_item(&mut hist, &huge, false));
    assert!(hist.is_empty());
}

#[test]
fn clipboard_03_deduplicates_and_moves_to_front() {
    let mut hist = Vec::new();
    assert!(push_ram_clipboard_item(&mut hist, "alpha", false));
    assert!(push_ram_clipboard_item(&mut hist, "beta", false));
    assert!(push_ram_clipboard_item(&mut hist, "alpha", false));
    assert_eq!(hist, vec!["alpha".to_string(), "beta".to_string()]);
}

#[test]
fn clipboard_04_evicts_at_20_items_and_wipes_cleanly() {
    let mut hist = Vec::new();
    for i in 0..25 {
        assert!(push_ram_clipboard_item(
            &mut hist,
            &format!("item-{}", i),
            false
        ));
    }
    assert_eq!(hist.len(), MAX_CLIPBOARD_HISTORY);
    assert_eq!(hist[0], "item-24");
    assert_eq!(hist[19], "item-5");

    wipe_ram_clipboard_history(&mut hist);
    assert!(hist.is_empty());
}

#[test]
fn stats_01_initial_state() {
    let s = TypingStats::new();
    assert_eq!(s.total_words, 0);
    assert_eq!(s.wpm_at(1_000), 0);
    assert_eq!(s.vietnamese_percentage(), 100);
}

#[test]
fn stats_02_rolling_wpm_and_percentage() {
    let mut s = TypingStats::new();
    for i in 0..30 {
        s.record_word_at(1000 + (i % 10), 4, i % 4 != 0);
    }
    assert_eq!(s.total_words, 30);
    assert_eq!(s.wpm_at(1009), 180);
    assert_eq!(s.vietnamese_percentage(), 73);
}

#[test]
fn stats_03_wpm_decays_after_60_seconds() {
    let mut s = TypingStats::new();
    for _ in 0..10 {
        s.record_word_at(500, 5, true);
    }
    assert!(s.wpm_at(510) > 0);
    assert_eq!(s.wpm_at(600), 0);
    assert_eq!(s.total_words, 10);
}

#[test]
fn stats_04_macro_and_retro_fix_counters_and_reset() {
    let mut s = TypingStats::new();
    s.record_macro_expansion(8);
    s.record_retro_fix();
    assert_eq!(s.macros_expanded, 1);
    assert_eq!(s.retro_fixes, 1);
    assert_eq!(s.total_words, 1);

    s.reset();
    assert_eq!(s.total_words, 0);
    assert_eq!(s.macros_expanded, 0);
    assert_eq!(s.retro_fixes, 0);
}

#[test]
fn config_01_ini_roundtrip_all_v2_fields() {
    let mut cfg = AppConfig {
        vietnamese_enabled: false,
        input_method: InputMethod::Vni,
        charset: OutputCharset::VniWindows,
        toggle_shortcut: ToggleShortcut::AltZ,
        modern_orthography: true,
        free_tone_marking: false,
        auto_restore_english: true,
        w_as_u_horn_shortcut: false,
        macro_enabled: true,
        macro_in_english_mode: true,
        smart_per_app_memory: true,
        show_floating_bar: false,
        show_accent_popup: true,
        show_caret_indicator: false,
        show_wpm_on_floating_bar: false,
        auto_english_in_fullscreen: false,
        suspend_hook_in_games: false,
        performance_preference: PerformancePreference::UltraLight,
        orb_idle_opacity: OrbIdleOpacity::Half50,
        elder_large_ui: true,
        autostart_windows: false,
        theme_mode: ThemeMode::Dark,
        floating_x: 420,
        floating_y: 680,
        ..AppConfig::default()
    };
    cfg.upsert_macro("pipe", "A|B=C\\D");
    cfg.set_app_mode("Code.exe", false);
    cfg.set_app_mode("WINWORD.EXE", true);
    assert!(cfg.add_game_exclusion("MyCustomGame.exe"));
    #[cfg(feature = "auto-clicker")]
    {
        cfg.clicker_hotkey_enabled = true;
        cfg.clicker_button = ClickButtonPref::Middle;
        cfg.clicker_double = true;
        cfg.clicker_interval_ms = 45;
        cfg.clicker_repeat_count = 100;
        cfg.clicker_fixed_location = true;
        cfg.clicker_x = 880;
        cfg.clicker_y = 440;
        cfg.clicker_hotkey_vk = 0x77;
    }

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let tmp_path = manifest_dir
        .join("target")
        .join("test-tmp")
        .join("test_config_v2.ini");
    cfg.save_to_path(&tmp_path)
        .expect("save config inside target/test-tmp");
    let loaded = AppConfig::load_from_path(&tmp_path).expect("load config from target/test-tmp");
    let _ = fs::remove_file(&tmp_path);

    assert_eq!(loaded, cfg);
    assert_eq!(loaded.get_app_mode("code.exe"), Some(false));
    assert_eq!(loaded.get_app_mode("winword.exe"), Some(true));
}

#[test]
fn config_02_json_export_import_roundtrip() {
    let mut cfg = AppConfig {
        input_method: InputMethod::Viqr,
        performance_preference: PerformancePreference::HighQuality,
        orb_size: OrbSize::Large,
        orb_idle_opacity: OrbIdleOpacity::Full100,
        ..AppConfig::default()
    };
    #[cfg(feature = "auto-clicker")]
    {
        cfg.clicker_interval_ms = 75;
    }
    cfg.upsert_macro("sig", "Trân trọng,\n\"Team\" \\ v2.0");

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let json_path = manifest_dir
        .join("target")
        .join("test-tmp")
        .join("profile_v2.json");
    cfg.export_json_to_path(&json_path).expect("export json");
    let restored = AppConfig::import_json_from_path(&json_path).expect("import json");
    let _ = fs::remove_file(&json_path);

    assert_eq!(restored, cfg);
}

#[test]
fn config_03_json_invalid_rejected() {
    assert!(AppConfig::from_json_str("not json").is_err());
    assert!(AppConfig::from_json_str("{\"app\": \"x\"}").is_err());
}

#[test]
fn config_04_per_app_eviction_and_macro_crud() {
    let mut cfg = AppConfig::default();
    for i in 0..140 {
        cfg.set_app_mode(&format!("app_{}.exe", i), i % 2 == 0);
    }
    assert_eq!(cfg.per_app_modes.len(), 128);
    assert_eq!(cfg.get_app_mode("app_0.exe"), None);
    assert_eq!(cfg.get_app_mode("app_139.exe"), Some(false));

    assert!(!cfg.upsert_macro("bad space", "val"));
    assert!(!cfg.upsert_macro("", "val"));
    assert!(cfg.upsert_macro("ok", "Ổn áp"));
    let idx = cfg.macros.len() - 1;
    assert!(cfg.toggle_macro(idx));
    assert!(!cfg.macros[idx].enabled);
    assert!(cfg.remove_macro(idx));
}

#[test]
fn config_05_game_exclusions_and_legacy_clicker_ini_ignored() {
    let legacy_ini = "\
[General]\n\
suspend_hook_in_games=false\n\
clicker_hotkey_enabled=true\n\
clicker_interval_ms=25\n\
[GameExclusions]\n\
exe_0=CustomRPG.exe\n\
exe_1=customrpg.exe\n";
    let mut cfg = AppConfig::from_ini_str(legacy_ini);
    assert!(!cfg.suspend_hook_in_games);
    assert_eq!(cfg.game_exclusions, vec!["customrpg.exe".to_string()]);
    assert!(!cfg.add_game_exclusion("customrpg.exe"));
    assert!(!cfg.add_game_exclusion("bad space.exe"));
    assert!(cfg.add_game_exclusion("SpaceSim.EXE"));
    assert_eq!(cfg.game_exclusions.len(), 2);
    assert!(cfg.remove_game_exclusion(0));
    assert_eq!(cfg.game_exclusions, vec!["spacesim.exe".to_string()]);
}

#[test]
fn secure_mem_01_zeroes_bytes_strings_and_vecs() {
    let mut bytes = [0xAAu8, 0x55, 0xFF, 0x12];
    secure_zero_bytes(&mut bytes);
    assert_eq!(bytes, [0, 0, 0, 0]);

    let mut secret = String::from("MatKhauBiMat123!");
    secure_zero_string(&mut secret);
    assert!(secret.is_empty());

    let mut vec_buf = vec![10u32, 20, 30];
    secure_zero_vec(&mut vec_buf, 0);
    assert!(vec_buf.is_empty());
}

#[test]
fn game_mode_01_protected_process_and_hook_suspension() {
    let custom = vec!["mygame.exe".to_string()];
    assert!(is_protected_game_process(
        "VALORANT-Win64-Shipping.exe",
        &[]
    ));
    assert!(is_protected_game_process("League of Legends.exe", &[]));
    assert!(is_protected_game_process("mygame.exe", &custom));
    assert!(!is_protected_game_process("notepad.exe", &custom));

    assert_eq!(
        evaluate_game_mode_directive(false, true, true),
        GameHookDirective::SuspendForGame
    );
    assert_eq!(
        evaluate_game_mode_directive(true, false, true),
        GameHookDirective::SuspendForGame
    );
    assert_eq!(
        evaluate_game_mode_directive(true, true, false),
        GameHookDirective::KeepActive
    );
    assert_eq!(
        evaluate_game_mode_directive(false, false, true),
        GameHookDirective::KeepActive
    );
}

#[test]
fn game_mode_02_productivity_fullscreen_keeps_hook_active() {
    assert!(is_known_desktop_productivity_app("chrome.exe"));
    assert!(is_known_desktop_productivity_app("MSEdge.EXE"));
    assert!(is_known_desktop_productivity_app("Code.exe"));
    assert!(is_known_desktop_productivity_app("POWERPNT.EXE"));
    assert!(!is_known_desktop_productivity_app("valorant.exe"));
    assert!(!is_known_desktop_productivity_app("unknown_dx12_game.exe"));

    let f11_in_browser_game_fs = false;
    assert_eq!(
        evaluate_game_mode_directive(f11_in_browser_game_fs, false, true),
        GameHookDirective::KeepActive
    );

    let unknown_game_fs = true;
    assert_eq!(
        evaluate_game_mode_directive(unknown_game_fs, false, true),
        GameHookDirective::SuspendForGame
    );
}

#[test]
fn sender_01_injection_strategy_and_atomic_batch() {
    assert_eq!(
        classify_injection_strategy("chrome.exe"),
        InjectionStrategy::ChromiumOmnibox
    );
    assert_eq!(
        classify_injection_strategy("WindowsTerminal.exe"),
        InjectionStrategy::TerminalSafe
    );
    assert_eq!(
        classify_injection_strategy("notepad.exe"),
        InjectionStrategy::StandardBatch
    );

    assert_eq!(hardware_scan_code_for_vk(0x08), 0x0E);
    assert_eq!(hardware_scan_code_for_vk(0x0D), 0x1C);
    let batch = build_replacement_inputs(2, "Việt", InjectionStrategy::ChromiumOmnibox);
    assert_eq!(batch.len(), 12);
    // SAFETY: Union variant `ki` was initialized for `INPUT_KEYBOARD` events.
    unsafe {
        assert_eq!(batch[0].u.ki.w_vk, 0x08);
        assert_eq!(batch[0].u.ki.w_scan, 0x0E);
    }
}

#[cfg(windows)]
#[test]
fn win32_abi_struct_sizes_and_key_translation() {
    use vietnamese_for_window::platform::hook::translate_vk_to_char;
    use vietnamese_for_window::platform::{GUITHREADINFO, INPUT, MONITORINFO, NOTIFYICONDATAW};

    if cfg!(target_pointer_width = "64") {
        assert_eq!(std::mem::size_of::<INPUT>(), 40);
        assert_eq!(std::mem::size_of::<NOTIFYICONDATAW>(), 976);
        assert_eq!(std::mem::size_of::<GUITHREADINFO>(), 72);
    } else {
        assert_eq!(std::mem::size_of::<INPUT>(), 28);
        assert_eq!(std::mem::size_of::<NOTIFYICONDATAW>(), 956);
        assert_eq!(std::mem::size_of::<GUITHREADINFO>(), 48);
    }
    assert_eq!(std::mem::size_of::<MONITORINFO>(), 40);

    assert_eq!(translate_vk_to_char(0x41, false, false), Some('a'));
    assert_eq!(translate_vk_to_char(0x41, true, false), Some('A'));
    assert_eq!(translate_vk_to_char(0x41, false, true), Some('A'));
    assert_eq!(translate_vk_to_char(0x41, true, true), Some('a'));
    assert_eq!(translate_vk_to_char(0x36, true, false), Some('^'));
    assert_eq!(translate_vk_to_char(0x39, true, false), Some('('));
}

#[test]
fn performance_keystroke_latency_under_half_millisecond() {
    let cfg = AppConfig::default();
    let mut engine = InputEngine::new();
    let sample = "Coongj hofa Xax hooij Chur nghiax Vieetj Nam dduowcj laapj trinhf bawngf Rust ";
    let iterations = 150usize;
    let total_keys = sample.chars().count() * iterations;

    let start = Instant::now();
    for _ in 0..iterations {
        let out = engine.simulate_typing(sample, &cfg);
        assert!(!out.is_empty());
    }
    let elapsed = start.elapsed();
    let avg_ms = elapsed.as_secs_f64() * 1000.0 / (total_keys as f64);
    assert!(
        avg_ms < 0.5,
        "Average keystroke latency {} ms exceeded 0.5 ms limit",
        avg_ms
    );
}

#[test]
fn strict_zero_comment_policy_across_repository() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let mut rust_files = Vec::new();
    rust_files.push(root.join("build.rs"));
    collect_files_with_ext(&root.join("src"), "rs", &mut rust_files);
    collect_files_with_ext(&root.join("tests"), "rs", &mut rust_files);

    for path in rust_files {
        let src = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("Failed reading {}: {}", path.display(), e));
        assert!(
            !rust_source_contains_comment(&src),
            "Comment violation found in Rust file: {}",
            path.display()
        );
    }

    let hash_checked_files = [
        root.join("Cargo.toml"),
        root.join(".cargo").join("config.toml"),
        root.join(".gitignore"),
        root.join(".github").join("workflows").join("ci.yml"),
        root.join(".github").join("workflows").join("release.yml"),
        root.join("installer").join("build-installer.ps1"),
    ];
    for path in &hash_checked_files {
        let content = fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("Failed reading {}: {}", path.display(), e));
        for (line_no, line) in content.lines().enumerate() {
            assert!(
                !line.trim_start().starts_with('#'),
                "Hash comment found in {} at line {}",
                path.display(),
                line_no + 1
            );
        }
    }

    let iss_path = root.join("installer").join("vietnamese-for-window.iss");
    let iss_content = fs::read_to_string(&iss_path).expect("Failed reading .iss installer");
    for (line_no, line) in iss_content.lines().enumerate() {
        let trimmed = line.trim_start();
        assert!(
            !trimmed.starts_with(';'),
            "Semicolon comment found in {} at line {}",
            iss_path.display(),
            line_no + 1
        );
    }
}

fn collect_files_with_ext(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                collect_files_with_ext(&p, ext, out);
            } else if p.extension().and_then(|s| s.to_str()) == Some(ext) {
                out.push(p);
            }
        }
    }
}

fn rust_source_contains_comment(source: &str) -> bool {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut in_string = false;
    let mut in_char = false;

    while i < len {
        let b = bytes[i];
        if in_string {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if in_char {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == b'\'' {
                in_char = false;
            }
            i += 1;
            continue;
        }

        if b == b'"' {
            in_string = true;
            i += 1;
            continue;
        }

        if b == b'\'' {
            if i + 2 < len && bytes[i + 1] != b'\\' && bytes[i + 2] == b'\'' {
                in_char = true;
                i += 1;
                continue;
            }
            if i + 3 < len && bytes[i + 1] == b'\\' && bytes[i + 3] == b'\'' {
                in_char = true;
                i += 1;
                continue;
            }
        }

        if b == b'/' && i + 1 < len {
            if bytes[i + 1] == b'/' {
                let tail = &source[i..];
                if tail.starts_with("// SAFETY:") {
                    while i < len && bytes[i] != b'\n' {
                        i += 1;
                    }
                    continue;
                }
                return true;
            }
            if bytes[i + 1] == b'*' {
                return true;
            }
        }

        i += 1;
    }

    false
}
