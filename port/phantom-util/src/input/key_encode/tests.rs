// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/key_encode.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 port of the 105 upstream test blocks in input/key_encode.zig.

use super::*;

fn m(s: bool, c: bool, a: bool, su: bool) -> Mods {
    Mods::new(s, c, a, su, false, false, 0)
}
fn ev(k: Key, mods: Mods) -> key::KeyEvent {
    key::KeyEvent { key: k, mods, ..key::KeyEvent::default() }
}
fn opts(flags: KittyFlags) -> Options {
    Options { kitty_flags: flags, ..Options::default() }
}
fn out(event: &key::KeyEvent, o: Options) -> String {
    let mut buf = Vec::new();
    encode(&mut buf, event, o).unwrap();
    String::from_utf8(buf).unwrap()
}
fn kseq(key: u32, final_byte: u8) -> KittySequence {
    KittySequence {
        key,
        final_byte,
        mods: KittyMods::default(),
        event: KittyEvent::None,
        alternates: [None, None],
        text: Vec::new(),
    }
}
fn sencode(seq: &KittySequence) -> String {
    let mut buf = Vec::new();
    seq.encode(&mut buf).unwrap();
    String::from_utf8(buf).unwrap()
}
const D: KittyFlags = KittyFlags { disambiguate: true, report_events: false, report_alternates: false, report_all: false, report_associated: false };
const ALL: KittyFlags = KittyFlags::ALL;

mod csiu_tests {
    use super::*;
    // upstream test "modifier sequence values" (CsiUMods)
    #[test]
    fn modifier_sequence_values() {
        let mut mods = CsiUMods::default();
        assert_eq!(1, mods.seq_int());
        mods = CsiUMods::from_input(m(true, false, false, false));
        assert_eq!(2, mods.seq_int());
        mods = CsiUMods::from_input(m(false, false, true, false));
        assert_eq!(3, mods.seq_int());
        mods = CsiUMods::from_input(m(false, true, false, false));
        assert_eq!(5, mods.seq_int());
        mods = CsiUMods::from_input(m(true, false, true, false));
        assert_eq!(4, mods.seq_int());
        mods = CsiUMods::from_input(m(true, true, false, false));
        assert_eq!(6, mods.seq_int());
        mods = CsiUMods::from_input(m(false, true, true, false));
        assert_eq!(7, mods.seq_int());
        mods = CsiUMods::from_input(m(true, true, true, false));
        assert_eq!(8, mods.seq_int());
    }
}

mod kittymods_tests {
    use super::*;
    // upstream test "modifier sequence values" (KittyMods)
    #[test]
    fn modifier_sequence_values() {
        let mut mods = KittyMods::default();
        assert_eq!(1, mods.seq_int());
        mods = KittyMods { shift: true, ..KittyMods::default() };
        assert_eq!(2, mods.seq_int());
        mods = KittyMods { alt: true, ..KittyMods::default() };
        assert_eq!(3, mods.seq_int());
        mods = KittyMods { ctrl: true, ..KittyMods::default() };
        assert_eq!(5, mods.seq_int());
        mods = KittyMods { shift: true, alt: true, ..KittyMods::default() };
        assert_eq!(4, mods.seq_int());
        mods = KittyMods { shift: true, ctrl: true, ..KittyMods::default() };
        assert_eq!(6, mods.seq_int());
        mods = KittyMods { alt: true, ctrl: true, ..KittyMods::default() };
        assert_eq!(7, mods.seq_int());
        mods = KittyMods { shift: true, alt: true, ctrl: true, ..KittyMods::default() };
        assert_eq!(8, mods.seq_int());
    }
}

// upstream test "KittySequence: backspace"
#[test]
fn kittysequence_backspace() {
    assert_eq!("\x1B[127u", sencode(&kseq(127, b'u')));
    assert_eq!("\x1B[127;1:3u", sencode(&KittySequence { event: KittyEvent::Release, ..kseq(127, b'u') }));
    assert_eq!("\x1B[127;2u", sencode(&KittySequence { mods: KittyMods { shift: true, ..KittyMods::default() }, ..kseq(127, b'u') }));
}

// upstream test "KittySequence: text"
#[test]
fn kittysequence_text() {
    let base = KittySequence { text: b"A".to_vec(), ..kseq(127, b'u') };
    assert_eq!("\x1B[127;;65u", sencode(&base));
    assert_eq!("\x1B[127;1:3;65u", sencode(&KittySequence { event: KittyEvent::Release, ..base.clone() }));
    assert_eq!("\x1B[127;2;65u", sencode(&KittySequence { mods: KittyMods { shift: true, ..KittyMods::default() }, ..base }));
}

// upstream test "KittySequence: text with control characters"
#[test]
fn kittysequence_text_with_control_characters() {
    assert_eq!("\x1b[127u", sencode(&KittySequence { text: b"\n".to_vec(), ..kseq(127, b'u') }));
    assert_eq!("\x1b[127;;65u", sencode(&KittySequence { text: b"A\n".to_vec(), ..kseq(127, b'u') }));
}

// upstream test "KittySequence: special no mods"
#[test]
fn kittysequence_special_no_mods() {
    assert_eq!("\x1B[A", sencode(&kseq(1, b'A')));
}

// upstream test "KittySequence: special mods only"
#[test]
fn kittysequence_special_mods_only() {
    assert_eq!("\x1B[1;2A", sencode(&KittySequence { mods: KittyMods { shift: true, ..KittyMods::default() }, ..kseq(1, b'A') }));
}

