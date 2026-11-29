// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/snapshot/style.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Snapshot style entry encoding (upstream `src/terminal/snapshot/style.zig`).
//!
//! One entry is exactly 16 bytes: fg/bg/underline colors (4 bytes each),
//! a `u16` flag word at 12..14 and `u16` reserved padding at 14..16.
//! The native packed `Style` layout is deliberately NOT the wire layout;
//! this codec translates field by field, exactly as upstream does.
//!
//! The reader mirrors Zig's `std.Io.Reader.fixed`: reads past the end report
//! `EndOfStream` without moving the cursor. Semantic validation errors are
//! kept distinct from structural truncation, matching upstream's
//! `ParseError` vs `std.Io.Reader.Error` split.

use super::style::{Color, ColorValue, Flags, Style, Underline};

/// Bytes in one encoded style entry (upstream `len`).
pub const LEN: usize = 16;

/// Semantic validation errors for one complete style entry buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    InvalidColorKind,
    InvalidColor,
    InvalidUnderline,
    InvalidFlags,
    InvalidReserved,
}

/// Errors possible while decoding one style entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    EndOfStream,
    Parse(ParseError),
}

/// Minimal fixed reader, equivalent to upstream's `.fixed(&bytes)` reader.
#[derive(Debug, Clone, Copy)]
pub struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader { bytes, pos: 0 }
    }

    pub fn read_exact(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        if self.bytes.len().saturating_sub(self.pos) < n {
            return Err(DecodeError::EndOfStream);
        }
        let out = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        Ok(out)
    }

    pub fn take_byte(&mut self) -> Result<u8, DecodeError> {
        Ok(self.read_exact(1)?[0])
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    /// Remaining unread bytes, for codecs that hand a sub-slice to another
    /// decoder (T-0193 SCREEN cursor-hyperlink path). Additive only.
    pub fn remaining_bytes(&self) -> &'a [u8] {
        &self.bytes[self.pos..]
    }

    /// Consume every remaining byte after a nested decoder has read them.
    pub fn consume_all(&mut self) {
        self.pos = self.bytes.len();
    }
}

/// Encode one terminal style into a fixed-size snapshot style entry.
pub fn encode(value: Style, out: &mut Vec<u8>) {
    let mut encoded = [0u8; LEN];
    encode_color_buf(&mut encoded[0..4], value.fg());
    encode_color_buf(&mut encoded[4..8], value.bg());
    encode_color_buf(&mut encoded[8..12], value.underline_color());

    let mut flags = value.flags();
    // Upstream flags.padding is the 5 reserved bits; encode never sets it.
    flags.padding = 0;
    encoded[12..14].copy_from_slice(&flags.bits().to_le_bytes());
    encoded[14..16].copy_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&encoded);
}

fn encode_color_buf(encoded: &mut [u8], value: Color) {
    match value.value() {
        ColorValue::None => encoded[0] = 0,
        ColorValue::Palette(idx) => {
            encoded[0] = 1;
            encoded[1] = idx;
        }
        ColorValue::Rgb(rgb) => {
            encoded[0] = 2;
            encoded[1] = rgb.r;
            encoded[2] = rgb.g;
            encoded[3] = rgb.b;
        }
    }
}

/// Decode and validate one fixed-size snapshot style entry.
pub fn decode(reader: &mut Reader<'_>) -> Result<Style, DecodeError> {
    let buf = reader.read_exact(LEN)?;
    let mut encoded = [0u8; LEN];
    encoded.copy_from_slice(buf);
    parse(&encoded).map_err(DecodeError::Parse)
}

/// Decode strictly after consuming one complete fixed-size style entry.
/// A semantic error still leaves the reader at the next entry (the 16 bytes
/// were consumed before validation), matching upstream `decodeOrDiscard`.
pub fn decode_or_discard(reader: &mut Reader<'_>) -> Result<Style, DecodeError> {
    decode(reader)
}

