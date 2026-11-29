// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/snapshot/screen.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Fixed SCREEN payload header and saved-cursor codecs (upstream
//! `src/terminal/snapshot/screen.zig`). The wire registry is kept as raw
//! little-endian integers because the native cursor-shape, Kitty and semantic
//! enums live outside the owned `screen*`/`page*` files; this is the same
//! type-level adaptation T-0181 applied to the TERMINAL header. Every field
//! offset, validation and decode-normalization rule is translated 1:1.
//!
//! Upstream's robustness rule is preserved: validate on encode, degrade
//! gracefully on decode.

use super::snapshot_style::{self, Reader};

/// Bytes in the fixed SCREEN payload header (upstream `Header.len`).
pub const HEADER_LEN: usize = 53;
/// Bytes in one optional saved cursor (upstream `SavedCursor.len`).
pub const SAVED_CURSOR_LEN: usize = 23;

// Stable native enum registries used by the SCREEN format. Wire widths are
// fixed by this payload, independent of the Rust enum representations.
pub const WIRE_SCREEN_KEY_PRIMARY: u16 = 0;
pub const WIRE_SCREEN_KEY_ALTERNATE: u16 = 1;
pub const WIRE_CURSOR_STYLE_BAR: u8 = 0;
pub const WIRE_CURSOR_STYLE_BLOCK: u8 = 1;
pub const WIRE_CURSOR_STYLE_UNDERLINE: u8 = 2;
pub const WIRE_CURSOR_STYLE_BLOCK_HOLLOW: u8 = 3;
pub const WIRE_SEMANTIC_CONTENT_OUTPUT: u8 = 0;
pub const WIRE_SEMANTIC_CONTENT_INPUT: u8 = 1;
pub const WIRE_SEMANTIC_CONTENT_PROMPT: u8 = 2;
pub const WIRE_CHARSET_UTF8: u8 = 0;
pub const WIRE_CHARSET_ASCII: u8 = 1;
pub const WIRE_CHARSET_BRITISH: u8 = 2;
pub const WIRE_CHARSET_DEC_SPECIAL: u8 = 3;
pub const WIRE_SLOT_G0: u8 = 0;
pub const WIRE_SLOT_G1: u8 = 1;
pub const WIRE_SLOT_G2: u8 = 2;
pub const WIRE_SLOT_G3: u8 = 3;
pub const WIRE_PROTECTED_OFF: u8 = 0;
pub const WIRE_PROTECTED_ISO: u8 = 1;
pub const WIRE_PROTECTED_DEC: u8 = 2;
pub const WIRE_CLICK_KIND_NONE: u8 = 0;
pub const WIRE_CLICK_KIND_CLICK_EVENTS: u8 = 1;
pub const WIRE_CLICK_KIND_CL: u8 = 2;
pub const WIRE_CLICK_EVENTS_ABSOLUTE: u8 = 0;
pub const WIRE_CLICK_EVENTS_RELATIVE: u8 = 1;
pub const WIRE_CLICK_LINE: u8 = 0;
pub const WIRE_CLICK_MULTIPLE: u8 = 1;
pub const WIRE_CLICK_CONSERVATIVE_VERTICAL: u8 = 2;
pub const WIRE_CLICK_SMART_VERTICAL: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    InvalidCursorFlags,
    InvalidCharsetState,
    InvalidKittyKeyboardIndex,
    InvalidKittyKeyboardFlags,
    InvalidSavedCursorFlags,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    EndOfStream,
    InvalidKey,
    InvalidHyperlink,
}

impl From<snapshot_style::DecodeError> for DecodeError {
    fn from(err: snapshot_style::DecodeError) -> DecodeError {
        match err {
            snapshot_style::DecodeError::EndOfStream => DecodeError::EndOfStream,
            snapshot_style::DecodeError::Parse(_) => {
                unreachable!("style semantic errors cannot arise from raw byte reads")
            }
        }
    }
}

/// Cursor flags packed into one byte (upstream `CursorFlags`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorFlags {
    pub pending_wrap: bool,
    pub protected: bool,
    pub semantic_content: u8,
    pub semantic_content_clear_eol: bool,
    pub padding: u8,
}

