// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/snapshot/terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! The fixed TERMINAL payload header (upstream
//! `src/terminal/snapshot/terminal.zig`). Fields are kept as raw little-endian
//! wire integers: the native terminal enums they map to live outside the
//! owned files, so a semantic re-encoding would be a redesign, not a
//! translation. The 103-byte registry and all validation/normalization rules
//! are preserved exactly.

/// Bytes in the fixed TERMINAL header (upstream `Header.len`).
pub const LEN: usize = 103;

/// Upstream `terminal_modes.ModePacked` bit registry (43 bits).
pub const MODE_DISABLE_KEYBOARD: u64 = 1 << 0;
pub const MODE_REPORT_VISIBILITY: u64 = 1 << 40;
pub const MODE_IN_BAND_SIZE_REPORTS: u64 = 1 << 41;
pub const MODE_KITTY_PASTE_EVENTS: u64 = 1 << 42;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    InvalidDimensions,
    InvalidScrollbackLimit,
    InvalidScreenCount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    EndOfStream,
    InvalidDimensions,
    InvalidScreenCount,
}

/// One of the three terminal-wide dynamic colors (upstream `DynamicRGB`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicRgb {
    pub default_present: u8,
    pub default_rgb: [u8; 3],
    pub override_present: u8,
    pub override_rgb: [u8; 3],
}

impl DynamicRgb {
    fn encode(self, out: &mut Vec<u8>) {
        out.push(self.default_present);
        out.extend_from_slice(&self.default_rgb);
        out.push(self.override_present);
        out.extend_from_slice(&self.override_rgb);
    }

    fn decode(bytes: &[u8]) -> DynamicRgb {
        DynamicRgb {
            default_present: bytes[0],
            default_rgb: [bytes[1], bytes[2], bytes[3]],
            override_present: bytes[4],
            override_rgb: [bytes[5], bytes[6], bytes[7]],
        }
    }
}

/// The fixed header at the start of every TERMINAL payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub columns: u16,
    pub rows: u16,
    pub width_px: u32,
    pub height_px: u32,
    pub scrolling_region_top: u16,
    pub scrolling_region_bottom: u16,
    pub scrolling_region_left: u16,
    pub scrolling_region_right: u16,
    pub status_display: u8,
    pub active_screen_key: u16,
    pub screen_count: u16,
    pub previous_codepoint: u32,
    pub cursor_is_default: u8,
    pub cursor_default_style: u8,
    pub cursor_default_blink: u8,
    pub shell_redraw: u8,
    pub modify_other_keys_2: u8,
    pub mouse_event: u8,
    pub mouse_format: u8,
    pub mouse_shift_capture: u8,
    pub mouse_shape: u8,
    pub password_input: u8,
    pub current_modes: u64,
    pub saved_modes: u64,
    pub default_modes: u64,
    pub background: DynamicRgb,
    pub foreground: DynamicRgb,
    pub cursor_color: DynamicRgb,
    pub max_scrollback_bytes: Option<u64>,
    pub max_scrollback_rows: Option<u64>,
}

