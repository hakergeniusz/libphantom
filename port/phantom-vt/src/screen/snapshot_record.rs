// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/snapshot/record.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Snapshot record framing (upstream `src/terminal/snapshot/record.zig`).
//!
//! Every record is a ten-byte header followed by exactly `payload_len` bytes.
//! The CRC32C covers the first six header bytes (tag + payload length) and the
//! payload. Unknown tags are read in full, checksum-checked, and skipped, so a
//! decoder can still find the next record it understands. All integers are
//! unsigned and little-endian.
//!
//! This is the self-contained framing codec: payload *semantics* (SCREEN,
//! PAGE, HISTORY, ...) live in their own modules and stay waived where they
//! need a native page/terminal body.

use phantom_util::util::crc32c::Crc32c;

/// Number of bytes in a fixed record header (upstream `Header.len`).
pub const HEADER_LEN: usize = 10;

/// Errors while reading or framing a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordError {
    EndOfStream,
    InvalidChecksum,
    PayloadTooLarge,
}

/// Upstream `record.Tag`: a `u16` value that may name a record this build
/// understands or an unknown tag from a newer encoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    Terminal,
    Screen,
    Page,
    History,
    Ready,
    Finish,
    Continuation,
    KittyImageStorage,
    KittyImagePayload,
    KittyImagePagePlacements,
    Unknown(u16),
}

impl Tag {
    pub fn from_code(code: u16) -> Tag {
        match code {
            1 => Tag::Terminal,
            2 => Tag::Screen,
            3 => Tag::Page,
            4 => Tag::History,
            5 => Tag::Ready,
            6 => Tag::Finish,
            7 => Tag::Continuation,
            8 => Tag::KittyImageStorage,
            9 => Tag::KittyImagePayload,
            10 => Tag::KittyImagePagePlacements,
            other => Tag::Unknown(other),
        }
    }

    pub fn code(self) -> u16 {
        match self {
            Tag::Terminal => 1,
            Tag::Screen => 2,
            Tag::Page => 3,
            Tag::History => 4,
            Tag::Ready => 5,
            Tag::Finish => 6,
            Tag::Continuation => 7,
            Tag::KittyImageStorage => 8,
            Tag::KittyImagePayload => 9,
            Tag::KittyImagePagePlacements => 10,
            Tag::Unknown(other) => other,
        }
    }

    /// This build decodes the seven core tags; Kitty tags are optional and
    /// unknown tags are skipped (upstream `Tag.known` with Kitty disabled).
    pub fn known(self) -> bool {
        !matches!(
            self,
            Tag::KittyImageStorage
                | Tag::KittyImagePayload
                | Tag::KittyImagePagePlacements
                | Tag::Unknown(_)
        )
    }
}

/// Upstream `record.Header`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub tag: Tag,
    pub payload_len: u32,
    pub crc32c: u32,
}

impl Header {
    pub fn encode(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.tag.code().to_le_bytes());
        out.extend_from_slice(&self.payload_len.to_le_bytes());
        out.extend_from_slice(&self.crc32c.to_le_bytes());
    }

    pub fn decode(bytes: &[u8], pos: &mut usize) -> Result<Header, RecordError> {
        if bytes.len().saturating_sub(*pos) < HEADER_LEN {
            return Err(RecordError::EndOfStream);
        }
        let at = *pos;
        let tag = Tag::from_code(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
        let payload_len = u32::from_le_bytes([
            bytes[at + 2], bytes[at + 3], bytes[at + 4], bytes[at + 5],
        ]);
        let crc32c = u32::from_le_bytes([
            bytes[at + 6], bytes[at + 7], bytes[at + 8], bytes[at + 9],
        ]);
        *pos += HEADER_LEN;
        Ok(Header { tag, payload_len, crc32c })
    }
}

/// The CRC32C over the encoded tag, payload length, and payload (upstream
/// `Checksum`).
pub fn checksum(tag: Tag, payload_len: u32, payload: &[u8]) -> u32 {
    let mut hasher = Crc32c::init();
    hasher.update(&tag.code().to_le_bytes());
    hasher.update(&payload_len.to_le_bytes());
    hasher.update(payload);
    hasher.r#final()
}

