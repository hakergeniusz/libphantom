// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/key.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Config keys and their value types (mirrors `src/config/key.zig`).

use super::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    RepeatableString,
    OptionalBool,
}

/// The value type for a key, mirroring `key.Value(comptime key: Key)`.
pub fn value(key: Key) -> ValueKind {
    match key {
        Key::FontFamily => ValueKind::RepeatableString,
        Key::MouseHideWhenTyping => ValueKind::OptionalBool,
        _ => ValueKind::RepeatableString,
    }
}

#[cfg(test)]
mod tests {
    use super::{value as value_of, Key, ValueKind};

    // upstream test: "Value"
    #[test]
    fn value() {
        assert_eq!(value_of(Key::FontFamily), ValueKind::RepeatableString);
        assert_eq!(value_of(Key::MouseHideWhenTyping), ValueKind::OptionalBool);
    }
}