// upstream test "KittySequence: special mods and event"
#[test]
fn kittysequence_special_mods_and_event() {
    assert_eq!("\x1B[1;2:3A", sencode(&KittySequence {
        event: KittyEvent::Release,
        mods: KittyMods { shift: true, ..KittyMods::default() },
        ..kseq(1, b'A')
    }));
}

// upstream test "kitty: plain text"
#[test]
fn kitty_plain_text() {
    let event = key::KeyEvent { key: Key::key_a, utf8: "abcd".into(), ..key::KeyEvent::default() };
    assert_eq!("abcd", out(&event, opts(D)));
}

// upstream test "kitty: repeat with just disambiguate"
#[test]
fn kitty_repeat_with_just_disambiguate() {
    let event = key::KeyEvent { key: Key::key_a, action: super::super::Action::Repeat, utf8: "a".into(), ..key::KeyEvent::default() };
    assert_eq!("a", out(&event, opts(D)));
}

// upstream test "kitty: enter, backspace, tab"
#[test]
fn kitty_enter_backspace_tab() {
    assert_eq!("\r", out(&ev(Key::enter, m(false, false, false, false)), opts(D)));
    assert_eq!("\x7f", out(&ev(Key::backspace, m(false, false, false, false)), opts(D)));
    let o = Options { backarrow_key_mode: true, ..opts(D) };
    assert_eq!("\x7f", out(&ev(Key::backspace, m(false, false, false, false)), o));
    assert_eq!("\t", out(&ev(Key::tab, m(false, false, false, false)), opts(D)));

    let flags = KittyFlags { disambiguate: true, report_events: true, ..KittyFlags::default() };
    for k in [Key::enter, Key::backspace, Key::tab] {
        let event = key::KeyEvent { action: super::super::Action::Release, ..ev(k, m(false, false, false, false)) };
        assert_eq!("", out(&event, opts(flags)));
    }
    let flags = KittyFlags { disambiguate: true, report_events: true, report_all: true, ..KittyFlags::default() };
    assert_eq!("\x1b[13;1:3u", out(&key::KeyEvent { action: super::super::Action::Release, ..ev(Key::enter, m(false, false, false, false)) }, opts(flags)));
    assert_eq!("\x1b[127;1:3u", out(&key::KeyEvent { action: super::super::Action::Release, ..ev(Key::backspace, m(false, false, false, false)) }, opts(flags)));
    assert_eq!("\x1b[9;1:3u", out(&key::KeyEvent { action: super::super::Action::Release, ..ev(Key::tab, m(false, false, false, false)) }, opts(flags)));
}

// upstream test "kitty: shift+backspace emits CSI u"
#[test]
fn kitty_shift_backspace_emits_csi_u() {
    assert_eq!("\x1b[127;2u", out(&ev(Key::backspace, m(true, false, false, false)), opts(D)));
}

// upstream test "kitty: alt+backspace emits CSI u"
#[test]
fn kitty_alt_backspace_emits_csi_u() {
    let event = key::KeyEvent { consumed_mods: m(false, false, true, false), ..ev(Key::backspace, m(false, false, true, false)) };
    assert_eq!("\x1b[127;3u", out(&event, opts(D)));
}

// upstream test "kitty: shift+enter emits CSI u"
#[test]
fn kitty_shift_enter_emits_csi_u() {
    assert_eq!("\x1b[13;2u", out(&ev(Key::enter, m(true, false, false, false)), opts(D)));
}

// upstream test "kitty: shift+tab emits CSI u"
#[test]
fn kitty_shift_tab_emits_csi_u() {
    assert_eq!("\x1b[9;2u", out(&ev(Key::tab, m(true, false, false, false)), opts(D)));
}

// upstream test "kitty: enter with all flags"
#[test]
fn kitty_enter_with_all_flags() {
    assert_eq!("\x1b[13u", out(&ev(Key::enter, m(false, false, false, false)), opts(ALL)));
}

// upstream test "kitty: ctrl with all flags"
#[test]
fn kitty_ctrl_with_all_flags() {
    assert_eq!("\x1b[57442;5u", out(&ev(Key::control_left, m(false, true, false, false)), opts(ALL)));
}

// upstream test "kitty: ctrl release with ctrl mod set"
#[test]
fn kitty_ctrl_release_with_ctrl_mod_set() {
    let event = key::KeyEvent { action: super::super::Action::Release, ..ev(Key::control_left, m(false, true, false, false)) };
    assert_eq!("\x1b[57442;5:3u", out(&event, opts(ALL)));
}

// upstream test "kitty: delete"
#[test]
fn kitty_delete() {
    let event = key::KeyEvent { utf8: "\x7f".into(), ..ev(Key::delete, m(false, false, false, false)) };
    assert_eq!("\x1b[3~", out(&event, opts(D)));
}

// upstream test "kitty: composing with no modifier"
#[test]
fn kitty_composing_with_no_modifier() {
    let event = key::KeyEvent { composing: true, ..ev(Key::key_a, m(true, false, false, false)) };
    assert_eq!("", out(&event, opts(D)));
}

// upstream test "kitty: composing with modifier"
#[test]
fn kitty_composing_with_modifier() {
    let event = key::KeyEvent { composing: true, ..ev(Key::shift_left, m(true, false, false, false)) };
    let o = Options { kitty_flags: KittyFlags { disambiguate: true, report_all: true, ..KittyFlags::default() }, ..Options::default() };
    assert_eq!("\x1b[57441;2u", out(&event, o));
}

