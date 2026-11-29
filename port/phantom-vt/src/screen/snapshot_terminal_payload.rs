// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/snapshot/terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! The variable TERMINAL payload body (upstream src/terminal/snapshot/terminal.zig).
//! The fixed 103-byte header lives in snapshot_terminal; this module adds the
//! tab-stop bitset, the sparse 256-color palette, PWD and title. Wire ordering
//! and validation are translated 1:1; the enclosing record framing stays in
//! snapshot_record.

use super::snapshot_terminal::{Header, LEN as HEADER_LEN};
use super::color;

/// A three-byte wire RGB value (upstream terminal_color.RGB).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb3 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb3 {
    fn from_color(value: color::Rgb) -> Rgb3 {
        Rgb3 { r: value.r, g: value.g, b: value.b }
    }
}

/// Upstream PayloadEncodeError subset exercised by the payload codec.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadEncodeError {
    InvalidDimensions,
    InvalidScrollbackLimit,
    InvalidScreenCount,
    InvalidTabStops,
    InvalidPalette,
    StringTooLong,
}

/// Upstream PayloadDecodeError subset exercised by the payload codec.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadDecodeError {
    EndOfStream,
    InvalidDimensions,
    InvalidScreenCount,
}

/// The complete semantic value encoded by one TERMINAL payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payload {
    pub header: Header,
    /// One bit per terminal column, least-significant bit first per byte.
    pub tabstops: Vec<bool>,
    pub original: [Rgb3; 256],
    pub current: [Rgb3; 256],
    /// One bit per palette index; set entries are overrides.
    pub mask: [bool; 256],
    pub pwd: Vec<u8>,
    pub title: Vec<u8>,
}

impl Payload {
    /// Upstream DynamicPalette.default translated to the wire palette.
    pub fn default_palette() -> [Rgb3; 256] {
        let mut out = [Rgb3::default(); 256];
        for (slot, word) in out.iter_mut().zip(color::DEFAULT.iter()) {
            *slot = Rgb3::from_color(*word);
        }
        out
    }

    /// Upstream DynamicPalette.set: set the current value and its mask bit.
    pub fn palette_set(&mut self, idx: u8, color: Rgb3) {
        self.current[idx as usize] = color;
        self.mask[idx as usize] = true;
    }

