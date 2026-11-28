// SPDX-License-Identifier: MIT
// Upstream: src/font/opentype/glyf.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Glyph Data Table. Stores a reference to the underlying data and functions
//! for getting and interpreting specific parts.

use super::sfnt::{self, SFNT};
use crate::font::be::Cursor;
use crate::font::embedded;

#[derive(Debug, PartialEq, Eq)]
pub enum GlyfError {
    Io(std::io::ErrorKind),
    InstructionsNotSupported,
    CompositeNotSupported,
    EndPointsOutOfOrder,
    TooManyPoints,
    CoordinateOverflow,
}

impl From<std::io::Error> for GlyfError {
    fn from(e: std::io::Error) -> Self {
        GlyfError::Io(e.kind())
    }
}

/// Glyph Data Table.
#[derive(Debug, Clone, Copy)]
pub struct Glyf<'a> {
    pub data: &'a [u8],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outline {
    pub contours: Vec<u16>,
    pub points: Vec<Point>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
    pub on_curve: bool,
}

impl Outline {
    /// Return the point slice for the contour at `index`.
    pub fn contour(&self, index: usize) -> &[Point] {
        let start = if index == 0 {
            0
        } else {
            self.contours[index - 1] as usize + 1
        };
        let end = self.contours[index] as usize + 1;
        &self.points[start..end]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Entry<'a> {
    pub header: Header,
    pub data: &'a [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub numberOfContours: i16,
    pub xMin: i16,
    pub yMin: i16,
    pub xMax: i16,
    pub yMax: i16,
}

impl Header {
    fn parse(data: &[u8]) -> Result<Self, std::io::Error> {
        let mut reader = Cursor::new(data);
        Ok(Self {
            numberOfContours: reader.i16()?,
            xMin: reader.i16()?,
            yMin: reader.i16()?,
            xMax: reader.i16()?,
            yMax: reader.i16()?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimpleFlags(u8);

impl SimpleFlags {
    pub fn from_byte(b: u8) -> Self {
        Self(b)
    }

    pub fn on_curve(self) -> bool {
        self.0 & 0x01 != 0
    }
    pub fn x_short(self) -> bool {
        self.0 & 0x02 != 0
    }
    pub fn y_short(self) -> bool {
        self.0 & 0x04 != 0
    }
    pub fn repeat(self) -> bool {
        self.0 & 0x08 != 0
    }
    pub fn x_repeat_or_sign(self) -> bool {
        self.0 & 0x10 != 0
    }
    pub fn y_repeat_or_sign(self) -> bool {
        self.0 & 0x20 != 0
    }
    pub fn overlap(self) -> bool {
        self.0 & 0x40 != 0
    }
    pub fn reserved(self) -> bool {
        self.0 & 0x80 != 0
    }
    pub fn xBytes(self) -> usize {
        if self.x_short() {
            1
        } else if self.x_repeat_or_sign() {
            0
        } else {
            2
        }
    }
    pub fn yBytes(self) -> usize {
        if self.y_short() {
            1
        } else if self.y_repeat_or_sign() {
            0
        } else {
            2
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryType {
    Simple,
    Composite,
}

impl<'a> Entry<'a> {
    /// Initialize an entry from the provided data. This does not copy the data.
    pub fn init(data: &'a [u8]) -> Result<Self, std::io::Error> {
        let header = Header::parse(data)?;
        Ok(Self {
            header,
            data: &data[10..],
        })
    }

    pub fn entryType(self) -> EntryType {
        if self.header.numberOfContours >= 0 {
            EntryType::Simple
        } else {
            EntryType::Composite
        }
    }

    /// Determines the size (in bytes) of this entry, including its header.
    pub fn size(self) -> Result<usize, GlyfError> {
        let mut reader = Cursor::new(self.data);
        match self.entryType() {
            EntryType::Simple => {
                let num_contours = self.header.numberOfContours as usize;
                if num_contours == 0 && self.data.len() < 2 {
                    return Ok(10);
                }
                let mut max_point_index: isize = -1;
                for _ in 0..num_contours {
                    let index = reader.u16()? as isize;
                    if index <= max_point_index {
                        return Err(GlyfError::EndPointsOutOfOrder);
                    }
                    max_point_index = index;
                }
                let instructions_length = reader.u16()?;
                if instructions_length > 0 {
                    return Err(GlyfError::InstructionsNotSupported);
                }
                let mut i: usize = 0;
                let mut x_coords_len = 0usize;
                let mut y_coords_len = 0usize;
                while (i as isize) <= max_point_index {
                    let flag = SimpleFlags::from_byte(reader.u8()?);
                    x_coords_len += flag.xBytes();
                    y_coords_len += flag.yBytes();
                    if flag.repeat() {
                        let repeat_count = reader.u8()? as usize;
                        i += repeat_count;
                        x_coords_len += repeat_count * flag.xBytes();
                        y_coords_len += repeat_count * flag.yBytes();
                        if (i as isize) > max_point_index {
                            return Err(GlyfError::TooManyPoints);
                        }
                    }
                    i += 1;
                }
                // readSkipBytes validates that the coordinate arrays fit.
                reader.seek = reader
                    .seek
                    .checked_add(x_coords_len)
                    .and_then(|v| v.checked_add(y_coords_len))
                    .ok_or(GlyfError::Io(std::io::ErrorKind::InvalidData))?;
                if reader.seek > self.data.len() {
                    return Err(GlyfError::Io(std::io::ErrorKind::UnexpectedEof));
                }
            }
            EntryType::Composite => return Err(GlyfError::CompositeNotSupported),
        }
        Ok(10 + reader.seek)
    }

    /// Decode this simple glyph entry into an owned outline.
    pub fn decode(&self) -> Result<Outline, GlyfError> {
        if self.entryType() == EntryType::Composite {
            return Err(GlyfError::CompositeNotSupported);
        }
        let mut reader = Cursor::new(self.data);
        let num_contours = self.header.numberOfContours as usize;
        if num_contours == 0 && self.data.len() < 2 {
            return Ok(Outline {
                points: vec![],
                contours: vec![],
            });
        }
        let mut contours = Vec::with_capacity(num_contours);
        if num_contours == 0 {
            let instructions_length = reader.u16()?;
            if instructions_length > 0 {
                return Err(GlyfError::InstructionsNotSupported);
            }
            return Ok(Outline {
                points: vec![],
                contours,
            });
        }
        let mut prev_end_point: isize = -1;
        for _ in 0..num_contours {
            let index = reader.u16()? as isize;
            if index <= prev_end_point {
                return Err(GlyfError::EndPointsOutOfOrder);
            }
            prev_end_point = index;
            contours.push(index as u16);
        }
        let point_count = contours[contours.len() - 1] as usize + 1;
        let instructions_length = reader.u16()?;
        if instructions_length > 0 {
            return Err(GlyfError::InstructionsNotSupported);
        }
        let mut flags: Vec<SimpleFlags> = Vec::with_capacity(point_count);
        while flags.len() < point_count {
            let flag = SimpleFlags::from_byte(reader.u8()?);
            flags.push(flag);
            if flag.repeat() {
                let repeat_count = reader.u8()? as usize;
                if flags.len() + repeat_count > point_count {
                    return Err(GlyfError::TooManyPoints);
                }
                for _ in 0..repeat_count {
                    flags.push(flag);
                }
            }
        }
        let mut points = Vec::with_capacity(point_count);
        for _ in 0..point_count {
            points.push(Point {
                x: 0,
                y: 0,
                on_curve: false,
            });
        }
        let mut x: i32 = 0;
        for (flag, point) in flags.iter().zip(points.iter_mut()) {
            let dx: i32 = if flag.x_short() {
                if flag.x_repeat_or_sign() {
                    reader.u8()? as i32
                } else {
                    -(reader.u8()? as i32)
                }
            } else if !flag.x_repeat_or_sign() {
                reader.i16()? as i32
            } else {
                0
            };
            x = x.checked_add(dx).ok_or(GlyfError::CoordinateOverflow)?;
            point.x = x;
        }
        let mut y: i32 = 0;
        for (flag, point) in flags.iter().zip(points.iter_mut()) {
            let dy: i32 = if flag.y_short() {
                if flag.y_repeat_or_sign() {
                    reader.u8()? as i32
                } else {
                    -(reader.u8()? as i32)
                }
            } else if !flag.y_repeat_or_sign() {
                reader.i16()? as i32
            } else {
                0
            };
            y = y.checked_add(dy).ok_or(GlyfError::CoordinateOverflow)?;
            point.y = y;
            point.on_curve = flag.on_curve();
        }
        Ok(Outline { points, contours })
    }
}

impl<'a> Glyf<'a> {
    pub fn init(data: &'a [u8]) -> Self {
        Self { data }
    }

    /// Retrieve the entry at the provided offset.
    pub fn entry(&self, index: usize) -> Result<Entry<'a>, std::io::Error> {
        Entry::init(self.data.get(index..).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "glyf offset out of bounds")
        })?)
    }
}

/// TESTING ONLY: retrieves the glyf at the provided index from the provided font.
fn get_glyph<'s, 'd>(font: &'s SFNT<'d>, index: usize) -> Result<(usize, Entry<'d>), std::io::Error> {
    let glyf = Glyf::init(font.get_table(b"glyf").unwrap());
    let head = super::head::Head::init(font.get_table(b"head").unwrap())?;
    let loca = font.get_table(b"loca").unwrap();
    let read_offset = |i: usize| -> Result<usize, std::io::Error> {
        if head.indexToLocFormat == 0 {
            let b = loca
                .get(i * 2..i * 2 + 2)
                .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "loca"))?;
            Ok(u16::from_be_bytes([b[0], b[1]]) as usize * 2)
        } else {
            let b = loca
                .get(i * 4..i * 4 + 4)
                .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "loca"))?;
            Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize)
        }
    };
    let start_offset = read_offset(index)?;
    let end_offset = read_offset(index + 1)?;
    Ok((end_offset - start_offset, glyf.entry(start_offset)?))
}

