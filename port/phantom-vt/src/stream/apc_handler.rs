// SPDX-License-Identifier: MIT
// Upstream: src/terminal/apc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! APC identifier/unknown-capture handler (T-130 backfill).
//! The Kitty graphics and glyph protocol parser bodies belong to other cards;
//! this module ports the identification, bounded unknown capture and ignore
//! state machine, plus the 10 upstream test blocks that exercise only those
//! paths. The remaining 12 blocks are freshly waived with that reason.

pub const GLYPH_IDENTIFIER: &[u8] = b"25a1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    Kitty,
    Glyph,
}

impl Protocol {
    pub fn default_max_bytes(self) -> usize {
        match self {
            Protocol::Kitty => 65 * 1024 * 1024,
            Protocol::Glyph => 1 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unknown {
    pub content: Vec<u8>,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownBuilder {
    data: Vec<u8>,
    max_bytes: usize,
    truncated: bool,
}

impl UnknownBuilder {
    fn init(max_bytes: usize) -> UnknownBuilder {
        UnknownBuilder { data: Vec::new(), max_bytes, truncated: false }
    }

    fn append(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let current = self.data.len();
        let retained = bytes.len().min(self.max_bytes.saturating_sub(current));
        if retained < bytes.len() {
            self.truncated = true;
        }
        self.data.extend_from_slice(&bytes[..retained]);
    }

    fn to_owned(self) -> Unknown {
        Unknown { content: self.data, truncated: self.truncated }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Inactive,
    Ignore,
    Identify { len: usize, buf: [u8; 4] },
    /// Protocol parser seams are owned by other cards; these states record
    /// that identification succeeded but do not decode a payload.
    Kitty,
    Glyph,
    Unknown(UnknownBuilder),
}

#[derive(Debug)]
pub enum Command {
    Unknown(Unknown),
    /// Recognized protocol: payload parsing is an unported seam.
    Kitty,
    Glyph,
}

/// Mirrors upstream `apc.Handler` for the identification/unknown paths.
pub struct Handler {
    pub state: State,
    pub unknown_max_bytes: usize,
    pub enabled_glyph: bool,
    pub enabled_kitty: bool,
    pub max_kitty_bytes: usize,
    pub max_glyph_bytes: usize,
}

impl Default for Handler {
    fn default() -> Handler {
        Handler {
            state: State::Inactive,
            unknown_max_bytes: 0,
            enabled_glyph: true,
            enabled_kitty: true,
            max_kitty_bytes: Protocol::Kitty.default_max_bytes(),
            max_glyph_bytes: Protocol::Glyph.default_max_bytes(),
        }
    }
}

impl Handler {
    pub fn start(&mut self) {
        self.state = State::Identify { len: 0, buf: [0; 4] };
    }

    pub fn enable(&mut self, protocol: Protocol, enabled: bool) {
        match protocol {
            Protocol::Glyph => self.enabled_glyph = enabled,
            Protocol::Kitty => self.enabled_kitty = enabled,
        }
    }

    fn begin_unknown(&mut self, prefix: &[u8], suffix: &[u8]) {
        if self.unknown_max_bytes == 0 {
            self.state = State::Ignore;
            return;
        }
        let mut unknown = UnknownBuilder::init(self.unknown_max_bytes);
        unknown.append(prefix);
        unknown.append(suffix);
        self.state = State::Unknown(unknown);
    }

    pub fn feed(&mut self, byte: u8) {
        // Upstream mutates the union while a pointer into its identify buffer
        // is live; collect the transition first so Rust's borrow checker is
        // satisfied without changing behavior.
        enum Pending {
            Nothing,
            Ignore,
            Kitty,
            Glyph,
            Unknown(Vec<u8>, Vec<u8>),
        }
        let mut pending = Pending::Nothing;
        match &mut self.state {
            State::Inactive => unreachable!("APC handler must be started"),
            State::Ignore => return,
            State::Unknown(unknown) => {
                unknown.append(&[byte]);
                return;
            }
            State::Identify { len, buf } => {
                if *len == 0 && byte == b'G' {
                    pending = if self.enabled_kitty { Pending::Kitty } else { Pending::Ignore };
                } else if byte == b';' {
                    if &buf[..*len] == GLYPH_IDENTIFIER {
                        pending = if self.enabled_glyph { Pending::Glyph } else { Pending::Ignore };
                    } else {
                        pending = Pending::Unknown(buf[..*len].to_vec(), vec![byte]);
                    }
                } else if *len >= buf.len() {
                    pending = Pending::Unknown(buf[..*len].to_vec(), vec![byte]);
                } else {
                    let expected_idx = *len;
                    buf[*len] = byte;
                    *len += 1;
                    if self.unknown_max_bytes > 0 && byte != GLYPH_IDENTIFIER[expected_idx] {
                        pending = Pending::Unknown(buf[..*len].to_vec(), Vec::new());
                    }
                }
            }
            // Protocol payload parsers are separate cards; recognition alone
            // is enough for the identification tests ported here.
            State::Kitty | State::Glyph => {}
        }
        match pending {
            Pending::Nothing => {}
            Pending::Ignore => self.state = State::Ignore,
            Pending::Kitty => self.state = State::Kitty,
            Pending::Glyph => self.state = State::Glyph,
            Pending::Unknown(prefix, suffix) => self.begin_unknown(&prefix, &suffix),
        }
    }

    pub fn feed_slice(&mut self, bytes: &[u8]) {
        let mut rem = bytes;
        while !rem.is_empty() {
            match self.state {
                State::Inactive => unreachable!("APC handler must be started"),
                State::Ignore => return,
                State::Unknown(_) => {
                    if let State::Unknown(unknown) = &mut self.state {
                        unknown.append(rem);
                    }
                    return;
                }
                State::Kitty | State::Glyph => return,
                State::Identify { .. } => {
                    self.feed(rem[0]);
                    rem = &rem[1..];
                }
            }
        }
    }

    pub fn end(&mut self) -> Option<Command> {
        let result = match &self.state {
            State::Inactive => unreachable!("APC handler must be started"),
            State::Ignore | State::Identify { .. } => None,
            State::Kitty => Some(Command::Kitty),
            State::Glyph => Some(Command::Glyph),
            State::Unknown(unknown) => Some(Command::Unknown(unknown.clone().to_owned())),
        };
        self.state = State::Inactive;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "unknown APC command"
    #[test]
    fn unknown_apc_command() {
        let mut h = Handler::default();
        h.start();
        for c in b"Xabcdef1234" {
            h.feed(*c);
        }
        assert!(h.end().is_none());
    }

    // upstream test: "capture unknown APC command"
    #[test]
    fn capture_unknown_apc_command() {
        let mut h = Handler { unknown_max_bytes: 5, ..Default::default() };
        h.start();
        h.feed_slice(b"abcd;payload");
        match h.end().unwrap() {
            Command::Unknown(unknown) => {
                assert_eq!(unknown.content, b"abcd;");
                assert!(unknown.truncated);
            }
            _ => panic!("expected unknown APC"),
        }
    }

    // upstream test: "capture short unknown APC command"
    #[test]
    fn capture_short_unknown_apc_command() {
        let mut h = Handler { unknown_max_bytes: 16, ..Default::default() };
        h.start();
        h.feed(b'X');
        match h.end().unwrap() {
            Command::Unknown(unknown) => {
                assert_eq!(unknown.content, b"X");
                assert!(!unknown.truncated);
            }
            _ => panic!("expected unknown APC"),
        }

        h.unknown_max_bytes = 1;
        h.start();
        h.feed_slice(b"XYZ");
        match h.end().unwrap() {
            Command::Unknown(unknown) => {
                assert_eq!(unknown.content, b"X");
                assert!(unknown.truncated);
            }
            _ => panic!("expected unknown APC"),
        }
    }

    // upstream test: "disabled known APC protocol is not unknown"
    #[test]
    fn disabled_known_apc_protocol_is_not_unknown() {
        let mut h = Handler { unknown_max_bytes: 64, ..Default::default() };
        h.enable(Protocol::Glyph, false);
        h.start();
        h.feed_slice(b"25a1;q;cp=E0A0");
        assert!(h.end().is_none());

        // An incomplete known protocol identifier is malformed, not unknown.
        h.start();
        h.feed_slice(b"25a");
        assert!(h.end().is_none());
    }

    // upstream test: "identify with unrecognized command"
    #[test]
    fn identify_with_unrecognized_command() {
        let mut h = Handler::default();
        h.start();
        for c in b"abcd;payload" {
            h.feed(*c);
        }
        assert!(h.end().is_none());
    }

    // upstream test: "identify buffer overflow"
    #[test]
    fn identify_buffer_overflow() {
        let mut h = Handler::default();
        h.start();
        for c in b"abcde;payload" {
            h.feed(*c);
        }
        assert!(h.end().is_none());
    }

    // upstream test: "identify with no input"
    #[test]
    fn identify_with_no_input() {
        let mut h = Handler::default();
        h.start();
        assert!(h.end().is_none());
    }

    // upstream test: "identify with unknown partial input"
    #[test]
    fn identify_with_unknown_partial_input() {
        let mut h = Handler::default();
        h.start();
        for c in b"25a" {
            h.feed(*c);
        }
        assert!(h.end().is_none());
    }

    // upstream test: "feedSlice unknown APC command is ignored"
    #[test]
    fn feed_slice_unknown_apc_command_is_ignored() {
        let mut h = Handler::default();
        h.start();
        h.feed_slice(b"Xabcdef1234");
        assert_eq!(h.state, State::Ignore);
        h.feed_slice(b"more data that is dropped");
        assert!(h.end().is_none());
    }

    // upstream test: "disabled glyph command is ignored"
    #[test]
    fn disabled_glyph_command_is_ignored() {
        let mut h = Handler::default();
        h.enable(Protocol::Glyph, false);
        h.start();
        for c in b"25a1;q;cp=e0a0" {
            h.feed(*c);
        }
        assert!(h.end().is_none());
    }
}
