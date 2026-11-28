// SPDX-License-Identifier: MIT
// Upstream: src/font/opentype/svg.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! SVG glyphs description table. Focused purely on checking whether a glyph ID
//! is present in the SVG table.

use crate::font::be::Cursor;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvgError {
    SVGVersionNotSupported,
    Io(io::ErrorKind),
}

/// SVG glyphs description table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SVG<'a> {
    /// The start and end glyph IDs (inclusive) present in the table.
    pub start_glyph_id: u16,
    pub end_glyph_id: u16,
    /// All records in the table.
    pub records: &'a [[u8; 12]],
}

impl<'a> SVG<'a> {
    pub fn init(data: &'a [u8]) -> Result<Self, SvgError> {
        let mut reader = Cursor::new(data);

        // Version
        if reader.u16().map_err(|e| SvgError::Io(e.kind()))? != 0 {
            return Err(SvgError::SVGVersionNotSupported);
        }

        // Offset
        let offset = reader.u32().map_err(|e| SvgError::Io(e.kind()))? as usize;

        // Seek to the offset to get our document list
        if offset > data.len() {
            return Err(SvgError::Io(io::ErrorKind::UnexpectedEof));
        }
        reader.seek = offset;

        // Get our document records along with the start/end glyph range.
        let len = reader.u16().map_err(|e| SvgError::Io(e.kind()))? as usize;
        if len == 0 || data.len() < reader.seek + 12 {
            return Err(SvgError::Io(io::ErrorKind::UnexpectedEof));
        }
        let records: &'a [[u8; 12]] = bytemuck_records(&data[reader.seek..], len)?;
        let start_range = glyph_range(&records[0])?;
        let end_range = if len == 1 {
            start_range
        } else {
            glyph_range(&records[len - 1])?
        };

        Ok(Self {
            start_glyph_id: start_range.0,
            end_glyph_id: end_range.1,
            records: &records[..len],
        })
    }

    pub fn hasGlyph(&self, glyph_id: u16) -> bool {
        // Fast path: outside the table range
        if glyph_id < self.start_glyph_id || glyph_id > self.end_glyph_id {
            return false;
        }
        // Fast path, matches the start/end glyph IDs
        if glyph_id == self.start_glyph_id || glyph_id == self.end_glyph_id {
            return true;
        }
        // Slow path: binary search our records
        self.records
            .binary_search_by(|record| compare_glyph_id(glyph_id, record))
            .is_ok()
    }
}

/// Reinterpret a byte slice as a slice of 12-byte records without unsafe
/// alignment assumptions (Zig used a direct pointer cast).
fn bytemuck_records<'a>(data: &'a [u8], len: usize) -> Result<&'a [[u8; 12]], SvgError> {
    let need = len.checked_mul(12).ok_or(SvgError::Io(io::ErrorKind::InvalidData))?;
    let bytes = data.get(..need).ok_or(SvgError::Io(io::ErrorKind::UnexpectedEof))?;
    // SAFETY: `[u8; 12]` has alignment 1, so any byte slice is suitably aligned,
    // and every bit pattern is valid for `u8`.
    Ok(unsafe { std::slice::from_raw_parts(bytes.as_ptr() as *const [u8; 12], len) })
}

fn compare_glyph_id(glyph_id: u16, record: &[u8; 12]) -> std::cmp::Ordering {
    let (start, end) = match glyph_range(record) {
        Ok(v) => v,
        Err(_) => return std::cmp::Ordering::Less,
    };
    if glyph_id < start {
        std::cmp::Ordering::Less
    } else if glyph_id > end {
        std::cmp::Ordering::Greater
    } else {
        std::cmp::Ordering::Equal
    }
}

fn glyph_range(record: &[u8]) -> Result<(u16, u16), SvgError> {
    let mut reader = Cursor::new(record);
    Ok((
        reader.u16().map_err(|e| SvgError::Io(e.kind()))?,
        reader.u16().map_err(|e| SvgError::Io(e.kind()))?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::opentype::sfnt;
    use crate::font::embedded;

    // upstream: test "SVG"
    #[test]
    fn SVG() {
        let test_font = embedded::julia_mono;
        let font = sfnt::SFNT::init(test_font).unwrap();
        let table = font.get_table(b"SVG ").unwrap();
        let svg = SVG::init(table).unwrap();
        assert_eq!(11482, svg.start_glyph_id);
        assert_eq!(11482, svg.end_glyph_id);
        assert!(svg.hasGlyph(11482));
    }

    // upstream: test "SVG document list offset past end"
    #[test]
    fn svg_document_list_offset_past_end() {
        let table = [
            0, 0, // Version
            0, 0, 0, 7, // Document list offset, one byte past end
        ];
        assert_eq!(Err(SvgError::Io(io::ErrorKind::UnexpectedEof)), SVG::init(&table));
    }
}
