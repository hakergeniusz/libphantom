// SPDX-License-Identifier: MIT
// Upstream: src/font/opentype/post.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! PostScript Table. This implementation doesn't parse the extra fields in
//! versions 2.0 and 2.5.

use super::sfnt::{self, Fixed, Version16Dot16};
use crate::font::be::Cursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Post {
    pub version: Version16Dot16,
    pub italicAngle: Fixed,
    pub underlinePosition: i16,
    pub underlineThickness: i16,
    pub isFixedPitch: u32,
    pub minMemType42: u32,
    pub maxMemType42: u32,
    pub minMemType1: u32,
    pub maxMemType1: u32,
}

impl Post {
    /// Parse the table from raw data.
    pub fn init(data: &[u8]) -> Result<Self, std::io::Error> {
        let mut reader = Cursor::new(data);
        Ok(Self {
            version: Version16Dot16::parse(&mut reader)?,
            italicAngle: Fixed::parse(&mut reader)?,
            underlinePosition: reader.i16()?,
            underlineThickness: reader.i16()?,
            isFixedPitch: reader.u32()?,
            minMemType42: reader.u32()?,
            maxMemType42: reader.u32()?,
            minMemType1: reader.u32()?,
            maxMemType1: reader.u32()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::embedded;

    // upstream: test "post"
    #[test]
    fn post() {
        let font = embedded::julia_mono;
        let sfnt = sfnt::SFNT::init(font).unwrap();
        let table = sfnt.get_table(b"post").unwrap();
        let post = Post::init(table).unwrap();
        assert_eq!(
            Post {
                version: Version16Dot16 {
                    minor: 0,
                    major: 2,
                },
                italicAngle: Fixed::from(0.0),
                underlinePosition: -200,
                underlineThickness: 100,
                isFixedPitch: 1,
                minMemType42: 0,
                maxMemType42: 0,
                minMemType1: 0,
                maxMemType1: 0,
            },
            post
        );
    }
}