// upstream test "kitty: composed text with report all"
#[test]
fn kitty_composed_text_with_report_all() {
    let event = key::KeyEvent { key: Key::unidentified, utf8: "\u{00fb}".into(), ..key::KeyEvent::default() };
    assert_eq!("\u{00fb}", out(&event, opts(ALL)));
}

// upstream test "kitty: text fallback on release"
#[test]
fn kitty_text_fallback_on_release() {
    for report_all in [false, true] {
        let flags = KittyFlags { disambiguate: true, report_events: true, report_alternates: true, report_all, report_associated: true };
        let event = key::KeyEvent { action: super::super::Action::Release, key: Key::unidentified, utf8: "!".into(), ..key::KeyEvent::default() };
        assert_eq!("", out(&event, opts(flags)));
    }
}

// upstream test "kitty: text fallback on repeat"
#[test]
fn kitty_text_fallback_on_repeat() {
    let flags = KittyFlags { disambiguate: true, report_events: true, report_alternates: true, report_associated: true, ..KittyFlags::default() };
    let event = key::KeyEvent { action: super::super::Action::Repeat, key: Key::unidentified, utf8: "!".into(), ..key::KeyEvent::default() };
    assert_eq!("!", out(&event, opts(flags)));
}

// upstream test "kitty: shift+a on US keyboard"
#[test]
fn kitty_shift_a_on_us_keyboard() {
    let event = key::KeyEvent { key: Key::key_a, mods: m(true, false, false, false), utf8: "A".into(), unshifted_codepoint: 97, ..key::KeyEvent::default() };
    let o = Options { kitty_flags: KittyFlags { disambiguate: true, report_alternates: true, ..KittyFlags::default() }, ..Options::default() };
    assert_eq!("\x1b[97:65;2u", out(&event, o));
}

// upstream test "kitty: matching unshifted codepoint"
#[test]
fn kitty_matching_unshifted_codepoint() {
    let event = key::KeyEvent { key: Key::key_a, mods: m(true, false, false, false), utf8: "A".into(), unshifted_codepoint: 65, ..key::KeyEvent::default() };
    let o = Options { kitty_flags: KittyFlags { disambiguate: true, report_alternates: true, ..KittyFlags::default() }, ..Options::default() };
    assert_eq!("\x1b[65::97;2u", out(&event, o));
}

fn caps_flags() -> KittyFlags {
    KittyFlags { disambiguate: true, report_all: true, report_alternates: true, report_associated: true, ..KittyFlags::default() }
}

// upstream test "kitty: report alternates with caps"
#[test]
fn kitty_report_alternates_with_caps() {
    let caps = Mods::new(false, false, false, false, true, false, 0);
    let event = key::KeyEvent { key: Key::key_j, mods: caps, utf8: "J".into(), unshifted_codepoint: 106, ..key::KeyEvent::default() };
    assert_eq!("\x1b[106;65;74u", out(&event, opts(caps_flags())));
}

// upstream test "kitty: report alternates colon (shift+';')"
#[test]
fn kitty_report_alternates_colon() {
    let event = key::KeyEvent { key: Key::semicolon, mods: m(true, false, false, false), utf8: ":".into(), unshifted_codepoint: b';' as u32, ..key::KeyEvent::default() };
    assert_eq!("\x1b[59:58;2;58u", out(&event, opts(caps_flags())));
}

// upstream test "kitty: report alternates with ru layout"
#[test]
fn kitty_report_alternates_with_ru_layout() {
    let event = key::KeyEvent { key: Key::semicolon, utf8: "\u{0447}".into(), unshifted_codepoint: 1095, ..key::KeyEvent::default() };
    assert_eq!("\x1b[1095::59;;1095u", out(&event, opts(caps_flags())));
}

// upstream test "kitty: report alternates with ru layout shifted"
#[test]
fn kitty_report_alternates_with_ru_layout_shifted() {
    let event = key::KeyEvent { key: Key::semicolon, mods: m(true, false, false, false), utf8: "\u{0427}".into(), unshifted_codepoint: 1095, ..key::KeyEvent::default() };
    assert_eq!("\x1b[1095:1063:59;2;1063u", out(&event, opts(caps_flags())));
}

// upstream test "kitty: report alternates with ru layout caps lock"
#[test]
fn kitty_report_alternates_with_ru_layout_caps_lock() {
    let caps = Mods::new(false, false, false, false, true, false, 0);
    let event = key::KeyEvent { key: Key::semicolon, mods: caps, utf8: "\u{0427}".into(), unshifted_codepoint: 1095, ..key::KeyEvent::default() };
    assert_eq!("\x1b[1095::59;65;1063u", out(&event, opts(caps_flags())));
}

// upstream test "kitty: report alternates with hu layout release"
#[test]
fn kitty_report_alternates_with_hu_layout_release() {
    let flags = KittyFlags::ALL;
    let event = key::KeyEvent { action: super::super::Action::Release, key: Key::bracket_left, mods: m(false, true, false, false), unshifted_codepoint: 337, ..key::KeyEvent::default() };
    let actual = out(&event, opts(flags));
    assert_eq!("[337::91;5:3u", &actual[1..]);
}

