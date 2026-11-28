// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/snapshot/history.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! The fixed HISTORY payload header (upstream `src/terminal/snapshot/history.zig`).
//!
//! Six bytes: a `u16` screen key followed by a `u32` count of the complete PAGE
//! records that immediately follow the record. The rest of history.zig (the
//! newest-first PAGE sequence) needs the native Page body and stays waived.

/// Bytes in one HISTORY header (upstream `Header.len`).
pub const LEN: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    EndOfStream,
    InvalidKey,
}

/// Upstream `ScreenSet.Key` values used by the HISTORY wire format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenKey {
    Primary,
    Alternate,
}

impl ScreenKey {
    fn from_code(raw: u16) -> Option<ScreenKey> {
        match raw {
            0 => Some(ScreenKey::Primary),
            1 => Some(ScreenKey::Alternate),
            _ => None,
        }
    }

    fn code(self) -> u16 {
        match self {
            ScreenKey::Primary => 0,
            ScreenKey::Alternate => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub key: ScreenKey,
    pub page_count: u32,
}

impl Header {
    pub fn encode(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.key.code().to_le_bytes());
        out.extend_from_slice(&self.page_count.to_le_bytes());
    }

    pub fn decode(bytes: &[u8]) -> Result<Header, DecodeError> {
        if bytes.len() < LEN {
            return Err(DecodeError::EndOfStream);
        }
        let key = ScreenKey::from_code(u16::from_le_bytes([bytes[0], bytes[1]]))
            .ok_or(DecodeError::InvalidKey)?;
        let page_count = u32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]);
        Ok(Header { key, page_count })
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use super::*;

    // `src/terminal/snapshot/testdata/history-header-v1.hex`.
    const GOLDEN: &[u8] = &[0x01, 0x00, 0x04, 0x03, 0x02, 0x01];

    // Upstream test: "HISTORY header golden encoding and decoding"
    // (history.zig:391).
    #[test]
    fn HISTORY_header_golden_encoding_and_decoding() {
        let expected = Header { key: ScreenKey::Alternate, page_count: 0x0102_0304 };
        let mut encoded = Vec::new();
        expected.encode(&mut encoded);
        assert_eq!(GOLDEN, encoded.as_slice());
        assert_eq!(LEN, GOLDEN.len());
        assert_eq!(expected, Header::decode(GOLDEN).unwrap());
        for len in 0..LEN {
            assert_eq!(Err(DecodeError::EndOfStream), Header::decode(&GOLDEN[..len]));
        }
        let mut invalid_key = [0u8; LEN];
        invalid_key.copy_from_slice(GOLDEN);
        invalid_key[0] = 2;
        assert_eq!(Err(DecodeError::InvalidKey), Header::decode(&invalid_key));
    }
}