/// One complete record: its header and borrowed payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record<'a> {
    pub header: Header,
    pub payload: &'a [u8],
}

/// Read the next record with a known tag, skipping unknown records. Skipped
/// records are still read to their end and checksum-checked, exactly as
/// upstream `nextHeader` + `Reader.finish` do. The payload is bounded by the
/// declared length, so a malformed payload cannot consume the next record.
pub fn read_next<'a>(bytes: &'a [u8], pos: &mut usize) -> Result<Record<'a>, RecordError> {
    loop {
        let header = Header::decode(bytes, pos)?;
        let len = header.payload_len as usize;
        if bytes.len().saturating_sub(*pos) < len {
            return Err(RecordError::EndOfStream);
        }
        let payload = &bytes[*pos..*pos + len];
        *pos += len;
        if checksum(header.tag, header.payload_len, payload) != header.crc32c {
            return Err(RecordError::InvalidChecksum);
        }
        if header.tag.known() {
            return Ok(Record { header, payload });
        }
    }
}

/// Stream complete records while retaining one payload at a time (upstream
/// `record.Writer`). Rust owns the scratch buffer, so cancellation just clears
/// it.
pub struct Writer {
    pub destination: Vec<u8>,
    active: Option<(Tag, Vec<u8>)>,
}

impl Writer {
    pub fn new() -> Writer {
        Writer { destination: Vec::new(), active: None }
    }

    /// The destination writer for unframed snapshot bytes (the envelope).
    pub fn unframed(&mut self) -> &mut Vec<u8> {
        assert!(self.active.is_none());
        &mut self.destination
    }

    /// Begin one record and return its payload buffer.
    pub fn begin(&mut self, tag: Tag) -> &mut Vec<u8> {
        assert!(self.active.is_none());
        self.active = Some((tag, Vec::new()));
        &mut self.active.as_mut().unwrap().1
    }

    /// Finish and emit the active record's header followed by its payload.
    pub fn finish(&mut self) -> Result<(), RecordError> {
        let (tag, payload) = self.active.take().ok_or(RecordError::EndOfStream)?;
        let payload_len = u32::try_from(payload.len()).map_err(|_| RecordError::PayloadTooLarge)?;
        let header = Header { tag, payload_len, crc32c: checksum(tag, payload_len, &payload) };
        header.encode(&mut self.destination);
        self.destination.extend_from_slice(&payload);
        Ok(())
    }

    /// Discard the active record without emitting any bytes (idempotent).
    pub fn cancel(&mut self) {
        self.active = None;
    }
}

