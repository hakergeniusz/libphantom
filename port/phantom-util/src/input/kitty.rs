// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/kitty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty keyboard protocol key table (upstream/src/input/kitty.zig).

use super::key::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub key: Key,
    pub code: u32,
    pub final_byte: u8,
    pub modifier: bool,
}

/// Raw tuple form used to build `ENTRIES` (upstream `RawEntry`).
pub type RawEntry = (Key, u32, u8, bool);

pub const RAW_ENTRIES: [RawEntry; 81] = [
    (Key::escape, 27, b'u', false),
    (Key::enter, 13, b'u', false),
    (Key::tab, 9, b'u', false),
    (Key::backspace, 127, b'u', false),
    (Key::insert, 2, b'~', false),
    (Key::delete, 3, b'~', false),
    (Key::arrow_left, 1, b'D', false),
    (Key::arrow_right, 1, b'C', false),
    (Key::arrow_up, 1, b'A', false),
    (Key::arrow_down, 1, b'B', false),
    (Key::page_up, 5, b'~', false),
    (Key::page_down, 6, b'~', false),
    (Key::home, 1, b'H', false),
    (Key::end, 1, b'F', false),
    (Key::caps_lock, 57358, b'u', true),
    (Key::scroll_lock, 57359, b'u', false),
    (Key::num_lock, 57360, b'u', true),
    (Key::print_screen, 57361, b'u', false),
    (Key::pause, 57362, b'u', false),
    (Key::f1, 1, b'P', false),
    (Key::f2, 1, b'Q', false),
    (Key::f3, 13, b'~', false),
    (Key::f4, 1, b'S', false),
    (Key::f5, 15, b'~', false),
    (Key::f6, 17, b'~', false),
    (Key::f7, 18, b'~', false),
    (Key::f8, 19, b'~', false),
    (Key::f9, 20, b'~', false),
    (Key::f10, 21, b'~', false),
    (Key::f11, 23, b'~', false),
    (Key::f12, 24, b'~', false),
    (Key::f13, 57376, b'u', false),
    (Key::f14, 57377, b'u', false),
    (Key::f15, 57378, b'u', false),
    (Key::f16, 57379, b'u', false),
    (Key::f17, 57380, b'u', false),
    (Key::f18, 57381, b'u', false),
    (Key::f19, 57382, b'u', false),
    (Key::f20, 57383, b'u', false),
    (Key::f21, 57384, b'u', false),
    (Key::f22, 57385, b'u', false),
    (Key::f23, 57386, b'u', false),
    (Key::f24, 57387, b'u', false),
    (Key::f25, 57388, b'u', false),
    (Key::numpad_0, 57399, b'u', false),
    (Key::numpad_1, 57400, b'u', false),
    (Key::numpad_2, 57401, b'u', false),
    (Key::numpad_3, 57402, b'u', false),
    (Key::numpad_4, 57403, b'u', false),
    (Key::numpad_5, 57404, b'u', false),
    (Key::numpad_6, 57405, b'u', false),
    (Key::numpad_7, 57406, b'u', false),
    (Key::numpad_8, 57407, b'u', false),
    (Key::numpad_9, 57408, b'u', false),
    (Key::numpad_decimal, 57409, b'u', false),
    (Key::numpad_divide, 57410, b'u', false),
    (Key::numpad_multiply, 57411, b'u', false),
    (Key::numpad_subtract, 57412, b'u', false),
    (Key::numpad_add, 57413, b'u', false),
    (Key::numpad_enter, 57414, b'u', false),
    (Key::numpad_equal, 57415, b'u', false),
    (Key::numpad_separator, 57416, b'u', false),
    (Key::numpad_left, 57417, b'u', false),
    (Key::numpad_right, 57418, b'u', false),
    (Key::numpad_up, 57419, b'u', false),
    (Key::numpad_down, 57420, b'u', false),
    (Key::numpad_page_up, 57421, b'u', false),
    (Key::numpad_page_down, 57422, b'u', false),
    (Key::numpad_home, 57423, b'u', false),
    (Key::numpad_end, 57424, b'u', false),
    (Key::numpad_insert, 57425, b'u', false),
    (Key::numpad_delete, 57426, b'u', false),
    (Key::numpad_begin, 57427, b'u', false),
    (Key::shift_left, 57441, b'u', true),
    (Key::shift_right, 57447, b'u', true),
    (Key::control_left, 57442, b'u', true),
    (Key::control_right, 57448, b'u', true),
    (Key::meta_left, 57444, b'u', true),
    (Key::meta_right, 57450, b'u', true),
    (Key::alt_left, 57443, b'u', true),
    (Key::alt_right, 57449, b'u', true),
];

/// The full kitty keymap (upstream `entries`).
pub fn entries() -> &'static [Entry] {
    use std::sync::OnceLock;
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| RAW_ENTRIES.iter().map(|&(key, code, final_byte, modifier)| {
        Entry { key, code, final_byte, modifier }
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    // upstream test { (force comptime evaluation of entries) }
    #[test]
    fn entries_resolve() {
        assert!(!entries().is_empty());
    }
}
