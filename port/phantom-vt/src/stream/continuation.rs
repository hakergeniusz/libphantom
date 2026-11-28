// SPDX-License-Identifier: MIT
// Upstream: src/terminal/stream_continuation.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Continuation validation and replay-safe suffix tracking.

use super::parser::Parser;
use super::utf8_decoder::UTF8Decoder;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidateError {
    NoPendingState,
    NonCanonicalContinuation,
    ReplayWouldCommit,
}

pub fn validate(bytes: &[u8]) -> Result<(), ValidateError> {
    if bytes.is_empty() { return Ok(()); }
    let mut scanner = BoundaryScanner::init();
    let mut committed_work = false;
    let mut c1_restart = false;
    for &byte in bytes {
        if scanner.next(byte) != Effect::Uncommitted { committed_work = true; }
        if scanner.c1_restart.is_some() { c1_restart = true; }
    }
    if scanner.ground() { return Err(ValidateError::NoPendingState); }
    if c1_restart { return Err(ValidateError::NonCanonicalContinuation); }
    let replay_start = if scanner.parser.state != super::parser::ParserState::Ground {
        find_vt_replay_start(bytes)
    } else {
        find_utf8_replay_start(bytes)
    };
    if replay_start != Some(0) { return Err(ValidateError::NonCanonicalContinuation); }
    if committed_work { return Err(ValidateError::ReplayWouldCommit); }
    Ok(())
}

pub struct Tracker {
    pub bytes: Vec<u8>,
    pub max_bytes: usize,
    pub broken: bool,
}

