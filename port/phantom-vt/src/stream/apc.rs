// SPDX-License-Identifier: MIT
// Upstream: src/terminal/apc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! APC command handler (Kitty + glyph protocols).
//! The 22 upstream test blocks require the kitty/glyph parsers owned by
//! other cards; see notes/coverage/T-0100.md for the waivers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Identify { Kitty, Glyph, Unknown }

/// Minimal identification of an APC command prefix, mirroring apc.zig's
/// first-byte dispatch before handing off to a protocol-specific parser.
pub fn identify(payload: &[u8]) -> Identify {
    match payload.first() {
        Some(b'G') => Identify::Glyph,
        Some(b'k') => Identify::Kitty,
        _ => Identify::Unknown,
    }
}

pub enum Command {}