impl CursorFlags {
    pub const fn bits(self) -> u8 {
        (self.pending_wrap as u8)
            | ((self.protected as u8) << 1)
            | ((self.semantic_content & 0x3) << 2)
            | ((self.semantic_content_clear_eol as u8) << 4)
            | ((self.padding & 0x7) << 5)
    }

    /// Decode cursor flags, normalizing unknown semantic state and padding.
    pub const fn decode(raw: u8) -> CursorFlags {
        let semantic = (raw >> 2) & 0x3;
        CursorFlags {
            pending_wrap: raw & 1 != 0,
            protected: raw & 2 != 0,
            semantic_content: if semantic <= WIRE_SEMANTIC_CONTENT_PROMPT {
                semantic
            } else {
                WIRE_SEMANTIC_CONTENT_OUTPUT
            },
            semantic_content_clear_eol: raw & 0x10 != 0,
            padding: 0,
        }
    }
}

/// One Kitty keyboard flag byte (upstream `KittyKeyboard.Flags`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KittyFlags {
    pub disambiguate: bool,
    pub report_events: bool,
    pub report_alternates: bool,
    pub report_all: bool,
    pub report_associated: bool,
    pub padding: u8,
}

impl KittyFlags {
    pub const fn bits(self) -> u8 {
        (self.disambiguate as u8)
            | ((self.report_events as u8) << 1)
            | ((self.report_alternates as u8) << 2)
            | ((self.report_all as u8) << 3)
            | ((self.report_associated as u8) << 4)
            | ((self.padding & 0x7) << 5)
    }

    pub const fn decode(raw: u8) -> KittyFlags {
        KittyFlags {
            disambiguate: raw & 1 != 0,
            report_events: raw & 2 != 0,
            report_alternates: raw & 4 != 0,
            report_all: raw & 8 != 0,
            report_associated: raw & 0x10 != 0,
            padding: 0,
        }
    }
}

/// Current Kitty keyboard stack (upstream `KittyKeyboard`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KittyKeyboard {
    pub index: u8,
    pub flags: [KittyFlags; 8],
}

impl Default for KittyKeyboard {
    fn default() -> KittyKeyboard {
        KittyKeyboard {
            index: 0,
            flags: [KittyFlags::decode(0); 8],
        }
    }
}

/// Wire view of upstream `Screen.CharsetState` (no native enum coupling).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharsetStateWire {
    pub charsets: [u8; 4],
    pub gl: u8,
    pub gr: u8,
    pub single_shift: Option<u8>,
}

impl Default for CharsetStateWire {
    fn default() -> CharsetStateWire {
        CharsetStateWire {
            charsets: [WIRE_CHARSET_UTF8; 4],
            gl: WIRE_SLOT_G0,
            gr: WIRE_SLOT_G2,
            single_shift: None,
        }
    }
}

/// Upstream `encodeCharsetState`, kept fallible so invalid values are rejected.
pub fn encode_charset_state(value: CharsetStateWire) -> Result<u16, EncodeError> {
    let field = |v: u8| -> Result<u16, EncodeError> {
        if v <= 3 {
            Ok(v as u16)
        } else {
            Err(EncodeError::InvalidCharsetState)
        }
    };
    let g0 = field(value.charsets[0])?;
    let g1 = field(value.charsets[1])?;
    let g2 = field(value.charsets[2])?;
    let g3 = field(value.charsets[3])?;
    let gl = field(value.gl)?;
    let gr = field(value.gr)?;
    let single_shift = match value.single_shift {
        None => 0,
        Some(slot) => field(slot)? + 1,
    };
    Ok(g0 | (g1 << 2) | (g2 << 4) | (g3 << 6) | (gl << 8) | (gr << 10) | (single_shift << 12))
}

/// Upstream `decodeCharsetState`: unknown semantic values use native defaults.
pub fn decode_charset_state(raw: u16) -> CharsetStateWire {
    let mut result = CharsetStateWire::default();
    result.gl = ((raw >> 8) & 0x3) as u8;
    result.gr = ((raw >> 10) & 0x3) as u8;
    result.single_shift = match (raw >> 12) & 0x7 {
        0 => None,
        n if n <= 4 => Some((n - 1) as u8),
        _ => None,
    };
    result.charsets = [
        (raw & 0x3) as u8,
        ((raw >> 2) & 0x3) as u8,
        ((raw >> 4) & 0x3) as u8,
        ((raw >> 6) & 0x3) as u8,
    ];
    result
}