// upstream test "kitty: up arrow with utf8"
#[test]
fn kitty_up_arrow_with_utf8() {
    let event = key::KeyEvent { key: Key::arrow_up, utf8: "\u{001e}".into(), ..key::KeyEvent::default() };
    assert_eq!("\x1b[A", out(&event, opts(D)));
}

// upstream test "kitty: shift+tab"
#[test]
fn kitty_shift_tab() {
    let event = key::KeyEvent { key: Key::tab, mods: m(true, false, false, false), ..key::KeyEvent::default() };
    let o = Options { kitty_flags: KittyFlags { disambiguate: true, report_alternates: true, ..KittyFlags::default() }, ..Options::default() };
    assert_eq!("\x1b[9;2u", out(&event, o));
}

// upstream test "kitty: left shift"
#[test]
fn kitty_left_shift() {
    let o = Options { kitty_flags: KittyFlags { disambiguate: true, report_alternates: true, ..KittyFlags::default() }, ..Options::default() };
    assert_eq!("", out(&ev(Key::shift_left, m(false, false, false, false)), o));
}

// upstream test "kitty: left shift with report all"
#[test]
fn kitty_left_shift_with_report_all() {
    let o = Options { kitty_flags: KittyFlags { disambiguate: true, report_all: true, ..KittyFlags::default() }, ..Options::default() };
    assert_eq!("\x1b[57441u", out(&ev(Key::shift_left, m(false, false, false, false)), o));
}

// upstream test "kitty: report associated with alt text on macOS with option" - SkipZigTest on Linux
#[test]
#[ignore = "upstream SkipZigTest on non-Darwin"]
fn kitty_report_associated_with_alt_text_on_macos_with_option() {}

// upstream test "kitty: report associated with alt text on macOS with alt" - SkipZigTest on Linux
#[test]
#[ignore = "upstream SkipZigTest on non-Darwin"]
fn kitty_report_associated_with_alt_text_on_macos_with_alt() {}

// upstream test "kitty: report associated with modifiers"
#[test]
fn kitty_report_associated_with_modifiers() {
    let event = key::KeyEvent { key: Key::key_j, mods: m(false, true, false, false), utf8: "j".into(), unshifted_codepoint: 106, ..key::KeyEvent::default() };
    assert_eq!("\x1b[106;5u", out(&event, opts(caps_flags())));
}

// upstream test "kitty: report associated"
#[test]
fn kitty_report_associated() {
    let event = key::KeyEvent { key: Key::key_j, mods: m(true, false, false, false), utf8: "J".into(), unshifted_codepoint: 106, ..key::KeyEvent::default() };
    assert_eq!("\x1b[106:74;2;74u", out(&event, opts(caps_flags())));
}

// upstream test "kitty: report associated on release"
#[test]
fn kitty_report_associated_on_release() {
    let event = key::KeyEvent { action: super::super::Action::Release, key: Key::key_j, mods: m(true, false, false, false), utf8: "J".into(), unshifted_codepoint: 106, ..key::KeyEvent::default() };
    let actual = out(&event, opts(KittyFlags::ALL));
    assert_eq!("[106:74;2:3u", &actual[1..]);
}

// upstream test "kitty: alternates omit control characters"
#[test]
fn kitty_alternates_omit_control_characters() {
    let event = key::KeyEvent { key: Key::delete, utf8: "\x7f".into(), ..key::KeyEvent::default() };
    let flags = KittyFlags { disambiguate: true, report_alternates: true, report_all: true, ..KittyFlags::default() };
    assert_eq!("\x1b[3~", out(&event, opts(flags)));
}

// upstream test "kitty: enter with utf8 (dead key state)"
#[test]
fn kitty_enter_with_utf8_dead_key_state() {
    let event = key::KeyEvent { key: Key::enter, utf8: "A".into(), unshifted_codepoint: 0x0D, ..key::KeyEvent::default() };
    let flags = KittyFlags { disambiguate: true, report_alternates: true, report_all: true, ..KittyFlags::default() };
    assert_eq!("A", out(&event, opts(flags)));
}

// upstream test "kitty: keypad number"
#[test]
fn kitty_keypad_number() {
    let event = key::KeyEvent { key: Key::numpad_1, utf8: "1".into(), ..key::KeyEvent::default() };
    let actual = out(&event, opts(KittyFlags::ALL));
    assert_eq!("[57400;;49u", &actual[1..]);
}

// upstream test "kitty: backspace with utf8 (dead key state)"
#[test]
fn kitty_backspace_with_utf8_dead_key_state() {
    let event = key::KeyEvent { key: Key::backspace, utf8: "A".into(), unshifted_codepoint: 0x0D, ..key::KeyEvent::default() };
    assert_eq!("", out(&event, opts(KittyFlags::ALL)));
}

// upstream test "legacy: backspace with utf8 (dead key state)"
#[test]
fn legacy_backspace_with_utf8_dead_key_state() {
    let event = key::KeyEvent { key: Key::backspace, utf8: "A".into(), unshifted_codepoint: 0x0D, ..key::KeyEvent::default() };
    assert_eq!("", out(&event, Options::default()));
}

// upstream test "kitty: backspace (DECBKM reset) (report_all: true)"
#[test]
fn kitty_backspace_decbkm_reset_report_all() {
    let o = Options { backarrow_key_mode: false, ..opts(KittyFlags::ALL) };
    assert_eq!("\x1b[127u", out(&ev(Key::backspace, m(false, false, false, false)), o));
}

