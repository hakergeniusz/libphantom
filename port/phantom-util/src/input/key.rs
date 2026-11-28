// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/key.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Physical key codes and key events. Mirrors upstream/src/input/key.zig.

use super::key_mods::Mods;

/// Backed by a C int; discriminant order matches upstream and include/ghostty.h.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Key {
    unidentified, backquote, backslash, bracket_left, bracket_right, comma, digit_0, digit_1, digit_2, digit_3, digit_4, digit_5, digit_6, digit_7, digit_8, digit_9, equal, intl_backslash, intl_ro, intl_yen, key_a, key_b, key_c, key_d, key_e, key_f, key_g, key_h, key_i, key_j, key_k, key_l, key_m, key_n, key_o, key_p, key_q, key_r, key_s, key_t, key_u, key_v, key_w, key_x, key_y, key_z, minus, period, quote, semicolon, slash, alt_left, alt_right, backspace, caps_lock, context_menu, control_left, control_right, enter, meta_left, meta_right, shift_left, shift_right, space, tab, convert, kana_mode, non_convert, delete, end, help, home, insert, page_down, page_up, arrow_down, arrow_left, arrow_right, arrow_up, num_lock, numpad_0, numpad_1, numpad_2, numpad_3, numpad_4, numpad_5, numpad_6, numpad_7, numpad_8, numpad_9, numpad_add, numpad_backspace, numpad_clear, numpad_clear_entry, numpad_comma, numpad_decimal, numpad_divide, numpad_enter, numpad_equal, numpad_memory_add, numpad_memory_clear, numpad_memory_recall, numpad_memory_store, numpad_memory_subtract, numpad_multiply, numpad_paren_left, numpad_paren_right, numpad_subtract, numpad_separator, numpad_up, numpad_down, numpad_right, numpad_left, numpad_begin, numpad_home, numpad_end, numpad_insert, numpad_delete, numpad_page_up, numpad_page_down, escape, f1, f2, f3, f4, f5, f6, f7, f8, f9, f10, f11, f12, f13, f14, f15, f16, f17, f18, f19, f20, f21, f22, f23, f24, f25, r#fn, fn_lock, print_screen, scroll_lock, pause, browser_back, browser_favorites, browser_forward, browser_home, browser_refresh, browser_search, browser_stop, eject, launch_app_1, launch_app_2, launch_mail, media_play_pause, media_select, media_stop, media_track_next, media_track_previous, power, sleep, audio_volume_down, audio_volume_mute, audio_volume_up, wake_up, copy, cut, paste,
}