/// Saved-cursor flags (upstream `SavedCursor.Flags`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedCursorFlags {
    pub protected: bool,
    pub pending_wrap: bool,
    pub origin: bool,
    pub padding: u8,
}

impl SavedCursorFlags {
    pub const fn bits(self) -> u8 {
        (self.protected as u8)
            | ((self.pending_wrap as u8) << 1)
            | ((self.origin as u8) << 2)
            | ((self.padding & 0x1f) << 3)
    }

    pub const fn decode(raw: u8) -> SavedCursorFlags {
        SavedCursorFlags {
            protected: raw & 1 != 0,
            pending_wrap: raw & 2 != 0,
            origin: raw & 4 != 0,
            padding: 0,
        }
    }
}

/// The optional fixed-size saved cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedCursor {
    pub x: u16,
    pub y: u16,
    pub pen: crate::screen::style::Style,
    pub flags: SavedCursorFlags,
    pub charset: CharsetStateWire,
}

impl SavedCursor {
    /// Upstream `SavedCursor.encode`, validating before writing.
    pub fn encode(self, out: &mut Vec<u8>) -> Result<(), EncodeError> {
        if self.flags.padding != 0 {
            return Err(EncodeError::InvalidSavedCursorFlags);
        }
        let charset = encode_charset_state(self.charset)?;
        let start = out.len();
        out.resize(start + SAVED_CURSOR_LEN, 0);
        let buf = &mut out[start..];
        buf[0..2].copy_from_slice(&self.x.to_le_bytes());
        buf[2..4].copy_from_slice(&self.y.to_le_bytes());
        let mut style_bytes = Vec::with_capacity(snapshot_style::LEN);
        snapshot_style::encode(self.pen, &mut style_bytes);
        buf[4..20].copy_from_slice(&style_bytes);
        buf[20] = self.flags.bits();
        buf[21..23].copy_from_slice(&charset.to_le_bytes());
        Ok(())
    }

    /// Upstream `SavedCursor.decode`, with semantic normalization.
    pub fn decode(reader: &mut Reader<'_>) -> Result<SavedCursor, DecodeError> {
        let bytes = reader.read_exact(SAVED_CURSOR_LEN)?;
        let x = u16::from_le_bytes([bytes[0], bytes[1]]);
        let y = u16::from_le_bytes([bytes[2], bytes[3]]);
        let mut style_reader = Reader::new(&bytes[4..20]);
        let pen = snapshot_style::decode_or_null(&mut style_reader)?
            .unwrap_or_else(crate::screen::style::Style::empty);
        let flags = SavedCursorFlags::decode(bytes[20]);
        let charset = decode_charset_state(u16::from_le_bytes([bytes[21], bytes[22]]));
        Ok(SavedCursor { x, y, pen, flags, charset })
    }
}

/// The fixed fields at the start of every SCREEN payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub key: u16,
    pub page_count: u16,
    pub history_rows: u64,
    pub cursor_x: u16,
    pub cursor_y: u16,
    pub cursor_style: u8,
    pub cursor_flags: CursorFlags,
    pub cursor_pen: crate::screen::style::Style,
    pub hyperlink_implicit_id: u32,
    pub charset: CharsetStateWire,
    pub protected_mode: u8,
    pub kitty_keyboard: KittyKeyboard,
    pub semantic_click_kind: u8,
    pub semantic_click_value: u8,
    pub saved_cursor_present: bool,
}

