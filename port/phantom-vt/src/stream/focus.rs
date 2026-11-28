// SPDX-License-Identifier: MIT
// Upstream: src/terminal/focus.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Focus event encoding (CSI I / CSI O).

pub const MAX_ENCODE_SIZE: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event { Gained, Lost }

pub fn encode(event: Event) -> &'static str {
    match event {
        Event::Gained => "\x1B[I",
        Event::Lost => "\x1B[O",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "encode focus gained"
    #[test]
    fn encode_focus_gained() { assert_eq!(encode(Event::Gained), "\x1B[I"); }

    // upstream test: "encode focus lost"
    #[test]
    fn encode_focus_lost() { assert_eq!(encode(Event::Lost), "\x1B[O"); }
}
