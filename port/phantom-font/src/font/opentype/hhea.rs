// SPDX-License-Identifier: MIT
// Upstream: src/font/opentype/hhea.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Horizontal Header Table. Field names are in camelCase to match names in spec.

use super::sfnt;
use crate::font::be::Cursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hhea {
    pub majorVersion: u16,
    pub minorVersion: u16,
    pub ascender: i16,
    pub descender: i16,
    pub lineGap: i16,
    pub advanceWidthMax: u16,
    pub minLeftSideBearing: i16,
    pub minRightSideBearing: i16,
    pub xMaxExtent: i16,
    pub caretSlopeRise: i16,
    pub caretSlopeRun: i16,
    pub caretOffset: i16,
    pub _reserved0: i16,
    pub _reserved1: i16,
    pub _reserved2: i16,
    pub _reserved3: i16,
    pub metricDataFormat: i16,
    pub numberOfHMetrics: u16,
}

impl Hhea {
    /// Parse the table from raw data.
    pub fn init(data: &[u8]) -> Result<Self, std::io::Error> {
        let mut reader = Cursor::new(data);
        Ok(Self {
            majorVersion: reader.u16()?,
            minorVersion: reader.u16()?,
            ascender: reader.i16()?,
            descender: reader.i16()?,
            lineGap: reader.i16()?,
            advanceWidthMax: reader.u16()?,
            minLeftSideBearing: reader.i16()?,
            minRightSideBearing: reader.i16()?,
            xMaxExtent: reader.i16()?,
            caretSlopeRise: reader.i16()?,
            caretSlopeRun: reader.i16()?,
            caretOffset: reader.i16()?,
            _reserved0: reader.i16()?,
            _reserved1: reader.i16()?,
            _reserved2: reader.i16()?,
            _reserved3: reader.i16()?,
            metricDataFormat: reader.i16()?,
            numberOfHMetrics: reader.u16()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::embedded;

    // upstream: test "hhea"
    #[test]
    fn hhea() {
        let font = embedded::julia_mono;
        let sfnt = sfnt::SFNT::init(font).unwrap();
        let table = sfnt.get_table(b"hhea").unwrap();
        let hhea = Hhea::init(table).unwrap();
        assert_eq!(
            Hhea {
                majorVersion: 1,
                minorVersion: 0,
                ascender: 1900,
                descender: -450,
                lineGap: 0,
                advanceWidthMax: 1200,
                minLeftSideBearing: -1000,
                minRightSideBearing: -1889,
                xMaxExtent: 3089,
                caretSlopeRise: 1,
                caretSlopeRun: 0,
                caretOffset: 0,
                _reserved0: 0,
                _reserved1: 0,
                _reserved2: 0,
                _reserved3: 0,
                metricDataFormat: 0,
                numberOfHMetrics: 2,
            },
            hhea
        );
    }
}