fn test_append_int(buf: &mut Vec<u8>, value: impl ToBeBytes) {
    buf.extend_from_slice(&value.to_be_bytes());
}

trait ToBeBytes {
    fn to_be_bytes(&self) -> Vec<u8>;
}

impl ToBeBytes for i16 {
    fn to_be_bytes(&self) -> Vec<u8> {
        let v: i16 = *self;
        v.to_be_bytes().to_vec()
    }
}
impl ToBeBytes for u16 {
    fn to_be_bytes(&self) -> Vec<u8> {
        let v: u16 = *self;
        v.to_be_bytes().to_vec()
    }
}

fn test_append_header(
    buf: &mut Vec<u8>,
    number_of_contours: i16,
    x_min: i16,
    y_min: i16,
    x_max: i16,
    y_max: i16,
) {
    test_append_int(buf, number_of_contours);
    test_append_int(buf, x_min);
    test_append_int(buf, y_min);
    test_append_int(buf, x_max);
    test_append_int(buf, y_max);
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream: test "glyf"
    #[test]
    fn glyf() {
        let font = SFNT::init(embedded::cozette).unwrap();
        let (len_nul, glyph_nul) = get_glyph(&font, 1).unwrap();
        assert_eq!(EntryType::Simple, glyph_nul.entryType());
        assert!(len_nul >= glyph_nul.size().unwrap());
        let (len_a, glyph_a) = get_glyph(&font, 66).unwrap();
        assert_eq!(EntryType::Simple, glyph_a.entryType());
        assert!(len_a >= glyph_a.size().unwrap());
        let outline_a = glyph_a.decode().unwrap();
        assert_eq!(glyph_a.header.numberOfContours as usize, outline_a.contours.len());
        assert!(!outline_a.points.is_empty());
        let (len_itilde, glyph_itilde) = get_glyph(&font, 265).unwrap();
        assert_eq!(EntryType::Simple, glyph_itilde.entryType());
        assert!(len_itilde >= glyph_itilde.size().unwrap());
    }

    // upstream: test "glyf: decode triangle"
    #[test]
    fn glyf_decode_triangle() {
        let mut buf = Vec::new();
        test_append_header(&mut buf, 1, 100, 100, 900, 900);
        test_append_int(&mut buf, 2u16);
        test_append_int(&mut buf, 0u16);
        buf.push(0x01);
        buf.push(0x01);
        buf.push(0x01);
        for v in [500i16, -400, 800, 900, -800, 0] {
            test_append_int(&mut buf, v);
        }
        let glyph = Entry::init(&buf).unwrap();
        let outline = glyph.decode().unwrap();
        assert_eq!(100, glyph.header.xMin);
        assert_eq!(900, glyph.header.xMax);
        assert_eq!(1, outline.contours.len());
        assert_eq!(3, outline.points.len());
        let contour = outline.contour(0);
        assert_eq!(3, contour.len());
        assert_eq!(Point { x: 500, y: 900, on_curve: true }, contour[0]);
        assert_eq!(Point { x: 100, y: 100, on_curve: true }, contour[1]);
        assert_eq!(Point { x: 900, y: 100, on_curve: true }, contour[2]);
    }

    // upstream: test "glyf: decode multiple contours"
    #[test]
    fn glyf_decode_multiple_contours() {
        let mut buf = Vec::new();
        test_append_header(&mut buf, 2, 0, 0, 30, 10);
        test_append_int(&mut buf, 1u16);
        test_append_int(&mut buf, 3u16);
        test_append_int(&mut buf, 0u16);
        for _ in 0..4 {
            buf.push(0x01);
        }
        for dx in [0i16, 10, 10, 10] {
            test_append_int(&mut buf, dx);
        }
        for dy in [0i16, 0, 10, 0] {
            test_append_int(&mut buf, dy);
        }
        let glyph = Entry::init(&buf).unwrap();
        let outline = glyph.decode().unwrap();
        assert_eq!(2, outline.contours.len());
        assert_eq!(4, outline.points.len());
        assert_eq!(1, outline.contours[0]);
        assert_eq!(3, outline.contours[1]);
        assert_eq!(2, outline.contour(0).len());
        assert_eq!(2, outline.contour(1).len());
        assert_eq!(
            &outline.points[0] as *const Point,
            &outline.contour(0)[0] as *const Point
        );
        assert_eq!(
            &outline.points[2] as *const Point,
            &outline.contour(1)[0] as *const Point
        );
    }

    // upstream: test "glyf: decode repeat and short vector flags"
    #[test]
    fn glyf_decode_repeat_and_short_vector_flags() {
        let mut buf = Vec::new();
        test_append_header(&mut buf, 1, 0, -16, 16, 0);
        test_append_int(&mut buf, 3u16);
        test_append_int(&mut buf, 0u16);
        buf.push(0x01 | 0x02 | 0x04 | 0x08 | 0x10);
        buf.push(3);
        for dx in [1u8, 2, 4, 8] {
            buf.push(dx);
        }
        for dy in [1u8, 2, 4, 8] {
            buf.push(dy);
        }
        let glyph = Entry::init(&buf).unwrap();
        let outline = glyph.decode().unwrap();
        assert_eq!(4, outline.points.len());
        assert_eq!(Point { x: 1, y: -1, on_curve: true }, outline.points[0]);
        assert_eq!(Point { x: 3, y: -3, on_curve: true }, outline.points[1]);
        assert_eq!(Point { x: 7, y: -7, on_curve: true }, outline.points[2]);
        assert_eq!(Point { x: 15, y: -15, on_curve: true }, outline.points[3]);
    }

    // upstream: test "glyf: decode off curve and same coordinate flags"
    #[test]
    fn glyf_decode_off_curve_and_same_coordinate_flags() {
        let mut buf = Vec::new();
        test_append_header(&mut buf, 1, 0, 0, 7, 9);
        test_append_int(&mut buf, 1u16);
        test_append_int(&mut buf, 0u16);
        buf.push(0x10 | 0x20);
        buf.push(0x01 | 0x02 | 0x04 | 0x10 | 0x20);
        buf.push(7);
        buf.push(9);
        let glyph = Entry::init(&buf).unwrap();
        let outline = glyph.decode().unwrap();
        assert_eq!(Point { x: 0, y: 0, on_curve: false }, outline.points[0]);
        assert_eq!(Point { x: 7, y: 9, on_curve: true }, outline.points[1]);
    }

    // upstream: test "glyf: decode one-point contour"
    #[test]
    fn glyf_decode_one_point_contour() {
        let mut buf = Vec::new();
        test_append_header(&mut buf, 1, 0, 0, 0, 0);
        test_append_int(&mut buf, 0u16);
        test_append_int(&mut buf, 0u16);
        buf.push(0x01 | 0x10 | 0x20);
        let glyph = Entry::init(&buf).unwrap();
        let outline = glyph.decode().unwrap();
        assert_eq!(1, outline.points.len());
        assert_eq!(1, outline.contours.len());
        assert_eq!(0, outline.contours[0]);
        assert_eq!(Point { x: 0, y: 0, on_curve: true }, outline.contour(0)[0]);
    }

    // upstream: test "glyf: decode contour ending at max point index"
    #[test]
    fn glyf_decode_contour_ending_at_max_point_index() {
        let mut buf = Vec::new();
        test_append_header(&mut buf, 1, 0, 0, 0, 0);
        test_append_int(&mut buf, u16::MAX);
        test_append_int(&mut buf, 0u16);
        let flag = 0x01 | 0x10 | 0x20;
        let mut remaining: usize = u16::MAX as usize + 1;
        while remaining > 0 {
            let run = remaining.min(256);
            if run == 1 {
                buf.push(flag);
            } else {
                buf.push(flag | 0x08);
                buf.push((run - 1) as u8);
            }
            remaining -= run;
        }
        let glyph = Entry::init(&buf).unwrap();
        let outline = glyph.decode().unwrap();
        assert_eq!(65536, outline.points.len());
        assert_eq!(65536, outline.contour(0).len());
    }

    // upstream: test "glyf: reject glyphs with instructions and composite glyphs"
    #[test]
    fn glyf_reject_glyphs_with_instructions_and_composite_glyphs() {
        let font = SFNT::init(embedded::jetbrains_mono).unwrap();
        let (len_notdef, glyph_notdef) = get_glyph(&font, 0).unwrap();
        assert_eq!(100, len_notdef);
        assert_eq!(EntryType::Simple, glyph_notdef.entryType());
        assert_eq!(Err(GlyfError::InstructionsNotSupported), glyph_notdef.size());
        assert_eq!(Err(GlyfError::InstructionsNotSupported), glyph_notdef.decode());
        let (len_aacute, glyph_aacute) = get_glyph(&font, 2).unwrap();
        assert_eq!(24, len_aacute);
        assert_eq!(EntryType::Composite, glyph_aacute.entryType());
        assert_eq!(Err(GlyfError::CompositeNotSupported), glyph_aacute.size());
        assert_eq!(Err(GlyfError::CompositeNotSupported), glyph_aacute.decode());
    }

    // upstream: test "glyf: reject truncated"
    #[test]
    fn glyf_reject_truncated() {
        let font = SFNT::init(embedded::cozette).unwrap();
        let (_, mut glyph_nul) = get_glyph(&font, 1).unwrap();
        assert_eq!(EntryType::Simple, glyph_nul.entryType());
        glyph_nul.data = &glyph_nul.data[0..227 - 10];
        assert_eq!(Err(GlyfError::Io(std::io::ErrorKind::UnexpectedEof)), glyph_nul.size());
        assert_eq!(Err(GlyfError::Io(std::io::ErrorKind::UnexpectedEof)), glyph_nul.decode());
    }

    // upstream: test "glyf: reject endpoints out of order"
    #[test]
    fn glyf_reject_endpoints_out_of_order() {
        let mut font_data = embedded::cozette.to_vec();
        // Mutate through a fresh SFNT borrowing the owned copy.
        let mut patched: Vec<u8> = Vec::new();
        {
            let font = SFNT::init(&font_data).unwrap();
            let (_, glyph_nul) = get_glyph(&font, 1).unwrap();
            let offset = glyph_nul.data.as_ptr() as usize - font_data.as_ptr() as usize;
            patched = font_data.clone();
            // The third endpoint (index 3 in the u16 endpoint array) is set to 0.
            let ep = offset + 3 * 2;
            patched[ep] = 0;
            patched[ep + 1] = 0;
        }
        font_data = patched;
        let font = SFNT::init(&font_data).unwrap();
        let (_, glyph_nul) = get_glyph(&font, 1).unwrap();
        assert_eq!(EntryType::Simple, glyph_nul.entryType());
        assert_eq!(Err(GlyfError::EndPointsOutOfOrder), glyph_nul.size());
        assert_eq!(Err(GlyfError::EndPointsOutOfOrder), glyph_nul.decode());
    }

    // upstream: test "glyf: reject too many points"
    #[test]
    fn glyf_reject_too_many_points() {
        let font_data = embedded::cozette.to_vec();
        let mut patched = font_data.clone();
        {
            let font = SFNT::init(&font_data).unwrap();
            let (_, glyph_nul) = get_glyph(&font, 1).unwrap();
            let offset = glyph_nul.data.as_ptr() as usize - font_data.as_ptr() as usize;
            patched[offset + 107] |= 0x08;
            patched[offset + 108] = 0xFF;
        }
        let font = SFNT::init(&patched).unwrap();
        let (_, glyph_nul) = get_glyph(&font, 1).unwrap();
        assert_eq!(EntryType::Simple, glyph_nul.entryType());
        assert_eq!(Err(GlyfError::TooManyPoints), glyph_nul.size());
        assert_eq!(Err(GlyfError::TooManyPoints), glyph_nul.decode());
    }

    // upstream: test "glyf: zero-contour glyph can be header-only"
    #[test]
    fn glyf_zero_contour_glyph_can_be_header_only() {
        let header = Header {
            numberOfContours: 0,
            xMin: 0,
            yMin: 0,
            xMax: 0,
            yMax: 0,
        };
        let mut data = Vec::new();
        data.extend_from_slice(&header.numberOfContours.to_be_bytes());
        data.extend_from_slice(&header.xMin.to_be_bytes());
        data.extend_from_slice(&header.yMin.to_be_bytes());
        data.extend_from_slice(&header.xMax.to_be_bytes());
        data.extend_from_slice(&header.yMax.to_be_bytes());
        let glyph = Entry::init(&data).unwrap();
        assert_eq!(10, glyph.size().unwrap());
        let outline = glyph.decode().unwrap();
        assert_eq!(0, outline.points.len());
        assert_eq!(0, outline.contours.len());
    }

    // upstream: test "glyf: zero-contour glyph can include instruction length"
    #[test]
    fn glyf_zero_contour_glyph_can_include_instruction_length() {
        let mut buf = Vec::new();
        test_append_header(&mut buf, 0, 0, 0, 0, 0);
        test_append_int(&mut buf, 0u16);
        let glyph = Entry::init(&buf).unwrap();
        assert_eq!(10 + 2, glyph.size().unwrap());
        let outline = glyph.decode().unwrap();
        assert_eq!(0, outline.points.len());
        assert_eq!(0, outline.contours.len());
    }

    // upstream: test "glyf: zero-contour glyph rejects instructions"
    #[test]
    fn glyf_zero_contour_glyph_rejects_instructions() {
        let mut buf = Vec::new();
        test_append_header(&mut buf, 0, 0, 0, 0, 0);
        test_append_int(&mut buf, 1u16);
        let glyph = Entry::init(&buf).unwrap();
        assert_eq!(Err(GlyfError::InstructionsNotSupported), glyph.size());
        assert_eq!(Err(GlyfError::InstructionsNotSupported), glyph.decode());
    }
}