/// Decode one complete entry, returning `None` for invalid semantic contents.
/// Structural truncation is propagated, as upstream `decodeOrNull` does.
pub fn decode_or_null(reader: &mut Reader<'_>) -> Result<Option<Style>, DecodeError> {
    match decode_or_discard(reader) {
        Ok(style) => Ok(Some(style)),
        Err(DecodeError::EndOfStream) => Err(DecodeError::EndOfStream),
        Err(DecodeError::Parse(_)) => Ok(None),
    }
}

/// `decode_or_null` over one already-buffered entry.
pub fn parse_or_null(encoded: &[u8; LEN]) -> Option<Style> {
    parse(encoded).ok()
}

fn parse(encoded: &[u8; LEN]) -> Result<Style, ParseError> {
    let fg = parse_color(&encoded[0..4])?;
    let bg = parse_color(&encoded[4..8])?;
    let underline_color = parse_color(&encoded[8..12])?;

    let bits = u16::from_le_bytes([encoded[12], encoded[13]]);
    let flags = Flags::from_bits(bits);
    if flags.padding != 0 {
        return Err(ParseError::InvalidFlags);
    }

    let underline_raw = (bits >> 8) & 0x7;
    let underline = match underline_raw {
        0 => Underline::None,
        1 => Underline::Single,
        2 => Underline::Double,
        3 => Underline::Curly,
        4 => Underline::Dotted,
        5 => Underline::Dashed,
        _ => return Err(ParseError::InvalidUnderline),
    };

    let reserved = u16::from_le_bytes([encoded[14], encoded[15]]);
    if reserved != 0 {
        return Err(ParseError::InvalidReserved);
    }

    Ok(Style::empty()
        .with_fg(fg)
        .with_bg(bg)
        .with_underline_color(underline_color)
        .with_flags(Flags {
            underline,
            ..flags
        }))
}