impl Header {
    /// Upstream `Header.encode`: validate every packed field before writing.
    pub fn encode(self, out: &mut Vec<u8>) -> Result<(), EncodeError> {
        if self.cursor_flags.padding != 0 {
            return Err(EncodeError::InvalidCursorFlags);
        }
        let charset = encode_charset_state(self.charset)?;
        if self.kitty_keyboard.index as usize >= self.kitty_keyboard.flags.len() {
            return Err(EncodeError::InvalidKittyKeyboardIndex);
        }
        if self.kitty_keyboard.flags.iter().any(|f| f.padding != 0) {
            return Err(EncodeError::InvalidKittyKeyboardFlags);
        }
        let start = out.len();
        out.resize(start + HEADER_LEN, 0);
        let buf = &mut out[start..];
        buf[0..2].copy_from_slice(&self.key.to_le_bytes());
        buf[2..4].copy_from_slice(&self.page_count.to_le_bytes());
        buf[4..12].copy_from_slice(&self.history_rows.to_le_bytes());
        buf[12..14].copy_from_slice(&self.cursor_x.to_le_bytes());
        buf[14..16].copy_from_slice(&self.cursor_y.to_le_bytes());
        buf[16] = self.cursor_style;
        buf[17] = self.cursor_flags.bits();
        let mut style_bytes = Vec::with_capacity(snapshot_style::LEN);
        snapshot_style::encode(self.cursor_pen, &mut style_bytes);
        buf[18..34].copy_from_slice(&style_bytes);
        buf[34..38].copy_from_slice(&self.hyperlink_implicit_id.to_le_bytes());
        buf[38..40].copy_from_slice(&charset.to_le_bytes());
        buf[40] = self.protected_mode;
        buf[41] = self.kitty_keyboard.index;
        for (i, flags) in self.kitty_keyboard.flags.iter().enumerate() {
            buf[42 + i] = flags.bits();
        }
        buf[50] = self.semantic_click_kind;
        buf[51] = self.semantic_click_value;
        buf[52] = u8::from(self.saved_cursor_present);
        Ok(())
    }

    /// Upstream `Header.decode`, normalizing unknown semantic fields.
    pub fn decode(reader: &mut Reader<'_>) -> Result<Header, DecodeError> {
        let bytes = reader.read_exact(HEADER_LEN)?;
        let key = u16::from_le_bytes([bytes[0], bytes[1]]);
        if key > WIRE_SCREEN_KEY_ALTERNATE {
            return Err(DecodeError::InvalidKey);
        }
        let cursor_style = if bytes[16] <= WIRE_CURSOR_STYLE_BLOCK_HOLLOW {
            bytes[16]
        } else {
            WIRE_CURSOR_STYLE_BLOCK
        };
        let cursor_flags = CursorFlags::decode(bytes[17]);
        let mut style_reader = Reader::new(&bytes[18..34]);
        let cursor_pen = snapshot_style::decode_or_null(&mut style_reader)?
            .unwrap_or_else(crate::screen::style::Style::empty);
        let protected_mode = if bytes[40] <= WIRE_PROTECTED_DEC {
            bytes[40]
        } else {
            WIRE_PROTECTED_OFF
        };
        let index = if (bytes[41] as usize) < 8 { bytes[41] } else { 0 };
        let mut flags = [KittyFlags::decode(0); 8];
        for (slot, byte) in flags.iter_mut().zip(&bytes[42..50]) {
            *slot = KittyFlags::decode(*byte);
        }
        let semantic_click_kind = if bytes[50] <= WIRE_CLICK_KIND_CL {
            bytes[50]
        } else {
            WIRE_CLICK_KIND_NONE
        };
        let valid_click_value = match semantic_click_kind {
            WIRE_CLICK_KIND_NONE => true,
            WIRE_CLICK_KIND_CLICK_EVENTS => bytes[51] <= WIRE_CLICK_EVENTS_RELATIVE,
            WIRE_CLICK_KIND_CL => bytes[51] <= WIRE_CLICK_SMART_VERTICAL,
            _ => false,
        };
        Ok(Header {
            key,
            page_count: u16::from_le_bytes([bytes[2], bytes[3]]),
            history_rows: u64::from_le_bytes(bytes[4..12].try_into().unwrap()),
            cursor_x: u16::from_le_bytes([bytes[12], bytes[13]]),
            cursor_y: u16::from_le_bytes([bytes[14], bytes[15]]),
            cursor_style,
            cursor_flags,
            cursor_pen,
            hyperlink_implicit_id: u32::from_le_bytes(bytes[34..38].try_into().unwrap()),
            charset: decode_charset_state(u16::from_le_bytes([bytes[38], bytes[39]])),
            protected_mode,
            kitty_keyboard: KittyKeyboard { index, flags },
            semantic_click_kind: if valid_click_value { semantic_click_kind } else { WIRE_CLICK_KIND_NONE },
            semantic_click_value: if valid_click_value { bytes[51] } else { 0 },
            saved_cursor_present: bytes[52] != 0,
        })
    }
}