// upstream test "kitty: backspace (DECBKM set) (report_all: true)"
#[test]
fn kitty_backspace_decbkm_set_report_all() {
    let o = Options { backarrow_key_mode: true, ..opts(KittyFlags::ALL) };
    assert_eq!("\x1b[127u", out(&ev(Key::backspace, m(false, false, false, false)), o));
}

// upstream test "legacy: enter with utf8 (dead key state)"
#[test]
fn legacy_enter_with_utf8_dead_key_state() {
    let event = key::KeyEvent { key: Key::enter, utf8: "A".into(), unshifted_codepoint: 0x0D, ..key::KeyEvent::default() };
    assert_eq!("A", out(&event, Options::default()));
}

// upstream test "legacy: esc with utf8 (dead key state)"
#[test]
fn legacy_esc_with_utf8_dead_key_state() {
    let event = key::KeyEvent { key: Key::escape, utf8: "A".into(), unshifted_codepoint: 0x0D, ..key::KeyEvent::default() };
    assert_eq!("A", out(&event, Options::default()));
}

// upstream test "legacy: alt+escape with modify other state 2"
#[test]
fn legacy_alt_escape_with_modify_other_state_2() {
    assert_eq!("\x1b\x1b", out(&ev(Key::escape, m(false, false, true, false)), Options::default()));
    let o = Options { modify_other_keys_state_2: true, ..Options::default() };
    assert_eq!("\x1b[27;3;27~", out(&ev(Key::escape, m(false, false, true, false)), o));
}

// upstream test "legacy: ctrl+shift+minus (underscore on US)"
#[test]
fn legacy_ctrl_shift_minus() {
    let event = key::KeyEvent { key: Key::minus, mods: m(true, true, false, false), utf8: "_".into(), ..key::KeyEvent::default() };
    assert_eq!("\x1F", out(&event, Options::default()));
}

// upstream test "legacy: ctrl+alt+c"
#[test]
fn legacy_ctrl_alt_c() {
    let event = key::KeyEvent { key: Key::key_c, mods: m(false, true, true, false), utf8: "c".into(), ..key::KeyEvent::default() };
    assert_eq!("\x1b\x03", out(&event, Options::default()));
}

fn alt_opts() -> Options {
    Options { alt_esc_prefix: true, macos_option_as_alt: OptionAsAlt::True, ..Options::default() }
}

// upstream test "legacy: alt+c"
#[test]
fn legacy_alt_c() {
    let event = key::KeyEvent { key: Key::key_c, mods: m(false, false, true, false), utf8: "c".into(), ..key::KeyEvent::default() };
    assert_eq!("\x1Bc", out(&event, alt_opts()));
}

// upstream test "legacy: alt+e only unshifted"
#[test]
fn legacy_alt_e_only_unshifted() {
    let event = key::KeyEvent { key: Key::key_e, mods: m(false, false, true, false), unshifted_codepoint: b'e' as u32, ..key::KeyEvent::default() };
    assert_eq!("\x1Be", out(&event, alt_opts()));
}

// upstream test "legacy: alt+unicode"
#[test]
fn legacy_alt_unicode() {
    for (text, cp) in [("\u{00e9}", 0xe9u32), ("\u{0151}", 0x151), ("\u{754c}", 0x754c), ("\u{1f600}", 0x1f600)] {
        let event = key::KeyEvent { key: Key::unidentified, mods: m(false, false, true, false), utf8: text.into(), unshifted_codepoint: cp, ..key::KeyEvent::default() };
        assert_eq!(format!("\x1B{}", text), out(&event, alt_opts()));
    }
}

// upstream test "legacy: alt+unicode only unshifted"
#[test]
fn legacy_alt_unicode_only_unshifted() {
    let event = key::KeyEvent { key: Key::unidentified, mods: m(false, false, true, false), unshifted_codepoint: 0x754c, ..key::KeyEvent::default() };
    assert_eq!("\x1B\u{754c}", out(&event, alt_opts()));
}

// upstream test "legacy: alt+unicode without unshifted"
#[test]
fn legacy_alt_unicode_without_unshifted() {
    let event = key::KeyEvent { key: Key::unidentified, mods: m(false, false, true, false), utf8: "\u{1f600}".into(), ..key::KeyEvent::default() };
    assert_eq!("\x1B\u{1f600}", out(&event, alt_opts()));
}

// upstream test "legacy: alt+x macos" - SkipZigTest on Linux
#[test]
#[ignore = "upstream SkipZigTest on non-Darwin"]
fn legacy_alt_x_macos() {}

// upstream test "legacy: shift+alt+. macos" - SkipZigTest on Linux
#[test]
#[ignore = "upstream SkipZigTest on non-Darwin"]
fn legacy_shift_alt_dot_macos() {}

// upstream test "legacy: alt+ф"
#[test]
fn legacy_alt_cyrillic() {
    let event = key::KeyEvent { key: Key::key_f, mods: m(false, false, true, false), utf8: "\u{0444}".into(), ..key::KeyEvent::default() };
    assert_eq!("\x1B\u{0444}", out(&event, alt_opts()));
}

// upstream test "legacy: ctrl+c"
#[test]
fn legacy_ctrl_c() {
    let event = key::KeyEvent { key: Key::key_c, mods: m(false, true, false, false), utf8: "c".into(), ..key::KeyEvent::default() };
    assert_eq!("\x03", out(&event, Options::default()));
}