fn parse_color(encoded: &[u8]) -> Result<Color, ParseError> {
    match encoded[0] {
        0 => {
            if encoded[1] == 0 && encoded[2] == 0 && encoded[3] == 0 {
                Ok(Color::NONE)
            } else {
                Err(ParseError::InvalidColor)
            }
        }
        1 => {
            if encoded[2] == 0 && encoded[3] == 0 {
                Ok(Color::palette(encoded[1]))
            } else {
                Err(ParseError::InvalidColor)
            }
        }
        2 => Ok(Color::rgb(super::color::Rgb {
            r: encoded[1],
            g: encoded[2],
            b: encoded[3],
        })),
        _ => Err(ParseError::InvalidColorKind),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::color::Rgb;

    // `src/terminal/snapshot/testdata/style-v1.hex`, decoded from its hex dump.
    const GOLDEN: [u8; LEN] = [
        0x00, 0x00, 0x00, 0x00, 0x01, 0x7f, 0x00, 0x00, 0x02, 0x12, 0x34, 0x56, 0xff, 0x03,
        0x00, 0x00,
    ];

    #[test]
    fn golden_encoding_and_decoding() {
        let value = Style::empty()
            .with_fg(Color::NONE)
            .with_bg(Color::palette(0x7f))
            .with_underline_color(Color::rgb(Rgb {
                r: 0x12,
                g: 0x34,
                b: 0x56,
            }))
            .with_flags(Flags {
                bold: true,
                italic: true,
                faint: true,
                blink: true,
                inverse: true,
                invisible: true,
                strikethrough: true,
                overline: true,
                underline: Underline::Curly,
                padding: 0,
            });

        let mut encoded = Vec::new();
        encode(value, &mut encoded);
        assert_eq!(&GOLDEN[..], encoded.as_slice());

        let mut reader = Reader::new(&GOLDEN);
        assert!(value.eql(decode(&mut reader).unwrap()));
    }

    #[test]
    fn flag_bit_layout() {
        let cases: [(Flags, u16); 14] = [
            (Flags { bold: true, ..Flags::empty() }, 1 << 0),
            (Flags { italic: true, ..Flags::empty() }, 1 << 1),
            (Flags { faint: true, ..Flags::empty() }, 1 << 2),
            (Flags { blink: true, ..Flags::empty() }, 1 << 3),
            (Flags { inverse: true, ..Flags::empty() }, 1 << 4),
            (Flags { invisible: true, ..Flags::empty() }, 1 << 5),
            (Flags { strikethrough: true, ..Flags::empty() }, 1 << 6),
            (Flags { overline: true, ..Flags::empty() }, 1 << 7),
            (Flags { underline: Underline::Single, ..Flags::empty() }, 1 << 8),
            (Flags { underline: Underline::Double, ..Flags::empty() }, 2 << 8),
            (Flags { underline: Underline::Curly, ..Flags::empty() }, 3 << 8),
            (Flags { underline: Underline::Dotted, ..Flags::empty() }, 4 << 8),
            (Flags { underline: Underline::Dashed, ..Flags::empty() }, 5 << 8),
            (Flags { padding: 1, ..Flags::empty() }, 1 << 11),
        ];
        for (value, expected) in cases {
            assert_eq!(expected, value.bits());
        }
    }

    #[test]
    fn reject_invalid_colors() {
        for offset in [0usize, 4, 8] {
            let mut invalid_kind = [0u8; LEN];
            invalid_kind[offset] = 3;
            let mut reader = Reader::new(&invalid_kind);
            assert_eq!(
                Err(DecodeError::Parse(ParseError::InvalidColorKind)),
                decode(&mut reader)
            );
        }

        let mut invalid_none = [0u8; LEN];
        invalid_none[1] = 1;
        let mut reader = Reader::new(&invalid_none);
        assert_eq!(
            Err(DecodeError::Parse(ParseError::InvalidColor)),
            decode(&mut reader)
        );

        let mut invalid_palette = [0u8; LEN];
        invalid_palette[0] = 1;
        invalid_palette[2] = 1;
        let mut reader = Reader::new(&invalid_palette);
        assert_eq!(
            Err(DecodeError::Parse(ParseError::InvalidColor)),
            decode(&mut reader)
        );
    }

    #[test]
    fn reject_invalid_flags_and_reserved_field() {
        for underline in [6u16, 7] {
            let mut invalid_underline = [0u8; LEN];
            invalid_underline[12..14].copy_from_slice(&(underline << 8).to_le_bytes());
            let mut reader = Reader::new(&invalid_underline);
            assert_eq!(
                Err(DecodeError::Parse(ParseError::InvalidUnderline)),
                decode(&mut reader)
            );
        }

        let mut invalid_flags = [0u8; LEN];
        invalid_flags[12..14].copy_from_slice(&(1u16 << 11).to_le_bytes());
        let mut reader = Reader::new(&invalid_flags);
        assert_eq!(
            Err(DecodeError::Parse(ParseError::InvalidFlags)),
            decode(&mut reader)
        );

        let mut invalid_reserved = [0u8; LEN];
        invalid_reserved[14..16].copy_from_slice(&1u16.to_le_bytes());
        let mut reader = Reader::new(&invalid_reserved);
        assert_eq!(
            Err(DecodeError::Parse(ParseError::InvalidReserved)),
            decode(&mut reader)
        );
    }

    #[test]
    fn decodeOrDiscard_preserves_the_next_entry_boundary() {
        let mut fixture = [0u8; LEN + 1];
        fixture[0] = 3;
        fixture[LEN] = 0xff;
        let mut reader = Reader::new(&fixture);
        assert_eq!(
            Err(DecodeError::Parse(ParseError::InvalidColorKind)),
            decode_or_discard(&mut reader)
        );
        assert_eq!(0xff, reader.take_byte().unwrap());
    }

    #[test]
    fn decodeOrNull_distinguishes_semantic_errors_from_truncation() {
        let mut invalid = [0u8; LEN];
        invalid[0] = 3;
        let mut reader = Reader::new(&invalid);
        assert_eq!(Ok(None), decode_or_null(&mut reader));

        let mut truncated = Reader::new(&invalid[..LEN - 1]);
        assert_eq!(Err(DecodeError::EndOfStream), decode_or_null(&mut truncated));
    }

    #[test]
    fn reject_every_truncation() {
        let fixture = [0u8; LEN];
        for fixture_len in 0..LEN {
            let mut reader = Reader::new(&fixture[..fixture_len]);
            assert_eq!(Err(DecodeError::EndOfStream), decode(&mut reader));
        }
    }
}
