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

/// Upstream `terminal_hyperlink.Set.Item` size, from the pinned Zig oracle.
pub const HYPERLINK_ITEM_SIZE: usize = 40;
/// Upstream `terminal_page.hyperlink_cell_multiplier` (page.zig:129).
pub const HYPERLINK_CELL_MULTIPLIER: usize = 16;
/// Upstream `Header.max_hinted_hyperlink_items`.
pub const MAX_HINTED_HYPERLINK_ITEMS: usize = u16::MAX as usize / HYPERLINK_ITEM_SIZE;
/// Upstream `Header.max_hinted_hyperlink_cells`.
pub const MAX_HINTED_HYPERLINK_CELLS: usize = MAX_HINTED_HYPERLINK_ITEMS * HYPERLINK_CELL_MULTIPLIER;

/// Upstream `Header.CapacityError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapacityError {
    InvalidDimensions,
    PageTooLarge,
}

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

    /// Upstream `Header.hyperlinkCapacityBytes`: one hint covers both the
    /// hyperlink set (bytes) and its cell map (cells per set item).
    pub fn hyperlink_capacity_bytes(cap: crate::page::Capacity) -> u16 {
        let items_for_cells = (cap.hyperlink_cells as usize)
            .div_ceil(HYPERLINK_CELL_MULTIPLIER);
        usize::max(cap.hyperlink_bytes as usize, items_for_cells * HYPERLINK_ITEM_SIZE)
            .min(u16::MAX as usize) as u16
    }

    /// Upstream `Header.pageCapacity`: validate dimensions and allocation
    /// requirements, then decode the hint back into both hyperlink tables.
    pub fn page_capacity(self) -> Result<crate::page::Capacity, CapacityError> {
        if self.columns == 0 || self.rows == 0 {
            return Err(CapacityError::InvalidDimensions);
        }
        let hyperlink_items = self.hyperlink_capacity_bytes as usize / HYPERLINK_ITEM_SIZE;
        let hyperlink_cells = if hyperlink_items >= MAX_HINTED_HYPERLINK_ITEMS {
            self.columns as usize * self.rows as usize
        } else {
            hyperlink_items * HYPERLINK_CELL_MULTIPLIER
        };
        let cap = crate::page::Capacity {
            cols: self.columns,
            rows: self.rows,
            styles: self.style_capacity,
            hyperlink_bytes: self.hyperlink_capacity_bytes,
            hyperlink_cells: hyperlink_cells.min(u16::MAX as usize) as u16,
            grapheme_bytes: self.grapheme_capacity_bytes,
            string_bytes: self.string_capacity_bytes,
        };
        let layout_cap = crate::page::layout::Capacity {
            cols: cap.cols,
            rows: cap.rows,
            styles: cap.styles,
            hyperlink_bytes: cap.hyperlink_bytes,
            hyperlink_cells: cap.hyperlink_cells,
            grapheme_bytes: cap.grapheme_bytes,
            string_bytes: cap.string_bytes,
        };
        if crate::page::layout::layout(layout_cap).total_size > u32::MAX as usize {
            return Err(CapacityError::PageTooLarge);
        }
        Ok(cap)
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

    fn header_from_capacity(cap: crate::page::Capacity) -> Header {
        Header {
            columns: cap.cols,
            rows: cap.rows,
            style_count: 0,
            hyperlink_count: 0,
            style_capacity: cap.styles,
            hyperlink_capacity_bytes: Header::hyperlink_capacity_bytes(cap),
            grapheme_capacity_bytes: cap.grapheme_bytes,
            string_capacity_bytes: cap.string_bytes,
        }
    }

    // Upstream test: PAGE header hyperlink capacity hint covers both tables
    // (page.zig:970).
    #[test]
    fn PAGE_header_hyperlink_capacity_hint_covers_both_tables() {
        let cases: [crate::page::Capacity; 6] = [
            crate::page::Capacity { cols: 80, rows: 24, hyperlink_bytes: 2 * HYPERLINK_ITEM_SIZE as u16, hyperlink_cells: 1500, ..Default::default() },
            crate::page::Capacity { cols: 80, rows: 24, hyperlink_bytes: (300 * HYPERLINK_ITEM_SIZE) as u16, hyperlink_cells: 8, ..Default::default() },
            crate::page::Capacity { cols: 80, rows: 24, hyperlink_bytes: 0, hyperlink_cells: 0, ..Default::default() },
            crate::page::Capacity { cols: 80, rows: 24, ..Default::default() },
            crate::page::Capacity { cols: 200, rows: 200, hyperlink_cells: u16::MAX, ..Default::default() },
            crate::page::Capacity { cols: 200, rows: 200, hyperlink_cells: MAX_HINTED_HYPERLINK_CELLS as u16 + 1, ..Default::default() },
        ];
        for cap in cases {
            let decoded = header_from_capacity(cap).page_capacity().unwrap();
            assert!(decoded.hyperlink_bytes >= cap.hyperlink_bytes);
            assert!((decoded.hyperlink_cells as usize) >= (cap.hyperlink_cells as usize).min(cap.cols as usize * cap.rows as usize));
            assert_eq!(cap.styles, decoded.styles);
            assert_eq!(cap.string_bytes, decoded.string_bytes);
        }
        let zero = header_from_capacity(cases[2]).page_capacity().unwrap();
        assert_eq!(0, zero.hyperlink_cells);
        assert_eq!(0, zero.hyperlink_bytes);
        assert_eq!(cases[3], header_from_capacity(cases[3]).page_capacity().unwrap());
    }

    // Upstream test: decode validates dimensions (page.zig:1566).
    #[test]
    fn decode_validates_dimensions() {
        for (columns, rows) in [(0u16, 24u16), (80, 0)] {
            let header = Header {
                columns, rows,
                style_count: 0,
                hyperlink_count: 0,
                style_capacity: 0,
                hyperlink_capacity_bytes: 0,
                grapheme_capacity_bytes: 0,
                string_capacity_bytes: 0,
            };
            let mut encoded = Vec::new();
            header.encode(&mut encoded);
            let mut reader = Reader::new(&encoded);
            assert_eq!(header, Header::decode(&mut reader).unwrap());
            assert_eq!(Err(CapacityError::InvalidDimensions), header.page_capacity());
        }
    }

    // Upstream test: decode rejects capacity exceeding maximum page size
    // (page.zig:1509).
    #[test]
    fn decode_rejects_capacity_exceeding_maximum_page_size() {
        let cases: [Header; 4] = [
            Header { columns: 80, rows: 24, style_count: 0, hyperlink_count: 0, style_capacity: 0, hyperlink_capacity_bytes: 0, grapheme_capacity_bytes: u32::MAX, string_capacity_bytes: 0 },
            Header { columns: 80, rows: 24, style_count: 0, hyperlink_count: 0, style_capacity: 0, hyperlink_capacity_bytes: 0, grapheme_capacity_bytes: 0, string_capacity_bytes: u32::MAX },
            Header { columns: 23169, rows: 23170, style_count: 0, hyperlink_count: 0, style_capacity: 0, hyperlink_capacity_bytes: u16::MAX, grapheme_capacity_bytes: 0, string_capacity_bytes: 0 },
            Header { columns: u16::MAX, rows: u16::MAX, style_count: 0, hyperlink_count: 0, style_capacity: 0, hyperlink_capacity_bytes: 0, grapheme_capacity_bytes: 0, string_capacity_bytes: 0 },
        ];
        for header in cases {
            let mut encoded = Vec::new();
            header.encode(&mut encoded);
            let mut reader = Reader::new(&encoded);
            assert_eq!(header, Header::decode(&mut reader).unwrap());
            assert_eq!(Err(CapacityError::PageTooLarge), header.page_capacity());
        }
    }
}