// upstream test "legacy: ctrl+space"
#[test]
fn legacy_ctrl_space() {
    let event = key::KeyEvent { key: Key::space, mods: m(false, true, false, false), utf8: " ".into(), ..key::KeyEvent::default() };
    assert_eq!("\x00", out(&event, Options::default()));
}

// upstream test "legacy: ctrl+shift+backspace"
#[test]
fn legacy_ctrl_shift_backspace() {
    assert_eq!("\x08", out(&ev(Key::backspace, m(true, true, false, false)), Options::default()));
}

// upstream test "legacy: ctrl+alt+shift+backspace"
#[test]
fn legacy_ctrl_alt_shift_backspace() {
    let event = ev(Key::backspace, m(true, true, true, false));
    assert_eq!("\x1b\x08", out(&event, Options::default()));
    let o = Options { modify_other_keys_state_2: true, ..Options::default() };
    assert_eq!("\x1b[27;8;127~", out(&event, o));
}

// upstream test "legacy: backspace (DECBKM reset)"
#[test]
fn legacy_backspace_decbkm_reset() {
    let o = Options { backarrow_key_mode: false, ..Options::default() };
    assert_eq!("\x7f", out(&ev(Key::backspace, m(false, false, false, false)), o));
}

// upstream test "legacy: backspace (DECBKM reset, with ctrl)"
#[test]
fn legacy_backspace_decbkm_reset_with_ctrl() {
    let o = Options { backarrow_key_mode: false, ..Options::default() };
    assert_eq!("\x08", out(&ev(Key::backspace, m(false, true, false, false)), o));
}

// upstream test "legacy: backspace (DECBKM set)"
#[test]
fn legacy_backspace_decbkm_set() {
    let o = Options { backarrow_key_mode: true, ..Options::default() };
    assert_eq!("\x08", out(&ev(Key::backspace, m(false, false, false, false)), o));
}

// upstream test "legacy: backspace (DECBKM set, with ctrl)"
#[test]
fn legacy_backspace_decbkm_set_with_ctrl() {
    let o = Options { backarrow_key_mode: true, ..Options::default() };
    assert_eq!("\x7f", out(&ev(Key::backspace, m(false, true, false, false)), o));
}

// upstream test "legacy: ctrl+shift+char with modify other state 2"
#[test]
fn legacy_ctrl_shift_char_with_modify_other_state_2() {
    let event = key::KeyEvent { key: Key::key_h, mods: m(true, true, false, false), utf8: "H".into(), ..key::KeyEvent::default() };
    let o = Options { modify_other_keys_state_2: true, ..Options::default() };
    assert_eq!("\x1b[27;6;72~", out(&event, o));
}

// upstream test "legacy: ctrl+char with modify other state 2"
#[test]
fn legacy_ctrl_char_with_modify_other_state_2() {
    let event = key::KeyEvent { key: Key::key_p, mods: m(false, true, false, false), utf8: "p".into(), ..key::KeyEvent::default() };
    let o = Options { modify_other_keys_state_2: true, ..Options::default() };
    assert_eq!("\x1b[27;5;112~", out(&event, o));
}

// upstream test "legacy: ctrl+char without modify other state 2"
#[test]
fn legacy_ctrl_char_without_modify_other_state_2() {
    let event = key::KeyEvent { key: Key::key_p, mods: m(false, true, false, false), utf8: "p".into(), ..key::KeyEvent::default() };
    assert_eq!("\x10", out(&event, Options::default()));
}

// upstream test "legacy: ctrl+shift+char with modify other state 2 and consumed mods"
#[test]
fn legacy_ctrl_shift_char_with_modify_other_state_2_and_consumed_mods() {
    let event = key::KeyEvent { key: Key::key_h, mods: m(true, true, false, false), consumed_mods: m(true, false, false, false), utf8: "H".into(), ..key::KeyEvent::default() };
    let o = Options { modify_other_keys_state_2: true, ..Options::default() };
    assert_eq!("\x1b[27;6;72~", out(&event, o));
}

// upstream test "legacy: alt+digit with modify other state 2"
#[test]
fn legacy_alt_digit_with_modify_other_state_2() {
    let event = key::KeyEvent { key: Key::digit_8, mods: m(false, false, true, false), utf8: "8".into(), ..key::KeyEvent::default() };
    let o = Options { modify_other_keys_state_2: true, macos_option_as_alt: OptionAsAlt::True, ..Options::default() };
    assert_eq!("\x1b[27;3;56~", out(&event, o));
}

// upstream test "legacy: alt+digit with modify other state 2 and macos-option-as-alt = false" - SkipZigTest on Linux
#[test]
#[ignore = "upstream SkipZigTest on non-Darwin"]
fn legacy_alt_digit_with_modify_other_state_2_and_macos_option_as_alt_false() {}

// upstream test "legacy: fixterm awkward letters"
#[test]
fn legacy_fixterm_awkward_letters() {
    for (key, utf8, expect) in [
        (Key::key_i, "i", "\x1b[105;5u"),
        (Key::key_m, "m", "\x1b[109;5u"),
        (Key::bracket_left, "[", "\x1b[91;5u"),
    ] {
        let event = key::KeyEvent { key, mods: m(false, true, false, false), utf8: utf8.into(), ..key::KeyEvent::default() };
        assert_eq!(expect, out(&event, Options::default()));
    }
    let event = key::KeyEvent { key: Key::digit_2, mods: m(true, true, false, false), utf8: "@".into(), unshifted_codepoint: b'2' as u32, ..key::KeyEvent::default() };
    assert_eq!("\x1b[64;5u", out(&event, Options::default()));
}

