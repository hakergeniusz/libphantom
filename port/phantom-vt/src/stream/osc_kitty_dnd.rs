// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc/parsers/kitty_dnd_protocol.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty drag-and-drop OSC 72 raw capture parser (T-141 backfill).
//! Scalar-first 1:1 translation of the metadata/payload split.

use super::osc_test_support::Terminator;

/// Mirrors upstream `kitty_dnd_protocol.OSC`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Osc {
    pub metadata: String,
    pub payload: Option<String>,
    pub terminator: Terminator,
}

/// Mirrors upstream `parse`: everything before the first `;` is metadata,
/// everything after it (possibly empty) is the payload. No `;` means no
/// payload.
pub fn parse(body: &[u8], terminator_ch: Option<u8>) -> Osc {
    let (metadata, payload) = match body.iter().position(|&c| c == b';') {
        Some(sep) => (
            String::from_utf8_lossy(&body[..sep]).into_owned(),
            Some(String::from_utf8_lossy(&body[sep + 1..]).into_owned()),
        ),
        None => (String::from_utf8_lossy(body).into_owned(), None),
    };
    Osc {
        metadata,
        payload,
        terminator: Terminator::init(terminator_ch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::osc_test_support::BodyParser;

    fn run(input: &str, term: Option<u8>) -> Osc {
        let p = BodyParser::feed(input);
        parse(p.body().unwrap(), term)
    }

    // upstream test: "OSC 72: metadata only, no payload"
    #[test]
    fn osc72_metadata_only_no_payload() {
        let cmd = run("72;t=a", None);
        assert_eq!(cmd.metadata, "t=a");
        assert_eq!(cmd.payload, None);
    }

    // upstream test: "OSC 72: metadata and empty payload"
    #[test]
    fn osc72_metadata_and_empty_payload() {
        let cmd = run("72;t=a;", None);
        assert_eq!(cmd.metadata, "t=a");
        assert_eq!(cmd.payload.as_deref(), Some(""));
    }

    // upstream test: "OSC 72: metadata and non-empty payload"
    #[test]
    fn osc72_metadata_and_non_empty_payload() {
        let cmd = run("72;t=a:i=5;text/plain text/uri-list", None);
        assert_eq!(cmd.metadata, "t=a:i=5");
        assert_eq!(cmd.payload.as_deref(), Some("text/plain text/uri-list"));
    }

    // upstream test: "OSC 72: empty metadata with payload"
    #[test]
    fn osc72_empty_metadata_with_payload() {
        let cmd = run("72;;payload", None);
        assert_eq!(cmd.metadata, "");
        assert_eq!(cmd.payload.as_deref(), Some("payload"));
    }

    // upstream test: "OSC 72: BEL terminator recorded"
    #[test]
    fn osc72_bel_terminator_recorded() {
        let cmd = run("72;t=q", Some(0x07));
        assert_eq!(cmd.terminator, Terminator::Bel);
    }
}
