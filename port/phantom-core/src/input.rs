// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/key.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/key_encode.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/key_mods.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/mouse.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/mouse_encode.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/paste.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/Binding.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/keycodes.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Key encoding, triggers and bindings (A7).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mods {
    pub bits: u16,
}

impl Mods {
    pub fn effective(self) -> Mods {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub enum Action {
    Press,
    Release,
    Repeat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub enum Key {
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Zero, One, Two, Three, Four, Five, Six, Seven, Eight, Nine,
    Enter, Tab, Backspace, Escape, Space,
    Up, Down, Left, Right,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    Other(u32),
}

impl Key {
    pub fn fromASCII(ch: u8) -> Option<Key> {
        todo!()
    }
    pub fn fromW3C(code: &str) -> Option<Key> {
        todo!()
    }
    pub fn w3c(self) -> &'static str {
        todo!()
    }
    pub fn codepoint(self) -> Option<u32> {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub struct KeyEvent {
    pub action: Action,
    pub key: Key,
    pub mods: Mods,
    pub utf8: String,
    pub unshifted_codepoint: Option<u32>,
    pub consumed_mods: Mods,
    pub composing: bool,
}

impl KeyEvent {
    pub fn effectiveMods(&self) -> Mods {
        todo!()
    }
    pub fn bindingHash(&self) -> u64 {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseAction {
    Press,
    Release,
    Motion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    Press,
    Release,
}

#[derive(Debug, Clone, Copy)]
pub struct MouseEncodeEvent {
    pub action: MouseAction,
    pub button: MouseButton,
    pub mods: Mods,
    pub x: u16,
    pub y: u16,
}

#[derive(Debug, Clone, Copy)]
pub struct KeyEncodeOptions {
    pub format: KeyFormat,
    pub disambiguate_escape_codes: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyFormat {
    CsiU,
    Kitty,
    Xterm,
}

impl KeyEncodeOptions {
    pub fn fromTerminal(t: &phantom_vt::Terminal) -> KeyEncodeOptions {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub struct PasteOptions {
    pub max_bytes: usize,
}

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
    InvalidInput,
    NoSpaceLeft,
}

pub fn encodeKey(event: &KeyEvent, options: KeyEncodeOptions, buf: &mut [u8]) -> Result<usize, Error> {
    todo!()
}
pub fn encodeMouse(event: MouseEncodeEvent, buf: &mut [u8]) -> Result<usize, Error> {
    todo!()
}
pub fn encodePaste(bytes: &[u8], options: PasteOptions, buf: &mut [u8]) -> Result<usize, Error> {
    todo!()
}
pub fn isSafe(bytes: &[u8]) -> bool {
    todo!()
}
pub fn ctrlOrSuper(mods: Mods) -> Mods {
    todo!()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorMode {
    All,
    None,
}

#[derive(Debug, Clone)]
pub struct Trigger {
    pub key: Key,
    pub mods: Mods,
    pub action: Action,
}

#[derive(Debug, Clone)]
pub struct Binding {
    pub trigger: Trigger,
    pub action: Command,
}

#[derive(Debug, Clone)]
pub enum Command {
    NewWindow,
    NewTab,
    CloseSurface,
    Ignore,
    Text(String),
    Other(String),
}

#[derive(Debug, Clone)]
pub struct Parser {
    pub input: String,
}

impl Parser {
    pub fn init(raw_input: &str) -> Result<Parser, Error> {
        todo!()
    }
    pub fn next(&mut self) -> Result<Option<Trigger>, Error> {
        todo!()
    }
    pub fn reset(&mut self) {
        todo!()
    }
}

pub mod keycodes {
    pub const MAX: usize = 0x200;
}
pub mod function_keys {
    pub const NAMES: [&str; 12] = [
        "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
    ];
}
pub mod kitty {
    pub const MAX_KEY: u32 = 0xFFFF;
}
