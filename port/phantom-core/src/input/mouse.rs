// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/mouse.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Mouse input types (upstream/src/input/mouse.zig).

/// The type of action associated with a mouse event (upstream `Action`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Action {
    Press,
    Release,
    Motion,
}

/// The state of a mouse button (upstream `ButtonState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ButtonState {
    Release,
    Press,
}

/// Mouse buttons (upstream `Button`). Backed by a C int.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Button {
    Unknown = 0,
    Left = 1,
    Right = 2,
    Middle = 3,
    Four = 4,
    Five = 5,
    Six = 6,
    Seven = 7,
    Eight = 8,
    Nine = 9,
    Ten = 10,
    Eleven = 11,
}

impl Button {
    pub const MAX: i32 = 11;
}

/// Momentum phase of a scroll event (upstream `Momentum`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Momentum {
    #[default]
    None = 0,
    Began = 1,
    Stationary = 2,
    Changed = 3,
    Ended = 4,
    Cancelled = 5,
    MayBegin = 6,
}

/// Pressure stage (upstream `PressureStage`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum PressureStage {
    #[default]
    None = 0,
    Normal = 1,
    Deep = 2,
}

/// Bitmask for scroll modifiers (upstream `ScrollMods`, u8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScrollMods(u8);

impl ScrollMods {
    pub fn with_precision(mut self, v: bool) -> Self {
        if v { self.0 |= 0b0000_0001; } else { self.0 &= !0b0000_0001; }
        self
    }
    pub fn int(self) -> u8 { self.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    // upstream test { (For our own understanding) inside ScrollMods }
    #[test]
    fn scroll_mods_bit_layout() {
        assert_eq!(ScrollMods::default().int(), 0b0);
        assert_eq!(ScrollMods::default().with_precision(true).int(), 0b0000_0001);
    }
}
