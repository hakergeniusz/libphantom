// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/snapshot/hyperlink.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Snapshot hyperlink entry encoding (upstream
//! `src/terminal/snapshot/hyperlink.zig`).
//!
//! Both variants have 9 bytes of fixed overhead followed by two arbitrary
//! byte strings. Strings must be non-empty on encode and on standalone
//! decode; PAGE decoding consumes and ignores empty strings (that behavior
//! needs the native page body and is not ported here).
//!
//! The allocator is an explicit seam so upstream's `FailingAllocator` test
//! keeps its exact case: Rust `Vec` allocation aborts on OOM, so a tiny
//! fallible allocator trait mirrors Zig's `std.mem.Allocator` instead.

use super::snapshot_style::Reader;

/// Hyperlink ID as represented on the wire (`terminal_hyperlink.Id`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Id {
    Implicit(u32),
    Explicit(Vec<u8>),
}

/// Allocator-owned hyperlink, equivalent to `terminal_hyperlink.Hyperlink`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hyperlink {
    pub id: Id,
    pub uri: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    InvalidUri,
    InvalidExplicitId,
    StringTooLong,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    EndOfStream,
    InvalidKind,
    InvalidUri,
    InvalidExplicitId,
    OutOfMemory,
}

// Shared fixed reader reports truncation with the style codec's error type;
// the only structural error a hyperlink decode can hit is EndOfStream.
impl From<super::snapshot_style::DecodeError> for DecodeError {
    fn from(err: super::snapshot_style::DecodeError) -> DecodeError {
        match err {
            super::snapshot_style::DecodeError::EndOfStream => DecodeError::EndOfStream,
            super::snapshot_style::DecodeError::Parse(_) => {
                unreachable!("style semantic errors cannot arise from raw byte reads")
            }
        }
    }
}

/// Minimal stand-in for Zig's `std.mem.Allocator`, used by `decode`.
pub trait Allocator {
    fn alloc(&mut self, len: usize) -> Result<Vec<u8>, DecodeError>;
}

/// Ordinary allocation (`std.testing.allocator` in upstream's tests).
pub struct StdAllocator;

impl Allocator for StdAllocator {
    fn alloc(&mut self, len: usize) -> Result<Vec<u8>, DecodeError> {
        Ok(vec![0u8; len])
    }
}

/// `std.testing.FailingAllocator`: the `fail_index`-th allocation fails.
pub struct FailingAllocator {
    pub fail_index: usize,
    calls: usize,
}

impl FailingAllocator {
    pub fn new(fail_index: usize) -> FailingAllocator {
        FailingAllocator { fail_index, calls: 0 }
    }
}

impl Allocator for FailingAllocator {
    fn alloc(&mut self, len: usize) -> Result<Vec<u8>, DecodeError> {
        if self.calls == self.fail_index {
            return Err(DecodeError::OutOfMemory);
        }
        self.calls += 1;
        Ok(vec![0u8; len])
    }
}

/// Encode one hyperlink entry, validating the whole value before writing.
pub fn encode(value: &Hyperlink, out: &mut Vec<u8>) -> Result<(), EncodeError> {
    if value.uri.is_empty() {
        return Err(EncodeError::InvalidUri);
    }
    if value.uri.len() > u32::MAX as usize {
        return Err(EncodeError::StringTooLong);
    }
    if let Id::Explicit(id) = &value.id {
        if id.is_empty() {
            return Err(EncodeError::InvalidExplicitId);
        }
        if id.len() > u32::MAX as usize {
            return Err(EncodeError::StringTooLong);
        }
    }

    match &value.id {
        Id::Implicit(id) => {
            out.push(1);
            out.extend_from_slice(&id.to_le_bytes());
            out.extend_from_slice(&(value.uri.len() as u32).to_le_bytes());
            out.extend_from_slice(&value.uri);
        }
        Id::Explicit(id) => {
            out.push(2);
            out.extend_from_slice(&(id.len() as u32).to_le_bytes());
            out.extend_from_slice(id);
            out.extend_from_slice(&(value.uri.len() as u32).to_le_bytes());
            out.extend_from_slice(&value.uri);
        }
    }
    Ok(())
}

fn read_u32(reader: &mut Reader<'_>) -> Result<u32, DecodeError> {
    let mut buf = [0u8; 4];
    buf.copy_from_slice(reader.read_exact(4)?);
    Ok(u32::from_le_bytes(buf))
}

fn read_string(
    reader: &mut Reader<'_>,
    alloc: &mut dyn Allocator,
) -> Result<Vec<u8>, DecodeError> {
    let len = read_u32(reader)? as usize;
    if len == 0 {
        return Err(DecodeError::InvalidUri);
    }
    let mut value = alloc.alloc(len)?;
    value.copy_from_slice(reader.read_exact(len)?);
    Ok(value)
}

