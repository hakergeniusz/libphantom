// SPDX-License-Identifier: MIT
// Upstream: src/font/opentype/os2.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OS/2 and Windows Metrics Table. Field names are in camelCase to match spec.

use super::sfnt;
use crate::font::be::Cursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FSSelection {
    pub italic: bool,
    pub underscore: bool,
    pub negative: bool,
    pub outlined: bool,
    pub strikeout: bool,
    pub bold: bool,
    pub regular: bool,
    pub use_typo_metrics: bool,
    pub wws: bool,
    pub oblique: bool,
    pub _reserved: u8,
}

impl Default for FSSelection {
    fn default() -> Self {
        Self {
            italic: false,
            underscore: false,
            negative: false,
            outlined: false,
            strikeout: false,
            bold: false,
            regular: false,
            use_typo_metrics: false,
            wws: false,
            oblique: false,
            _reserved: 0,
        }
    }
}

impl FSSelection {
    fn parse(raw: u16) -> Self {
        Self {
            italic: raw & (1 << 0) != 0,
            underscore: raw & (1 << 1) != 0,
            negative: raw & (1 << 2) != 0,
            outlined: raw & (1 << 3) != 0,
            strikeout: raw & (1 << 4) != 0,
            bold: raw & (1 << 5) != 0,
            regular: raw & (1 << 6) != 0,
            use_typo_metrics: raw & (1 << 7) != 0,
            wws: raw & (1 << 8) != 0,
            oblique: raw & (1 << 9) != 0,
            _reserved: ((raw >> 10) & 0x3f) as u8,
        }
    }
}

/// Generic OS/2 table with optional fields for those that don't exist in all
/// versions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OS2 {
    pub version: u16,
    pub xAvgCharWidth: i16,
    pub usWeightClass: u16,
    pub usWidthClass: u16,
    pub fsType: u16,
    pub ySubscriptXSize: i16,
    pub ySubscriptYSize: i16,
    pub ySubscriptXOffset: i16,
    pub ySubscriptYOffset: i16,
    pub ySuperscriptXSize: i16,
    pub ySuperscriptYSize: i16,
    pub ySuperscriptXOffset: i16,
    pub ySuperscriptYOffset: i16,
    pub yStrikeoutSize: i16,
    pub yStrikeoutPosition: i16,
    pub sFamilyClass: i16,
    pub panose: [u8; 10],
    pub ulUnicodeRange1: u32,
    pub ulUnicodeRange2: u32,
    pub ulUnicodeRange3: u32,
    pub ulUnicodeRange4: u32,
    pub achVendID: [u8; 4],
    pub fsSelection: FSSelection,
    pub usFirstCharIndex: u16,
    pub usLastCharIndex: u16,
    pub sTypoAscender: i16,
    pub sTypoDescender: i16,
    pub sTypoLineGap: i16,
    pub usWinAscent: u16,
    pub usWinDescent: u16,
    pub ulCodePageRange1: Option<u32>,
    pub ulCodePageRange2: Option<u32>,
    pub sxHeight: Option<i16>,
    pub sCapHeight: Option<i16>,
    pub usDefaultChar: Option<u16>,
    pub usBreakChar: Option<u16>,
    pub usMaxContext: Option<u16>,
    pub usLowerOpticalPointSize: Option<u16>,
    pub usUpperOpticalPointSize: Option<u16>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum OS2Error {
    OS2VersionNotSupported,
    Io(std::io::ErrorKind),
}