impl Default for Writer {
    fn default() -> Self {
        Writer::new()
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use super::*;

    // Upstream test: "golden PAGE record header and checksum" (record.zig:549).
    #[test]
    fn golden_PAGE_record_header_and_checksum() {
        let page_header: [u8; 24] = [
            0x50, 0x00, 0x18, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        assert_eq!(0x7178_441b, checksum(Tag::Page, page_header.len() as u32, &page_header));
        let header = Header {
            tag: Tag::Page,
            payload_len: 24,
            crc32c: 0x7178_441b,
        };
        let mut encoded = Vec::new();
        header.encode(&mut encoded);
        assert_eq!(
            &[0x03, 0x00, 0x18, 0x00, 0x00, 0x00, 0x1b, 0x44, 0x78, 0x71],
            encoded.as_slice()
        );
    }

    // Upstream test: "headers decode unknown tags" (record.zig:580).
    #[test]
    fn headers_decode_unknown_tags() {
        let header = Header { tag: Tag::Unknown(0x4000), payload_len: 7, crc32c: 0x1234_5678 };
        let mut encoded = Vec::new();
        header.encode(&mut encoded);
        let mut pos = 0;
        assert_eq!(header, Header::decode(&encoded, &mut pos).unwrap());
        assert_eq!(HEADER_LEN, pos);
        assert!(!header.tag.known());
    }

    // Upstream test: "record reader skips unknown records" (record.zig:609).
    #[test]
    fn record_reader_skips_unknown_records() {
        let mut stream = Writer::new();
        stream.begin(Tag::Unknown(0x4000)).extend_from_slice(b"junk");
        stream.finish().unwrap();
        stream.begin(Tag::Page).extend_from_slice(b"page");
        stream.finish().unwrap();
        let mut pos = 0;
        let record = read_next(&stream.destination, &mut pos).unwrap();
        assert_eq!(Tag::Page, record.header.tag);
        assert_eq!(b"page", record.payload);
    }

    // Upstream test: "record reader rejects a corrupted unknown record"
    // (record.zig:634).
    #[test]
    fn record_reader_rejects_corrupted_unknown_record() {
        let mut stream = Writer::new();
        stream.begin(Tag::Unknown(0x4000)).extend_from_slice(b"junk");
        stream.finish().unwrap();
        let mut bytes = stream.destination.clone();
        bytes[HEADER_LEN] ^= 0xff;
        let mut pos = 0;
        assert_eq!(Err(RecordError::InvalidChecksum), read_next(&bytes, &mut pos));
    }

    // Upstream test: "reject every header truncation" (record.zig:649).
    #[test]
    fn reject_every_header_truncation() {
        let header = Header { tag: Tag::Page, payload_len: 0, crc32c: 0 };
        let mut encoded = Vec::new();
        header.encode(&mut encoded);
        for len in 0..HEADER_LEN {
            let mut pos = 0;
            assert_eq!(Err(RecordError::EndOfStream), Header::decode(&encoded[..len], &mut pos));
        }
    }

    // Upstream test: "record reader verifies exhaustion and checksum"
    // (record.zig:658).
    #[test]
    fn record_reader_verifies_exhaustion_and_checksum() {
        let mut stream = Writer::new();
        stream.begin(Tag::Terminal).extend_from_slice(b"terminal");
        stream.finish().unwrap();
        let mut pos = 0;
        let record = read_next(&stream.destination, &mut pos).unwrap();
        assert_eq!(b"terminal", record.payload);
        assert_eq!(stream.destination.len(), pos);
    }

    // Upstream test: "record reader rejects remaining bytes and invalid
    // checksum" (record.zig:683).
    #[test]
    fn record_reader_rejects_invalid_checksum() {
        let mut stream = Writer::new();
        stream.begin(Tag::Screen).extend_from_slice(b"screen");
        stream.finish().unwrap();
        let mut bytes = stream.destination.clone();
        bytes[HEADER_LEN + 1] ^= 0xff;
        let mut pos = 0;
        assert_eq!(Err(RecordError::InvalidChecksum), read_next(&bytes, &mut pos));
    }

    // Upstream test: "payload limit does not consume the next record"
    // (record.zig:719).
    #[test]
    fn payload_limit_does_not_consume_next_record() {
        let mut stream = Writer::new();
        stream.begin(Tag::Page).extend_from_slice(b"a");
        stream.finish().unwrap();
        stream.begin(Tag::Page).extend_from_slice(b"bb");
        stream.finish().unwrap();
        let mut pos = 0;
        assert_eq!(b"a", read_next(&stream.destination, &mut pos).unwrap().payload);
        assert_eq!(b"bb", read_next(&stream.destination, &mut pos).unwrap().payload);
        assert_eq!(stream.destination.len(), pos);
    }

    // Upstream test: "record writer buffers a payload and appends framing"
    // (record.zig:746).
    #[test]
    fn record_writer_buffers_payload_and_appends_framing() {
        let mut stream = Writer::new();
        stream.unframed().extend_from_slice(b"abc");
        stream.begin(Tag::Ready);
        stream.finish().unwrap();
        assert_eq!(stream.destination.len(), 3 + HEADER_LEN);
        let mut pos = 3;
        let record = read_next(&stream.destination, &mut pos).unwrap();
        assert_eq!(Tag::Ready, record.header.tag);
        assert!(record.payload.is_empty());
    }

    // Upstream test: "record writer cancel preserves preceding bytes"
    // (record.zig:779).
    #[test]
    fn record_writer_cancel_preserves_preceding_bytes() {
        let mut stream = Writer::new();
        stream.unframed().extend_from_slice(b"prefix");
        stream.begin(Tag::Page).extend_from_slice(b"discard");
        stream.cancel();
        assert_eq!(b"prefix", stream.destination.as_slice());
    }
}