/// W3C names, indexed by `Key as usize` (upstream `Key.w3c()`).
pub const W3C_NAMES: [&str; 176] = [
    "Unidentified",
    "Backquote",
    "Backslash",
    "BracketLeft",
    "BracketRight",
    "Comma",
    "Digit0",
    "Digit1",
    "Digit2",
    "Digit3",
    "Digit4",
    "Digit5",
    "Digit6",
    "Digit7",
    "Digit8",
    "Digit9",
    "Equal",
    "IntlBackslash",
    "IntlRo",
    "IntlYen",
    "KeyA",
    "KeyB",
    "KeyC",
    "KeyD",
    "KeyE",
    "KeyF",
    "KeyG",
    "KeyH",
    "KeyI",
    "KeyJ",
    "KeyK",
    "KeyL",
    "KeyM",
    "KeyN",
    "KeyO",
    "KeyP",
    "KeyQ",
    "KeyR",
    "KeyS",
    "KeyT",
    "KeyU",
    "KeyV",
    "KeyW",
    "KeyX",
    "KeyY",
    "KeyZ",
    "Minus",
    "Period",
    "Quote",
    "Semicolon",
    "Slash",
    "AltLeft",
    "AltRight",
    "Backspace",
    "CapsLock",
    "ContextMenu",
    "ControlLeft",
    "ControlRight",
    "Enter",
    "MetaLeft",
    "MetaRight",
    "ShiftLeft",
    "ShiftRight",
    "Space",
    "Tab",
    "Convert",
    "KanaMode",
    "NonConvert",
    "Delete",
    "End",
    "Help",
    "Home",
    "Insert",
    "PageDown",
    "PageUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "ArrowUp",
    "NumLock",
    "Numpad0",
    "Numpad1",
    "Numpad2",
    "Numpad3",
    "Numpad4",
    "Numpad5",
    "Numpad6",
    "Numpad7",
    "Numpad8",
    "Numpad9",
    "NumpadAdd",
    "NumpadBackspace",
    "NumpadClear",
    "NumpadClearEntry",
    "NumpadComma",
    "NumpadDecimal",
    "NumpadDivide",
    "NumpadEnter",
    "NumpadEqual",
    "NumpadMemoryAdd",
    "NumpadMemoryClear",
    "NumpadMemoryRecall",
    "NumpadMemoryStore",
    "NumpadMemorySubtract",
    "NumpadMultiply",
    "NumpadParenLeft",
    "NumpadParenRight",
    "NumpadSubtract",
    "NumpadSeparator",
    "NumpadUp",
    "NumpadDown",
    "NumpadRight",
    "NumpadLeft",
    "NumpadBegin",
    "NumpadHome",
    "NumpadEnd",
    "NumpadInsert",
    "NumpadDelete",
    "NumpadPageUp",
    "NumpadPageDown",
    "Escape",
    "F1",
    "F2",
    "F3",
    "F4",
    "F5",
    "F6",
    "F7",
    "F8",
    "F9",
    "F10",
    "F11",
    "F12",
    "F13",
    "F14",
    "F15",
    "F16",
    "F17",
    "F18",
    "F19",
    "F20",
    "F21",
    "F22",
    "F23",
    "F24",
    "F25",
    "Fn",
    "FnLock",
    "PrintScreen",
    "ScrollLock",
    "Pause",
    "BrowserBack",
    "BrowserFavorites",
    "BrowserForward",
    "BrowserHome",
    "BrowserRefresh",
    "BrowserSearch",
    "BrowserStop",
    "Eject",
    "LaunchApp1",
    "LaunchApp2",
    "LaunchMail",
    "MediaPlayPause",
    "MediaSelect",
    "MediaStop",
    "MediaTrackNext",
    "MediaTrackPrevious",
    "Power",
    "Sleep",
    "AudioVolumeDown",
    "AudioVolumeMute",
    "AudioVolumeUp",
    "WakeUp",
    "Copy",
    "Cut",
    "Paste",
];