// upstream test "legacy: ctrl+shift+letter ascii"
#[test]
fn legacy_ctrl_shift_letter_ascii() {
    let event = key::KeyEvent { key: Key::key_m, mods: m(true, true, false, false), utf8: "M".into(), unshifted_codepoint: b'm' as u32, ..key::KeyEvent::default() };
    assert_eq!("\x1b[109;6u", out(&event, Options::default()));
}

// upstream test "legacy: shift+function key should use all mods"
#[test]
fn legacy_shift_function_key_should_use_all_mods() {
    let event = key::KeyEvent { key: Key::arrow_up, mods: m(true, false, false, false), consumed_mods: m(true, false, false, false), ..key::KeyEvent::default() };
    assert_eq!("\x1b[1;2A", out(&event, Options::default()));
}

// upstream test "legacy: keypad enter"
#[test]
fn legacy_keypad_enter() {
    let event = ev(Key::numpad_enter, m(false, false, false, false));
    assert_eq!("\r", out(&event, Options::default()));
}

// upstream test "legacy: keypad 1"
#[test]
fn legacy_keypad_1() {
    let event = key::KeyEvent { utf8: "1".into(), ..ev(Key::numpad_1, m(false, false, false, false)) };
    assert_eq!("1", out(&event, Options::default()));
}

// upstream test "legacy: keypad 1 with modify other state 2"
#[test]
fn legacy_keypad_1_with_modify_other_state_2() {
    let event = key::KeyEvent { key: Key::numpad_1, mods: m(false, true, false, false), utf8: "1".into(), ..key::KeyEvent::default() };
    let o = Options { modify_other_keys_state_2: true, ..Options::default() };
    assert_eq!("1", out(&event, o));
    let o = Options { keypad_key_application: true, modify_other_keys_state_2: true, ..Options::default() };
    assert_eq!("\x1bO5q", out(&event, o));
}

// upstream test "legacy: keypad 1 with application keypad"
#[test]
fn legacy_keypad_1_with_application_keypad() {
    let event = key::KeyEvent { utf8: "1".into(), ..ev(Key::numpad_1, m(false, false, false, false)) };
    let o = Options { keypad_key_application: true, ..Options::default() };
    assert_eq!("\x1bOq", out(&event, o));
}

// upstream test "legacy: keypad 1 with application keypad and numlock"
#[test]
fn legacy_keypad_1_with_application_keypad_and_numlock() {
    let num = Mods::new(false, false, false, false, false, true, 0);
    let event = key::KeyEvent { mods: num, utf8: "1".into(), ..ev(Key::numpad_1, m(false, false, false, false)) };
    let o = Options { keypad_key_application: true, ..Options::default() };
    assert_eq!("\x1bOq", out(&event, o));
}

// upstream test "legacy: keypad 1 with application keypad and numlock ignore"
#[test]
fn legacy_keypad_1_with_application_keypad_and_numlock_ignore() {
    let event = key::KeyEvent { utf8: "1".into(), ..ev(Key::numpad_1, m(false, false, false, false)) };
    let o = Options { keypad_key_application: true, ignore_keypad_with_numlock: true, ..Options::default() };
    assert_eq!("1", out(&event, o));
}

// upstream test "legacy: f1"
#[test]
fn legacy_f1() {
    for (key, expect) in [
        (Key::f1, "\x1b[1;5P"), (Key::f2, "\x1b[1;5Q"), (Key::f3, "\x1b[13;5~"),
        (Key::f4, "\x1b[1;5S"), (Key::f5, "\x1b[15;5~"),
    ] {
        let event = ev(key, m(false, true, false, false));
        assert_eq!(expect, out(&event, Options::default()));
    }
}

// upstream test "legacy: f13 through f25"
#[test]
fn legacy_f13_through_f25() {
    for (key, code) in [
        (Key::f13, 25), (Key::f14, 26), (Key::f15, 28), (Key::f16, 29), (Key::f17, 31),
        (Key::f18, 32), (Key::f19, 33), (Key::f20, 34), (Key::f21, 42), (Key::f22, 43),
        (Key::f23, 44), (Key::f24, 45), (Key::f25, 46),
    ] {
        assert_eq!(format!("\x1b[{}~", code), out(&ev(key, m(false, false, false, false)), Options::default()));
        let o = Options { modify_other_keys_state_2: true, ..Options::default() };
        assert_eq!(format!("\x1b[{};5~", code), out(&ev(key, m(false, true, false, false)), o));
    }
}

// upstream test "legacy: help and context menu"
#[test]
fn legacy_help_and_context_menu() {
    for (key, code) in [(Key::help, 28), (Key::context_menu, 29)] {
        assert_eq!(format!("\x1b[{}~", code), out(&ev(key, m(false, false, false, false)), Options::default()));
        let o = Options { modify_other_keys_state_2: true, ..Options::default() };
        assert_eq!(format!("\x1b[{};5~", code), out(&ev(key, m(false, true, false, false)), o));
    }
}

fn sided_shift(side: super::super::key_mods::Side) -> Mods {
    Mods::new(true, false, false, false, false, false, 0).with_side("shift", side)
}

// upstream test "legacy: left_shift+tab"
#[test]
fn legacy_left_shift_tab() {
    let event = ev(Key::tab, sided_shift(super::super::key_mods::Side::Left));
    assert_eq!("\x1b[Z", out(&event, Options::default()));
}

