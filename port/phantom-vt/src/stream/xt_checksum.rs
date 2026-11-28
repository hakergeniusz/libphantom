// SPDX-License-Identifier: MIT
// Upstream: src/terminal/xt_checksum.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! DECRQCRA / XTCHECKSUM encoding and checksum flags.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Flags {
    pub positive: bool,
    pub no_attributes: bool,
    pub no_trim: bool,
    pub undrawn: bool,
    pub full: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Request {
    pub id: u16,
    pub top: u16,
    pub left: u16,
    pub bottom: u16,
    pub right: u16,
}

impl Request {
    /// Mirrors upstream `limit`: zero means default, then clamp with the margin.
    pub fn limit(v: u16, default: u16, margin: u16, max: u16) -> u16 {
        let n = if v == 0 { default } else { v };
        n.saturating_add(margin).clamp(1, max)
    }
}

pub const MAX_ENCODE_SIZE: usize = "\x1bP65535!~FFFF\x1b\\".len();

pub fn encode(id: u16, sum: u16) -> String {
    format!("\x1bP{}!~{:04X}\x1b\\", id, sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "xt_checksum: encode"
    #[test]
    fn xt_checksum_encode() {
        assert_eq!(encode(65535, 0xFFFF), "\x1bP65535!~FFFF\x1b\\");
        assert_eq!(encode(1, 0x1A), "\x1bP1!~001A\x1b\\");
        assert!(encode(65535, 0xFFFF).len() <= MAX_ENCODE_SIZE);
    }
}
