// SPDX-License-Identifier: MIT
// Upstream: src/font/opentype/sfnt.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! SFNT table directory. Mirrors `src/font/opentype/sfnt.zig`.

use crate::font::be::Cursor;
use crate::font::embedded;

/// 32-bit signed fixed-point number (16.16). Upstream represents this as a
/// packed struct with `frac` in the low 16 bits and `int` in the high 16 bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Fixed {
    pub frac: u16,
    pub int: i16,
}

impl Fixed {
    pub fn from(v: f64) -> Self {
        let raw = (v * 65536.0).round() as i32;
        Self {
            frac: (raw as u32 & 0xffff) as u16,
            int: (raw >> 16) as i16,
        }
    }

    pub fn to(self, _: f64) -> f64 {
        self.raw() as f64 / 65536.0
    }

    pub fn to_f64(self) -> f64 {
        self.raw() as f64 / 65536.0
    }

    pub fn raw(self) -> i32 {
        ((self.int as i32) << 16) | (self.frac as i32)
    }

    /// Round to the nearest integer, .5 rounds away from 0.
    pub fn round(self) -> i32 {
        if self.frac & 0x8000 != 0 {
            self.int as i32 + 1
        } else {
            self.int as i32
        }
    }

    pub(crate) fn parse(reader: &mut Cursor<'_>) -> Result<Self, std::io::Error> {
        // `readStructEndian(..., .big)` reads the packed struct's storage as a
        // single big-endian 32-bit integer.
        let raw = reader.u32()? as i32;
        Ok(Self {
            frac: (raw as u32 & 0xffff) as u16,
            int: (raw >> 16) as i16,
        })
    }
}

/// 16-bit signed fixed number with the low 14 bits of fraction (2.14).
pub type F2Dot14 = i16;
pub type uint8 = u8;
pub type int8 = i8;
pub type uint16 = u16;
pub type int16 = i16;
pub type uint24 = u32;
pub type uint32 = u32;
pub type int32 = i32;
pub type FWORD = i16;
pub type UFWORD = u16;
pub type LONGDATETIME = i64;
pub type Tag = [u8; 4];
pub type Offset8 = u8;
pub type Offset16 = u16;
pub type Offset24 = u32;
pub type Offset32 = u32;
/// 32-bit signed 26.6 fixed point. Mirrors `FixedPoint(i32, 26, 6)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct F26Dot6 {
    pub frac: u8,
    pub int: i32,
}

impl F26Dot6 {
    pub fn from(v: f64) -> Self {
        let raw = (v * 64.0).round() as i32;
        Self {
            frac: (raw as u32 & 0x3f) as u8,
            int: raw >> 6,
        }
    }
    pub fn to_f64(self) -> f64 {
        (((self.int as i64) << 6) | self.frac as i64) as f64 / 64.0
    }
    /// Round to the nearest integer, .5 rounds away from 0.
    pub fn round(self) -> i32 {
        if self.frac & 0b10_0000 != 0 {
            self.int + 1
        } else {
            self.int
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version16Dot16 {
    pub minor: u16,
    pub major: u16,
}

impl Version16Dot16 {
    pub(crate) fn parse(reader: &mut Cursor<'_>) -> Result<Self, std::io::Error> {
        // packed struct(u32) { minor: u16, major: u16 } read as big-endian u32.
        let raw = reader.u32()?;
        Ok(Self {
            minor: (raw & 0xffff) as u16,
            major: (raw >> 16) as u16,
        })
    }
}

/// Wrapper for parsing a SFNT font and accessing its tables.
#[derive(Debug)]
pub struct SFNT<'a> {
    pub directory: Directory,
    pub data: &'a [u8],
}

#[derive(Debug)]
pub struct Directory {
    pub offset: OffsetSubtable,
    pub records: Vec<TableRecord>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetSubtable {
    pub sfnt_version: u32,
    pub num_tables: u16,
    pub search_range: u16,
    pub entry_selector: u16,
    pub range_shift: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableRecord {
    pub tag: Tag,
    pub checksum: u32,
    pub offset: u32,
    pub length: u32,
}

impl<'a> SFNT<'a> {
    /// Parse a font from raw data. The struct keeps a reference to `data`.
    pub fn init(data: &'a [u8]) -> Result<Self, std::io::Error> {
        let mut reader = Cursor::new(data);
        let offset = OffsetSubtable {
            sfnt_version: reader.u32()?,
            num_tables: reader.u16()?,
            search_range: reader.u16()?,
            entry_selector: reader.u16()?,
            range_shift: reader.u16()?,
        };
        let mut records = Vec::with_capacity(offset.num_tables as usize);
        for _ in 0..offset.num_tables {
            records.push(TableRecord {
                tag: [reader.u8()?, reader.u8()?, reader.u8()?, reader.u8()?],
                checksum: reader.u32()?,
                offset: reader.u32()?,
                length: reader.u32()?,
            });
        }
        Ok(Self {
            directory: Directory { offset, records },
            data,
        })
    }

    pub fn deinit(self) {}

    /// Returns the bytes of the table with the provided tag if present.
    pub fn get_table(&self, tag: &[u8; 4]) -> Option<&'a [u8]> {
        for record in &self.directory.records {
            if tag == &record.tag {
                let start = record.offset as usize;
                let end = start.checked_add(record.length as usize)?;
                return self.data.get(start..end);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream: test FixedPoint
    #[test]
    fn FixedPoint() {
        let p26d6 = F26Dot6::from(26.6);
        assert_eq!(26, p26d6.int);
        assert_eq!(38, p26d6.frac);
        assert_eq!(26.59375, p26d6.to_f64());
        assert_eq!(27, p26d6.round());

        let n26d6 = F26Dot6::from(-26.6);
        assert_eq!(-27, n26d6.int);
        assert_eq!(26, n26d6.frac);
        assert_eq!(-26.59375, n26d6.to_f64());
        assert_eq!(-27, n26d6.round());
    }

    // upstream: test "parse font"
    #[test]
    fn parse_font() {
        let font = embedded::julia_mono;
        let sfnt = SFNT::init(font).unwrap();
        assert_eq!(19, sfnt.directory.offset.num_tables);
        assert_eq!(b"prep", &sfnt.directory.records[18].tag);
    }

    // upstream: test "get table"
    #[test]
    fn get_table() {
        let font = embedded::julia_mono;
        let sfnt = SFNT::init(font).unwrap();
        let svg = sfnt.get_table(b"SVG ").unwrap();
        assert_eq!(430, svg.len());
    }
}