impl OS2 {
    /// Parse the table from raw data.
    pub fn init(data: &[u8]) -> Result<Self, OS2Error> {
        let mut reader = Cursor::new(data);
        let version = reader.u16().map_err(|e| OS2Error::Io(e.kind()))?;
        // Return to the start, because the version is part of the struct.
        reader.seek = 0;
        if version > 5 {
            return Err(OS2Error::OS2VersionNotSupported);
        }
        let mut table = Self {
            version: reader.u16().map_err(|e| OS2Error::Io(e.kind()))?,
            xAvgCharWidth: reader.i16().map_err(|e| OS2Error::Io(e.kind()))?,
            usWeightClass: reader.u16().map_err(|e| OS2Error::Io(e.kind()))?,
            usWidthClass: reader.u16().map_err(|e| OS2Error::Io(e.kind()))?,
            fsType: reader.u16().map_err(|e| OS2Error::Io(e.kind()))?,
            ySubscriptXSize: reader.i16().map_err(|e| OS2Error::Io(e.kind()))?,
            ySubscriptYSize: reader.i16().map_err(|e| OS2Error::Io(e.kind()))?,
            ySubscriptXOffset: reader.i16().map_err(|e| OS2Error::Io(e.kind()))?,
            ySubscriptYOffset: reader.i16().map_err(|e| OS2Error::Io(e.kind()))?,
            ySuperscriptXSize: reader.i16().map_err(|e| OS2Error::Io(e.kind()))?,
            ySuperscriptYSize: reader.i16().map_err(|e| OS2Error::Io(e.kind()))?,
            ySuperscriptXOffset: reader.i16().map_err(|e| OS2Error::Io(e.kind()))?,
            ySuperscriptYOffset: reader.i16().map_err(|e| OS2Error::Io(e.kind()))?,
            yStrikeoutSize: reader.i16().map_err(|e| OS2Error::Io(e.kind()))?,
            yStrikeoutPosition: reader.i16().map_err(|e| OS2Error::Io(e.kind()))?,
            sFamilyClass: reader.i16().map_err(|e| OS2Error::Io(e.kind()))?,
            panose: [0; 10],
            ulUnicodeRange1: 0,
            ulUnicodeRange2: 0,
            ulUnicodeRange3: 0,
            ulUnicodeRange4: 0,
            achVendID: [0; 4],
            fsSelection: FSSelection::default(),
            usFirstCharIndex: 0,
            usLastCharIndex: 0,
            sTypoAscender: 0,
            sTypoDescender: 0,
            sTypoLineGap: 0,
            usWinAscent: 0,
            usWinDescent: 0,
            ulCodePageRange1: None,
            ulCodePageRange2: None,
            sxHeight: None,
            sCapHeight: None,
            usDefaultChar: None,
            usBreakChar: None,
            usMaxContext: None,
            usLowerOpticalPointSize: None,
            usUpperOpticalPointSize: None,
        };
        for i in 0..10 {
            table.panose[i] = reader.u8().map_err(|e| OS2Error::Io(e.kind()))?;
        }
        table.ulUnicodeRange1 = reader.u32().map_err(|e| OS2Error::Io(e.kind()))?;
        table.ulUnicodeRange2 = reader.u32().map_err(|e| OS2Error::Io(e.kind()))?;
        table.ulUnicodeRange3 = reader.u32().map_err(|e| OS2Error::Io(e.kind()))?;
        table.ulUnicodeRange4 = reader.u32().map_err(|e| OS2Error::Io(e.kind()))?;
        for i in 0..4 {
            table.achVendID[i] = reader.u8().map_err(|e| OS2Error::Io(e.kind()))?;
        }
        table.fsSelection = FSSelection::parse(reader.u16().map_err(|e| OS2Error::Io(e.kind()))?);
        table.usFirstCharIndex = reader.u16().map_err(|e| OS2Error::Io(e.kind()))?;
        table.usLastCharIndex = reader.u16().map_err(|e| OS2Error::Io(e.kind()))?;
        table.sTypoAscender = reader.i16().map_err(|e| OS2Error::Io(e.kind()))?;
        table.sTypoDescender = reader.i16().map_err(|e| OS2Error::Io(e.kind()))?;
        table.sTypoLineGap = reader.i16().map_err(|e| OS2Error::Io(e.kind()))?;
        table.usWinAscent = reader.u16().map_err(|e| OS2Error::Io(e.kind()))?;
        table.usWinDescent = reader.u16().map_err(|e| OS2Error::Io(e.kind()))?;
        if version >= 1 {
            table.ulCodePageRange1 = Some(reader.u32().map_err(|e| OS2Error::Io(e.kind()))?);
            table.ulCodePageRange2 = Some(reader.u32().map_err(|e| OS2Error::Io(e.kind()))?);
        }
        if version >= 2 {
            table.sxHeight = Some(reader.i16().map_err(|e| OS2Error::Io(e.kind()))?);
            table.sCapHeight = Some(reader.i16().map_err(|e| OS2Error::Io(e.kind()))?);
            table.usDefaultChar = Some(reader.u16().map_err(|e| OS2Error::Io(e.kind()))?);
            table.usBreakChar = Some(reader.u16().map_err(|e| OS2Error::Io(e.kind()))?);
            table.usMaxContext = Some(reader.u16().map_err(|e| OS2Error::Io(e.kind()))?);
        }
        if version == 5 {
            table.usLowerOpticalPointSize = Some(reader.u16().map_err(|e| OS2Error::Io(e.kind()))?);
            table.usUpperOpticalPointSize = Some(reader.u16().map_err(|e| OS2Error::Io(e.kind()))?);
        }
        Ok(table)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::embedded;

    // upstream: test "OS/2"
    #[test]
    fn OS2() {
        let font = embedded::julia_mono;
        let sfnt = sfnt::SFNT::init(font).unwrap();
        let table = sfnt.get_table(b"OS/2").unwrap();
        let os2 = OS2::init(table).unwrap();
        let mut fs_selection = FSSelection::default();
        fs_selection.regular = true;
        fs_selection.use_typo_metrics = true;
        assert_eq!(
            OS2 {
                version: 4,
                xAvgCharWidth: 1200,
                usWeightClass: 400,
                usWidthClass: 5,
                fsType: 0,
                ySubscriptXSize: 1300,
                ySubscriptYSize: 1200,
                ySubscriptXOffset: 0,
                ySubscriptYOffset: 150,
                ySuperscriptXSize: 1300,
                ySuperscriptYSize: 1200,
                ySuperscriptXOffset: 0,
                ySuperscriptYOffset: 700,
                yStrikeoutSize: 100,
                yStrikeoutPosition: 550,
                sFamilyClass: 0,
                panose: [2, 11, 6, 9, 6, 3, 0, 2, 0, 4],
                ulUnicodeRange1: 3843162111,
                ulUnicodeRange2: 3603300351,
                ulUnicodeRange3: 117760229,
                ulUnicodeRange4: 96510060,
                achVendID: *b"corm",
                fsSelection: fs_selection,
                usFirstCharIndex: 13,
                usLastCharIndex: 65535,
                sTypoAscender: 1900,
                sTypoDescender: -450,
                sTypoLineGap: 0,
                usWinAscent: 2400,
                usWinDescent: 450,
                ulCodePageRange1: Some(1613234687),
                ulCodePageRange2: Some(0),
                sxHeight: Some(1100),
                sCapHeight: Some(1450),
                usDefaultChar: Some(0),
                usBreakChar: Some(32),
                usMaxContext: Some(126),
                usLowerOpticalPointSize: None,
                usUpperOpticalPointSize: None,
            },
            os2
        );
    }
}