/// Upstream `encodeCursorHyperlink`: only the null form is needed by the
/// fixed-payload tests; implicit/explicit links reuse `snapshot_hyperlink`.
pub fn encode_cursor_hyperlink_null(out: &mut Vec<u8>) {
    out.push(0);
}

/// Upstream `decodeCursorHyperlink`: zero means no link. Nonzero kinds use
/// the hyperlink codec (kind 1 implicit, kind 2 explicit).
pub fn decode_cursor_hyperlink(
    reader: &mut Reader<'_>,
) -> Result<Option<super::snapshot_hyperlink::Hyperlink>, DecodeError> {
    use super::snapshot_hyperlink::{self, StdAllocator};
    let kind = reader.take_byte()?;
    if kind == 0 {
        return Ok(None);
    }
    if kind != 1 && kind != 2 {
        return Err(DecodeError::InvalidHyperlink);
    }
    // Reassemble the one kind byte with the unread payload and decode it as
    // one hyperlink entry, then mark the nested bytes consumed.
    let mut full = Vec::with_capacity(1 + reader.remaining_bytes().len());
    full.push(kind);
    full.extend_from_slice(reader.remaining_bytes());
    let mut link_reader = Reader::new(&full);
    let link = snapshot_hyperlink::decode(&mut link_reader, &mut StdAllocator)
        .map_err(|_| DecodeError::InvalidHyperlink)?;
    reader.consume_all();
    Ok(Some(link))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::style::{Color, Flags as StyleFlags, Underline};

    const HEADER_FIXTURE: [u8; HEADER_LEN] = [
        0x01, 0x00, 0x03, 0x02, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01,
        0x05, 0x04, 0x07, 0x06, 0x03, 0x19, 0x00, 0x00, 0x00, 0x00, 0x01, 0x7f,
        0x00, 0x00, 0x02, 0x12, 0x34, 0x56, 0xff, 0x03, 0x00, 0x00, 0x0d, 0x0c,
        0x0b, 0x0a, 0xe4, 0x3d, 0x02, 0x07, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1f,
        0x00, 0x11, 0x02, 0x03, 0x01,
    ];

    const SAVED_FIXTURE: [u8; SAVED_CURSOR_LEN] = [
        0x02, 0x01, 0x04, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x07, 0xe4, 0x3d,
    ];

    fn test_charset() -> CharsetStateWire {
        CharsetStateWire {
            charsets: [
                WIRE_CHARSET_UTF8,
                WIRE_CHARSET_ASCII,
                WIRE_CHARSET_BRITISH,
                WIRE_CHARSET_DEC_SPECIAL,
            ],
            gl: WIRE_SLOT_G1,
            gr: WIRE_SLOT_G3,
            single_shift: Some(WIRE_SLOT_G2),
        }
    }

    fn test_header() -> Header {
        let mut style_flags = StyleFlags::empty();
        style_flags.bold = true;
        style_flags.italic = true;
        style_flags.faint = true;
        style_flags.blink = true;
        style_flags.inverse = true;
        style_flags.invisible = true;
        style_flags.strikethrough = true;
        style_flags.overline = true;
        style_flags.underline = Underline::Curly;
        Header {
            key: WIRE_SCREEN_KEY_ALTERNATE,
            page_count: 0x0203,
            history_rows: 0x0102030405060708,
            cursor_x: 0x0405,
            cursor_y: 0x0607,
            cursor_style: WIRE_CURSOR_STYLE_BLOCK_HOLLOW,
            cursor_flags: CursorFlags {
                pending_wrap: true,
                protected: false,
                semantic_content: WIRE_SEMANTIC_CONTENT_PROMPT,
                semantic_content_clear_eol: true,
                padding: 0,
            },
            cursor_pen: crate::screen::style::Style::empty()
                .with_bg(Color::palette(0x7f))
                .with_underline_color(Color::rgb(crate::screen::color::Rgb { r: 0x12, g: 0x34, b: 0x56 }))
                .with_flags(style_flags),
            hyperlink_implicit_id: 0x0a0b0c0d,
            charset: test_charset(),
            protected_mode: WIRE_PROTECTED_DEC,
            kitty_keyboard: KittyKeyboard {
                index: 7,
                flags: [
                    KittyFlags { disambiguate: true, ..KittyFlags::decode(0) },
                    KittyFlags { report_events: true, ..KittyFlags::decode(0) },
                    KittyFlags { report_alternates: true, ..KittyFlags::decode(0) },
                    KittyFlags { report_all: true, ..KittyFlags::decode(0) },
                    KittyFlags { report_associated: true, ..KittyFlags::decode(0) },
                    KittyFlags {
                        disambiguate: true,
                        report_events: true,
                        report_alternates: true,
                        report_all: true,
                        report_associated: true,
                        padding: 0,
                    },
                    KittyFlags::decode(0),
                    KittyFlags { disambiguate: true, report_associated: true, ..KittyFlags::decode(0) },
                ],
            },
            semantic_click_kind: WIRE_CLICK_KIND_CL,
            semantic_click_value: WIRE_CLICK_SMART_VERTICAL,
            saved_cursor_present: true,
        }
    }

    fn test_saved_cursor() -> SavedCursor {
        SavedCursor {
            x: 0x0102,
            y: 0x0304,
            pen: crate::screen::style::Style::empty(),
            flags: SavedCursorFlags {
                protected: true,
                pending_wrap: true,
                origin: true,
                padding: 0,
            },
            charset: test_charset(),
        }
    }

    #[test]
    fn SCREEN_header_golden_encoding_and_decoding() {
        let mut encoded = Vec::new();
        test_header().encode(&mut encoded).unwrap();
        assert_eq!(HEADER_FIXTURE.as_slice(), encoded.as_slice());
        assert_eq!(HEADER_LEN, encoded.len());
        let mut reader = Reader::new(&HEADER_FIXTURE);
        assert_eq!(test_header(), Header::decode(&mut reader).unwrap());
    }

    #[test]
    fn native_enum_values_used_by_the_SCREEN_format() {
        assert_eq!(crate::terminal::ScreenKey::Primary as u16, WIRE_SCREEN_KEY_PRIMARY);
        assert_eq!(crate::terminal::ScreenKey::Alternate as u16, WIRE_SCREEN_KEY_ALTERNATE);
        assert_eq!(WIRE_CURSOR_STYLE_BAR, 0);
        assert_eq!(WIRE_CURSOR_STYLE_BLOCK, 1);
        assert_eq!(WIRE_CURSOR_STYLE_UNDERLINE, 2);
        assert_eq!(WIRE_CURSOR_STYLE_BLOCK_HOLLOW, 3);
        assert_eq!(crate::page::cell::SemanticContent::Output as u8, WIRE_SEMANTIC_CONTENT_OUTPUT);
        assert_eq!(crate::page::cell::SemanticContent::Input as u8, WIRE_SEMANTIC_CONTENT_INPUT);
        assert_eq!(crate::page::cell::SemanticContent::Prompt as u8, WIRE_SEMANTIC_CONTENT_PROMPT);
        assert_eq!(crate::stream::Charset::Utf8 as u8, WIRE_CHARSET_UTF8);
        assert_eq!(crate::stream::Charset::Ascii as u8, WIRE_CHARSET_ASCII);
        assert_eq!(crate::stream::Charset::British as u8, WIRE_CHARSET_BRITISH);
        assert_eq!(crate::stream::Charset::DecSpecial as u8, WIRE_CHARSET_DEC_SPECIAL);
        assert_eq!(WIRE_SLOT_G0, 0);
        assert_eq!(WIRE_SLOT_G1, 1);
        assert_eq!(WIRE_SLOT_G2, 2);
        assert_eq!(WIRE_SLOT_G3, 3);
        assert_eq!(WIRE_PROTECTED_OFF, 0);
        assert_eq!(WIRE_PROTECTED_ISO, 1);
        assert_eq!(WIRE_PROTECTED_DEC, 2);
        assert_eq!(WIRE_CLICK_KIND_NONE, 0);
        assert_eq!(WIRE_CLICK_KIND_CLICK_EVENTS, 1);
        assert_eq!(WIRE_CLICK_KIND_CL, 2);
        assert_eq!(WIRE_CLICK_EVENTS_ABSOLUTE, 0);
        assert_eq!(WIRE_CLICK_EVENTS_RELATIVE, 1);
        assert_eq!(WIRE_CLICK_LINE, 0);
        assert_eq!(WIRE_CLICK_MULTIPLE, 1);
        assert_eq!(WIRE_CLICK_CONSERVATIVE_VERTICAL, 2);
        assert_eq!(WIRE_CLICK_SMART_VERTICAL, 3);
    }

    #[test]
    fn cursor_Kitty_and_saved_cursor_flag_bit_layouts() {
        let cursor_cases = [
            (CursorFlags { pending_wrap: true, ..CursorFlags::decode(0) }, 1 << 0),
            (CursorFlags { protected: true, ..CursorFlags::decode(0) }, 1 << 1),
            (CursorFlags { semantic_content: WIRE_SEMANTIC_CONTENT_INPUT, ..CursorFlags::decode(0) }, 1 << 2),
            (CursorFlags { semantic_content: WIRE_SEMANTIC_CONTENT_PROMPT, ..CursorFlags::decode(0) }, 2 << 2),
            (CursorFlags { semantic_content_clear_eol: true, ..CursorFlags::decode(0) }, 1 << 4),
        ];
        for (value, expected) in cursor_cases {
            assert_eq!(expected, value.bits());
        }
        let kitty_cases = [
            (KittyFlags { disambiguate: true, ..KittyFlags::decode(0) }, 1 << 0),
            (KittyFlags { report_events: true, ..KittyFlags::decode(0) }, 1 << 1),
            (KittyFlags { report_alternates: true, ..KittyFlags::decode(0) }, 1 << 2),
            (KittyFlags { report_all: true, ..KittyFlags::decode(0) }, 1 << 3),
            (KittyFlags { report_associated: true, ..KittyFlags::decode(0) }, 1 << 4),
        ];
        for (value, expected) in kitty_cases {
            assert_eq!(expected, value.bits());
        }
        let saved_cases = [
            (SavedCursorFlags { protected: true, ..SavedCursorFlags::decode(0) }, 1 << 0),
            (SavedCursorFlags { pending_wrap: true, ..SavedCursorFlags::decode(0) }, 1 << 1),
            (SavedCursorFlags { origin: true, ..SavedCursorFlags::decode(0) }, 1 << 2),
        ];
        for (value, expected) in saved_cases {
            assert_eq!(expected, value.bits());
        }
    }

    #[test]
    fn header_encoding_rejects_invalid_state() {
        let mut invalid_cursor_flags = test_header();
        invalid_cursor_flags.cursor_flags.padding = 1;
        assert_eq!(Err(EncodeError::InvalidCursorFlags), invalid_cursor_flags.encode(&mut Vec::new()));
        let mut invalid_kitty_index = test_header();
        invalid_kitty_index.kitty_keyboard.index = 8;
        assert_eq!(Err(EncodeError::InvalidKittyKeyboardIndex), invalid_kitty_index.encode(&mut Vec::new()));
        let mut invalid_kitty_flags = test_header();
        invalid_kitty_flags.kitty_keyboard.flags[3].padding = 1;
        assert_eq!(Err(EncodeError::InvalidKittyKeyboardFlags), invalid_kitty_flags.encode(&mut Vec::new()));
    }

    #[test]
    fn header_decoding_rejects_structural_values() {
        let mut invalid_key = HEADER_FIXTURE;
        invalid_key[0] = 2;
        let mut reader = Reader::new(&invalid_key);
        assert_eq!(Err(DecodeError::InvalidKey), Header::decode(&mut reader));
    }

    #[test]
    fn header_decoding_normalizes_unknown_semantic_values() {
        let mut fixture = [0u8; HEADER_LEN];
        fixture[16] = 4;
        fixture[17] = 0xFF;
        fixture[18] = 3;
        fixture[39] = 0xD0;
        fixture[40] = 3;
        fixture[41] = 8;
        for byte in &mut fixture[42..50] {
            *byte = 0xFF;
        }
        fixture[50] = 3;
        fixture[51] = 0xFF;
        fixture[52] = 2;
        let mut reader = Reader::new(&fixture);
        let decoded = Header::decode(&mut reader).unwrap();
        assert_eq!(WIRE_CURSOR_STYLE_BLOCK, decoded.cursor_style);
        assert!(decoded.cursor_pen.is_default());
        assert!(decoded.cursor_flags.pending_wrap);
        assert!(decoded.cursor_flags.protected);
        assert_eq!(WIRE_SEMANTIC_CONTENT_OUTPUT, decoded.cursor_flags.semantic_content);
        assert!(decoded.cursor_flags.semantic_content_clear_eol);
        assert_eq!(0, decoded.cursor_flags.padding);
        assert_eq!(None, decoded.charset.single_shift);
        assert_eq!(WIRE_SLOT_G0, decoded.charset.gr);
        assert_eq!(WIRE_PROTECTED_OFF, decoded.protected_mode);
        assert_eq!(0, decoded.kitty_keyboard.index);
        for flags in decoded.kitty_keyboard.flags {
            assert!(flags.disambiguate);
            assert!(flags.report_events);
            assert!(flags.report_alternates);
            assert!(flags.report_all);
            assert!(flags.report_associated);
            assert_eq!(0, flags.padding);
        }
        assert_eq!(WIRE_CLICK_KIND_NONE, decoded.semantic_click_kind);
        assert!(decoded.saved_cursor_present);
        for invalid in [[0u8, 1u8], [1, 2], [2, 4]] {
            let mut fixture = [0u8; HEADER_LEN];
            fixture[50] = invalid[0];
            fixture[51] = invalid[1];
            let mut reader = Reader::new(&fixture);
            let decoded = Header::decode(&mut reader).unwrap();
            assert_eq!(WIRE_CLICK_KIND_NONE, decoded.semantic_click_kind);
        }
    }

    #[test]
    fn header_decoding_rejects_every_truncation() {
        for len in 0..HEADER_LEN {
            let mut reader = Reader::new(&HEADER_FIXTURE[0..len]);
            assert_eq!(Err(DecodeError::EndOfStream), Header::decode(&mut reader));
        }
    }

    #[test]
    fn saved_cursor_golden_encoding_and_decoding() {
        let mut encoded = Vec::new();
        test_saved_cursor().encode(&mut encoded).unwrap();
        assert_eq!(SAVED_FIXTURE.as_slice(), encoded.as_slice());
        assert_eq!(SAVED_CURSOR_LEN, encoded.len());
        let mut reader = Reader::new(&SAVED_FIXTURE);
        assert_eq!(test_saved_cursor(), SavedCursor::decode(&mut reader).unwrap());
    }

    #[test]
    fn saved_cursor_encoding_rejects_and_decoding_normalizes_invalid_state() {
        let mut invalid_flags = test_saved_cursor();
        invalid_flags.flags.padding = 1;
        assert_eq!(Err(EncodeError::InvalidSavedCursorFlags), invalid_flags.encode(&mut Vec::new()));
        let mut invalid = [0u8; SAVED_CURSOR_LEN];
        invalid[4] = 3;
        invalid[20] = 0xF9;
        invalid[22] = 0xD0;
        let mut reader = Reader::new(&invalid);
        let decoded = SavedCursor::decode(&mut reader).unwrap();
        assert!(decoded.pen.is_default());
        assert!(decoded.flags.protected);
        assert!(!decoded.flags.pending_wrap);
        assert!(!decoded.flags.origin);
        assert_eq!(0, decoded.flags.padding);
        assert_eq!(None, decoded.charset.single_shift);
        assert_eq!(WIRE_SLOT_G0, decoded.charset.gr);
    }

    #[test]
    fn saved_cursor_decoding_rejects_every_truncation() {
        for len in 0..SAVED_CURSOR_LEN {
            let mut reader = Reader::new(&SAVED_FIXTURE[0..len]);
            assert_eq!(Err(DecodeError::EndOfStream), SavedCursor::decode(&mut reader));
        }
    }

    #[test]
    fn cursor_hyperlink_null_encoding_and_decoding() {
        let mut encoded = Vec::new();
        encode_cursor_hyperlink_null(&mut encoded);
        assert_eq!(&[0u8], encoded.as_slice());
        let mut reader = Reader::new(&encoded);
        assert_eq!(None, decode_cursor_hyperlink(&mut reader).unwrap());
    }
}

