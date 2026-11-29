// SPDX-License-Identifier: MIT
// Upstream: src/font/sprite.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Special codepoints used for sprites rather than text.

pub mod face;
pub mod canvas;

/// Sprites are special codepoints outside the Unicode range. Unicode maxes
/// out at U+10FFFF (21 bits); the high 11 bits hide our special characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Sprite {
    /// Start one above the maximum Unicode codepoint.
    Underline = Self::START,
    UnderlineDouble,
    UnderlineDotted,
    UnderlineDashed,
    UnderlineCurly,
    Strikethrough,
    Overline,
    CursorRect,
    CursorHollowRect,
    CursorBar,
    CursorUnderline,
}

impl Sprite {
    pub const START: u32 = 0x10_FFFF + 1;
    pub const END: u32 = u32::MAX;

    pub const fn codepoint(self) -> u32 {
        self as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream: test inside `pub const Sprite = enum(u32) { ... test { ... } }`
    #[test]
    fn sprite_start() {
        assert_eq!(Sprite::START, Sprite::Underline.codepoint());
    }

    // upstream test { refAllDecls(@This()) }
    #[test]
    fn ref_all_decls() {
        let _ = std::mem::size_of::<Sprite>();
        assert_eq!(u32::MAX, Sprite::END);
    }
}
