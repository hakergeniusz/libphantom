// SPDX-License-Identifier: MIT
// Upstream: src/font/opentype/head.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Font Header Table. Field names are in camelCase to match names in spec.

use super::sfnt::{self, Fixed};
use crate::font::be::Cursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Head {
    pub majorVersion: u16,
    pub minorVersion: u16,
    pub fontRevision: Fixed,
    pub checksumAdjustment: u32,
    pub magicNumber: u32,
    pub flags: u16,
    pub unitsPerEm: u16,
    pub created: i64,
    pub modified: i64,
    pub xMin: i16,
    pub yMin: i16,
    pub xMax: i16,
    pub yMax: i16,
    pub macStyle: u16,
    pub lowestRecPPEM: u16,
    pub fontDirectionHint: i16,
    pub indexToLocFormat: i16,
    pub glyphDataFormat: i16,
}

impl Head {
    /// Parse the table from raw data.
    pub fn init(data: &[u8]) -> Result<Self, std::io::Error> {
        let mut reader = Cursor::new(data);
        Ok(Self {
            majorVersion: reader.u16()?,
            minorVersion: reader.u16()?,
            fontRevision: Fixed::parse(&mut reader)?,
            checksumAdjustment: reader.u32()?,
            magicNumber: reader.u32()?,
            flags: reader.u16()?,
            unitsPerEm: reader.u16()?,
            created: reader.i64()?,
            modified: reader.i64()?,
            xMin: reader.i16()?,
            yMin: reader.i16()?,
            xMax: reader.i16()?,
            yMax: reader.i16()?,
            macStyle: reader.u16()?,
            lowestRecPPEM: reader.u16()?,
            fontDirectionHint: reader.i16()?,
            indexToLocFormat: reader.i16()?,
            glyphDataFormat: reader.i16()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::embedded;

    // upstream: test "head"
    #[test]
    fn head() {
        let font = embedded::julia_mono;
        let sfnt = sfnt::SFNT::init(font).unwrap();
        let table = sfnt.get_table(b"head").unwrap();
        let head = Head::init(table).unwrap();
        assert_eq!(
            Head {
                majorVersion: 1,
                minorVersion: 0,
                fontRevision: Fixed::from(0.05499267578125),
                checksumAdjustment: 1007668681,
                magicNumber: 1594834165,
                flags: 7,
                unitsPerEm: 2000,
                created: 3797757830,
                modified: 3797760444,
                xMin: -1000,
                yMin: -1058,
                xMax: 3089,
                yMax: 2400,
                macStyle: 0,
                lowestRecPPEM: 7,
                fontDirectionHint: 2,
                indexToLocFormat: 1,
                glyphDataFormat: 0,
            },
            head
        );
    }
}
