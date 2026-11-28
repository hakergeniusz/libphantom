// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/function_keys.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! PC-style function keys table (upstream/src/input/function_keys.zig).

use super::key::Key;
use super::key_mods::Mods;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorMode { Any, Normal, Application }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeypadMode { Any, Normal, Application }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModifyKeys { Any, Set, SetOther }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub mods: Mods,
    pub mods_empty_is_any: bool,
    pub cursor: CursorMode,
    pub keypad: KeypadMode,
    pub modify_other_keys: ModifyKeys,
    pub sequence: String,
    pub sequence_decbkm: Option<String>,
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            mods: Mods::default(),
            mods_empty_is_any: true,
            cursor: CursorMode::Any,
            keypad: KeypadMode::Any,
            modify_other_keys: ModifyKeys::Any,
            sequence: String::new(),
            sequence_decbkm: None,
        }
    }
}

fn entry(seq: &str) -> Entry {
    Entry { sequence: seq.to_string(), ..Entry::default() }
}

fn with_mods(mods: Mods, seq: &str) -> Entry {
    Entry { mods, sequence: seq.to_string(), ..Entry::default() }
}

fn modify(mods: Mods, mode: ModifyKeys, seq: &str) -> Entry {
    Entry { mods, modify_other_keys: mode, sequence: seq.to_string(), ..Entry::default() }
}

/// Modifier combinations for modify-other-key sequences (code = index + 2).
pub static MODIFIERS: [Mods; 15] = [
    Mods::new(false, false, false, false, false, false, 0).with_shift(true),
    Mods::new(false, false, false, false, false, false, 0).with_alt(true),
    Mods::new(false, false, false, false, false, false, 0).with_shift(true).with_alt(true),
    Mods::new(false, false, false, false, false, false, 0).with_ctrl(true),
    Mods::new(false, false, false, false, false, false, 0).with_shift(true).with_ctrl(true),
    Mods::new(false, false, false, false, false, false, 0).with_alt(true).with_ctrl(true),
    Mods::new(false, false, false, false, false, false, 0).with_shift(true).with_alt(true).with_ctrl(true),
    Mods::new(false, false, false, false, false, false, 0).with_super(true),
    Mods::new(false, false, false, false, false, false, 0).with_shift(true).with_super(true),
    Mods::new(false, false, false, false, false, false, 0).with_alt(true).with_super(true),
    Mods::new(false, false, false, false, false, false, 0).with_shift(true).with_alt(true).with_super(true),
    Mods::new(false, false, false, false, false, false, 0).with_ctrl(true).with_super(true),
    Mods::new(false, false, false, false, false, false, 0).with_shift(true).with_ctrl(true).with_super(true),
    Mods::new(false, false, false, false, false, false, 0).with_alt(true).with_ctrl(true).with_super(true),
    Mods::new(false, false, false, false, false, false, 0).with_shift(true).with_alt(true).with_ctrl(true).with_super(true),
];

/// Constructs a set of pc-style function key entries using the given format.
/// The format has exactly one `{}` hole for the mods code.
fn pc_style(fmt: &str) -> Vec<Entry> {
    MODIFIERS.iter().enumerate().map(|(i, mods)| {
        let code = i + 2;
        entry(&fmt.replace("{}", &code.to_string()))
            .with_mods_impl(*mods)
    }).collect()
}

impl Entry {
    fn with_mods_impl(mut self, mods: Mods) -> Self {
        self.mods = mods;
        self
    }
    fn keypad_mode(mut self, mode: KeypadMode) -> Self {
        self.keypad = mode;
        self
    }
    fn cursor_mode(mut self, mode: CursorMode) -> Self {
        self.cursor = mode;
        self
    }
}

/// Entries that depend on the cursor key setting.
fn cursor_key(normal: &str, application: &str) -> Vec<Entry> {
    vec![
        entry(normal).cursor_mode(CursorMode::Normal),
        entry(application).cursor_mode(CursorMode::Application),
    ]
}

/// Default keypad application mode entry.
fn kp_default(suffix: &str) -> Entry {
    Entry {
        mods_empty_is_any: false,
        keypad: KeypadMode::Application,
        sequence: format!("\x1bO{}", suffix),
        ..Entry::default()
    }
}

/// Entries for a keypad key.
fn kp_keys(suffix: &str, normal: &str) -> Vec<Entry> {
    let mut result = vec![kp_default(suffix)];
    for mut e in pc_style(&format!("\x1bO{{}}{}", suffix)) {
        e.keypad = KeypadMode::Application;
        result.push(e);
    }
    result.push(Entry {
        keypad: KeypadMode::Normal,
        sequence: normal.to_string(),
        ..Entry::default()
    });
    result
}

