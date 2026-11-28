// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/snapshot/page.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! The fixed PAGE payload header from upstream `src/terminal/snapshot/page.zig`.
//!
//! This 20-byte header is fully self-contained: it copies logical dimensions,
//! table counts and allocation hints, and only reads/writes little-endian
//! integers. The rest of snapshot/page.zig (grid, style/hyperlink tables,
//! native page integrity) needs the unported Page body and is not included.

use super::snapshot_style::Reader;

/// Number of bytes written by `encode` (upstream `Header.len`).
pub const LEN: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    /// Number of logical cells in every encoded row.
    pub columns: u16,
    /// Number of logical rows encoded after the tables.
    pub rows: u16,
    /// Number of non-default style entries following the header.
    pub style_count: u16,
    /// Number of unique hyperlink entries following the style table.
    pub hyperlink_count: u16,
    /// Suggested capacity for the native non-default style set.
    pub style_capacity: u16,
    /// Suggested native hyperlink storage capacity in bytes.
    pub hyperlink_capacity_bytes: u16,
    /// Suggested native grapheme storage capacity in bytes.
    pub grapheme_capacity_bytes: u32,
    /// Suggested native string storage capacity in bytes.
    pub string_capacity_bytes: u32,
}

impl Header {
    /// Encode the fixed PAGE payload header, field by field, little-endian.
    pub fn encode(self, out: &mut Vec<u8>) {
        let start = out.len();
        out.resize(start + LEN, 0);
        out[start..start + 2].copy_from_slice(&self.columns.to_le_bytes());
        out[start + 2..start + 4].copy_from_slice(&self.rows.to_le_bytes());
        out[start + 4..start + 6].copy_from_slice(&self.style_count.to_le_bytes());
        out[start + 6..start + 8].copy_from_slice(&self.hyperlink_count.to_le_bytes());
        out[start + 8..start + 10].copy_from_slice(&self.style_capacity.to_le_bytes());
        out[start + 10..start + 12].copy_from_slice(&self.hyperlink_capacity_bytes.to_le_bytes());
        out[start + 12..start + 16].copy_from_slice(&self.grapheme_capacity_bytes.to_le_bytes());
        out[start + 16..start + 20].copy_from_slice(&self.string_capacity_bytes.to_le_bytes());
    }

    /// Decode the fixed PAGE payload header. Only field values are read;
    /// applying configured limits is the complete PAGE decoder's job.
    pub fn decode(reader: &mut Reader<'_>) -> Result<Header, super::snapshot_style::DecodeError> {
        let buf = reader.read_exact(LEN)?;
        let field = |offset: usize| -> [u8; 2] {
            [buf[offset], buf[offset + 1]]
        };
        let field32 = |offset: usize| -> [u8; 4] {
            [buf[offset], buf[offset + 1], buf[offset + 2], buf[offset + 3]]
        };
        Ok(Header {
            columns: u16::from_le_bytes(field(0)),
            rows: u16::from_le_bytes(field(2)),
            style_count: u16::from_le_bytes(field(4)),
            hyperlink_count: u16::from_le_bytes(field(6)),
            style_capacity: u16::from_le_bytes(field(8)),
            hyperlink_capacity_bytes: u16::from_le_bytes(field(10)),
            grapheme_capacity_bytes: u32::from_le_bytes(field32(12)),
            string_capacity_bytes: u32::from_le_bytes(field32(16)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // `src/terminal/snapshot/testdata/page-header-v1.hex`.
    const GOLDEN: &[u8] = &[
        0x02, 0x01, 0x04, 0x03, 0x06, 0x05, 0x08, 0x07, 0x0a, 0x09, 0x0c, 0x0b, 0x10, 0x0f,
        0x0e, 0x0d, 0x14, 0x13, 0x12, 0x11,
    ];

    fn golden_header() -> Header {
        Header {
            columns: 0x0102,
            rows: 0x0304,
            style_count: 0x0506,
            hyperlink_count: 0x0708,
            style_capacity: 0x090a,
            hyperlink_capacity_bytes: 0x0b0c,
            grapheme_capacity_bytes: 0x0d0e0f10,
            string_capacity_bytes: 0x11121314,
        }
    }

    #[test]
    fn PAGE_header_golden_encoding_and_decoding() {
        let header = golden_header();
        let mut encoded = Vec::new();
        header.encode(&mut encoded);
        assert_eq!(LEN, encoded.len());
        assert_eq!(GOLDEN, encoded.as_slice());

        let mut reader = Reader::new(GOLDEN);
        assert_eq!(header, Header::decode(&mut reader).unwrap());
    }

    #[test]
    fn reject_every_truncation() {
        for fixture_len in 0..LEN {
            let mut reader = Reader::new(&GOLDEN[..fixture_len]);
            assert_eq!(
                Err(super::super::snapshot_style::DecodeError::EndOfStream),
                Header::decode(&mut reader)
            );
        }
    }
}