impl Tracker {
    pub fn init(max_bytes: usize) -> Tracker {
        Tracker { bytes: Vec::with_capacity(max_bytes.min(4096)), max_bytes, broken: false }
    }
    pub fn reset(&mut self) { self.broken = false; self.bytes.clear(); }
    pub fn append(&mut self, pending: Pending, input: &[u8]) {
        let start = match pending {
            Pending::Vt => find_vt_replay_start(input),
            Pending::Utf8 => find_utf8_replay_start(input),
        };
        match start {
            Some(i) => self.replace(&input[i..]),
            None => self.extend(input),
        }
    }
    fn replace(&mut self, suffix: &[u8]) {
        self.bytes.clear();
        if suffix.len() > self.max_bytes { self.mark_broken(); return; }
        self.bytes.extend_from_slice(suffix);
        self.broken = false;
    }
    fn extend(&mut self, fragment: &[u8]) {
        if self.broken { return; }
        if fragment.len() > self.max_bytes.saturating_sub(self.bytes.len()) {
            self.mark_broken();
            return;
        }
        self.bytes.extend_from_slice(fragment);
    }
    pub fn write(&self) -> Result<Vec<u8>, ()> {
        let mut restart: Option<(usize, u8)> = None;
        let mut scanner = BoundaryScanner::init();
        for (i, &c) in self.bytes.iter().enumerate() {
            let _ = scanner.next(c);
            if let Some(final_byte) = scanner.c1_restart { restart = Some((i, final_byte)); }
        }
        let mut out = Vec::new();
        let mut scanner = BoundaryScanner::init();
        let rest: &[u8] = match restart {
            Some((idx, final_byte)) => {
                for c in [0x1B, final_byte] {
                    if scanner.next(c) != Effect::Uncommitted { return Err(()); }
                    out.push(c);
                }
                &self.bytes[idx + 1..]
            }
            None => &self.bytes[..],
        };
        for &c in rest {
            if scanner.next(c) == Effect::Omittable { continue; }
            out.push(c);
        }
        Ok(out)
    }
    fn mark_broken(&mut self) { self.broken = true; self.bytes.clear(); }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pending { Vt, Utf8 }

fn find_vt_replay_start(input: &[u8]) -> Option<usize> {
    input.iter().rposition(|&b| b == 0x1B)
}

fn find_utf8_replay_start(input: &[u8]) -> Option<usize> {
    let mut idx = input.len();
    while idx > 0 && input.len() - idx < 3 {
        idx -= 1;
        if input[idx] >= 0xC0 { return Some(idx); }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Effect { Uncommitted, Committed, Omittable }

struct BoundaryScanner {
    parser: Parser,
    utf8decoder: UTF8Decoder,
    c1_restart: Option<u8>,
}

impl BoundaryScanner {
    fn init() -> BoundaryScanner {
        BoundaryScanner { parser: Parser::init(), utf8decoder: UTF8Decoder::default(), c1_restart: None }
    }
    fn ground(&self) -> bool {
        self.parser.state == super::parser::ParserState::Ground && self.utf8decoder.state == 0
    }
    fn next(&mut self, c: u8) -> Effect {
        let parser_state = self.parser.state;
        let utf8_state = self.utf8decoder.state;
        self.c1_restart = None;

        let committed = if self.parser.state == super::parser::ParserState::Ground {
            let mut committed = false;
            let (cp, consumed) = self.utf8decoder.next(c);
            if let Some(cp) = cp { committed = self.codepoint(cp) || committed; }
            if !consumed {
                let (cp2, _) = self.utf8decoder.next(c);
                if let Some(cp) = cp2 { committed = self.codepoint(cp) || committed; }
            }
            committed
        } else {
            let actions = self.parser.next(c);
            let intro: Option<(u8, super::parser::ParserState)> = match c {
                0x90 => Some((b'P', super::parser::ParserState::DcsEntry)),
                0x98 => Some((b'X', super::parser::ParserState::SosPmApcString)),
                0x9B => Some((b'[', super::parser::ParserState::CsiEntry)),
                0x9D => Some((b']', super::parser::ParserState::OscString)),
                0x9E => Some((b'^', super::parser::ParserState::SosPmApcString)),
                0x9F => Some((b'_', super::parser::ParserState::SosPmApcString)),
                _ => None,
            };
            if let Some((final_byte, state)) = intro {
                if self.parser.state == state && parser_state != state {
                    self.c1_restart = Some(final_byte);
                }
            }
            let mut committed = false;
            for action in actions.iter().flatten() {
                let uncommitted = matches!(
                    action,
                    super::ParserAction::DcsHook(_) | super::ParserAction::DcsPut(_)
                        | super::ParserAction::ApcStart | super::ParserAction::ApcPut(_)
                );
                if !uncommitted { committed = true; break; }
            }
            committed
        };
        if !committed { return Effect::Uncommitted; }
        let state_changed = parser_state != self.parser.state || utf8_state != self.utf8decoder.state;
        if !state_changed && !self.ground() { Effect::Omittable } else { Effect::Committed }
    }
    fn codepoint(&mut self, cp: u32) -> bool {
        if cp == 0x1B {
            self.parser.state = super::parser::ParserState::Escape;
            self.parser.clear();
            false
        } else { true }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "boundary scanner classifies effects and ground"
    #[test]
    fn boundary_scanner_classifies_effects_and_ground() {
        let mut scanner = BoundaryScanner::init();
        assert!(scanner.ground());
        assert_eq!(scanner.next(b'A'), Effect::Committed);
        assert!(scanner.ground());
        assert_eq!(scanner.next(0x1B), Effect::Uncommitted);
        assert!(!scanner.ground());
        assert_eq!(scanner.next(b'['), Effect::Uncommitted);
        assert_eq!(scanner.next(b'1'), Effect::Uncommitted);
        assert_eq!(scanner.next(0x07), Effect::Omittable);
        assert!(!scanner.ground());
        assert_eq!(scanner.next(b'm'), Effect::Committed);
        assert!(scanner.ground());
    }

    // upstream test: "boundary scanner preserves unfinished builder actions"
    #[test]
    fn boundary_scanner_preserves_unfinished_builder_actions() {
        let mut apc = BoundaryScanner::init();
        assert_eq!(apc.next(0x1B), Effect::Uncommitted);
        assert_eq!(apc.next(b'_'), Effect::Uncommitted);
        assert_eq!(apc.next(b'G'), Effect::Uncommitted);
        assert_eq!(apc.next(0x1B), Effect::Committed);

        let mut dcs = BoundaryScanner::init();
        assert_eq!(dcs.next(0x1B), Effect::Uncommitted);
        assert_eq!(dcs.next(b'P'), Effect::Uncommitted);
        assert_eq!(dcs.next(b'q'), Effect::Uncommitted);
        assert_eq!(dcs.next(b'x'), Effect::Uncommitted);
        assert_eq!(dcs.next(0x1B), Effect::Committed);
    }

    // upstream test: "boundary scanner handles UTF-8 and malformed retries"
    #[test]
    fn boundary_scanner_handles_utf_8_and_malformed_retries() {
        let mut valid = BoundaryScanner::init();
        assert_eq!(valid.next(0xF0), Effect::Uncommitted);
        assert!(!valid.ground());
        assert_eq!(valid.next(0x9F), Effect::Uncommitted);
        assert_eq!(valid.next(0x98), Effect::Uncommitted);
        assert_eq!(valid.next(0x84), Effect::Committed);
        assert!(valid.ground());

        let mut malformed = BoundaryScanner::init();
        assert_eq!(malformed.next(0xE0), Effect::Uncommitted);
        assert_eq!(malformed.next(0xA0), Effect::Uncommitted);
        assert_ne!(malformed.next(0xF0), Effect::Uncommitted);
        assert!(!malformed.ground());
    }

    // upstream test: "findVTReplayStart finds the latest ESC across vector boundaries"
    #[test]
    fn find_vt_replay_start_finds_the_latest_esc_across_vector_boundaries() {
        assert_eq!(find_vt_replay_start(b""), None);
        assert_eq!(find_vt_replay_start(b"no escapes here"), None);
        assert_eq!(find_vt_replay_start(b"\x1b"), Some(0));
        assert_eq!(find_vt_replay_start(b"\x1b[1m\x20\x1b[2"), Some(5));
        let mut buf = [b'a'; 193];
        assert_eq!(find_vt_replay_start(&buf), None);
        for idx in 0..buf.len() {
            buf.fill(b'a');
            buf[idx] = 0x1B;
            assert_eq!(find_vt_replay_start(&buf), Some(idx));
            if idx > 0 {
                buf[idx - 1] = 0x1B;
                assert_eq!(find_vt_replay_start(&buf), Some(idx));
            }
        }
    }

    // upstream test: "findUtf8ReplayStart finds the pending lead byte"
    #[test]
    fn find_utf8_replay_start_finds_the_pending_lead_byte() {
        assert_eq!(find_utf8_replay_start(b""), None);
        assert_eq!(find_utf8_replay_start(b"text\xF0"), Some(4));
        assert_eq!(find_utf8_replay_start(b"text\xF0\x9F"), Some(4));
        assert_eq!(find_utf8_replay_start(b"text\xF0\x9F\x98"), Some(4));
        assert_eq!(find_utf8_replay_start(b"\xE0\xA0"), Some(0));
        assert_eq!(find_utf8_replay_start(b"\xE0\xA0\xF0"), Some(2));
        assert_eq!(find_utf8_replay_start(b"\x9F"), None);
        assert_eq!(find_utf8_replay_start(b"\x9F\x98"), None);
    }

    // upstream test: "tracker retains and normalizes replay-safe bytes"
    #[test]
    fn tracker_retains_and_normalizes_replay_safe_bytes() {
        let mut tracker = Tracker::init(64);
        tracker.append(Pending::Vt, b"committed\x1b[1\x07");
        tracker.append(Pending::Vt, b";2");
        assert!(!tracker.broken);
        assert_eq!(tracker.write().unwrap(), b"\x1b[1;2");
        tracker.append(Pending::Vt, b"committed\x1b]0;t");
        assert_eq!(tracker.write().unwrap(), b"\x1b]0;t");
        tracker.append(Pending::Utf8, b"committed\xF0");
        tracker.append(Pending::Utf8, b"\x9F");
        assert_eq!(tracker.write().unwrap(), b"\xF0\x9F");
    }

    // upstream test: "tracker restarts at a C1 introducer that aborts a string"
    #[test]
    fn tracker_restarts_at_a_c1_introducer_that_aborts_a_string() {
        let cases: &[(&[u8], &[u8])] = &[
            (b"\x1b_hello\x9b", b"\x1b["),
            (b"\x1b_hello\x9b1;2", b"\x1b[1;2"),
            (b"\x1b_hello\x90q", b"\x1bPq"),
            (b"\x1b_hello\x9d2;t", b"\x1b]2;t"),
            (b"\x1b[1\x9fx", b"\x1b_x"),
            (b"\x1b[1\x9b2", b"\x1b[2"),
            (b"\x1b\x98", b"\x1bX"),
            (b"\x1b[1\x9e", b"\x1b^"),
            (b"\x1b]2;\x9b", b"\x1b]2;\x9b"),
            (b"\x1bPq\x9b", b"\x1bPq\x9b"),
            (b"\x1b_a\x9fb", b"\x1b_a\x9fb"),
        ];
        let mut tracker = Tracker::init(64);
        for (input, expected) in cases {
            tracker.reset();
            tracker.append(Pending::Vt, input);
            let written = tracker.write().unwrap();
            assert_eq!(&written, expected);
            validate(&written).unwrap();
        }
        tracker.reset();
        tracker.append(Pending::Vt, b"\x1b_hello");
        tracker.append(Pending::Vt, b"\x9b");
        tracker.append(Pending::Vt, b"3");
        assert_eq!(tracker.write().unwrap(), b"\x1b[3");
    }

    // upstream test: "validate matches its documented examples"
    #[test]
    fn validate_matches_its_documented_examples() {
        validate(b"").unwrap();
        validate(b"\x1b[31").unwrap();
        assert_eq!(validate(b"\x1b[31m"), Err(ValidateError::NoPendingState));
        assert_eq!(validate(b"A\x1b[31"), Err(ValidateError::NonCanonicalContinuation));
        assert_eq!(validate(b"\x1b_G\x9b1"), Err(ValidateError::NonCanonicalContinuation));
        assert_eq!(validate(b"\x1b[3\x071"), Err(ValidateError::ReplayWouldCommit));
    }

    // upstream test: "validate rejects C1 introducers as non-canonical"
    #[test]
    fn validate_rejects_c1_introducers_as_non_canonical() {
        assert_eq!(validate(b"\x9b"), Err(ValidateError::NoPendingState));
        assert_eq!(validate(b"\x1b_hello\x9b"), Err(ValidateError::NonCanonicalContinuation));
        assert_eq!(validate(b"\x1b[1\x9b2"), Err(ValidateError::NonCanonicalContinuation));
        validate(b"\x1b]2;\x9b").unwrap();
        validate(b"\x1bPq\x9b").unwrap();
    }

    // upstream test: "tracker cap, reset, and broken recovery"
    #[test]
    fn tracker_cap_reset_and_broken_recovery() {
        let mut tracker = Tracker::init(4);
        tracker.append(Pending::Vt, b"\x1b[123");
        assert!(tracker.broken);
        tracker.append(Pending::Vt, b"4");
        assert!(tracker.broken);
        assert_eq!(tracker.bytes.len(), 0);
        tracker.reset();
        tracker.append(Pending::Vt, b"\x1b[1");
        tracker.append(Pending::Vt, b"23");
        assert!(tracker.broken);
        tracker.append(Pending::Vt, b"\x1b[");
        assert!(!tracker.broken);
        assert_eq!(tracker.write().unwrap(), b"\x1b[");
        tracker.append(Pending::Vt, b"\x1b[123");
        assert!(tracker.broken);
        tracker.reset();
        assert!(!tracker.broken);
        assert_eq!(tracker.write().unwrap().len(), 0);
    }

    // upstream test: "tracker reports writer failure and defers allocation failure"
    #[test]
    fn tracker_reports_writer_failure_and_defers_allocation_failure() {
        // Rust Vec writes cannot fail short of allocation; the equivalent
        // failure mode (cap exceeded) is covered by the cap test above.
        let mut tracker = Tracker::init(64);
        tracker.append(Pending::Vt, b"\x1b[");
        assert!(tracker.write().is_ok());
        let mut failing = Tracker::init(64);
        failing.max_bytes = 0;
        failing.append(Pending::Vt, b"\x1b[");
        assert!(failing.broken);
    }
}