/// Upstream enum names, indexed by `Key as usize`.
pub const NAMES: [&str; 176] = [
    "unidentified",
    "backquote",
    "backslash",
    "bracket_left",
    "bracket_right",
    "comma",
    "digit_0",
    "digit_1",
    "digit_2",
    "digit_3",
    "digit_4",
    "digit_5",
    "digit_6",
    "digit_7",
    "digit_8",
    "digit_9",
    "equal",
    "intl_backslash",
    "intl_ro",
    "intl_yen",
    "key_a",
    "key_b",
    "key_c",
    "key_d",
    "key_e",
    "key_f",
    "key_g",
    "key_h",
    "key_i",
    "key_j",
    "key_k",
    "key_l",
    "key_m",
    "key_n",
    "key_o",
    "key_p",
    "key_q",
    "key_r",
    "key_s",
    "key_t",
    "key_u",
    "key_v",
    "key_w",
    "key_x",
    "key_y",
    "key_z",
    "minus",
    "period",
    "quote",
    "semicolon",
    "slash",
    "alt_left",
    "alt_right",
    "backspace",
    "caps_lock",
    "context_menu",
    "control_left",
    "control_right",
    "enter",
    "meta_left",
    "meta_right",
    "shift_left",
    "shift_right",
    "space",
    "tab",
    "convert",
    "kana_mode",
    "non_convert",
    "delete",
    "end",
    "help",
    "home",
    "insert",
    "page_down",
    "page_up",
    "arrow_down",
    "arrow_left",
    "arrow_right",
    "arrow_up",
    "num_lock",
    "numpad_0",
    "numpad_1",
    "numpad_2",
    "numpad_3",
    "numpad_4",
    "numpad_5",
    "numpad_6",
    "numpad_7",
    "numpad_8",
    "numpad_9",
    "numpad_add",
    "numpad_backspace",
    "numpad_clear",
    "numpad_clear_entry",
    "numpad_comma",
    "numpad_decimal",
    "numpad_divide",
    "numpad_enter",
    "numpad_equal",
    "numpad_memory_add",
    "numpad_memory_clear",
    "numpad_memory_recall",
    "numpad_memory_store",
    "numpad_memory_subtract",
    "numpad_multiply",
    "numpad_paren_left",
    "numpad_paren_right",
    "numpad_subtract",
    "numpad_separator",
    "numpad_up",
    "numpad_down",
    "numpad_right",
    "numpad_left",
    "numpad_begin",
    "numpad_home",
    "numpad_end",
    "numpad_insert",
    "numpad_delete",
    "numpad_page_up",
    "numpad_page_down",
    "escape",
    "f1",
    "f2",
    "f3",
    "f4",
    "f5",
    "f6",
    "f7",
    "f8",
    "f9",
    "f10",
    "f11",
    "f12",
    "f13",
    "f14",
    "f15",
    "f16",
    "f17",
    "f18",
    "f19",
    "f20",
    "f21",
    "f22",
    "f23",
    "f24",
    "f25",
    "fn",
    "fn_lock",
    "print_screen",
    "scroll_lock",
    "pause",
    "browser_back",
    "browser_favorites",
    "browser_forward",
    "browser_home",
    "browser_refresh",
    "browser_search",
    "browser_stop",
    "eject",
    "launch_app_1",
    "launch_app_2",
    "launch_mail",
    "media_play_pause",
    "media_select",
    "media_stop",
    "media_track_next",
    "media_track_previous",
    "power",
    "sleep",
    "audio_volume_down",
    "audio_volume_mute",
    "audio_volume_up",
    "wake_up",
    "copy",
    "cut",
    "paste",
];

/// Mapping from printable characters to keys (upstream `codepoint_map`).
const CODEPOINT_MAP: [(char, Key); 64] = [
    ('a', Key::key_a),
    ('b', Key::key_b),
    ('c', Key::key_c),
    ('d', Key::key_d),
    ('e', Key::key_e),
    ('f', Key::key_f),
    ('g', Key::key_g),
    ('h', Key::key_h),
    ('i', Key::key_i),
    ('j', Key::key_j),
    ('k', Key::key_k),
    ('l', Key::key_l),
    ('m', Key::key_m),
    ('n', Key::key_n),
    ('o', Key::key_o),
    ('p', Key::key_p),
    ('q', Key::key_q),
    ('r', Key::key_r),
    ('s', Key::key_s),
    ('t', Key::key_t),
    ('u', Key::key_u),
    ('v', Key::key_v),
    ('w', Key::key_w),
    ('x', Key::key_x),
    ('y', Key::key_y),
    ('z', Key::key_z),
    ('0', Key::digit_0),
    ('1', Key::digit_1),
    ('2', Key::digit_2),
    ('3', Key::digit_3),
    ('4', Key::digit_4),
    ('5', Key::digit_5),
    ('6', Key::digit_6),
    ('7', Key::digit_7),
    ('8', Key::digit_8),
    ('9', Key::digit_9),
    (';', Key::semicolon),
    (' ', Key::space),
    (',', Key::comma),
    ('`', Key::backquote),
    ('.', Key::period),
    ('/', Key::slash),
    ('-', Key::minus),
    ('=', Key::equal),
    ('[', Key::bracket_left),
    (']', Key::bracket_right),
    ('\\', Key::backslash),
    ('\t', Key::tab),
    ('0', Key::numpad_0),
    ('1', Key::numpad_1),
    ('2', Key::numpad_2),
    ('3', Key::numpad_3),
    ('4', Key::numpad_4),
    ('5', Key::numpad_5),
    ('6', Key::numpad_6),
    ('7', Key::numpad_7),
    ('8', Key::numpad_8),
    ('9', Key::numpad_9),
    ('.', Key::numpad_decimal),
    ('/', Key::numpad_divide),
    ('*', Key::numpad_multiply),
    ('-', Key::numpad_subtract),
    ('+', Key::numpad_add),
    ('=', Key::numpad_equal),
];

