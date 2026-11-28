// SPDX-License-Identifier: MIT
// Upstream: src/terminal/UTF8Decoder.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! DFA-based non-allocating error-replacing UTF-8 decoder (Bjoern Hoehrmann).

const CHAR_CLASSES: [u8; 256] = [
     0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,  0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
     0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,  0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
     0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,  0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
     0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,  0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
     1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,  9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,9,
     7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,  7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,
     8,8,2,2,2,2,2,2,2,2,2,2,2,2,2,2,  2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,
    10,3,3,3,3,3,3,3,3,3,3,3,3,4,3,3, 11,6,6,6,5,8,8,8,8,8,8,8,8,8,8,8,
];

const TRANSITIONS: [u8; 108] = [
    0,12,24,36,60,96,84,12,12,12,48,72, 12,12,12,12,12,12,12,12,12,12,12,12,
   12, 0,12,12,12,12,12, 0,12, 0,12,12, 12,24,12,12,12,12,12,24,12,24,12,12,
   12,12,12,12,12,12,12,24,12,12,12,12, 12,24,12,12,12,12,12,12,12,24,12,12,
   12,12,12,12,12,12,12,36,12,36,12,12, 12,36,12,12,12,12,12,36,12,36,12,12,
   12,36,12,12,12,12,12,12,12,12,12,12,
];

const ACCEPT_STATE: u8 = 0;
const REJECT_STATE: u8 = 12;

#[derive(Debug, Clone, Copy)]
pub struct UTF8Decoder {
    pub accumulator: u32,
    pub state: u8,
}

impl Default for UTF8Decoder {
    fn default() -> Self { Self { accumulator: 0, state: ACCEPT_STATE } }
}

impl UTF8Decoder {
    /// Returns (codepoint, consumed). On rejection, emits U+FFFD; the byte is
    /// not consumed unless it was the first byte of the sequence.
    pub fn next(&mut self, byte: u8) -> (Option<u32>, bool) {
        let char_class = CHAR_CLASSES[byte as usize] as usize;
        let initial_state = self.state;

        if self.state != ACCEPT_STATE {
            self.accumulator = self.accumulator.wrapping_shl(6) | ((byte & 0x3F) as u32);
        } else {
            self.accumulator = ((0xFFu32 >> char_class) & byte as u32);
        }
        self.state = TRANSITIONS[self.state as usize + char_class];

        if self.state == ACCEPT_STATE {
            let cp = self.accumulator;
            self.accumulator = 0;
            (Some(cp), true)
        } else if self.state == REJECT_STATE {
            self.accumulator = 0;
            self.state = ACCEPT_STATE;
            (Some(0xFFFD), initial_state == ACCEPT_STATE)
        } else {
            (None, true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "ASCII"
    #[test]
    fn ascii() {
        let mut d = UTF8Decoder::default();
        let mut out = [0u8; 13];
        for (i, &byte) in b"Hello, World!".iter().enumerate() {
            let (cp, consumed) = d.next( byte);
            assert!(consumed);
            if let Some(cp) = cp { out[i] = cp as u8; }
        }
        assert_eq!(&out, b"Hello, World!");
    }

    // upstream test: "Well formed utf-8"
    #[test]
    fn well_formed_utf_8() {
        let mut d = UTF8Decoder::default();
        let mut out = [0u32; 4];
        let mut i = 0;
        for byte in "😄✤ÁA".as_bytes() {
            let mut consumed = false;
            while !consumed {
                let (cp, c) = d.next( *byte);
                consumed = c;
                assert!(consumed);
                if let Some(cp) = cp { out[i] = cp; i += 1; }
            }
        }
        assert_eq!(out, [0x1F604, 0x2724, 0xC1, 0x41]);
    }

    // upstream test: "Partially invalid utf-8"
    #[test]
    fn partially_invalid_utf_8() {
        let mut d = UTF8Decoder::default();
        let mut out = [0u32; 5];
        let mut i = 0;
        let input = b"\xF0\x9F\xF0\x9F\x98\x84\xED\xA0\x80";
        for byte in input {
            let mut consumed = false;
            while !consumed {
                let (cp, c) = d.next( *byte);
                consumed = c;
                if let Some(cp) = cp { out[i] = cp; i += 1; }
            }
        }
        assert_eq!(out, [0xFFFD, 0x1F604, 0xFFFD, 0xFFFD, 0xFFFD]);
    }
}