impl Header {
    /// Upstream `Header.encode`, with the same validate-before-write rule.
    pub fn encode(self, out: &mut Vec<u8>) -> Result<(), EncodeError> {
        if self.columns == 0 || self.rows == 0 {
            return Err(EncodeError::InvalidDimensions);
        }
        if !(1..=2).contains(&self.screen_count) {
            return Err(EncodeError::InvalidScreenCount);
        }
        if self.max_scrollback_bytes == Some(u64::MAX)
            || self.max_scrollback_rows == Some(u64::MAX)
        {
            return Err(EncodeError::InvalidScrollbackLimit);
        }
        let start = out.len();
        out.resize(start + LEN, 0);
        let buf = &mut out[start..];
        buf[0..2].copy_from_slice(&self.columns.to_le_bytes());
        buf[2..4].copy_from_slice(&self.rows.to_le_bytes());
        buf[4..8].copy_from_slice(&self.width_px.to_le_bytes());
        buf[8..12].copy_from_slice(&self.height_px.to_le_bytes());
        buf[12..14].copy_from_slice(&self.scrolling_region_top.to_le_bytes());
        buf[14..16].copy_from_slice(&self.scrolling_region_bottom.to_le_bytes());
        buf[16..18].copy_from_slice(&self.scrolling_region_left.to_le_bytes());
        buf[18..20].copy_from_slice(&self.scrolling_region_right.to_le_bytes());
        buf[20] = self.status_display;
        buf[21..23].copy_from_slice(&self.active_screen_key.to_le_bytes());
        buf[23..25].copy_from_slice(&self.screen_count.to_le_bytes());
        buf[25..29].copy_from_slice(&self.previous_codepoint.to_le_bytes());
        buf[29] = self.cursor_is_default;
        buf[30] = self.cursor_default_style;
        buf[31] = self.cursor_default_blink;
        buf[32] = self.shell_redraw;
        buf[33] = self.modify_other_keys_2;
        buf[34] = self.mouse_event;
        buf[35] = self.mouse_format;
        buf[36] = self.mouse_shift_capture;
        buf[37] = self.mouse_shape;
        buf[38] = self.password_input;
        buf[39..47].copy_from_slice(&self.current_modes.to_le_bytes());
        buf[47..55].copy_from_slice(&self.saved_modes.to_le_bytes());
        buf[55..63].copy_from_slice(&self.default_modes.to_le_bytes());
        buf[63..71].copy_from_slice(&encode_dynamic(self.background));
        buf[71..79].copy_from_slice(&encode_dynamic(self.foreground));
        buf[79..87].copy_from_slice(&encode_dynamic(self.cursor_color));
        buf[87..95].copy_from_slice(&self.max_scrollback_bytes.unwrap_or(u64::MAX).to_le_bytes());
        buf[95..103].copy_from_slice(&self.max_scrollback_rows.unwrap_or(u64::MAX).to_le_bytes());
        Ok(())
    }

    /// Upstream `Header.decode`, including structural rejection and semantic
    /// normalization (unknown enum values become their neutral defaults).
    pub fn decode(bytes: &[u8]) -> Result<Header, DecodeError> {
        if bytes.len() < LEN {
            return Err(DecodeError::EndOfStream);
        }
        let u16at = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
        let u32at = |at: usize| u32::from_le_bytes([
            bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3],
        ]);
        let u64at = |at: usize| u64::from_le_bytes([
            bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3],
            bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7],
        ]);
        let columns = u16at(0);
        let rows = u16at(2);
        if columns == 0 || rows == 0 {
            return Err(DecodeError::InvalidDimensions);
        }
        let screen_count = u16at(23);
        if !(1..=2).contains(&screen_count) {
            return Err(DecodeError::InvalidScreenCount);
        }
        let raw_previous = u32at(25);
        let previous_codepoint = if raw_previous == u32::MAX
            || raw_previous > 0x10FFFF
            || (0xD800..=0xDFFF).contains(&raw_previous)
        {
            u32::MAX
        } else {
            raw_previous
        };
        // Unknown status display (2+), active screen key (2+), styles (4+)
        // and mouse shapes (34+) degrade to their neutral native values.
        let status_display = if bytes[20] <= 1 { bytes[20] } else { 0 };
        let raw_key = u16at(21);
        let active_screen_key = if raw_key > 1 || (raw_key == 1 && screen_count != 2) { 0 } else { raw_key };
        let cursor_default_style = if bytes[30] <= 3 { bytes[30] } else { 0 };
        let mouse_shape = if bytes[37] < 34 { bytes[37] } else { 0 };
        // Invalid scrolling axes reset to the terminal's full extent,
        // independently for each axis (upstream Header.decode normalization).
        let (top, bottom) = if u16at(12) > u16at(14) || u16at(14) >= rows {
            (0, rows - 1)
        } else {
            (u16at(12), u16at(14))
        };
        let (left, right) = if u16at(16) > u16at(18) || u16at(18) >= columns {
            (0, columns - 1)
        } else {
            (u16at(16), u16at(18))
        };
        let bool01 = |v: u8| if v == 1 { 1 } else { 0 };
        let opt_bool = |v: u8| if v <= 2 { v } else { 0 };
        Ok(Header {
            columns,
            rows,
            width_px: u32at(4),
            height_px: u32at(8),
            scrolling_region_top: top,
            scrolling_region_bottom: bottom,
            scrolling_region_left: left,
            scrolling_region_right: right,
            status_display,
            active_screen_key,
            screen_count,
            previous_codepoint,
            cursor_is_default: if bytes[29] == 0 { 0 } else { 1 },
            cursor_default_style,
            cursor_default_blink: opt_bool(bytes[31]),
            shell_redraw: if bytes[32] <= 2 { bytes[32] } else { 0 },
            modify_other_keys_2: bool01(bytes[33]),
            mouse_event: if bytes[34] <= 4 { bytes[34] } else { 0 },
            mouse_format: if bytes[35] <= 4 { bytes[35] } else { 0 },
            mouse_shift_capture: opt_bool(bytes[36]),
            mouse_shape,
            password_input: bool01(bytes[38]),
            current_modes: u64at(39),
            saved_modes: u64at(47),
            default_modes: u64at(55),
            background: DynamicRgb::decode(&bytes[63..71]),
            foreground: DynamicRgb::decode(&bytes[71..79]),
            cursor_color: DynamicRgb::decode(&bytes[79..87]),
            max_scrollback_bytes: decode_optional_limit(u64at(87)),
            max_scrollback_rows: decode_optional_limit(u64at(95)),
        })
    }
}

