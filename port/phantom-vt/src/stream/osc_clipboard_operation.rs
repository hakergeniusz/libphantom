// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc/parsers/clipboard_operation.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OSC 52 clipboard get/set parser (T-141 backfill). Scalar-first 1:1
//! translation of the optional-selection byte and terminator recording.

use super::osc_test_support::Terminator;

/// Mirrors upstream `osc.Command.clipboard_contents`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipboardContents {
    pub kind: u8,
    pub data: String,
    pub terminator: Terminator,
}

/// Mirrors upstream `clipboard_operation.parse`. The body is everything
/// after `52;`; a leading `;` selects the clipboard, otherwise a two-byte
/// selection (`kind;`) is required.
pub fn parse(body: &[u8], terminator_ch: Option<u8>) -> Option<ClipboardContents> {
    // Upstream writes a NUL first; an empty body cannot carry even a selection.
    if body.is_empty() {
        return None;
    }
    let (kind, data) = if body[0] == b';' {
        (b'c', &body[1..])
    } else {
        if body.len() < 2 || body[1] != b';' {
            return None;
        }
        (body[0], &body[2..])
    };
    Some(ClipboardContents {
        kind,
        data: String::from_utf8_lossy(data).into_owned(),
        terminator: Terminator::init(terminator_ch),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::osc_test_support::BodyParser;

    // upstream test: "OSC 52: get/set clipboard"
    #[test]
    fn osc52_get_set_clipboard() {
        let p = BodyParser::feed("52;s;?");
        let cmd = parse(p.body().unwrap(), None).unwrap();
        assert_eq!(cmd.kind, b's');
        assert_eq!(cmd.data, "?");
        assert_eq!(cmd.terminator, Terminator::St);
    }

    // upstream test: "OSC 52: get clipboard with BEL terminator"
    #[test]
    fn osc52_get_clipboard_with_bel_terminator() {
        let p = BodyParser::feed("52;c;?");
        let cmd = parse(p.body().unwrap(), Some(0x07)).unwrap();
        assert_eq!(cmd.terminator, Terminator::Bel);
    }

    // upstream test: "OSC 52: get/set clipboard (optional parameter)"
    #[test]
    fn osc52_get_set_clipboard_optional_parameter() {
        let p = BodyParser::feed("52;;?");
        let cmd = parse(p.body().unwrap(), None).unwrap();
        assert_eq!(cmd.kind, b'c');
        assert_eq!(cmd.data, "?");
    }

    // upstream test: "OSC 52: get/set clipboard with allocator"
    #[test]
    fn osc52_get_set_clipboard_with_allocator() {
        // The port uses owned Strings, so the allocator/no-allocator split is
        // invisible; the same input and expected values are asserted.
        let p = BodyParser::feed("52;s;?");
        let cmd = parse(p.body().unwrap(), None).unwrap();
        assert_eq!(cmd.kind, b's');
        assert_eq!(cmd.data, "?");
    }

    // upstream test: "OSC 52: clear clipboard"
    #[test]
    fn osc52_clear_clipboard() {
        let p = BodyParser::feed("52;;");
        let cmd = parse(p.body().unwrap(), None).unwrap();
        assert_eq!(cmd.kind, b'c');
        assert_eq!(cmd.data, "");
    }
}
