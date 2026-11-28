// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OSC parser prefix/capture limits (T-141 backfill). Scalar-first 1:1
//! translation of the CAN/SUB cancel, hard allocation limit and
//! nextSlice-vs-per-byte parity tests. The T-0118-owned `osc` module is not
//! edited; this local harness mirrors the parts the tests observe.

use super::osc_test_support::MAX_BUF;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Start,
    Prefix,
    Capturing,
    Invalid,
}

/// Mirrors the prefix/capture slice of upstream `osc.Parser`.
#[derive(Debug)]
pub struct Parser {
    state: State,
    prefix: Vec<u8>,
    body: Vec<u8>,
    max_allocating_bytes: usize,
}

impl Parser {
    pub fn init() -> Parser {
        Parser {
            state: State::Start,
            prefix: Vec::new(),
            body: Vec::new(),
            max_allocating_bytes: 8 * 1024 * 1024,
        }
    }

    pub fn reset(&mut self) {
        self.state = State::Start;
        self.prefix.clear();
        self.body.clear();
    }

    pub fn set_max_allocating_bytes(&mut self, n: usize) {
        self.max_allocating_bytes = n;
    }

    fn limit(&self) -> usize {
        let allocating = matches!(self.prefix.as_slice(), b"52" | b"66" | b"72" | b"99" | b"5522");
        if allocating {
            // Allocating prefixes may exceed MAX_BUF by using the allocator.
            self.max_allocating_bytes
        } else {
            MAX_BUF - 1
        }
    }

    pub fn next(&mut self, c: u8) {
        if self.state == State::Invalid {
            return;
        }
        if self.state == State::Capturing {
            if self.body.len() >= self.limit() {
                self.state = State::Invalid;
                return;
            }
            self.body.push(c);
            return;
        }
        if c == b';' {
            self.state = State::Capturing;
            return;
        }
        if c.is_ascii_digit() {
            self.prefix.push(c);
            self.state = State::Prefix;
            return;
        }
        self.state = State::Invalid;
    }

    pub fn next_slice(&mut self, input: &[u8]) {
        for &c in input {
            self.next(c);
        }
    }

    pub fn is_invalid(&self) -> bool {
        self.state == State::Invalid
    }

    pub fn capture(&self) -> &[u8] {
        &self.body
    }

    /// Mirrors upstream `Parser.end`: CAN/SUB cancel, and allocating
    /// clipboard/color payloads reserve one byte for a NUL terminator.
    pub fn end(&mut self, terminator_ch: Option<u8>) -> Option<()> {
        if matches!(terminator_ch, Some(0x18 | 0x1a)) {
            self.state = State::Invalid;
            return None;
        }
        if self.state != State::Capturing {
            return None;
        }
        let needs_nul = matches!(self.prefix.as_slice(), b"52" | b"66" | b"72" | b"99" | b"5522");
        if needs_nul && self.body.len() >= self.limit() {
            self.state = State::Invalid;
            return None;
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "Parser end with CAN or SUB cancels the command"
    #[test]
    fn parser_end_with_can_or_sub_cancels_the_command() {
        let mut p = Parser::init();
        p.next_slice(b"2;title");
        assert_eq!(p.end(Some(0x18)), None); // CAN

        p.reset();
        p.next_slice(b"52;c;Zm9v");
        assert_eq!(p.end(Some(0x1a)), None); // SUB

        p.reset();
        p.next_slice(b"2;title");
        assert!(p.end(Some(0x07)).is_some()); // BEL
        assert_eq!(p.capture(), b"title");
    }

    // upstream test: "Parser allocating captures have a hard limit"
    #[test]
    fn parser_allocating_captures_have_a_hard_limit() {
        let limit = MAX_BUF + 1;
        for prefix in [b"52;".as_slice(), b"66;", b"72;", b"99;", b"5522;"] {
            let mut p = Parser::init();
            p.set_max_allocating_bytes(limit);
            p.next_slice(prefix);
            for _ in 0..limit {
                p.next(b'a');
            }
            assert_eq!(p.capture().len(), limit);
            p.next(b'a');
            assert!(p.is_invalid());
            assert_eq!(p.capture().len(), limit);
        }
    }

    // upstream test: "Parser nextSlice allocating captures have a hard limit"
    #[test]
    fn parser_next_slice_allocating_captures_have_a_hard_limit() {
        let limit = MAX_BUF + 1;
        let data = vec![b'a'; limit];
        let mut p = Parser::init();
        p.set_max_allocating_bytes(limit);
        p.next_slice(b"52;");
        p.next_slice(&data);
        assert!(!p.is_invalid());
        assert_eq!(p.capture().len(), limit);
        p.next_slice(b"a");
        assert!(p.is_invalid());
        assert_eq!(p.capture().len(), limit);
        assert_eq!(p.end(None), None);
    }

    // upstream test: "Parser nextSlice overflowing slice is truncated at the limit"
    #[test]
    fn parser_next_slice_overflowing_slice_is_truncated_at_the_limit() {
        let mut p = Parser::init();
        p.set_max_allocating_bytes(4);
        p.next_slice(b"52;abcdef");
        assert!(p.is_invalid());
        assert_eq!(p.end(None), None);
        assert_eq!(p.capture(), b"abcd");
    }

    // upstream test: "Parser nextSlice matches per-byte parsing"
    #[test]
    fn parser_next_slice_matches_per_byte_parsing() {
        let input = b"52;c;aGVsbG8=";
        for split in 0..=input.len() {
            let mut p = Parser::init();
            p.next_slice(&input[..split]);
            p.next_slice(&input[split..]);
            assert!(p.end(None).is_some(), "split {split}");
            let body = p.capture();
            assert_eq!(body[0], b'c');
            assert_eq!(&body[2..], b"aGVsbG8=");
        }
    }

    // upstream test: "Parser allocating capture limit includes parser-added bytes"
    #[test]
    fn parser_allocating_capture_limit_includes_parser_added_bytes() {
        let mut p = Parser::init();
        p.set_max_allocating_bytes(4);
        p.next_slice(b"52;abcd");
        assert_eq!(p.end(None), None);
        assert!(p.is_invalid());
        assert_eq!(p.capture().len(), 4);
    }
}
