// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/osc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Local mirror of the prefix/capture portion of upstream `osc.Parser` used by
//! the 1:1 OSC parser tests in this batch. It mirrors `MAX_BUF`, the reserved
//! NUL byte, the terminator enum and the numeric-prefix state machine without
//! editing the T-0118-owned `osc` module.

/// Upstream `Parser.MAX_BUF`.
pub const MAX_BUF: usize = 2048;

/// Mirrors upstream `osc.Terminator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terminator {
    St,
    Bel,
}

impl Terminator {
    /// Mirrors upstream `Terminator.init`.
    pub fn init(ch: Option<u8>) -> Terminator {
        match ch {
            Some(0x07) => Terminator::Bel,
            _ => Terminator::St,
        }
    }
}

/// Mirrors the numeric-prefix and fixed-capture states of upstream
/// `osc.Parser`. One byte of the fixed buffer is always reserved for the NUL
/// terminator that the payload parsers write, so the body is at most
/// `MAX_BUF - 1` bytes.
#[derive(Debug)]
pub struct BodyParser {
    prefix_done: bool,
    data: Vec<u8>,
    invalid: bool,
    max_bytes: usize,
    pub alloc: bool,
    pub terminator: Terminator,
}

impl BodyParser {
    pub fn init(alloc: bool) -> BodyParser {
        BodyParser {
            prefix_done: false,
            data: Vec::new(),
            invalid: false,
            max_bytes: MAX_BUF - 1,
            alloc,
            terminator: Terminator::St,
        }
    }

    pub fn reset(&mut self) {
        self.prefix_done = false;
        self.data.clear();
        self.invalid = false;
        self.terminator = Terminator::St;
    }

    pub fn next(&mut self, c: u8) {
        if self.invalid {
            return;
        }
        if self.prefix_done {
            if self.data.len() >= self.max_bytes {
                self.invalid = true;
                return;
            }
            self.data.push(c);
            return;
        }
        if c == b';' {
            self.prefix_done = true;
            return;
        }
        // Upstream's prefix states only accept ASCII digits.
        if !c.is_ascii_digit() {
            self.invalid = true;
        }
    }

    pub fn next_slice(&mut self, s: &[u8]) {
        for &c in s {
            self.next(c);
        }
    }

    /// The captured body, or `None` when the parser entered the invalid state.
    pub fn body(&self) -> Option<&[u8]> {
        if self.invalid {
            None
        } else {
            Some(&self.data)
        }
    }

    pub fn is_invalid(&self) -> bool {
        self.invalid
    }

    /// Feed a whole numbered sequence (`"4;..."`, `"8;..."`, etc.).
    pub fn feed(input: &str) -> BodyParser {
        let mut p = BodyParser::init(true);
        p.next_slice(input.as_bytes());
        p
    }
}

/// `encoding.isSafeUtf8`: valid UTF-8 with no C0/DEL/C1 control characters.
pub fn is_safe_utf8(s: &[u8]) -> bool {
    let text = match std::str::from_utf8(s) {
        Ok(t) => t,
        Err(_) => return false,
    };
    !text.chars().any(|c| {
        let cp = c as u32;
        (0x00..=0x1f).contains(&cp) || cp == 0x7f || (0x80..=0x9f).contains(&cp)
    })
}
