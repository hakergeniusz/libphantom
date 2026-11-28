// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/snapshot/envelope.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Snapshot envelope codec (upstream `src/terminal/snapshot/envelope.zig`).
//!
//! Every snapshot blob starts with exactly ten bytes: the eight-byte magic
//! `GHOSTSNP` followed by a little-endian `u16` version. Encoding validates
//! the constant fields; decoding rejects a bad magic or version before any
//! record is read (upstream AGENTS.md: conservative on encode, liberal on
//! decode - but the envelope is a hard compatibility boundary).

use super::snapshot_style::Reader;

/// Upstream `magic`: all eight bytes are part of the wire value.
pub const MAGIC: &[u8; 8] = b"GHOSTSNP";
/// Upstream `version`: the only version a v1 reader accepts.
pub const VERSION: u16 = 1;
/// Upstream `encoded_len` (asserted to be 10 in a comptime block).
pub const ENCODED_LEN: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    EndOfStream,
    InvalidMagic,
    UnsupportedVersion,
}

impl From<super::snapshot_style::DecodeError> for DecodeError {
    fn from(err: super::snapshot_style::DecodeError) -> DecodeError {
        match err {
            super::snapshot_style::DecodeError::EndOfStream => DecodeError::EndOfStream,
            super::snapshot_style::DecodeError::Parse(_) => {
                unreachable!("raw reads cannot produce style semantic errors")
            }
        }
    }
}

/// Upstream `envelope.encode`: write magic then version, little-endian.
pub fn encode(out: &mut Vec<u8>) {
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
}

/// Upstream `envelope.decode`: validate magic and version before records.
pub fn decode(reader: &mut Reader<'_>) -> Result<(), DecodeError> {
    let actual_magic = reader.read_exact(MAGIC.len())?;
    if actual_magic != MAGIC {
        return Err(DecodeError::InvalidMagic);
    }
    let buf = reader.read_exact(2)?;
    let actual_version = u16::from_le_bytes([buf[0], buf[1]]);
    if actual_version != VERSION {
        return Err(DecodeError::UnsupportedVersion);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // `src/terminal/snapshot/testdata/envelope-v1.hex`.
    const GOLDEN: &[u8] = b"GHOSTSNP\x01\x00";

    // Upstream test: "golden encoding" (envelope.zig:71).
    #[test]
    fn golden_encoding() {
        let mut encoded = Vec::new();
        encode(&mut encoded);
        assert_eq!(ENCODED_LEN, encoded.len());
        assert_eq!(GOLDEN, encoded.as_slice());
        let mut reader = Reader::new(GOLDEN);
        assert_eq!(Ok(()), decode(&mut reader));
    }

    // Upstream test: "reject invalid magic and version" (envelope.zig:88).
    #[test]
    fn reject_invalid_magic_and_version() {
        let mut reader = Reader::new(b"GHOSTSNX\x01\x00");
        assert_eq!(Err(DecodeError::InvalidMagic), decode(&mut reader));
        let mut reader = Reader::new(b"GHOSTSNP\x00\x00");
        assert_eq!(Err(DecodeError::UnsupportedVersion), decode(&mut reader));
    }

    // Upstream test: "reject every truncation" (envelope.zig:99).
    #[test]
    fn reject_every_truncation() {
        for len in 0..ENCODED_LEN {
            let mut reader = Reader::new(&GOLDEN[..len]);
            assert_eq!(Err(DecodeError::EndOfStream), decode(&mut reader));
        }
    }
}