fn build_keys() -> Vec<Vec<Entry>> {
    let mut result: Vec<Vec<Entry>> = (0..super::key::W3C_NAMES.len()).map(|_| Vec::new()).collect();
    let mut set = |key: Key, entries: Vec<Entry>| {
        result[key as usize] = entries;
    };

    set(Key::arrow_up, {
        let mut v = pc_style("\x1b[1;{}A");
        v.extend(cursor_key("\x1b[A", "\x1bOA"));
        v
    });
    set(Key::arrow_down, {
        let mut v = pc_style("\x1b[1;{}B");
        v.extend(cursor_key("\x1b[B", "\x1bOB"));
        v
    });
    set(Key::arrow_right, {
        let mut v = pc_style("\x1b[1;{}C");
        v.extend(cursor_key("\x1b[C", "\x1bOC"));
        v
    });
    set(Key::arrow_left, {
        let mut v = pc_style("\x1b[1;{}D");
        v.extend(cursor_key("\x1b[D", "\x1bOD"));
        v
    });
    set(Key::home, {
        let mut v = pc_style("\x1b[1;{}H");
        v.extend(cursor_key("\x1b[H", "\x1bOH"));
        v
    });
    set(Key::end, {
        let mut v = pc_style("\x1b[1;{}F");
        v.extend(cursor_key("\x1b[F", "\x1bOF"));
        v
    });
    set(Key::insert, {
        let mut v = pc_style("\x1b[2;{}~");
        v.push(entry("\x1B[2~"));
        v
    });
    set(Key::delete, {
        let mut v = pc_style("\x1b[3;{}~");
        v.push(entry("\x1B[3~"));
        v
    });
    set(Key::page_up, {
        let mut v = pc_style("\x1b[5;{}~");
        v.push(entry("\x1B[5~"));
        v
    });
    set(Key::page_down, {
        let mut v = pc_style("\x1b[6;{}~");
        v.push(entry("\x1B[6~"));
        v
    });
    set(Key::help, {
        let mut v = pc_style("\x1b[28;{}~");
        v.push(entry("\x1B[28~"));
        v
    });
    set(Key::context_menu, {
        let mut v = pc_style("\x1b[29;{}~");
        v.push(entry("\x1B[29~"));
        v
    });

    let fkeys = [
        (Key::f1, "\x1b[1;{}P", "\x1BOP"),
        (Key::f2, "\x1b[1;{}Q", "\x1BOQ"),
        (Key::f3, "\x1b[13;{}~", "\x1BOR"),
        (Key::f4, "\x1b[1;{}S", "\x1BOS"),
        (Key::f5, "\x1b[15;{}~", "\x1B[15~"),
        (Key::f6, "\x1b[17;{}~", "\x1B[17~"),
        (Key::f7, "\x1b[18;{}~", "\x1B[18~"),
        (Key::f8, "\x1b[19;{}~", "\x1B[19~"),
        (Key::f9, "\x1b[20;{}~", "\x1B[20~"),
        (Key::f10, "\x1b[21;{}~", "\x1B[21~"),
        (Key::f11, "\x1b[23;{}~", "\x1B[23~"),
        (Key::f12, "\x1b[24;{}~", "\x1B[24~"),
        (Key::f13, "\x1b[25;{}~", "\x1B[25~"),
        (Key::f14, "\x1b[26;{}~", "\x1B[26~"),
        (Key::f15, "\x1b[28;{}~", "\x1B[28~"),
        (Key::f16, "\x1b[29;{}~", "\x1B[29~"),
        (Key::f17, "\x1b[31;{}~", "\x1B[31~"),
        (Key::f18, "\x1b[32;{}~", "\x1B[32~"),
        (Key::f19, "\x1b[33;{}~", "\x1B[33~"),
        (Key::f20, "\x1b[34;{}~", "\x1B[34~"),
        (Key::f21, "\x1b[42;{}~", "\x1B[42~"),
        (Key::f22, "\x1b[43;{}~", "\x1B[43~"),
        (Key::f23, "\x1b[44;{}~", "\x1B[44~"),
        (Key::f24, "\x1b[45;{}~", "\x1B[45~"),
        (Key::f25, "\x1b[46;{}~", "\x1B[46~"),
    ];
    for (key, fmt, seq) in fkeys {
        let mut v = pc_style(fmt);
        v.push(entry(seq));
        set(key, v);
    }

    let keypad = [
        (Key::numpad_0, "p", "0"), (Key::numpad_1, "q", "1"), (Key::numpad_2, "r", "2"),
        (Key::numpad_3, "s", "3"), (Key::numpad_4, "t", "4"), (Key::numpad_5, "u", "5"),
        (Key::numpad_6, "v", "6"), (Key::numpad_7, "w", "7"), (Key::numpad_8, "x", "8"),
        (Key::numpad_9, "y", "9"), (Key::numpad_decimal, "n", "."), (Key::numpad_divide, "o", "/"),
        (Key::numpad_multiply, "j", "*"), (Key::numpad_subtract, "m", "-"), (Key::numpad_add, "k", "+"),
        (Key::numpad_enter, "M", "\r"),
    ];
    for (key, suffix, normal) in keypad {
        set(key, kp_keys(suffix, normal));
    }
    set(Key::numpad_up, {
        let mut v = pc_style("\x1b[1;{}A");
        v.extend(cursor_key("\x1b[A", "\x1bOA"));
        v
    });
    set(Key::numpad_down, {
        let mut v = pc_style("\x1b[1;{}B");
        v.extend(cursor_key("\x1b[B", "\x1bOB"));
        v
    });
    set(Key::numpad_right, {
        let mut v = pc_style("\x1b[1;{}C");
        v.extend(cursor_key("\x1b[C", "\x1bOC"));
        v
    });
    set(Key::numpad_left, {
        let mut v = pc_style("\x1b[1;{}D");
        v.extend(cursor_key("\x1b[D", "\x1bOD"));
        v
    });
    set(Key::numpad_begin, {
        let mut v = pc_style("\x1b[1;{}E");
        v.extend(cursor_key("\x1b[E", "\x1bOE"));
        v
    });
    set(Key::numpad_home, {
        let mut v = pc_style("\x1b[1;{}H");
        v.extend(cursor_key("\x1b[H", "\x1bOH"));
        v
    });
    set(Key::numpad_end, {
        let mut v = pc_style("\x1b[1;{}F");
        v.extend(cursor_key("\x1b[F", "\x1bOF"));
        v
    });
    set(Key::numpad_insert, {
        let mut v = pc_style("\x1b[2;{}~");
        v.push(entry("\x1B[2~"));
        v
    });
    set(Key::numpad_delete, {
        let mut v = pc_style("\x1b[3;{}~");
        v.push(entry("\x1B[3~"));
        v
    });
    set(Key::numpad_page_up, {
        let mut v = pc_style("\x1b[5;{}~");
        v.push(entry("\x1B[5~"));
        v
    });
    set(Key::numpad_page_down, {
        let mut v = pc_style("\x1b[6;{}~");
        v.push(entry("\x1B[6~"));
        v
    });

    let sh = Mods::default().with_shift(true);
    let al = Mods::default().with_alt(true);
    let ct = Mods::default().with_ctrl(true);
    let sup = Mods::default().with_super(true);
    let sha = sh.with_alt(true);
    let ctsh = ct.with_shift(true);
    let alct = al.with_ctrl(true);
    let shalct = sha.with_ctrl(true);
    let supsh = sup.with_shift(true);
    let supal = sup.with_alt(true);
    let supalsh = supal.with_shift(true);
    let supct = sup.with_ctrl(true);
    let supctsh = supct.with_shift(true);
    let supalct = supal.with_ctrl(true);
    let supalctsh = supalct.with_shift(true);

    set(Key::backspace, vec![
        modify(sh, ModifyKeys::Set, "\x7f"),
        modify(al, ModifyKeys::Set, "\x1b\x7f"),
        modify(sha, ModifyKeys::Set, "\x1b\x7f"),
        modify(ctsh, ModifyKeys::Set, "\x08"),
        modify(alct, ModifyKeys::Set, "\x1b\x08"),
        modify(shalct, ModifyKeys::Set, "\x1b\x08"),
        modify(sup, ModifyKeys::Set, "\x7f"),
        modify(supsh, ModifyKeys::Set, "\x7f"),
        modify(supal, ModifyKeys::Set, "\x1b\x7f"),
        modify(supalsh, ModifyKeys::Set, "\x1b\x7f"),
        modify(supct, ModifyKeys::Set, "\x08"),
        modify(supctsh, ModifyKeys::Set, "\x08"),
        modify(supalct, ModifyKeys::Set, "\x1b\x08"),
        modify(supalctsh, ModifyKeys::Set, "\x1b\x08"),

        modify(sh, ModifyKeys::SetOther, "\x1b[27;2;127~"),
        modify(al, ModifyKeys::SetOther, "\x1b[27;3;127~"),
        modify(sha, ModifyKeys::SetOther, "\x1b[27;4;127~"),
        modify(ctsh, ModifyKeys::SetOther, "\x1b[27;6;127~"),
        modify(alct, ModifyKeys::SetOther, "\x1b[27;7;127~"),
        modify(shalct, ModifyKeys::SetOther, "\x1b[27;8;127~"),
        modify(sup, ModifyKeys::SetOther, "\x1b[27;9;127~"),
        modify(supsh, ModifyKeys::SetOther, "\x1b[27;10;127~"),
        modify(supal, ModifyKeys::SetOther, "\x1b[27;11;127~"),
        modify(supalsh, ModifyKeys::SetOther, "\x1b[27;12;127~"),
        modify(supct, ModifyKeys::SetOther, "\x1b[27;13;127~"),
        modify(supctsh, ModifyKeys::SetOther, "\x1b[27;14;127~"),
        modify(supalct, ModifyKeys::SetOther, "\x1b[27;15;127~"),
        modify(supalctsh, ModifyKeys::SetOther, "\x1b[27;16;127~"),

        Entry { sequence_decbkm: Some("\x7f".to_string()), ..with_mods(ct, "\x08") },
        Entry { sequence_decbkm: Some("\x08".to_string()), ..entry("\x7f") },
    ]);

    set(Key::tab, vec![
        modify(sh, ModifyKeys::Set, "\x1b[Z"),
        modify(al, ModifyKeys::Set, "\x1b\t"),
        modify(sh, ModifyKeys::SetOther, "\x1b[27;2;9~"),
        modify(al, ModifyKeys::SetOther, "\x1b[27;3;9~"),
        with_mods(sha, "\x1b[27;4;9~"),
        with_mods(ct, "\x1b[27;5;9~"),
        with_mods(ctsh, "\x1b[27;6;9~"),
        with_mods(alct, "\x1b[27;7;9~"),
        with_mods(shalct, "\x1b[27;8;9~"),
        with_mods(sup, "\x1b[27;9;9~"),
        with_mods(supsh, "\x1b[27;10;9~"),
        with_mods(supal, "\x1b[27;11;9~"),
        with_mods(supalsh, "\x1b[27;12;9~"),
        with_mods(supct, "\x1b[27;13;9~"),
        with_mods(supctsh, "\x1b[27;14;9~"),
        with_mods(supalct, "\x1b[27;15;9~"),
        with_mods(supalctsh, "\x1b[27;16;9~"),
        entry("\t"),
    ]);

    set(Key::enter, vec![
        with_mods(sh, "\x1b[27;2;13~"),
        modify(al, ModifyKeys::Set, "\x1b\r"),
        modify(al, ModifyKeys::SetOther, "\x1b[27;3;13~"),
        with_mods(sha, "\x1b[27;4;13~"),
        with_mods(ct, "\x1b[27;5;13~"),
        with_mods(ctsh, "\x1b[27;6;13~"),
        with_mods(alct, "\x1b[27;7;13~"),
        with_mods(shalct, "\x1b[27;8;13~"),
        with_mods(sup, "\x1b[27;9;13~"),
        with_mods(supsh, "\x1b[27;10;13~"),
        with_mods(supal, "\x1b[27;11;13~"),
        with_mods(supalsh, "\x1b[27;12;13~"),
        with_mods(supct, "\x1b[27;13;13~"),
        with_mods(supctsh, "\x1b[27;14;13~"),
        with_mods(supalct, "\x1b[27;15;13~"),
        with_mods(supalctsh, "\x1b[27;16;13~"),
        entry("\r"),
    ]);

    set(Key::escape, vec![
        with_mods(sh, "\x1b[27;2;27~"),
        modify(al, ModifyKeys::Set, "\x1b\x1b"),
        modify(al, ModifyKeys::SetOther, "\x1b[27;3;27~"),
        with_mods(sha, "\x1b[27;4;27~"),
        with_mods(ct, "\x1b[27;5;27~"),
        with_mods(ctsh, "\x1b[27;6;27~"),
        with_mods(alct, "\x1b[27;7;27~"),
        with_mods(shalct, "\x1b[27;8;27~"),
        with_mods(sup, "\x1b[27;9;27~"),
        with_mods(supsh, "\x1b[27;10;27~"),
        with_mods(supal, "\x1b[27;11;27~"),
        with_mods(supalsh, "\x1b[27;12;27~"),
        with_mods(supct, "\x1b[27;13;27~"),
        with_mods(supctsh, "\x1b[27;14;27~"),
        with_mods(supalct, "\x1b[27;15;27~"),
        with_mods(supalctsh, "\x1b[27;16;27~"),
        entry("\x1b"),
    ]);

    result
}

static KEYS: OnceLock<Vec<Vec<Entry>>> = OnceLock::new();

/// The list of keys and their entry values (upstream `keys`).
pub fn keys(key: Key) -> &'static [Entry] {
    &KEYS.get_or_init(build_keys)[key as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test "keys" - sequence must fit termio's Small buffer (38 bytes).
    #[test]
    fn keys() {
        let table = KEYS.get_or_init(build_keys);
        for entries in table {
            for e in entries {
                assert!(e.sequence.len() <= 38);
            }
        }
    }
}
