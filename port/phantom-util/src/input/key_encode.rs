// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/key_encode.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Key event encoding (legacy, CSI u and Kitty). Mirrors upstream/src/input/key_encode.zig.
//! No macOS-only branches are compiled on this Linux target.

use super::function_keys;
use super::key::{self, Key};
use super::key_mods::Mods;
use super::kitty;

/// Kitty keyboard protocol flags (upstream `terminal/kitty/key.zig:Flags`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KittyFlags {
    pub disambiguate: bool,
    pub report_events: bool,
    pub report_alternates: bool,
    pub report_all: bool,
    pub report_associated: bool,
}

impl KittyFlags {
    pub const DISABLED: KittyFlags = KittyFlags {
        disambiguate: false,
        report_events: false,
        report_alternates: false,
        report_all: false,
        report_associated: false,
    };
    pub const ALL: KittyFlags = KittyFlags {
        disambiguate: true,
        report_events: true,
        report_alternates: true,
        report_all: true,
        report_associated: true,
    };
    pub fn int(self) -> u8 {
        (self.disambiguate as u8)
            | (self.report_events as u8) << 1
            | (self.report_alternates as u8) << 2
            | (self.report_all as u8) << 3
            | (self.report_associated as u8) << 4
    }
}

/// How macOS option behaves (upstream `input/config.zig:OptionAsAlt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OptionAsAlt {
    #[default]
    False,
    True,
    Left,
    Right,
}

/// Options affecting key encoding (upstream `Options`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub cursor_key_application: bool,
    pub keypad_key_application: bool,
    pub backarrow_key_mode: bool,
    pub ignore_keypad_with_numlock: bool,
    pub alt_esc_prefix: bool,
    pub modify_other_keys_state_2: bool,
    pub kitty_flags: KittyFlags,
    pub macos_option_as_alt: OptionAsAlt,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            cursor_key_application: false,
            keypad_key_application: false,
            backarrow_key_mode: false,
            ignore_keypad_with_numlock: false,
            alt_esc_prefix: false,
            modify_other_keys_state_2: false,
            kitty_flags: KittyFlags::DISABLED,
            macos_option_as_alt: OptionAsAlt::False,
        }
    }
}