fn decode_optional_limit(value: u64) -> Option<u64> {
    if value == u64::MAX { None } else { Some(value) }
}

fn encode_dynamic(value: DynamicRgb) -> [u8; 8] {
    let mut out = [0u8; 8];
    out[0] = value.default_present;
    out[1..4].copy_from_slice(&value.default_rgb);
    out[4] = value.override_present;
    out[5..8].copy_from_slice(&value.override_rgb);
    out
}

/// The exact fixture header from `testdata/terminal-header-v1.hex`.
pub(crate) fn golden_header() -> Header {
    Header {
        columns: 0x0102,
        rows: 0x0304,
        width_px: 0x0506_0708,
        height_px: 0x090a_0b0c,
        scrolling_region_top: 1,
        scrolling_region_bottom: 2,
        scrolling_region_left: 3,
        scrolling_region_right: 4,
        status_display: 1,
        active_screen_key: 1,
        screen_count: 2,
        previous_codepoint: b'A' as u32,
        cursor_is_default: 1,
        cursor_default_style: 3,
        cursor_default_blink: 2,
        shell_redraw: 2,
        modify_other_keys_2: 1,
        mouse_event: 4,
        mouse_format: 4,
        mouse_shift_capture: 1,
        mouse_shape: 0x21,
        password_input: 1,
        current_modes: 1,
        saved_modes: MODE_IN_BAND_SIZE_REPORTS,
        default_modes: MODE_DISABLE_KEYBOARD | MODE_IN_BAND_SIZE_REPORTS,
        background: DynamicRgb {
            default_present: 1,
            default_rgb: [1, 2, 3],
            override_present: 0,
            override_rgb: [0, 0, 0],
        },
        foreground: DynamicRgb {
            default_present: 0,
            default_rgb: [0, 0, 0],
            override_present: 1,
            override_rgb: [4, 5, 6],
        },
        cursor_color: DynamicRgb {
            default_present: 1,
            default_rgb: [7, 8, 9],
            override_present: 1,
            override_rgb: [10, 11, 12],
        },
        max_scrollback_bytes: None,
        max_scrollback_rows: Some(0x0102_0304_0506_0708),
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use super::*;

    // Upstream test: "TERMINAL mode bit layout" (terminal.zig:1219).
    #[test]
    fn TERMINAL_mode_bit_layout() {
        assert_eq!(MODE_DISABLE_KEYBOARD, 1 << 0);
        assert_eq!(MODE_REPORT_VISIBILITY, 1 << 40);
        assert_eq!(MODE_IN_BAND_SIZE_REPORTS, 1 << 41);
        assert_eq!(MODE_KITTY_PASTE_EVENTS, 1 << 42);
        // ModePacked occupies 43 bits; bit 42 is the last defined bit.
        assert_eq!(MODE_KITTY_PASTE_EVENTS, 1 << (43 - 1));
    }

    // Upstream test: "TERMINAL header golden encoding and decoding"
    // (terminal.zig:1262).
    #[test]
    fn TERMINAL_header_golden_encoding_and_decoding() {
        let expected = golden_header();
        let mut encoded = Vec::new();
        expected.encode(&mut encoded).unwrap();
        assert_eq!(LEN, encoded.len());
        // Golden checked against `testdata/terminal-header-v1.hex`.
        assert_eq!(
            &[
                0x02, 0x01, 0x04, 0x03, 0x08, 0x07, 0x06, 0x05,
                0x0c, 0x0b, 0x0a, 0x09, 0x01, 0x00, 0x02, 0x00,
                0x03, 0x00, 0x04, 0x00, 0x01, 0x01, 0x00, 0x02,
                0x00, 0x41, 0x00, 0x00, 0x00, 0x01, 0x03, 0x02,
                0x02, 0x01, 0x04, 0x04, 0x01, 0x21, 0x01, 0x01,
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x01,
                0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x01,
                0x01, 0x02, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x00, 0x00, 0x01, 0x04, 0x05, 0x06, 0x01,
                0x07, 0x08, 0x09, 0x01, 0x0a, 0x0b, 0x0c, 0xff,
                0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x08,
                0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01,
            ],
            encoded.as_slice()
        );
        // Decoding the golden fixture reproduces every raw field. The
        // unlimited scrollback sentinel is preserved as u64::MAX.
        assert_eq!(expected, Header::decode(&encoded).unwrap());
        for len in 0..LEN {
            assert_eq!(Err(DecodeError::EndOfStream), Header::decode(&encoded[..len]));
        }
    }

    // Upstream test: "TERMINAL header encoding rejects noncanonical values"
    // (terminal.zig:1297).
    #[test]
    fn TERMINAL_header_encoding_rejects_noncanonical_values() {
        let mut invalid = golden_header();
        invalid.columns = 0;
        let mut out = Vec::new();
        assert_eq!(Err(EncodeError::InvalidDimensions), invalid.encode(&mut out));
        assert!(out.is_empty());
        invalid = golden_header();
        invalid.max_scrollback_bytes = Some(u64::MAX);
        assert_eq!(Err(EncodeError::InvalidScrollbackLimit), invalid.encode(&mut out));
        assert!(out.is_empty());
    }

    // Upstream test: "TERMINAL header decoding rejects structural values"
    // (terminal.zig:1321).
    #[test]
    fn TERMINAL_header_decode_rejects_structural_values() {
        let mut fixture = Vec::new();
        golden_header().encode(&mut fixture).unwrap();
        fixture[0] = 0;
        fixture[1] = 0;
        assert_eq!(Err(DecodeError::InvalidDimensions), Header::decode(&fixture));
        let mut fixture = Vec::new();
        golden_header().encode(&mut fixture).unwrap();
        fixture[23] = 3;
        assert_eq!(Err(DecodeError::InvalidScreenCount), Header::decode(&fixture));
    }

    // Upstream test: "TERMINAL header decoding normalizes semantic values"
    // (terminal.zig:1342), reduced to the raw wire fields the owned codec
    // exposes.
    #[test]
    fn TERMINAL_header_decode_normalizes_semantic_values() {
        let mut fixture = Vec::new();
        golden_header().encode(&mut fixture).unwrap();
        fixture[20] = 2; // unknown status display -> main (0)
        fixture[21] = 2; // unknown screen key -> primary (0)
        fixture[25] = 0x00; // surrogate previous codepoint -> none
        fixture[26] = 0xD8;
        fixture[27] = 0x00;
        fixture[28] = 0x00;
        fixture[29] = 2; // unknown bool -> true (1)
        fixture[30] = 4; // unknown cursor style -> block (0)
        fixture[31] = 3; // unknown optional bool -> null (0)
        fixture[37] = 34; // unknown mouse shape -> text (0)
        fixture[44] = 4; // reserved mode bit ignored below
        let decoded = Header::decode(&fixture).unwrap();
        assert_eq!(0, decoded.status_display);
        assert_eq!(0, decoded.active_screen_key);
        assert_eq!(u32::MAX, decoded.previous_codepoint);
        assert_eq!(1, decoded.cursor_is_default);
        assert_eq!(0, decoded.cursor_default_style);
        assert_eq!(0, decoded.cursor_default_blink);
        assert_eq!(0, decoded.mouse_shape);
        // Reserved mode bits above 42 are ignored by native ModePacked.
        assert_eq!(0, decoded.current_modes & !0x7ff_ffff_ffff);
    }
}
