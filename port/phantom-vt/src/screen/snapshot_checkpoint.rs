// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/snapshot/checkpoint.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! READY and FINISH marker records (upstream
//! `src/terminal/snapshot/checkpoint.zig`). Both are empty, independently
//! framed records protected by the same CRC32C as every other record.

use super::snapshot_record::{self, RecordError, Tag, Writer};

/// Upstream `checkpoint.Kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ready,
    Finish,
}

impl Kind {
    fn tag(self) -> Tag {
        match self {
            Kind::Ready => Tag::Ready,
            Kind::Finish => Tag::Finish,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    Record(RecordError),
    UnexpectedRecordTag,
    PayloadNotExhausted,
}

/// Append one empty marker record (upstream `checkpoint.encode`).
pub fn encode(kind: Kind, stream: &mut Writer) -> Result<(), RecordError> {
    stream.begin(kind.tag());
    stream.finish()
}

/// Decode one marker record and require an empty payload (upstream
/// `checkpoint.decode`). `pos` points at the record header on entry and at
/// the byte after the record payload on success.
pub fn decode(kind: Kind, bytes: &[u8], pos: &mut usize) -> Result<(), DecodeError> {
    let record = snapshot_record::read_next(bytes, pos).map_err(DecodeError::Record)?;
    if record.header.tag != kind.tag() {
        return Err(DecodeError::UnexpectedRecordTag);
    }
    if !record.payload.is_empty() {
        return Err(DecodeError::PayloadNotExhausted);
    }
    Ok(())
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use super::*;

    // `src/terminal/snapshot/testdata/checkpoint-ready-v1.hex`.
    const READY_GOLDEN: &[u8] = &[
        0x61, 0x62, 0x63, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0xe4, 0x20, 0xef, 0x0a,
    ];

    // Upstream test: "READY golden encoding" (checkpoint.zig:72).
    #[test]
    fn READY_golden_encoding() {
        let mut stream = Writer::new();
        stream.unframed().extend_from_slice(b"abc");
        encode(Kind::Ready, &mut stream).unwrap();
        assert_eq!(READY_GOLDEN, stream.destination.as_slice());
        let mut pos = 3;
        decode(Kind::Ready, &stream.destination, &mut pos).unwrap();
        assert_eq!(READY_GOLDEN.len(), pos);
    }

    // Upstream test: "READY and FINISH are empty marker records"
    // (checkpoint.zig:99).
    #[test]
    fn READY_and_FINISH_are_empty_marker_records() {
        let mut stream = Writer::new();
        stream.unframed().extend_from_slice(b"prefix");
        let ready_offset = stream.destination.len();
        encode(Kind::Ready, &mut stream).unwrap();
        stream.unframed().extend_from_slice(b"history");
        let finish_offset = stream.destination.len();
        encode(Kind::Finish, &mut stream).unwrap();
        assert_eq!(snapshot_record::HEADER_LEN, finish_offset - ready_offset - "history".len());
        assert_eq!(snapshot_record::HEADER_LEN, stream.destination.len() - finish_offset);
        let mut pos = ready_offset;
        decode(Kind::Ready, &stream.destination, &mut pos).unwrap();
        pos += "history".len();
        decode(Kind::Finish, &stream.destination, &mut pos).unwrap();
    }

    // Upstream test: "checkpoint rejects wrong tags and nonempty payloads"
    // (checkpoint.zig:133).
    #[test]
    fn checkpoint_rejects_wrong_tags_and_nonempty_payloads() {
        let mut stream = Writer::new();
        encode(Kind::Ready, &mut stream).unwrap();
        let mut pos = 0;
        assert_eq!(
            Err(DecodeError::UnexpectedRecordTag),
            decode(Kind::Finish, &stream.destination, &mut pos)
        );

        let mut invalid = Writer::new();
        invalid.begin(Tag::Ready).push(0);
        invalid.finish().unwrap();
        let mut pos = 0;
        assert_eq!(
            Err(DecodeError::PayloadNotExhausted),
            decode(Kind::Ready, &invalid.destination, &mut pos)
        );
    }

    // Upstream test: "FINISH leaves continuation bytes unread"
    // (checkpoint.zig:170).
    #[test]
    fn FINISH_leaves_continuation_bytes_unread() {
        let mut stream = Writer::new();
        encode(Kind::Finish, &mut stream).unwrap();
        stream.unframed().push(0);
        let mut pos = 0;
        decode(Kind::Finish, &stream.destination, &mut pos).unwrap();
        assert_eq!(Some(0), stream.destination.get(pos).copied());
    }
}