/// Encode the key event into `out` (upstream `encode`).
pub fn encode(out: &mut Vec<u8>, event: &key::KeyEvent, opts: Options) -> Result<(), Error> {
    if opts.kitty_flags.int() != 0 {
        kitty(out, event, opts)
    } else {
        legacy(out, event, opts)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OutOfMemory,
    InvalidInput,
    NoSpaceLeft,
}

/// Kitty keyboard protocol encoding (upstream `kitty`).
pub fn kitty(out: &mut Vec<u8>, event: &key::KeyEvent, opts: Options) -> Result<(), Error> {
    if opts.kitty_flags.int() == 0 {
        return legacy(out, event, opts);
    }

    if event.action == super::Action::Release {
        if !opts.kitty_flags.report_events {
            return Ok(());
        }
        if !opts.kitty_flags.report_all {
            match event.key {
                Key::enter | Key::backspace | Key::tab => return Ok(()),
                _ => {}
            }
        }
    }

    let all_mods = event.mods;
    let effective_mods = event.effective_mods();
    let binding_mods = effective_mods.binding();

    let entry_: Option<kitty::Entry> = {
        let mut found = None;
        for &entry in kitty::entries() {
            if entry.key == event.key {
                found = Some(entry);
                break;
            }
        }
        if found.is_none() && event.unshifted_codepoint > 0 {
            found = Some(kitty::Entry {
                key: event.key,
                code: event.unshifted_codepoint,
                final_byte: b'u',
                modifier: false,
            });
        }
        found
    };

    // preprocessing
    'preprocessing: {
        if event.composing {
            if let Some(entry) = entry_ {
                if entry.modifier {
                    break 'preprocessing;
                }
            }
            return Ok(());
        }

        if !event.utf8.is_empty() {
            match event.key {
                Key::enter => {
                    if is_control_utf8(&event.utf8) {
                        // fall through
                    } else {
                        return write_all(out, event.utf8.as_bytes());
                    }
                }
                Key::backspace => {
                    if is_control_utf8(&event.utf8) {
                        // fall through
                    } else {
                        return Ok(());
                    }
                }
                _ => {}
            }
        }

        if !opts.kitty_flags.report_all {
            if binding_mods.empty() {
                match event.key {
                    Key::enter => return out.write_all_bytes(b"\r"),
                    Key::tab => return out.write_all_bytes(b"\t"),
                    Key::backspace => return out.write_all_bytes(b"\x7f"),
                    _ => {}
                }
            }
            if !event.utf8.is_empty()
                && binding_mods.empty()
                && event.action != super::Action::Release
            {
                if let Some(text) = valid_utf8(&event.utf8) {
                    if !text.chars().any(|c| is_control(c as u32)) {
                        return write_all(out, event.utf8.as_bytes());
                    }
                }
            }
        }
    }

    let entry = match entry_ {
        Some(entry) => entry,
        None => {
            if event.action == super::Action::Release {
                return Ok(());
            }
            if event.utf8.is_empty() {
                return Ok(());
            }
            return write_all(out, event.utf8.as_bytes());
        }
    };

    if entry.modifier && !opts.kitty_flags.report_all {
        return Ok(());
    }

    let mut seq = KittySequence {
        key: entry.code,
        final_byte: entry.final_byte,
        mods: KittyMods::from_input(event.action, event.key, all_mods),
        event: KittyEvent::None,
        alternates: [None, None],
        text: Vec::new(),
    };

    if opts.kitty_flags.report_events {
        seq.event = match event.action {
            super::Action::Press => KittyEvent::Press,
            super::Action::Release => KittyEvent::Release,
            super::Action::Repeat => KittyEvent::Repeat,
        };
    }

    if opts.kitty_flags.report_alternates && !is_control(seq.key) {
        if let Some(text) = valid_utf8(&event.utf8) {
            let mut chars = text.chars();
            if let Some(cp1) = chars.next() {
                let cp1 = cp1 as u32;
                if cp1 != seq.key && seq.mods.shift {
                    seq.alternates[0] = Some(cp1);
                }
                let has_cp2 = chars.next().is_some();
                if let Some(base) = event.key.codepoint() {
                    if base != seq.key && cp1 != base && !has_cp2 {
                        seq.alternates[1] = Some(base);
                    }
                }
            } else if let Some(base) = event.key.codepoint() {
                if base != seq.key {
                    seq.alternates[1] = Some(base);
                }
            }
        } else if let Some(base) = event.key.codepoint() {
            if base != seq.key {
                seq.alternates[1] = Some(base);
            }
        }
    }

    if opts.kitty_flags.report_associated && seq.event != KittyEvent::Release {
        // On Linux, Alt always prevents printable text. The macOS
        // `macos_option_as_alt` branch is compiled out on this target.
        const ALT_PREVENTS_TEXT: bool = true;
        if !seq.mods.prevents_text(ALT_PREVENTS_TEXT) {
            seq.text = event.utf8.as_bytes().to_vec();
        }
    }

    seq.encode(out)
}

