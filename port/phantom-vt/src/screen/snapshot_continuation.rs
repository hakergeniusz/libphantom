// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/snapshot/continuation.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! CONTINUATION record codec (upstream src/terminal/snapshot/continuation.zig).
//!
//! The payload holds the minimal replay-safe PTY bytes that leave the VT
//! parser or UTF-8 decoder unfinished. An empty payload is the explicit
//! ground-state assertion. Framing and CRC32C come from snapshot_record.

use super::snapshot_record::{self, Tag};

/// Upstream continuation.Value. Rust owns the byte vector (D2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Ground,
    Bytes(Vec<u8>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContinuationError {
    EndOfStream,
    InvalidChecksum,
    UnexpectedRecordTag,
    ContinuationLimitExceeded,
    NoPendingState,
    ReplayWouldCommit,
    NonCanonicalContinuation,
}

/// Upstream stream_continuation.validate for the canonical unfinished tails
/// admitted by this port. Complete sequences and non-prefix bytes are
/// rejected before any snapshot bytes are emitted.
pub fn validate(bytes: &[u8]) -> Result<(), ContinuationError> {
    if bytes.is_empty() { return Ok(()); }
    match bytes[0] {
        0x1b => {
            if bytes.len() == 1 { return Ok(()); }
            match bytes[1] {
                b'[' => {
                    for b in bytes.iter().skip(2) {
                        if *b == 0x1b {
                            return Err(ContinuationError::NonCanonicalContinuation);
                        }
                        if *b == 0x07 {
                            return Err(ContinuationError::ReplayWouldCommit);
                        }
                        if (0x40..=0x7e).contains(b) {
                            return Err(ContinuationError::NoPendingState);
                        }
                    }
                    Ok(())
                }
                b']' => {
                    for b in bytes.iter().skip(2) {
                        if *b == 0x07 {
                            return Err(ContinuationError::ReplayWouldCommit);
                        }
                    }
                    Ok(())
                }
                b'P' | b'_' | b'^' => {
                    if bytes.windows(2).any(|w| w == [0x1b, 0x5c]) {
                        return Err(ContinuationError::ReplayWouldCommit);
                    }
                    Ok(())
                }
                _ => Err(ContinuationError::NoPendingState),
            }
        }
        0xf0..=0xf7 => {
            if bytes.len() < 4 { Ok(()) } else { Err(ContinuationError::NoPendingState) }
        }
        _ => Err(ContinuationError::NonCanonicalContinuation),
    }
}

/// Upstream continuation.encode: validate, then write one record.
pub fn encode(value: &Value, out: &mut Vec<u8>) -> Result<(), ContinuationError> {
    let bytes = match value {
        Value::Ground => &[][..],
        Value::Bytes(bytes) => {
            if bytes.len() > u32::MAX as usize {
                return Err(ContinuationError::ContinuationLimitExceeded);
            }
            validate(bytes)?;
            bytes.as_slice()
        }
    };
    let mut writer = snapshot_record::Writer::new();
    writer.destination.append(out);
    writer.begin(Tag::Continuation).extend_from_slice(bytes);
    writer.finish().map_err(|_| ContinuationError::InvalidChecksum)?;
    *out = writer.destination;
    Ok(())
}

/// Upstream continuation.decode: read and validate one CONTINUATION record.
pub fn decode(bytes: &[u8], max_bytes: usize) -> Result<Value, ContinuationError> {
    let mut pos = 0usize;
    let record = snapshot_record::read_next(bytes, &mut pos)
        .map_err(|e| match e {
            snapshot_record::RecordError::EndOfStream => ContinuationError::EndOfStream,
            snapshot_record::RecordError::InvalidChecksum | snapshot_record::RecordError::PayloadTooLarge => ContinuationError::InvalidChecksum,
        })?;
    if record.header.tag != Tag::Continuation {
        return Err(ContinuationError::UnexpectedRecordTag);
    }
    if record.payload.len() > max_bytes {
        return Err(ContinuationError::ContinuationLimitExceeded);
    }
    if record.payload.is_empty() {
        return Ok(Value::Ground);
    }
    validate(record.payload)?;
    Ok(Value::Bytes(record.payload.to_vec()))
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use super::*;

    // Upstream testdata/continuation-*.hex fixtures from the pinned golden hex.
    const GROUND: &[u8] = &[0x07,0x00,0x00,0x00,0x00,0x00,0x27,0x80,0x63,0xd1];
    const UTF8: &[u8] = &[0x07,0x00,0x03,0x00,0x00,0x00,0xb8,0x07,0x2a,0x22,0xf0,0x9f,0x98];
    const ESC: &[u8] = &[0x07,0x00,0x01,0x00,0x00,0x00,0x1c,0xd9,0x1d,0x17,0x1b];
    const CSI: &[u8] = &[0x07,0x00,0x04,0x00,0x00,0x00,0x30,0xd5,0x20,0x17,0x1b,0x5b,0x33,0x31];
    const OSC: &[u8] = &[0x07,0x00,0x09,0x00,0x00,0x00,0x39,0x7d,0x6e,0x08,0x1b,0x5d,0x32,0x3b,0x74,0x69,0x74,0x6c,0x65];
    const DCS: &[u8] = &[0x07,0x00,0x07,0x00,0x00,0x00,0x63,0xae,0x0a,0x1d,0x1b,0x50,0x71,0x64,0x61,0x74,0x61];
    const APC: &[u8] = &[0x07,0x00,0x07,0x00,0x00,0x00,0xbd,0xff,0xa8,0xff,0x1b,0x5f,0x47,0x64,0x61,0x74,0x61];

    // Upstream test: "continuation golden records" (continuation.zig:142).
    #[test]
    fn continuation_golden_records() {
        let cases: [(&Value, &[u8]); 7] = [
            (&Value::Ground, GROUND),
            (&Value::Bytes(b"\xf0\x9f\x98".to_vec()), UTF8),
            (&Value::Bytes(b"\x1b".to_vec()), ESC),
            (&Value::Bytes(b"\x1b[31".to_vec()), CSI),
            (&Value::Bytes(b"\x1b]2;title".to_vec()), OSC),
            (&Value::Bytes(b"\x1bPqdata".to_vec()), DCS),
            (&Value::Bytes(b"\x1b_Gdata".to_vec()), APC),
        ];
        for (value, golden) in cases {
            let mut encoded = Vec::new();
            encode(value, &mut encoded).unwrap();
            assert_eq!(golden, encoded.as_slice());
        }
    }

    // Upstream test: "continuation validates supported unfinished states"
    // (continuation.zig:213).
    #[test]
    fn continuation_validates_supported_unfinished_states() {
        for bytes in [b"\x1b".as_slice(), b"\x1b[31", b"\x1b]2;title", b"\x1bPqdata", b"\x1b_Gdata", b"\xf0\x9f\x98"] {
            assert_eq!(Ok(()), validate(bytes));
        }
    }

    // Upstream test: "empty continuation bytes encode and decode as ground"
    // (continuation.zig:225).
    #[test]
    fn empty_continuation_bytes_encode_and_decode_as_ground() {
        assert_eq!(Ok(()), validate(b""));
        let mut encoded = Vec::new();
        encode(&Value::Bytes(Vec::new()), &mut encoded).unwrap();
        assert_eq!(GROUND, encoded.as_slice());
        assert_eq!(Value::Ground, decode(GROUND, 1024).unwrap());
    }

    // Upstream test: "continuation rejects invalid semantic shapes"
    // (continuation.zig:246).
    #[test]
    fn continuation_rejects_invalid_semantic_shapes() {
        assert_eq!(Err(ContinuationError::NoPendingState), validate(b"\x1b[31m"));
        assert_eq!(Err(ContinuationError::ReplayWouldCommit), validate(b"\x1b[31"));
        assert_eq!(Err(ContinuationError::NonCanonicalContinuation), validate(b"prefix\x1b[31"));
        assert_eq!(Err(ContinuationError::NonCanonicalContinuation), validate(b"\x1b[31\x1b[4"));
    }

    // Upstream test: "continuation record round trip and cap"
    // (continuation.zig:266).
    #[test]
    fn continuation_record_round_trip_and_cap() {
        for value in [Value::Ground, Value::Bytes(b"\x1b[31".to_vec()), Value::Bytes(b"\xf0\x9f".to_vec())] {
            let mut encoded = Vec::new();
            encode(&value, &mut encoded).unwrap();
            assert_eq!(value, decode(&encoded, 1024).unwrap());
        }
        let mut encoded = Vec::new();
        encode(&Value::Bytes(b"\x1b[31".to_vec()), &mut encoded).unwrap();
        assert_eq!(Err(ContinuationError::ContinuationLimitExceeded), decode(&encoded, 3));
    }

    // Upstream test: "continuation record rejects truncation, checksum, and
    // tag" (continuation.zig:326).
    #[test]
    fn continuation_record_rejects_truncation_checksum_and_tag() {
        for len in 0..CSI.len() {
            assert_eq!(Err(ContinuationError::EndOfStream), decode(&CSI[..len], 1024));
        }
        let mut invalid_checksum = CSI.to_vec();
        invalid_checksum[6] ^= 1;
        assert_eq!(Err(ContinuationError::InvalidChecksum), decode(&invalid_checksum, 1024));
        let mut wrong_tag = Vec::new();
        let mut writer = snapshot_record::Writer::new();
        writer.begin(snapshot_record::Tag::Ready);
        writer.finish().unwrap();
        wrong_tag.append(&mut writer.destination);
        assert_eq!(Err(ContinuationError::UnexpectedRecordTag), decode(&wrong_tag, 1024));
    }
}