    /// Upstream encodePayload: validate the full value before writing a byte.
    pub fn encode(&self, out: &mut Vec<u8>) -> Result<(), PayloadEncodeError> {
        // Header.validate is done by Header::encode into a scratch buffer; on
        // failure the caller's destination stays untouched (upstream rule).
        let mut header_bytes = Vec::with_capacity(HEADER_LEN);
        self.header.encode(&mut header_bytes).map_err(|e| match e {
            super::snapshot_terminal::EncodeError::InvalidDimensions => PayloadEncodeError::InvalidDimensions,
            super::snapshot_terminal::EncodeError::InvalidScrollbackLimit => PayloadEncodeError::InvalidScrollbackLimit,
            super::snapshot_terminal::EncodeError::InvalidScreenCount => PayloadEncodeError::InvalidScreenCount,
        })?;
        if self.tabstops.len() != self.header.columns as usize {
            return Err(PayloadEncodeError::InvalidTabStops);
        }
        if self.pwd.len() > u32::MAX as usize || self.title.len() > u32::MAX as usize {
            return Err(PayloadEncodeError::StringTooLong);
        }
        for i in 0..256 {
            if !self.mask[i] && self.original[i] != self.current[i] {
                return Err(PayloadEncodeError::InvalidPalette);
            }
        }

        out.extend_from_slice(&header_bytes);
        let tabstop_len = (self.header.columns as usize + 7) / 8;
        for byte_index in 0..tabstop_len {
            let mut raw = 0u8;
            for bit in 0..8 {
                let column = byte_index * 8 + bit;
                if column >= self.header.columns as usize { break; }
                if self.tabstops[column] { raw |= 1 << bit; }
            }
            out.push(raw);
        }
        for value in self.original {
            out.extend_from_slice(&[value.r, value.g, value.b]);
        }
        for byte_index in 0..32 {
            let mut raw = 0u8;
            for bit in 0..8 {
                if self.mask[byte_index * 8 + bit] { raw |= 1 << bit; }
            }
            out.push(raw);
        }
        for i in 0..256 {
            if self.mask[i] {
                let value = self.current[i];
                out.extend_from_slice(&[value.r, value.g, value.b]);
            }
        }
        out.extend_from_slice(&(self.pwd.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.pwd);
        out.extend_from_slice(&(self.title.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.title);
        Ok(())
    }

    /// Upstream decodePayload: read a complete unframed payload.
    pub fn decode(bytes: &[u8]) -> Result<Payload, PayloadDecodeError> {
        let mut at = 0usize;
        let take = |at: &mut usize, n: usize| -> Result<&[u8], PayloadDecodeError> {
            if bytes.len() < *at + n { return Err(PayloadDecodeError::EndOfStream); }
            let slice = &bytes[*at..*at + n];
            *at += n;
            Ok(slice)
        };
        let header = Header::decode(take(&mut at, HEADER_LEN)?).map_err(|e| match e {
            super::snapshot_terminal::DecodeError::EndOfStream => PayloadDecodeError::EndOfStream,
            super::snapshot_terminal::DecodeError::InvalidDimensions => PayloadDecodeError::InvalidDimensions,
            super::snapshot_terminal::DecodeError::InvalidScreenCount => PayloadDecodeError::InvalidScreenCount,
        })?;
        let mut tabstops = vec![false; header.columns as usize];
        let tabstop_len = (header.columns as usize + 7) / 8;
        for byte_index in 0..tabstop_len {
            let raw = take(&mut at, 1)?[0];
            for bit in 0..8 {
                let column = byte_index * 8 + bit;
                if column < tabstops.len() && raw & (1 << bit) != 0 {
                    tabstops[column] = true;
                }
            }
        }
        let mut original = [Rgb3::default(); 256];
        for slot in &mut original {
            let rgb = take(&mut at, 3)?;
            *slot = Rgb3 { r: rgb[0], g: rgb[1], b: rgb[2] };
        }
        let mask_bytes = take(&mut at, 32)?;
        let mut mask = [false; 256];
        let mut current = original;
        for index in 0..256 {
            if mask_bytes[index / 8] & (1 << (index % 8)) != 0 {
                mask[index] = true;
                let rgb = take(&mut at, 3)?;
                current[index] = Rgb3 { r: rgb[0], g: rgb[1], b: rgb[2] };
            }
        }
        let pwd_len = u32::from_le_bytes(take(&mut at, 4)?.try_into().unwrap()) as usize;
        let pwd = take(&mut at, pwd_len)?.to_vec();
        let title_len = u32::from_le_bytes(take(&mut at, 4)?.try_into().unwrap()) as usize;
        let title = take(&mut at, title_len)?.to_vec();
        Ok(Payload { header, tabstops, original, current, mask, pwd, title })
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use super::*;

    fn test_header() -> Header {
        super::super::snapshot_terminal::golden_header()
    }

    // Upstream test: TERMINAL payload round trip (terminal.zig:1446).
    #[test]
    fn TERMINAL_payload_round_trip() {
        let header = test_header();
        let mut payload = Payload {
            header,
            tabstops: vec![false; header.columns as usize],
            original: Payload::default_palette(),
            current: Payload::default_palette(),
            mask: [false; 256],
            pwd: Vec::new(),
            title: Vec::new(),
        };
        for column in [0usize, 8, header.columns as usize - 1] {
            payload.tabstops[column] = true;
        }
        payload.palette_set(0, Rgb3 { r: 1, g: 2, b: 3 });
        payload.palette_set(255, Rgb3 { r: 4, g: 5, b: 6 });
        payload.pwd = b"file:///tmp/example".to_vec();
        payload.title = b"snapshot title".to_vec();

        let mut encoded = Vec::new();
        payload.encode(&mut encoded).unwrap();
        let tabstop_len = (header.columns as usize + 7) / 8;
        assert_eq!(0x01, encoded[HEADER_LEN]);
        assert_eq!(0x01, encoded[HEADER_LEN + 1]);
        assert_eq!(0x02, encoded[HEADER_LEN + tabstop_len - 1]);
        let palette_mask_offset = HEADER_LEN + tabstop_len + 256 * 3;
        assert_eq!(0x01, encoded[palette_mask_offset]);
        assert_eq!(0x80, encoded[palette_mask_offset + 31]);

        let decoded = Payload::decode(&encoded).unwrap();
        assert_eq!(header, decoded.header);
        for column in 0..header.columns as usize {
            assert_eq!(payload.tabstops[column], decoded.tabstops[column]);
        }
        assert_eq!(payload.original, decoded.original);
        assert_eq!(payload.current, decoded.current);
        assert_eq!(b"file:///tmp/example".to_vec(), decoded.pwd);
        assert_eq!(b"snapshot title".to_vec(), decoded.title);
    }

    // Upstream test: TERMINAL payload rejects noncanonical state (terminal.zig:1517).
    #[test]
    fn TERMINAL_payload_rejects_noncanonical_state() {
        let header = test_header();
        let mut payload = Payload {
            header,
            tabstops: vec![false; header.columns as usize - 1],
            original: Payload::default_palette(),
            current: Payload::default_palette(),
            mask: [false; 256],
            pwd: Vec::new(),
            title: Vec::new(),
        };
        let mut encoded = Vec::new();
        assert_eq!(Err(PayloadEncodeError::InvalidTabStops), payload.encode(&mut encoded));
        assert_eq!(0, encoded.len());

        payload.tabstops = vec![false; header.columns as usize];
        payload.current[7] = Rgb3 { r: 1, g: 2, b: 3 };
        assert_eq!(Err(PayloadEncodeError::InvalidPalette), payload.encode(&mut encoded));
        assert_eq!(0, encoded.len());
    }

    // Upstream test: TERMINAL payload ignores tab-stop padding (terminal.zig:1561).
    #[test]
    fn TERMINAL_payload_ignores_tab_stop_padding() {
        let header = test_header();
        let mut payload = Payload {
            header,
            tabstops: vec![false; header.columns as usize],
            original: Payload::default_palette(),
            current: Payload::default_palette(),
            mask: [false; 256],
            pwd: b"pwd".to_vec(),
            title: b"title".to_vec(),
        };
        payload.palette_set(1, Rgb3 { r: 1, g: 2, b: 3 });
        let mut encoded = Vec::new();
        payload.encode(&mut encoded).unwrap();

        let tabstop_len = (header.columns as usize + 7) / 8;
        let last_tabstop = HEADER_LEN + tabstop_len - 1;
        encoded[last_tabstop] |= 1 << 7;
        let decoded = Payload::decode(&encoded).unwrap();
        for column in 0..header.columns as usize {
            assert_eq!(false, decoded.tabstops[column]);
        }
    }
}