/// Legacy encoding (upstream `legacy`): traditional protocols, xterm
/// modifyOtherKeys and fixterms/CSI u.
pub fn legacy(out: &mut Vec<u8>, event: &key::KeyEvent, opts: Options) -> Result<(), Error> {
    let all_mods = event.mods;
    let effective_mods = event.effective_mods();
    let binding_mods = effective_mods.binding();

    if event.action != super::Action::Press && event.action != super::Action::Repeat {
        return Ok(());
    }
    if event.composing {
        return Ok(());
    }

    if let Some(sequence) = pc_style_function_key(
        event.key,
        all_mods,
        opts.cursor_key_application,
        opts.keypad_key_application,
        opts.ignore_keypad_with_numlock,
        opts.modify_other_keys_state_2,
        opts.backarrow_key_mode,
    ) {
        if !event.utf8.is_empty() {
            match event.key {
                Key::backspace | Key::enter | Key::escape => {
                    if is_control_utf8(&event.utf8) {
                        // fall through and emit the sequence
                    } else if event.key == Key::backspace {
                        return Ok(());
                    } else {
                        return write_all(out, event.utf8.as_bytes());
                    }
                }
                _ => {}
            }
        }
        return write_all(out, sequence.as_bytes());
    }

    if opts.modify_other_keys_state_2 {
        if let Some(text) = valid_utf8(&event.utf8) {
            let mut chars = text.chars();
            if let Some(cp) = chars.next() {
                if chars.next().is_none() {
                    // On Linux the binding mods are used unchanged; the
                    // macOS option-as-alt adjustment is compiled out.
                    let mods_for_lookup = event.mods.binding();
                    let should_modify = (0x40..=0x7f).contains(&(cp as u32))
                        || {
                            let mods_no_shift = mods_for_lookup.with_shift(false);
                            !mods_no_shift.empty() || cp as u32 == ' ' as u32
                        };
                    if should_modify {
                        for (i, modset) in function_keys::MODIFIERS.iter().enumerate() {
                            if mods_for_lookup.equal(*modset) {
                                let code = i + 2;
                                return write_all(
                                    out,
                                    format!("\x1B[27;{};{}~", code, cp as u32).as_bytes(),
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    if let Some(char) = ctrl_seq(event.key, &event.utf8, event.unshifted_codepoint, all_mods) {
        if binding_mods.alt() {
            out.push(0x1B);
            out.push(char);
            return Ok(());
        }
        out.push(char);
        return Ok(());
    }

    if event.utf8.is_empty() {
        legacy_alt_prefix(out, event, binding_mods, all_mods, opts)?;
        return Ok(());
    }

    if event.mods.ctrl() {
        let mut mods = CsiUMods::from_input(event.mods);
        let text = match valid_utf8(&event.utf8) {
            Some(text) => text,
            None => return Ok(()),
        };
        let mut chars = text.chars();
        let mut char = match chars.next() {
            Some(c) => c as u32,
            None => return Ok(()),
        };
        if chars.next().is_some() {
            return Ok(());
        }
        if char >= 'A' as u32 && char <= 'Z' as u32 && mods.shift() {
            char = (char as u8 as char).to_ascii_lowercase() as u32;
        }
        if event.unshifted_codepoint != char {
            mods.set_shift(false);
        }
        return write_all(out, format!("\x1B[{};{}u", char, mods.seq_int()).as_bytes());
    }

    if legacy_alt_prefix(out, event, binding_mods, all_mods, opts)? {
        return Ok(());
    }

    write_all(out, event.utf8.as_bytes())
}

fn legacy_alt_prefix(
    out: &mut Vec<u8>,
    event: &key::KeyEvent,
    binding_mods: Mods,
    _mods: Mods,
    opts: Options,
) -> Result<bool, Error> {
    if !binding_mods.alt() || !opts.alt_esc_prefix {
        return Ok(false);
    }
    let utf8 = &event.utf8;
    if utf8.len() == 1 {
        out.push(0x1B);
        return write_all(out, utf8.as_bytes()).map(|_| true);
    }
    let value: Vec<u8> = if !utf8.is_empty() {
        utf8.as_bytes().to_vec()
    } else if event.unshifted_codepoint > 0 {
        match char::from_u32(event.unshifted_codepoint) {
            Some(c) => {
                let mut buf = [0u8; 4];
                c.encode_utf8(&mut buf).as_bytes().to_vec()
            }
            None => return Ok(false),
        }
    } else {
        return Ok(false);
    };
    out.push(0x1B);
    write_all(out, &value)?;
    Ok(true)
}

/// PC-style function key lookup (upstream `pcStyleFunctionKey`).
pub fn pc_style_function_key(
    keyval: Key,
    mods: Mods,
    cursor_key_application: bool,
    keypad_key_application_req: bool,
    ignore_keypad_with_numlock: bool,
    modify_other_keys: bool,
    backarrow_key_mode: bool,
) -> Option<String> {
    let mods_int = mods.binding().int();

    let keypad_key_application = if ignore_keypad_with_numlock {
        false
    } else {
        keypad_key_application_req
    };

    for entry in function_keys::keys(keyval) {
        match entry.cursor {
            function_keys::CursorMode::Any => {}
            function_keys::CursorMode::Normal => if cursor_key_application { continue },
            function_keys::CursorMode::Application => if !cursor_key_application { continue },
        }
        match entry.keypad {
            function_keys::KeypadMode::Any => {}
            function_keys::KeypadMode::Normal => if keypad_key_application { continue },
            function_keys::KeypadMode::Application => if !keypad_key_application { continue },
        }
        match entry.modify_other_keys {
            function_keys::ModifyKeys::Any => {}
            function_keys::ModifyKeys::Set => if modify_other_keys { continue },
            function_keys::ModifyKeys::SetOther => if !modify_other_keys { continue },
        }

        let entry_mods_int = entry.mods.binding().int();
        if entry_mods_int == 0 {
            if mods_int != 0 && !entry.mods_empty_is_any {
                continue;
            }
        } else if entry_mods_int != mods_int {
            continue;
        }

        if backarrow_key_mode {
            if let Some(seq) = &entry.sequence_decbkm {
                return Some(seq.clone());
            }
        }
        return Some(entry.sequence.clone());
    }
    None
}

/// C0 byte for Ctrl+key (upstream `ctrlSeq`).
pub fn ctrl_seq(
    logical_key: Key,
    utf8: &str,
    unshifted_codepoint: u32,
    mods: Mods,
) -> Option<u8> {
    let ctrl_only = (1 << 1) as u16;
    if !mods.ctrl() {
        return None;
    }

    let mut unset_mods = mods.binding();
    unset_mods = unset_mods.with_alt(false);

    let mut char = if utf8.len() == 1 {
        utf8.as_bytes()[0]
    } else if let Some(cp) = logical_key.codepoint() {
        if cp > u8::MAX as u32 {
            return None;
        }
        if unset_mods.int() != ctrl_only {
            return None;
        }
        cp as u8
    } else {
        return None;
    };

    if unset_mods.shift() && !(char >= b'A' && char <= b'Z') {
        if char == b'@' {
            // fixterms awkward case: keep shift
        } else {
            unset_mods = unset_mods.with_shift(false);
        }
    }

    if char >= b'A' && char <= b'Z' && unshifted_codepoint > 0 && unshifted_codepoint <= 255 {
        char = unshifted_codepoint as u8;
    }

    if unset_mods.int() != ctrl_only {
        return None;
    }

    Some(match char {
        b' ' => 0,
        b'/' => 31,
        b'0' => 48,
        b'1' => 49,
        b'2' => 0,
        b'3' => 27,
        b'4' => 28,
        b'5' => 29,
        b'6' => 30,
        b'7' => 31,
        b'8' => 127,
        b'9' => 57,
        b'?' => 127,
        b'@' => 0,
        b'\\' => 28,
        b']' => 29,
        b'^' => 30,
        b'_' => 31,
        b'a' => 1,
        b'b' => 2,
        b'c' => 3,
        b'd' => 4,
        b'e' => 5,
        b'f' => 6,
        b'g' => 7,
        b'h' => 8,
        b'j' => 10,
        b'k' => 11,
        b'l' => 12,
        b'n' => 14,
        b'o' => 15,
        b'p' => 16,
        b'q' => 17,
        b'r' => 18,
        b's' => 19,
        b't' => 20,
        b'u' => 21,
        b'v' => 22,
        b'w' => 23,
        b'x' => 24,
        b'y' => 25,
        b'z' => 26,
        b'~' => 30,
        _ => return None,
    })
}

fn is_control(cp: u32) -> bool {
    cp < 0x20 || cp == 0x7F
}

fn is_control_utf8(s: &str) -> bool {
    s.len() == 1 && is_control(s.as_bytes()[0] as u32)
}

fn valid_utf8(s: &str) -> Option<&str> {
    // Rust strings are always valid UTF-8; this is the Zig `Utf8View.init`
    // equivalent for translated inputs (no invalid sequences possible).
    Some(s)
}

fn write_all(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), Error> {
    out.extend_from_slice(bytes);
    Ok(())
}

trait WriteBytes {
    fn write_all_bytes(&mut self, bytes: &[u8]) -> Result<(), Error>;
}
impl WriteBytes for Vec<u8> {
    fn write_all_bytes(&mut self, bytes: &[u8]) -> Result<(), Error> {
        write_all(self, bytes)
    }
}

/// Fixterms CSI u modifiers (upstream `CsiUMods`, packed u3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CsiUMods(u8);

impl CsiUMods {
    pub fn from_input(mods: Mods) -> Self {
        let mut bits = 0;
        if mods.shift() { bits |= 1; }
        if mods.alt() { bits |= 2; }
        if mods.ctrl() { bits |= 4; }
        Self(bits)
    }
    pub fn int(self) -> u8 { self.0 }
    pub fn seq_int(self) -> u8 { self.0 + 1 }
    pub fn shift(self) -> bool { self.0 & 1 != 0 }
    pub fn set_shift(&mut self, v: bool) {
        if v { self.0 |= 1; } else { self.0 &= !1; }
    }
}

/// Kitty sequence modifiers (upstream `KittyMods`, packed u8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KittyMods {
    pub shift: bool,
    pub alt: bool,
    pub ctrl: bool,
    pub super_key: bool,
    pub hyper: bool,
    pub meta: bool,
    pub caps_lock: bool,
    pub num_lock: bool,
}

impl KittyMods {
    pub fn from_input(_action: super::Action, _key: Key, mods: Mods) -> Self {
        Self {
            shift: mods.shift(),
            alt: mods.alt(),
            ctrl: mods.ctrl(),
            super_key: mods.super_key(),
            hyper: false,
            meta: false,
            caps_lock: mods.caps_lock(),
            num_lock: mods.num_lock(),
        }
    }
    pub fn prevents_text(self, alt_prevents_text: bool) -> bool {
        (self.alt && alt_prevents_text) || self.ctrl || self.super_key || self.hyper || self.meta
    }
    pub fn int(self) -> u8 {
        (self.shift as u8)
            | (self.alt as u8) << 1
            | (self.ctrl as u8) << 2
            | (self.super_key as u8) << 3
            | (self.hyper as u8) << 4
            | (self.meta as u8) << 5
            | (self.caps_lock as u8) << 6
            | (self.num_lock as u8) << 7
    }
    pub fn seq_int(self) -> u16 {
        self.int() as u16 + 1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KittyEvent {
    #[default]
    None = 0,
    Press = 1,
    Repeat = 2,
    Release = 3,
}

/// A Kitty key sequence (upstream `KittySequence`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KittySequence {
    pub key: u32,
    pub final_byte: u8,
    pub mods: KittyMods,
    pub event: KittyEvent,
    pub alternates: [Option<u32>; 2],
    pub text: Vec<u8>,
}

impl KittySequence {
    pub fn encode(&self, out: &mut Vec<u8>) -> Result<(), Error> {
        if self.final_byte == b'u' || self.final_byte == b'~' {
            self.encode_full(out)
        } else {
            self.encode_special(out)
        }
    }

    fn encode_full(&self, out: &mut Vec<u8>) -> Result<(), Error> {
        write_all(out, format!("\x1B[{}", self.key).as_bytes())?;
        if let Some(shifted) = self.alternates[0] {
            write_all(out, format!(":{}", shifted).as_bytes())?;
        }
        if let Some(base) = self.alternates[1] {
            if self.alternates[0].is_none() {
                write_all(out, format!("::{}", base).as_bytes())?;
            } else {
                write_all(out, format!(":{}", base).as_bytes())?;
            }
        }

        let mods = self.mods.seq_int();
        let mut emit_prior = false;
        if self.event != KittyEvent::None && self.event != KittyEvent::Press {
            write_all(out, format!(";{}:{}", mods, self.event as u8).as_bytes())?;
            emit_prior = true;
        } else if mods > 1 {
            write_all(out, format!(";{}", mods).as_bytes())?;
            emit_prior = true;
        }

        if !self.text.is_empty() {
            if let Ok(text) = std::str::from_utf8(&self.text) {
                let mut count = 0usize;
                for cp in text.chars() {
                    if is_control(cp as u32) {
                        continue;
                    }
                    if count == 0 {
                        if !emit_prior { out.push(b';'); }
                        out.push(b';');
                    } else {
                        out.push(b':');
                    }
                    write_all(out, (cp as u32).to_string().as_bytes())?;
                    count += 1;
                }
            }
        }
        out.push(self.final_byte);
        Ok(())
    }

    fn encode_special(&self, out: &mut Vec<u8>) -> Result<(), Error> {
        let mods = self.mods.seq_int();
        if self.event != KittyEvent::None {
            return write_all(
                out,
                format!("\x1B[1;{}:{}{}", mods, self.event as u8, self.final_byte as char).as_bytes(),
            );
        }
        if mods > 1 {
            return write_all(out, format!("\x1B[1;{}{}", mods, self.final_byte as char).as_bytes());
        }
        write_all(out, format!("\x1B[{}", self.final_byte as char).as_bytes())
    }
}

#[cfg(test)]
mod tests;
