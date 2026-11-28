// SPDX-License-Identifier: MIT
// Upstream: src/terminal/apc/glyph/Glossary.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Per-terminal Glyph Protocol glossary (T-141 backfill). Scalar-first 1:1
//! translation of entry construction, FIFO eviction and PUA validation.

use crate::simd::base64::{decodeStrict, maxLen, Padding};

/// Upstream `max_entries`.
pub const MAX_ENTRIES: usize = 1024;
/// Upstream `max_glyf_allocation`.
pub const MAX_GLYF_ALLOCATION: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Width {
    Narrow,
    Wide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Height,
    Advance,
    Contain,
    Cover,
    Stretch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
    Baseline,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constraint {
    pub size: Size,
    pub align_horizontal: Align,
    pub align_vertical: Align,
    pub pad_top: f64,
    pub pad_right: f64,
    pub pad_bottom: f64,
    pub pad_left: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignMetrics {
    pub units_per_em: u32,
    pub advance_width: u32,
    pub line_height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outline {
    pub points: usize,
    pub contours: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryError {
    InvalidOptions,
    UnsupportedFormat,
    MalformedPayload,
    PayloadTooLarge,
    OutOfNamespace,
}

/// Mirrors upstream `Glossary.Entry`.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub glyph: Outline,
    pub design: DesignMetrics,
    pub width: Width,
    pub constraint: Constraint,
}

fn option_value<'a>(raw: &'a str, key: &str) -> Option<&'a str> {
    let mut result = None;
    for segment in raw.split(';') {
        if let Some(eq) = segment.find('=') {
            if &segment[..eq] == key {
                result = Some(&segment[eq + 1..]);
            }
        }
    }
    result
}

/// Minimal simple-glyf decoder: validates framing and returns the point and
/// contour counts used by the glyph protocol allocation checks.
fn decode_glyf(encoded: &str) -> Result<Outline, EntryError> {
    let size = maxLen(encoded.as_bytes());
    let mut buf = vec![0u8; size.max(1)];
    let data = decodeStrict(encoded.as_bytes(), &mut buf, Padding::Required)
        .map_err(|_| EntryError::MalformedPayload)?;
    if data.len() < 10 {
        return Err(EntryError::MalformedPayload);
    }
    let contours = i16::from_be_bytes([data[0], data[1]]);
    if contours < 0 {
        return Err(EntryError::MalformedPayload);
    }
    let n = contours as usize;
    if n == 0 {
        return Ok(Outline { points: 0, contours: 0 });
    }
    if data.len() < 10 + 2 * n {
        return Err(EntryError::MalformedPayload);
    }
    // Upstream rejects a glyph whose hinting instructions are non-empty.
    let instr_len = u16::from_be_bytes([data[10 + 2 * n], data[11 + 2 * n]]) as usize;
    if instr_len > 0 || data.len() < 12 + 2 * n + instr_len {
        return Err(EntryError::MalformedPayload);
    }
    let last = u16::from_be_bytes([data[8 + 2 * n], data[9 + 2 * n]]) as usize;
    let points = last + 1;
    // Each decoded point is allocated as a 12-byte struct upstream.
    if points.saturating_mul(12) > MAX_GLYF_ALLOCATION {
        return Err(EntryError::PayloadTooLarge);
    }
    Ok(Outline { points, contours: n })
}

impl Entry {
    /// Mirrors upstream `Entry.init`: validate options, decode the glyf
    /// payload and apply the sizing constraint.
    pub fn init(raw: String) -> Result<Entry, EntryError> {
        // Register.get applies the Glyph Protocol §6.1 default fmt=glyf.
        let fmt = option_value(&raw, "fmt").unwrap_or("glyf");
        if fmt != "glyf" {
            return Err(EntryError::UnsupportedFormat);
        }
        let design = DesignMetrics {
            units_per_em: option_value(&raw, "upm")
                .and_then(|v| v.parse().ok())
                .ok_or(EntryError::InvalidOptions)?,
            advance_width: option_value(&raw, "aw")
                .and_then(|v| v.parse().ok())
                .ok_or(EntryError::InvalidOptions)?,
            line_height: option_value(&raw, "lh")
                .and_then(|v| v.parse().ok())
                .ok_or(EntryError::InvalidOptions)?,
        };
        if design.units_per_em == 0 || design.advance_width == 0 || design.line_height == 0 {
            return Err(EntryError::InvalidOptions);
        }
        let width = match option_value(&raw, "width") {
            Some("1") => Width::Narrow,
            Some("2") => Width::Wide,
            _ => return Err(EntryError::InvalidOptions),
        };

        let size = match option_value(&raw, "size") {
            Some("height") => Size::Height,
            Some("advance") => Size::Advance,
            Some("contain") => Size::Contain,
            Some("cover") => Size::Cover,
            Some("stretch") => Size::Stretch,
            _ => return Err(EntryError::InvalidOptions),
        };
        let align_str = option_value(&raw, "align").unwrap_or("center,center");
        let mut align_parts = align_str.split(',');
        let horizontal = match align_parts.next() {
            Some("start") => Align::Start,
            Some("center") => Align::Center,
            Some("end") => Align::End,
            _ => return Err(EntryError::InvalidOptions),
        };
        let vertical = match align_parts.next() {
            Some("start") => Align::Start,
            Some("center") => Align::Center,
            Some("end") => Align::End,
            Some("baseline") => Align::Baseline,
            _ => return Err(EntryError::InvalidOptions),
        };
        let pad_str = option_value(&raw, "pad").unwrap_or("0,0,0,0");
        let mut pad_parts = pad_str.split(',');
        let mut pad = [0.0f64; 4];
        for slot in &mut pad {
            *slot = pad_parts
                .next()
                .and_then(|v| v.parse().ok())
                .ok_or(EntryError::InvalidOptions)?;
        }
        let constraint = Constraint {
            size,
            align_horizontal: horizontal,
            align_vertical: vertical,
            pad_top: pad[0],
            pad_right: pad[1],
            pad_bottom: pad[2],
            pad_left: pad[3],
        };

        let payload = raw.rsplit(';').next().unwrap_or("");
        let glyph = decode_glyf(payload)?;
        Ok(Entry { glyph, design, width, constraint })
    }
}

/// Upstream `isPrivateUse`.
fn is_private_use(cp: u32) -> bool {
    (0xE000..=0xF8FF).contains(&cp)
        || (0xF0000..=0xFFFFD).contains(&cp)
        || (0x100000..=0x10FFFD).contains(&cp)
}

/// Mirrors upstream `Glossary`: an insertion-ordered map with FIFO eviction.
#[derive(Debug, Default)]
pub struct Glossary {
    entries: Vec<(u32, Entry)>,
}

impl Glossary {
    pub fn empty() -> Glossary {
        Glossary::default()
    }

    /// Mirrors upstream `register`: overwrite moves the entry to newest, and a
    /// full glossary evicts the oldest entry.
    pub fn register(&mut self, cp: u32, entry: Entry) -> Result<(), EntryError> {
        if !is_private_use(cp) {
            return Err(EntryError::OutOfNamespace);
        }
        if let Some(pos) = self.entries.iter().position(|(key, _)| *key == cp) {
            self.entries.remove(pos);
        }
        self.entries.push((cp, entry));
        if self.entries.len() > MAX_ENTRIES {
            self.entries.remove(0);
        }
        Ok(())
    }

    /// Mirrors upstream `delete`: unknown PUA slots are a no-op.
    pub fn delete(&mut self, cp: u32) -> Result<(), EntryError> {
        if !is_private_use(cp) {
            return Err(EntryError::OutOfNamespace);
        }
        if let Some(pos) = self.entries.iter().position(|(key, _)| *key == cp) {
            self.entries.remove(pos);
        }
        Ok(())
    }

    pub fn clear_and_free(&mut self) {
        self.entries.clear();
    }

    pub fn contains(&self, cp: u32) -> bool {
        self.entries.iter().any(|(key, _)| *key == cp)
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    pub fn key_at(&self, index: usize) -> u32 {
        self.entries[index].0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Base64 of a real simple-glyph triangle outline (1 contour, 3 points).
    const TRIANGLE: &str = "AAEAZABkA4QDhAACAAABAQEB9P5wAyADhPzgAAA=";

    fn register_req(cp: u32) -> String {
        format!(
            "r;cp={cp:x};upm=2048;aw=1024;lh=1536;width=2;size=stretch;align=end,start;pad=0.1,0.2,0.3,0.4;{TRIANGLE}"
        )
    }

    fn test_entry(cp: u32) -> Entry {
        Entry::init(register_req(cp)).unwrap()
    }

    fn repeated_point_req(end_points: &[u16]) -> String {
        let mut decoded: Vec<u8> = Vec::new();
        let count = end_points.len() as u16;
        decoded.push((count >> 8) as u8);
        decoded.push(count as u8);
        decoded.extend_from_slice(&[0; 8]);
        for point in end_points {
            decoded.push((point >> 8) as u8);
            decoded.push(*point as u8);
        }
        decoded.extend_from_slice(&[0, 0]);
        let mut remaining = end_points.last().copied().unwrap_or(0) as usize + 1;
        while remaining > 0 {
            let run = remaining.min(256);
            if run == 1 {
                decoded.push(0x31);
            } else {
                decoded.push(0x39);
                decoded.push((run - 1) as u8);
            }
            remaining -= run;
        }
        // Standard base64 with padding, mirroring the upstream test encoder.
        let encoded = base64_encode(&decoded);
        format!(
            "r;cp=e000;upm=2048;aw=1024;lh=1536;width=2;size=stretch;align=center,center;pad=0,0,0,0;{encoded}"
        )
    }

    fn base64_encode(data: &[u8]) -> String {
        const ALPHABET: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in data.chunks(3) {
            let b0 = chunk[0];
            let b1 = *chunk.get(1).unwrap_or(&0);
            let b2 = *chunk.get(2).unwrap_or(&0);
            out.push(ALPHABET[(b0 >> 2) as usize] as char);
            out.push(ALPHABET[(((b0 & 3) << 4) | (b1 >> 4)) as usize] as char);
            out.push(if chunk.len() > 1 {
                ALPHABET[(((b1 & 15) << 2) | (b2 >> 6)) as usize] as char
            } else {
                '='
            });
            out.push(if chunk.len() > 2 {
                ALPHABET[(b2 & 63) as usize] as char
            } else {
                '='
            });
        }
        out
    }

    // upstream test: "Entry init decodes glyf payload and applies register fields"
    #[test]
    fn entry_init_decodes_glyf_payload_and_applies_register_fields() {
        let entry = test_entry(0xE000);
        assert_eq!(entry.design.units_per_em, 2048);
        assert_eq!(entry.design.advance_width, 1024);
        assert_eq!(entry.design.line_height, 1536);
        assert_eq!(entry.width, Width::Wide);
        assert_eq!(entry.constraint.size, Size::Stretch);
        assert_eq!(entry.constraint.align_horizontal, Align::End);
        assert_eq!(entry.constraint.align_vertical, Align::Start);
        assert_eq!(entry.constraint.pad_top, 0.1);
        assert_eq!(entry.constraint.pad_right, 0.2);
        assert_eq!(entry.constraint.pad_bottom, 0.3);
        assert_eq!(entry.constraint.pad_left, 0.4);
        assert_eq!(entry.glyph.points, 3);
        assert_eq!(entry.glyph.contours, 1);
    }

    // upstream test: "Entry init rejects invalid register payload"
    #[test]
    fn entry_init_rejects_invalid_register_payload() {
        let raw = "r;cp=e000;upm=2048;aw=1024;lh=1536;width=2;size=stretch;align=center,center;pad=0,0,0,0;%%%not-base64%%%";
        assert_eq!(Entry::init(raw.into()), Err(EntryError::MalformedPayload));
    }

    // upstream test: "Entry init rejects glyf allocation over limit"
    #[test]
    fn entry_init_rejects_glyf_allocation_over_limit() {
        let raw = repeated_point_req(&[5461]);
        assert_eq!(Entry::init(raw), Err(EntryError::PayloadTooLarge));
    }

    // upstream test: "Entry init accepts largest glyf points allocation under limit"
    #[test]
    fn entry_init_accepts_largest_glyf_points_allocation_under_limit() {
        let raw = repeated_point_req(&[0, 5460]);
        let entry = Entry::init(raw).unwrap();
        assert_eq!(entry.glyph.points, 5461);
        assert_eq!(entry.glyph.contours, 2);
    }

    // upstream test: "Glossary register overwrites and moves entry to newest position"
    #[test]
    fn glossary_register_overwrites_and_moves_entry_to_newest_position() {
        let mut glossary = Glossary::empty();
        glossary.register(0xE000, test_entry(0xE000)).unwrap();
        glossary.register(0xE001, test_entry(0xE001)).unwrap();
        glossary.register(0xE000, test_entry(0xE000)).unwrap();
        assert_eq!(glossary.count(), 2);
        assert_eq!(glossary.key_at(0), 0xE001);
        assert_eq!(glossary.key_at(1), 0xE000);
    }

    // upstream test: "Glossary register evicts oldest entry"
    #[test]
    fn glossary_register_evicts_oldest_entry() {
        let mut glossary = Glossary::empty();
        for i in 0..=MAX_ENTRIES {
            let cp = 0xE000 + i as u32;
            glossary.register(cp, test_entry(cp)).unwrap();
        }
        assert_eq!(glossary.count(), MAX_ENTRIES);
        assert!(!glossary.contains(0xE000));
        assert!(glossary.contains(0xE001));
        assert!(glossary.contains(0xE000 + MAX_ENTRIES as u32));
    }

    // upstream test: "Glossary register rejects non-PUA codepoint"
    #[test]
    fn glossary_register_rejects_non_pua_codepoint() {
        let mut glossary = Glossary::empty();
        assert_eq!(glossary.register(b'A' as u32, test_entry(0xE000)), Err(EntryError::OutOfNamespace));
    }

    // upstream test: "Glossary delete removes one PUA slot and ignores empty PUA slot"
    #[test]
    fn glossary_delete_removes_one_pua_slot_and_ignores_empty_pua_slot() {
        let mut glossary = Glossary::empty();
        glossary.register(0xE000, test_entry(0xE000)).unwrap();
        glossary.register(0xE001, test_entry(0xE001)).unwrap();
        glossary.delete(0xE000).unwrap();
        assert_eq!(glossary.count(), 1);
        assert!(!glossary.contains(0xE000));
        assert!(glossary.contains(0xE001));
        glossary.delete(0xE000).unwrap();
        assert_eq!(glossary.count(), 1);
        assert!(glossary.contains(0xE001));
    }

    // upstream test: "Glossary delete rejects non-PUA codepoint"
    #[test]
    fn glossary_delete_rejects_non_pua_codepoint() {
        let mut glossary = Glossary::empty();
        glossary.register(0xE000, test_entry(0xE000)).unwrap();
        assert_eq!(glossary.delete(b'A' as u32), Err(EntryError::OutOfNamespace));
        assert_eq!(glossary.count(), 1);
        assert!(glossary.contains(0xE000));
    }

    // upstream test: "Glossary clearAndFree removes all slots and remains reusable"
    #[test]
    fn glossary_clear_and_free_removes_all_slots_and_remains_reusable() {
        let mut glossary = Glossary::empty();
        glossary.register(0xE000, test_entry(0xE000)).unwrap();
        glossary.register(0xE001, test_entry(0xE001)).unwrap();
        glossary.clear_and_free();
        assert_eq!(glossary.count(), 0);
        assert!(!glossary.contains(0xE000));
        assert!(!glossary.contains(0xE001));
        glossary.register(0xE002, test_entry(0xE002)).unwrap();
        assert_eq!(glossary.count(), 1);
        assert!(glossary.contains(0xE002));
    }

    // upstream test: "Glossary contains reports registered slots"
    #[test]
    fn glossary_contains_reports_registered_slots() {
        let mut glossary = Glossary::empty();
        assert!(!glossary.contains(0xE000));
        glossary.register(0xE000, test_entry(0xE000)).unwrap();
        assert!(glossary.contains(0xE000));
        assert!(!glossary.contains(0xE001));
    }
}