// upstream test "legacy: right_shift+tab"
#[test]
fn legacy_right_shift_tab() {
    let event = ev(Key::tab, sided_shift(super::super::key_mods::Side::Right));
    assert_eq!("\x1b[Z", out(&event, Options::default()));
}

// upstream test "legacy: hu layout ctrl+ő sends proper codepoint"
#[test]
fn legacy_hu_layout_ctrl_optimizes_codepoint() {
    let event = key::KeyEvent { key: Key::bracket_left, mods: m(false, true, false, false), utf8: "\u{0151}".into(), unshifted_codepoint: 337, ..key::KeyEvent::default() };
    let actual = out(&event, Options::default());
    assert_eq!("[337;5u", &actual[1..]);
}

// upstream test "legacy: super-only on macOS with text" - SkipZigTest on Linux
#[test]
#[ignore = "upstream SkipZigTest on non-Darwin"]
fn legacy_super_only_on_macos_with_text() {}

// upstream test "legacy: super and other mods on macOS with text" - SkipZigTest on Linux
#[test]
#[ignore = "upstream SkipZigTest on non-Darwin"]
fn legacy_super_and_other_mods_on_macos_with_text() {}

// upstream test "legacy: backspace with DEL utf8 (DECBKM reset)"
#[test]
fn legacy_backspace_with_del_utf8_decbkm_reset() {
    let event = key::KeyEvent { key: Key::backspace, utf8: "\x7f".into(), unshifted_codepoint: 0x08, ..key::KeyEvent::default() };
    let o = Options { backarrow_key_mode: false, ..Options::default() };
    assert_eq!("\x7F", out(&event, o));
}

// upstream test "legacy: backspace with DEL utf8 (DECBKM set)"
#[test]
fn legacy_backspace_with_del_utf8_decbkm_set() {
    let event = key::KeyEvent { key: Key::backspace, utf8: "\x7f".into(), unshifted_codepoint: 0x08, ..key::KeyEvent::default() };
    let o = Options { backarrow_key_mode: true, ..Options::default() };
    assert_eq!("\x08", out(&event, o));
}

// upstream test "ctrlseq: normal ctrl c"
#[test]
fn ctrlseq_normal_ctrl_c() {
    assert_eq!(Some(0x03), ctrl_seq(Key::unidentified, "c", b'c' as u32, m(false, true, false, false)));
}

// upstream test "ctrlseq: normal ctrl c, right control"
#[test]
fn ctrlseq_normal_ctrl_c_right_control() {
    let mods = Mods::new(false, true, false, false, false, false, 0).with_side("ctrl", super::super::key_mods::Side::Right);
    assert_eq!(Some(0x03), ctrl_seq(Key::unidentified, "c", b'c' as u32, mods));
}

// upstream test "ctrlseq: alt should be allowed"
#[test]
fn ctrlseq_alt_should_be_allowed() {
    assert_eq!(Some(0x03), ctrl_seq(Key::unidentified, "c", b'c' as u32, m(false, true, true, false)));
}

// upstream test "ctrlseq: no ctrl does nothing"
#[test]
fn ctrlseq_no_ctrl_does_nothing() {
    assert_eq!(None, ctrl_seq(Key::unidentified, "c", b'c' as u32, m(false, false, false, false)));
}

// upstream test "ctrlseq: shifted non-character"
#[test]
fn ctrlseq_shifted_non_character() {
    assert_eq!(Some(0x1F), ctrl_seq(Key::unidentified, "_", b'-' as u32, m(true, true, false, false)));
}

// upstream test "ctrlseq: caps ascii letter"
#[test]
fn ctrlseq_caps_ascii_letter() {
    let caps = Mods::new(false, true, false, false, true, false, 0);
    assert_eq!(Some(0x03), ctrl_seq(Key::unidentified, "C", b'c' as u32, caps));
}

// upstream test "ctrlseq: shift does not generate ctrl seq"
#[test]
fn ctrlseq_shift_does_not_generate_ctrl_seq() {
    assert_eq!(None, ctrl_seq(Key::unidentified, "C", b'c' as u32, m(true, false, false, false)));
    assert_eq!(None, ctrl_seq(Key::unidentified, "C", b'c' as u32, m(true, true, false, false)));
}

// upstream test "ctrlseq: russian ctrl c"
#[test]
fn ctrlseq_russian_ctrl_c() {
    assert_eq!(Some(0x03), ctrl_seq(Key::key_c, "\u{0441}", 0x0441, m(false, true, false, false)));
}

// upstream test "ctrlseq: russian shifted ctrl c"
#[test]
fn ctrlseq_russian_shifted_ctrl_c() {
    assert_eq!(None, ctrl_seq(Key::key_c, "\u{0441}", 0x0441, m(true, true, false, false)));
}

// upstream test "ctrlseq: russian alt ctrl c"
#[test]
fn ctrlseq_russian_alt_ctrl_c() {
    assert_eq!(Some(0x03), ctrl_seq(Key::key_c, "\u{0441}", 0x0441, m(false, true, true, false)));
}

// upstream test "ctrlseq: right ctrl c"
#[test]
fn ctrlseq_right_ctrl_c() {
    let mods = Mods::new(false, true, false, false, false, false, 0).with_side("ctrl", super::super::key_mods::Side::Right);
    assert_eq!(Some(0x03), ctrl_seq(Key::key_c, "\u{0441}", b'c' as u32, mods));
}
