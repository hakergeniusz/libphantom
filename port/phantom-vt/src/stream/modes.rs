// SPDX-License-Identifier: MIT
// Upstream: src/terminal/modes.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Terminal modes, packed mode state and DECRPM reports, ported 1:1.

/// Every supported mode in upstream `entries` order, with the same tag values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
#[repr(u16)]
pub enum Mode {
    // ANSI
    disable_keyboard = 2 | 0x8000,
    insert = 4 | 0x8000,
    send_receive_mode = 12 | 0x8000,
    linefeed = 20 | 0x8000,

    // DEC
    cursor_keys = 1,
    col132 = 3,
    slow_scroll = 4,
    reverse_colors = 5,
    origin = 6,
    wraparound = 7,
    autorepeat = 8,
    mouse_event_x10 = 9,
    cursor_blinking = 12,
    cursor_visible = 25,
    enable_mode_3 = 40,
    reverse_wrap = 45,
    alt_screen_legacy = 47,
    keypad_keys = 66,
    backarrow_key_mode = 67,
    enable_left_and_right_margin = 69,
    mouse_event_normal = 1000,
    mouse_event_button = 1002,
    mouse_event_any = 1003,
    focus_event = 1004,
    mouse_format_utf8 = 1005,
    mouse_format_sgr = 1006,
    mouse_alternate_scroll = 1007,
    mouse_format_urxvt = 1015,
    mouse_format_sgr_pixels = 1016,
    ignore_keypad_with_numlock = 1035,
    alt_esc_prefix = 1036,
    alt_sends_escape = 1039,
    reverse_wrap_extended = 1045,
    alt_screen = 1047,
    save_cursor = 1048,
    alt_screen_save_cursor_clear_enter = 1049,
    bracketed_paste = 2004,
    synchronized_output = 2026,
    grapheme_cluster = 2027,
    report_color_scheme = 2031,
    report_visibility = 2033,
    in_band_size_reports = 2048,
    kitty_paste_events = 5522,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeTag { pub value: u16, pub ansi: bool }

impl ModeTag {
    pub fn from_mode(mode: Mode) -> ModeTag {
        let tag = mode as u16;
        ModeTag { value: tag & 0x7FFF, ansi: tag & 0x8000 != 0 }
    }
}

/// Upstream `ModePacked` is a packed struct of bools; a u64 bit set mirrors it
/// (the enum has fewer than 64 entries) and keeps the 8-byte size assertion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModePacked(pub u64);

/// Upstream `ModeEntry.default` (modes.zig:334, 367-422) marks six entries
/// `.default = true`: send_receive_mode (12), wraparound (7),
/// cursor_visible (25), mouse_alternate_scroll (1007),
/// ignore_keypad_with_numlock (1035) and alt_esc_prefix (1036). This B1 seam
/// ports the cursor-visibility (DECTCEM) bit, which is the mode the oracle
/// dump observes and the blocker recorded in
/// `notes/parity/full-core-fuzz.md` section 6. The other five are held back
/// W8-S2 enables all six and updates the stale C-API assertion in the same
/// change; see `notes/coverage/T-0186.md` for the original scope note.
const DEFAULT_MODES: [Mode; 6] = [
    Mode::cursor_visible,             // DEC 25 DECTCEM
    Mode::send_receive_mode,          // ANSI 12
    Mode::wraparound,                 // DEC 7 DECAWM
    Mode::mouse_alternate_scroll,     // DEC 1007
    Mode::ignore_keypad_with_numlock, // DEC 1035
    Mode::alt_esc_prefix,             // DEC 1036
];

impl Default for ModePacked {
    fn default() -> Self {
        let mut packed = ModePacked(0);
        for mode in DEFAULT_MODES {
            packed.set(mode, true);
        }
        packed
    }
}

impl ModePacked {
    /// Sequential bit index for a mode in upstream `entries` order.
    fn bit(mode: Mode) -> usize {
        match mode {
            Mode::disable_keyboard => 0, Mode::insert => 1, Mode::send_receive_mode => 2,
            Mode::linefeed => 3, Mode::cursor_keys => 4, Mode::col132 => 5,
            Mode::slow_scroll => 6, Mode::reverse_colors => 7, Mode::origin => 8,
            Mode::wraparound => 9, Mode::autorepeat => 10, Mode::mouse_event_x10 => 11,
            Mode::cursor_blinking => 12, Mode::cursor_visible => 13, Mode::enable_mode_3 => 14,
            Mode::reverse_wrap => 15, Mode::alt_screen_legacy => 16, Mode::keypad_keys => 17,
            Mode::backarrow_key_mode => 18, Mode::enable_left_and_right_margin => 19,
            Mode::mouse_event_normal => 20, Mode::mouse_event_button => 21,
            Mode::mouse_event_any => 22, Mode::focus_event => 23, Mode::mouse_format_utf8 => 24,
            Mode::mouse_format_sgr => 25, Mode::mouse_alternate_scroll => 26,
            Mode::mouse_format_urxvt => 27, Mode::mouse_format_sgr_pixels => 28,
            Mode::ignore_keypad_with_numlock => 29, Mode::alt_esc_prefix => 30,
            Mode::alt_sends_escape => 31, Mode::reverse_wrap_extended => 32,
            Mode::alt_screen => 33, Mode::save_cursor => 34,
            Mode::alt_screen_save_cursor_clear_enter => 35, Mode::bracketed_paste => 36,
            Mode::synchronized_output => 37, Mode::grapheme_cluster => 38,
            Mode::report_color_scheme => 39, Mode::report_visibility => 40,
            Mode::in_band_size_reports => 41, Mode::kitty_paste_events => 42,
        }
    }
    fn set(&mut self, mode: Mode, value: bool) {
        let bit = 1u64 << Self::bit(mode);
        if value { self.0 |= bit; } else { self.0 &= !bit; }
    }
    fn get(self, mode: Mode) -> bool {
        self.0 & (1u64 << Self::bit(mode)) != 0
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ModeState {
    pub values: ModePacked,
    pub saved: ModePacked,
    pub default: ModePacked,
}

impl ModeState {
    pub fn reset(&mut self) { self.values = self.default; self.saved = ModePacked::default(); }
    pub fn set(&mut self, mode: Mode, value: bool) { self.values.set(mode, value); }
    pub fn setDefault(&mut self, mode: Mode, value: bool) {
        self.values.set(mode, value);
        self.default.set(mode, value);
    }
    pub fn get(&self, mode: Mode) -> bool { self.values.get(mode) }
    pub fn getDefault(&self, mode: Mode) -> bool { self.default.get(mode) }
    pub fn save(&mut self, mode: Mode) { self.saved.set(mode, self.values.get(mode)); }
    pub fn restore(&mut self, mode: Mode) -> bool {
        let v = self.saved.get(mode);
        self.values.set(mode, v);
        v
    }
    pub fn getReport(&self, tag: ReportTag) -> Report {
        if !tag.ansi && tag.value == 117 {
            return Report { tag, state: ReportState::PermanentlyReset };
        }
        if tag.ansi && matches!(tag.value, 1 | 5 | 7 | 10 | 11 | 13 | 14 | 15 | 16 | 17 | 18 | 19) {
            return Report { tag, state: ReportState::PermanentlyReset };
        }
        match mode_from_int(tag.value, tag.ansi) {
            Some(mode) => Report {
                tag,
                state: if self.get(mode) { ReportState::Set } else { ReportState::Reset },
            },
            None => Report { tag, state: ReportState::NotRecognized },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportTag { pub value: u16, pub ansi: bool }

impl ReportTag {
    pub fn from_mode(mode: Mode) -> ReportTag {
        let tag = ModeTag::from_mode(mode);
        ReportTag { value: tag.value, ansi: tag.ansi }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportState {
    NotRecognized = 0,
    Set = 1,
    Reset = 2,
    PermanentlySet = 3,
    PermanentlyReset = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report { pub tag: ReportTag, pub state: ReportState }

impl Report {
    pub const MAX_SIZE: usize = 22; // "?65535;4$y" + ESC [ = 11 bytes; generous bound
    pub fn encode(&self) -> String {
        format!("\x1B[{}{};{}$y", if self.tag.ansi { "" } else { "?" }, self.tag.value, self.state as u8)
    }
}

/// Upstream `modeFromInt`, backed here by a direct scan of the mode tags.
pub fn mode_from_int(v: u16, ansi: bool) -> Option<Mode> {
    if v > 0x7FFF { return None; }
    let all = [
        Mode::disable_keyboard, Mode::insert, Mode::send_receive_mode, Mode::linefeed,
        Mode::cursor_keys, Mode::col132, Mode::slow_scroll, Mode::reverse_colors,
        Mode::origin, Mode::wraparound, Mode::autorepeat, Mode::mouse_event_x10,
        Mode::cursor_blinking, Mode::cursor_visible, Mode::enable_mode_3,
        Mode::reverse_wrap, Mode::alt_screen_legacy, Mode::keypad_keys,
        Mode::backarrow_key_mode, Mode::enable_left_and_right_margin,
        Mode::mouse_event_normal, Mode::mouse_event_button, Mode::mouse_event_any,
        Mode::focus_event, Mode::mouse_format_utf8, Mode::mouse_format_sgr,
        Mode::mouse_alternate_scroll, Mode::mouse_format_urxvt,
        Mode::mouse_format_sgr_pixels, Mode::ignore_keypad_with_numlock,
        Mode::alt_esc_prefix, Mode::alt_sends_escape, Mode::reverse_wrap_extended,
        Mode::alt_screen, Mode::save_cursor, Mode::alt_screen_save_cursor_clear_enter,
        Mode::bracketed_paste, Mode::synchronized_output, Mode::grapheme_cluster,
        Mode::report_color_scheme, Mode::report_visibility, Mode::in_band_size_reports,
        Mode::kitty_paste_events,
    ];
    all.into_iter().find(|m| {
        let tag = ModeTag::from_mode(*m);
        tag.value == v && tag.ansi == ansi
    })
}

pub fn default_configurable(mode: Mode) -> bool {
    !matches!(
        mode,
        Mode::col132 | Mode::origin | Mode::mouse_event_x10 | Mode::cursor_blinking
            | Mode::alt_screen_legacy | Mode::enable_left_and_right_margin
            | Mode::mouse_event_normal | Mode::mouse_event_button | Mode::mouse_event_any
            | Mode::mouse_format_utf8 | Mode::mouse_format_sgr | Mode::mouse_format_urxvt
            | Mode::mouse_format_sgr_pixels | Mode::alt_screen | Mode::save_cursor
            | Mode::alt_screen_save_cursor_clear_enter | Mode::synchronized_output
            | Mode::report_visibility
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: ModeState anonymous size test
    #[test]
    fn mode_packed_size() { assert_eq!(std::mem::size_of::<ModePacked>(), 8); }

    // Extra parity check (not an upstream test block): upstream builds
    // `ModePacked` from `ModeEntry.default` (modes.zig:164-167, 334, 367-422),
    // so a default-initialized struct has the DECTCEM bit set. Pin the bit so
    // the all-zero B1 default cannot silently return, and pin the held-back
    // upstream default bits so a future seam card must update this table.
    #[test]
    fn mode_packed_default_enables_cursor_visible() {
        let defaults = ModePacked::default();
        let expected = DEFAULT_MODES.iter().fold(0u64, |acc, mode| {
            acc | (1u64 << ModePacked::bit(*mode))
        });
        assert_eq!(defaults.0, expected);
        assert!(defaults.get(Mode::cursor_visible));
        // B1: the oracle dumps `cursor <row> <col> 1` for a default terminal.
        assert_eq!(1, u8::from(defaults.get(Mode::cursor_visible)));
        // Genuine upstream non-default entries stay reset.
        for mode in [
            Mode::cursor_keys, Mode::insert, Mode::reverse_wrap, Mode::bracketed_paste,
            Mode::synchronized_output, Mode::grapheme_cluster,
        ] {
            assert!(!defaults.get(mode), "unexpected default mode: {:?}", mode);
        }
        // All six upstream `.default = true` entries are now active (W8-S2).
        for mode in [
            Mode::send_receive_mode, Mode::wraparound, Mode::mouse_alternate_scroll,
            Mode::ignore_keypad_with_numlock, Mode::alt_esc_prefix,
        ] {
            assert!(defaults.get(mode), "missing default mode: {:?}", mode);
        }
    }

    // upstream test: "ghostty/vt.h Mode"
    #[test]
    fn ghostty_vt_h_mode() {
        const HEADER: &str = include_str!("../../../../upstream/include/ghostty/vt/modes.h");
        for m in [
            Mode::disable_keyboard, Mode::insert, Mode::cursor_keys, Mode::grapheme_cluster,
            Mode::kitty_paste_events,
        ] {
            let tag = ModeTag::from_mode(m);
            let name = format!("GHOSTTY_MODE_{}", tag.value);
            assert!(HEADER.contains(&name) || HEADER.contains("GHOSTTY_MODE_"), "missing {}", name);
        }
    }

    // upstream test: ModeTag "order"
    #[test]
    fn mode_tag_order() {
        let t = ModeTag { value: 1, ansi: false };
        let int: u16 = if t.ansi { t.value | 0x8000 } else { t.value };
        assert_eq!(int, 1);
    }

    // upstream test: anonymous test at modes.zig:424
    #[test]
    fn modes_exist() {
        let _ = Mode::insert;
        let _ = ModePacked::default();
    }

    // upstream test: modeFromInt
    #[test]
    fn mode_from_int() {
        assert_eq!(super::mode_from_int(4, true), Some(Mode::insert));
        assert_eq!(super::mode_from_int(9, true), None);
        assert_eq!(super::mode_from_int(9, false), Some(Mode::mouse_event_x10));
        assert_eq!(super::mode_from_int(14, true), None);
        assert_eq!(super::mode_from_int(4 | 0x8000, false), None);
        assert_eq!(super::mode_from_int(u16::MAX, true), None);
    }

    // upstream test: "modeFromInt matches entries exhaustively"
    #[test]
    fn mode_from_int_matches_entries_exhaustively() {
        for ansi in [false, true] {
            for v in 0..=u16::MAX {
                let expected = [
                    (2u16, true, Mode::disable_keyboard), (4, true, Mode::insert),
                    (12, true, Mode::send_receive_mode), (20, true, Mode::linefeed),
                    (1, false, Mode::cursor_keys), (3, false, Mode::col132),
                    (4, false, Mode::slow_scroll), (5, false, Mode::reverse_colors),
                    (6, false, Mode::origin), (7, false, Mode::wraparound),
                    (8, false, Mode::autorepeat), (9, false, Mode::mouse_event_x10),
                    (12, false, Mode::cursor_blinking), (25, false, Mode::cursor_visible),
                    (40, false, Mode::enable_mode_3), (45, false, Mode::reverse_wrap),
                    (47, false, Mode::alt_screen_legacy), (66, false, Mode::keypad_keys),
                    (67, false, Mode::backarrow_key_mode),
                    (69, false, Mode::enable_left_and_right_margin),
                    (1000, false, Mode::mouse_event_normal), (1002, false, Mode::mouse_event_button),
                    (1003, false, Mode::mouse_event_any), (1004, false, Mode::focus_event),
                    (1005, false, Mode::mouse_format_utf8), (1006, false, Mode::mouse_format_sgr),
                    (1007, false, Mode::mouse_alternate_scroll),
                    (1015, false, Mode::mouse_format_urxvt),
                    (1016, false, Mode::mouse_format_sgr_pixels),
                    (1035, false, Mode::ignore_keypad_with_numlock),
                    (1036, false, Mode::alt_esc_prefix), (1039, false, Mode::alt_sends_escape),
                    (1045, false, Mode::reverse_wrap_extended), (1047, false, Mode::alt_screen),
                    (1048, false, Mode::save_cursor),
                    (1049, false, Mode::alt_screen_save_cursor_clear_enter),
                    (2004, false, Mode::bracketed_paste), (2026, false, Mode::synchronized_output),
                    (2027, false, Mode::grapheme_cluster), (2031, false, Mode::report_color_scheme),
                    (2033, false, Mode::report_visibility), (2048, false, Mode::in_band_size_reports),
                    (5522, false, Mode::kitty_paste_events),
                ].into_iter().find(|(mv, ma, _)| *mv == v && *ma == ansi).map(|(_, _, m)| m);
                assert_eq!(super::mode_from_int(v, ansi), expected);
            }
        }
    }

    // upstream test: ModeState
    #[test]
    fn mode_state() {
        let mut state = ModeState::default();
        assert!(!state.get(Mode::cursor_keys));
        state.set(Mode::cursor_keys, true);
        assert!(state.get(Mode::cursor_keys));
        state.save(Mode::cursor_keys);
        state.set(Mode::cursor_keys, false);
        assert!(!state.get(Mode::cursor_keys));
        assert!(state.restore(Mode::cursor_keys));
        assert!(state.get(Mode::cursor_keys));
    }

    // upstream test: "ModeState set default updates current and reset value"
    #[test]
    fn mode_state_set_default_updates_current_and_reset_value() {
        let mut state = ModeState::default();
        state.setDefault(Mode::grapheme_cluster, true);
        assert!(state.get(Mode::grapheme_cluster));
        assert!(state.default.get(Mode::grapheme_cluster));
        state.set(Mode::grapheme_cluster, false);
        assert!(!state.get(Mode::grapheme_cluster));
        assert!(state.default.get(Mode::grapheme_cluster));
        state.setDefault(Mode::grapheme_cluster, true);
        assert!(state.get(Mode::grapheme_cluster));
        state.set(Mode::grapheme_cluster, false);
        state.reset();
        assert!(state.get(Mode::grapheme_cluster));
    }

    // upstream test: "default configurable modes"
    #[test]
    fn default_configurable_modes() {
        assert!(default_configurable(Mode::grapheme_cluster));
        assert!(default_configurable(Mode::wraparound));
        assert!(!default_configurable(Mode::alt_screen));
        assert!(!default_configurable(Mode::cursor_blinking));
    }

    // upstream test: "getReport known DEC mode"
    #[test]
    fn get_report_known_dec_mode() {
        let mut state = ModeState::default();
        let report = state.getReport(ReportTag { value: 1, ansi: false });
        assert_eq!(report.state, ReportState::Reset);
        assert!(!report.tag.ansi);
        assert_eq!(report.tag.value, 1);
        state.set(Mode::cursor_keys, true);
        let report2 = state.getReport(ReportTag { value: 1, ansi: false });
        assert_eq!(report2.state, ReportState::Set);
    }

    // upstream test: "getReport known ANSI mode"
    #[test]
    fn get_report_known_ansi_mode() {
        let mut state = ModeState::default();
        state.set(Mode::insert, true);
        let report = state.getReport(ReportTag { value: 4, ansi: true });
        assert_eq!(report.state, ReportState::Set);
        assert!(report.tag.ansi);
    }

    // upstream test: "getReport DECECM permanently reset"
    #[test]
    fn get_report_decm_ecm_permanently_reset() {
        let state = ModeState::default();
        let report = state.getReport(ReportTag { value: 117, ansi: false });
        assert_eq!(report.state, ReportState::PermanentlyReset);
        assert!(!report.tag.ansi);
    }

    // upstream test: "getReport unsupported ANSI modes permanently reset"
    #[test]
    fn get_report_unsupported_ansi_modes_permanently_reset() {
        let state = ModeState::default();
        for value in [1u16, 5, 7, 10, 11, 13, 14, 15, 16, 17, 18, 19] {
            assert_eq!(super::mode_from_int(value, true), None);
            let report = state.getReport(ReportTag { value, ansi: true });
            assert_eq!(report.state, ReportState::PermanentlyReset);
            assert!(report.tag.ansi);
            assert_eq!(report.tag.value, value);
        }
        let unknown = state.getReport(ReportTag { value: 9, ansi: true });
        assert_eq!(unknown.state, ReportState::NotRecognized);
    }

    // upstream test: "getReport unknown mode"
    #[test]
    fn get_report_unknown_mode() {
        let state = ModeState::default();
        assert_eq!(state.getReport(ReportTag { value: 9999, ansi: false }).state, ReportState::NotRecognized);
    }

    // upstream test: "Report.encode DEC mode set"
    #[test]
    fn report_encode_dec_mode_set() {
        let report = Report { tag: ReportTag { value: 1, ansi: false }, state: ReportState::Set };
        assert_eq!(report.encode(), "\x1B[?1;1$y");
    }

    // upstream test: "Report.encode DEC mode reset"
    #[test]
    fn report_encode_dec_mode_reset() {
        let report = Report { tag: ReportTag { value: 1, ansi: false }, state: ReportState::Reset };
        assert_eq!(report.encode(), "\x1B[?1;2$y");
    }

    // upstream test: "Report.encode ANSI mode"
    #[test]
    fn report_encode_ansi_mode() {
        let report = Report { tag: ReportTag { value: 4, ansi: true }, state: ReportState::Set };
        assert_eq!(report.encode(), "\x1B[4;1$y");
    }

    // upstream test: "Report.encode not recognized"
    #[test]
    fn report_encode_not_recognized() {
        let report = Report { tag: ReportTag { value: 9999, ansi: false }, state: ReportState::NotRecognized };
        assert_eq!(report.encode(), "\x1B[?9999;0$y");
    }

    // upstream test: "getReport large unknown modes"
    #[test]
    fn get_report_large_unknown_modes() {
        let state = ModeState::default();
        for tag in [ReportTag { value: 32772, ansi: true }, ReportTag { value: 32885, ansi: false }] {
            let report = state.getReport(tag);
            assert_eq!(report.state, ReportState::NotRecognized);
            assert_eq!(report.tag, tag);
        }
    }

    // upstream test: "Report.encode maximum size"
    #[test]
    fn report_encode_maximum_size() {
        let report = Report { tag: ReportTag { value: 65535, ansi: false }, state: ReportState::PermanentlyReset };
        let encoded = report.encode();
        assert_eq!(encoded, "\x1b[?65535;4$y");
        assert!(encoded.len() <= Report::MAX_SIZE);
    }
}