/// Decode one allocator-owned hyperlink entry.
pub fn decode(
    reader: &mut Reader<'_>,
    alloc: &mut dyn Allocator,
) -> Result<Hyperlink, DecodeError> {
    let kind = reader.take_byte()?;
    match kind {
        1 => {
            let id = read_u32(reader)?;
            let uri = read_string(reader, alloc)?;
            Ok(Hyperlink { id: Id::Implicit(id), uri })
        }
        2 => {
            let id_len = read_u32(reader)? as usize;
            if id_len == 0 {
                return Err(DecodeError::InvalidExplicitId);
            }
            let mut id = alloc.alloc(id_len)?;
            id.copy_from_slice(reader.read_exact(id_len)?);
            let uri = read_string(reader, alloc)?;
            Ok(Hyperlink { id: Id::Explicit(id), uri })
        }
        _ => Err(DecodeError::InvalidKind),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // `src/terminal/snapshot/testdata/hyperlink-implicit-v1.hex`.
    const GOLDEN_IMPLICIT: &[u8] = &[
        0x01, 0x04, 0x03, 0x02, 0x01, 0x03, 0x00, 0x00, 0x00, b'u', b'r', b'i',
    ];
    // `src/terminal/snapshot/testdata/hyperlink-explicit-v1.hex`.
    const GOLDEN_EXPLICIT: &[u8] = &[
        0x02, 0x02, 0x00, 0x00, 0x00, b'i', b'd', 0x03, 0x00, 0x00, 0x00, b'u', b'r', b'i',
    ];

    #[test]
    fn golden_implicit_encoding() {
        let value = Hyperlink {
            id: Id::Implicit(0x01020304),
            uri: b"uri".to_vec(),
        };
        let mut encoded = Vec::new();
        encode(&value, &mut encoded).unwrap();
        assert_eq!(GOLDEN_IMPLICIT, encoded.as_slice());

        let mut reader = Reader::new(GOLDEN_IMPLICIT);
        let mut alloc = StdAllocator;
        assert_eq!(value, decode(&mut reader, &mut alloc).unwrap());
    }

    #[test]
    fn golden_explicit_encoding() {
        let value = Hyperlink {
            id: Id::Explicit(b"id".to_vec()),
            uri: b"uri".to_vec(),
        };
        let mut encoded = Vec::new();
        encode(&value, &mut encoded).unwrap();
        assert_eq!(GOLDEN_EXPLICIT, encoded.as_slice());

        let mut reader = Reader::new(GOLDEN_EXPLICIT);
        let mut alloc = StdAllocator;
        assert_eq!(value, decode(&mut reader, &mut alloc).unwrap());
    }

    #[test]
    fn encode_rejects_invalid_strings_before_writing() {
        let cases = [
            (
                Hyperlink { id: Id::Implicit(1), uri: Vec::new() },
                EncodeError::InvalidUri,
            ),
            (
                Hyperlink { id: Id::Explicit(Vec::new()), uri: b"uri".to_vec() },
                EncodeError::InvalidExplicitId,
            ),
            (
                Hyperlink { id: Id::Explicit(b"id".to_vec()), uri: Vec::new() },
                EncodeError::InvalidUri,
            ),
        ];

        for (value, expected) in cases {
            let mut encoded = Vec::new();
            assert_eq!(Err(expected), encode(&value, &mut encoded));
            assert_eq!(0, encoded.len());
        }
    }

    #[test]
    fn decode_rejects_empty_strings() {
        let cases: [(&[u8], DecodeError); 3] = [
            (&[0x01, 0x04, 0x03, 0x02, 0x01, 0, 0, 0, 0], DecodeError::InvalidUri),
            (&[0x02, 0, 0, 0, 0], DecodeError::InvalidExplicitId),
            (
                &[0x02, 2, 0, 0, 0, b'i', b'd', 0, 0, 0, 0],
                DecodeError::InvalidUri,
            ),
        ];

        for (fixture, expected) in cases {
            let mut reader = Reader::new(fixture);
            let mut alloc = StdAllocator;
            assert_eq!(Err(expected), decode(&mut reader, &mut alloc));
        }
    }

    #[test]
    fn decode_rejects_invalid_kinds() {
        for kind in [0u8, 3, u8::MAX] {
            let fixture = [kind];
            let mut reader = Reader::new(&fixture);
            let mut alloc = StdAllocator;
            assert_eq!(Err(DecodeError::InvalidKind), decode(&mut reader, &mut alloc));
        }
    }

    #[test]
    fn decode_allocation_failure() {
        {
            let mut reader = Reader::new(GOLDEN_IMPLICIT);
            let mut alloc = FailingAllocator::new(0);
            assert_eq!(Err(DecodeError::OutOfMemory), decode(&mut reader, &mut alloc));
        }

        for fail_index in 0..2 {
            let mut reader = Reader::new(GOLDEN_EXPLICIT);
            let mut alloc = FailingAllocator::new(fail_index);
            assert_eq!(Err(DecodeError::OutOfMemory), decode(&mut reader, &mut alloc));
        }
    }

    #[test]
    fn reject_every_truncation() {
        for fixture in [GOLDEN_IMPLICIT, GOLDEN_EXPLICIT] {
            for fixture_len in 0..fixture.len() {
                let mut reader = Reader::new(&fixture[..fixture_len]);
                let mut alloc = StdAllocator;
                assert_eq!(Err(DecodeError::EndOfStream), decode(&mut reader, &mut alloc));
            }
        }
    }
}