impl Key {
    /// Converts an ASCII character to a key, if possible (upstream `fromASCII`).
    /// Keypad keys are never returned.
    pub fn from_ascii(ch: u8) -> Option<Key> {
        for &(cp, key) in CODEPOINT_MAP.iter() {
            if key.keypad() {
                continue;
            }
            if cp as u32 == ch as u32 {
                return Some(key);
            }
        }
        None
    }

    /// Converts a W3C key code to a Ghostty key enum value (upstream `fromW3C`).
    pub fn from_w3c(code: &str) -> Option<Key> {
        if code.len() > 128 {
            return None;
        }
        let lower = code.to_ascii_lowercase();
        if let Some(key) = from_name(&lower) {
            return Some(key);
        }
        // Convert FooBar to foo_bar.
        let mut converted = String::with_capacity(code.len() * 2);
        for (i, ch) in code.chars().enumerate() {
            match ch {
                'a'..='z' => converted.push(ch),
                'A'..='Z' | '0'..='9' => {
                    if i > 0 {
                        converted.push('_');
                    }
                    converted.push(ch.to_ascii_lowercase());
                }
                _ => return None,
            }
        }
        from_name(&converted)
    }

    /// Converts a Ghostty key enum value to a W3C key code (upstream `w3c`).
    pub fn w3c(self) -> &'static str {
        W3C_NAMES[self as usize]
    }

    /// True if this key represents a printable character (upstream `printable`).
    pub fn printable(self) -> bool {
        CODEPOINT_MAP.iter().any(|&(_, key)| key == self)
    }

    /// True if this key is a modifier (upstream `modifier`).
    pub fn modifier(self) -> bool {
        matches!(self, Key::shift_left | Key::control_left | Key::alt_left | Key::meta_left
            | Key::shift_right | Key::control_right | Key::alt_right | Key::meta_right)
    }

    /// Whether this key should be remappable by the OS (upstream
    /// `shouldBeRemappable`). Writing-system keys are never remapped.
    pub fn should_be_remappable(self) -> bool {
        !matches!(self,
            Key::backquote | Key::backslash | Key::bracket_left | Key::bracket_right
            | Key::comma | Key::digit_0 | Key::digit_1 | Key::digit_2 | Key::digit_3
            | Key::digit_4 | Key::digit_5 | Key::digit_6 | Key::digit_7 | Key::digit_8
            | Key::digit_9 | Key::equal | Key::intl_backslash | Key::intl_ro | Key::intl_yen
            | Key::key_a | Key::key_b | Key::key_c | Key::key_d | Key::key_e | Key::key_f
            | Key::key_g | Key::key_h | Key::key_i | Key::key_j | Key::key_k | Key::key_l
            | Key::key_m | Key::key_n | Key::key_o | Key::key_p | Key::key_q | Key::key_r
            | Key::key_s | Key::key_t | Key::key_u | Key::key_v | Key::key_w | Key::key_x
            | Key::key_y | Key::key_z | Key::minus | Key::period | Key::quote
            | Key::semicolon | Key::slash)
    }

    /// True for keypad keys (upstream `keypad`).
    pub fn keypad(self) -> bool {
        self.w3c().starts_with("Numpad")
    }

    /// The codepoint representing this key, or null (upstream `codepoint`).
    pub fn codepoint(self) -> Option<u32> {
        CODEPOINT_MAP.iter().find(|&&(_, key)| key == self).map(|&(cp, _)| cp as u32)
    }

    /// The cimgui key constant for this key (upstream `imguiKey`). The imgui
    /// binding is a separate crate seam; without it no key has an imgui code.
    pub fn imgui_key(self) -> Option<i32> {
        let _ = self;
        None
    }

    /// True if this is a left/right super key on macOS or ctrl elsewhere.
    /// On this Linux build, ctrl keys only (upstream compile-time branch).
    pub fn ctrl_or_super(self) -> bool {
        matches!(self, Key::control_left | Key::control_right)
    }

    pub fn left_or_right_shift(self) -> bool {
        matches!(self, Key::shift_left | Key::shift_right)
    }

    pub fn left_or_right_alt(self) -> bool {
        matches!(self, Key::alt_left | Key::alt_right)
    }
}

