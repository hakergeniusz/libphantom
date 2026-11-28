// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc/parsers/change_window_title.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OSC 0 and OSC 2 change-window-title parser (T-141 backfill). Scalar-first
//! 1:1 translation: the body becomes the title verbatim, with one byte of the
//! fixed capture buffer reserved for the NUL terminator as upstream does.

use super::osc_test_support::{BodyParser, MAX_BUF};

/// Mirrors upstream `parse`: the whole captured body is the new title.
pub fn parse(body: &[u8]) -> Option<String> {
    // Upstream writes a NUL into the capture before reading `trailing()`, so a
    // body at the full MAX_BUF length cannot be represented.
    if body.len() >= MAX_BUF {
        return None;
    }
    Some(String::from_utf8_lossy(body).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "OSC 0: change_window_title"
    #[test]
    fn osc0_change_window_title() {
        let mut p = BodyParser::init(false);
        for ch in b"0;ab" {
            p.next(*ch);
        }
        assert_eq!(parse(p.body().unwrap()).as_deref(), Some("ab"));
    }

    // upstream test: "OSC 0: longer than buffer"
    #[test]
    fn osc0_longer_than_buffer() {
        let mut p = BodyParser::init(false);
        p.next_slice(b"0;");
        for _ in 0..MAX_BUF + 2 {
            p.next(b'a');
        }
        assert!(p.body().is_none() || parse(p.body().unwrap()).is_none());
    }

    // upstream test: "OSC 0: one shorter than buffer length"
    #[test]
    fn osc0_one_shorter_than_buffer_length() {
        let title: Vec<u8> = std::iter::repeat(b'a').take(MAX_BUF - 1).collect();
        let mut p = BodyParser::init(false);
        p.next_slice(b"0;");
        p.next_slice(&title);
        let got = parse(p.body().unwrap()).unwrap();
        assert_eq!(got.as_bytes(), title.as_slice());
    }

    // upstream test: "OSC 0: exactly at buffer length"
    #[test]
    fn osc0_exactly_at_buffer_length() {
        let mut p = BodyParser::init(false);
        p.next_slice(b"0;");
        for _ in 0..MAX_BUF {
            p.next(b'a');
        }
        assert!(p.body().is_none() || parse(p.body().unwrap()).is_none());
    }

    // upstream test: "OSC 2: change_window_title with 2"
    #[test]
    fn osc2_change_window_title_with_2() {
        let mut p = BodyParser::init(false);
        for ch in b"2;ab" {
            p.next(*ch);
        }
        assert_eq!(parse(p.body().unwrap()).as_deref(), Some("ab"));
    }

    // upstream test: "OSC 2: change_window_title with utf8"
    #[test]
    fn osc2_change_window_title_with_utf8() {
        let mut p = BodyParser::init(false);
        p.next_slice(b"2;");
        // '—' EM DASH U+2014 and '‐' HYPHEN U+2010 (0x90 conflicts with C1).
        p.next_slice(&[0xE2, 0x80, 0x94]);
        p.next(b' ');
        p.next_slice(&[0xE2, 0x80, 0x90]);
        assert_eq!(parse(p.body().unwrap()).as_deref(), Some("\u{2014} \u{2010}"));
    }

    // upstream test: "OSC 2: change_window_title empty"
    #[test]
    fn osc2_change_window_title_empty() {
        let mut p = BodyParser::init(false);
        p.next_slice(b"2;");
        assert_eq!(parse(p.body().unwrap()).as_deref(), Some(""));
    }
}