/// Reverse lookup by upstream enum name.
fn from_name(name: &str) -> Option<Key> {
    for (i, enum_name) in NAMES.iter().enumerate() {
        if *enum_name == name {
            // Safe: NAMES covers every discriminant of Key exactly once.
            return Some(unsafe { std::mem::transmute::<i32, Key>(i as i32) });
        }
    }
    None
}

/// A generic key input event (upstream `KeyEvent`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyEvent {
    pub action: super::Action,
    pub key: Key,
    pub mods: Mods,
    pub consumed_mods: Mods,
    pub composing: bool,
    pub utf8: String,
    pub unshifted_codepoint: u32,
}

impl Default for KeyEvent {
    fn default() -> Self {
        Self {
            action: super::Action::Press,
            key: Key::unidentified,
            mods: Mods::default(),
            consumed_mods: Mods::default(),
            composing: false,
            utf8: String::new(),
            unshifted_codepoint: 0,
        }
    }
}

impl KeyEvent {
    /// Effective modifiers for keybinding lookup (upstream `effectiveMods`).
    pub fn effective_mods(&self) -> Mods {
        if self.utf8.is_empty() {
            self.mods
        } else {
            self.mods.unset(self.consumed_mods)
        }
    }

    /// Unique hash for tracking binding uniqueness (upstream `bindingHash`).
    /// Mirrors Wyhash over key, unshifted codepoint and binding mods.
    pub fn binding_hash(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        use std::hash::{Hash, Hasher};
        (self.key as i32).hash(&mut hasher);
        self.unshifted_codepoint.hash(&mut hasher);
        self.mods.binding().int().hash(&mut hasher);
        hasher.finish()
    }
}

/// Sets ctrl (non-Darwin) on the given mods (upstream `ctrlOrSuper`).
pub fn ctrl_or_super(mut mods: Mods) -> Mods {
    mods = mods.with_ctrl(true);
    mods
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test "fromASCII should not return keypad keys"
    #[test]
    fn fromascii_should_not_return_keypad_keys() {
        assert_eq!(Some(Key::digit_0), Key::from_ascii(b'0'));
        assert_eq!(None, Key::from_ascii(b'*'));
    }

    // upstream test "keypad keys"
    #[test]
    fn keypad_keys() {
        assert!(Key::numpad_0.keypad());
        assert!(!Key::digit_1.keypad());
    }

    // upstream test "w3c"
    #[test]
    fn w3c() {
        for i in 0..W3C_NAMES.len() {
            let key = unsafe { std::mem::transmute::<i32, Key>(i as i32) };
            let name = key.w3c();
            assert_eq!(Some(key), Key::from_w3c(name), "key {}", i);
        }
    }

    // upstream test "ctrlOrSuper"
    #[test]
    fn ctrlorsuper() {
        let m = ctrl_or_super(Mods::default());
        assert!(m.ctrl_or_super());
    }
}
