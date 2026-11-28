// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/Utf8.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Generates UTF-8 (upstream `Utf8.zig`), including malformed, printable-only,
//! wide CJK and spaced distributions.

use crate::generator::{Error, Generate, Generator};
use crate::prng::Random;
use crate::writer::Writer;

/// Possible UTF-8 encoding lengths (upstream `enum(u3)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Utf8Len {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
}

impl Utf8Len {
    const ALL: [Utf8Len; 4] = [
        Utf8Len::One,
        Utf8Len::Two,
        Utf8Len::Three,
        Utf8Len::Four,
    ];
    fn as_bits(self) -> u8 {
        self as u8
    }
}

#[derive(Debug, Clone, Copy)]
struct InvalidSequence {
    len: u8,
    bytes: [u8; 4],
}

impl InvalidSequence {
    fn slice(&self) -> &[u8] {
        &self.bytes[..self.len as usize]
    }
}

const INVALID_SEQUENCES: [InvalidSequence; 9] = [
    InvalidSequence { len: 1, bytes: [0x80, 0x00, 0x00, 0x00] },
    InvalidSequence { len: 1, bytes: [0xC0, 0x00, 0x00, 0x00] },
    InvalidSequence { len: 1, bytes: [0xFF, 0x00, 0x00, 0x00] },
    InvalidSequence { len: 2, bytes: [0xC2, 0x20, 0x00, 0x00] },
    InvalidSequence { len: 2, bytes: [0xC0, 0xAF, 0x00, 0x00] },
    InvalidSequence { len: 2, bytes: [0x80, 0x80, 0x00, 0x00] },
    InvalidSequence { len: 3, bytes: [0xED, 0xA0, 0x80, 0x00] },
    InvalidSequence { len: 3, bytes: [0xE2, 0x28, 0x7A, 0x00] },
    InvalidSequence { len: 4, bytes: [0xF0, 0x90, 0x28, 0x7A] },
];

#[derive(Debug, Clone)]
pub struct Utf8 {
    pub rand: Random,
    pub min_len: usize,
    pub max_len: usize,
    /// Relative weights of one/two/three/four-byte sequences (default 1.0).
    pub p_length: [f64; 4],
    pub ascii_printable_only: bool,
    pub invalid_rate: f64,
    pub p_wide: f64,
    pub space_rate: f64,
}

impl Utf8 {
    pub fn generator(&mut self) -> Generator<'_> {
        Generator::init(self)
    }

    pub fn set(&mut self, len: Utf8Len, weight: f64) {
        self.p_length[(len.as_bits() - 1) as usize] = weight;
    }

    pub fn next(&mut self, writer: &mut dyn Writer, max_len: usize) -> Result<(), Error> {
        let chosen = self
            .rand
            .int_range_at_most_biased(64, self.min_len as u64, self.max_len as u64)
            as usize;
        let len = chosen.min(max_len);

        let mut rem = len;
        while rem > 0 {
            if let Some(written) = self.write_invalid(writer, rem)? {
                rem -= written;
                continue;
            }

            let written = self.write_valid(writer, rem)?;
            rem -= written;

            if rem > 0 && self.space_rate > 0.0 && self.rand.float64() < self.space_rate {
                writer.write_byte(b' ')?;
                rem -= 1;
            }
        }
        Ok(())
    }

    fn write_invalid(
        &mut self,
        writer: &mut dyn Writer,
        rem: usize,
    ) -> Result<Option<usize>, Error> {
        if self.invalid_rate <= 0.0 || self.rand.float64() >= self.invalid_rate {
            return Ok(None);
        }
        let seq = match self.invalid_sequence(rem) {
            Some(seq) => seq,
            None => return Ok(None),
        };
        writer.write_all(seq.slice())?;
        Ok(Some(seq.len as usize))
    }

    fn write_valid(&mut self, writer: &mut dyn Writer, rem: usize) -> Result<usize, Error> {
        loop {
            if self.p_wide > 0.0 && rem >= 3 && self.choose_wide() {
                let cp = self.rand.int_range_at_most_biased(21, 0x4E00, 0x9FFF) as u32;
                let mut buf = [0u8; 4];
                let l = encode_utf8(cp, &mut buf).expect("CJK ideograph is encodable");
                assert_eq!(l, 3);
                writer.write_all(&buf[..l])?;
                return Ok(l);
            }

            // Only wide codepoints are weighted and they don't fit: pad with
            // a space rather than pick from all-zero length weights.
            if self.length_weight() <= 0.0 {
                writer.write_byte(b' ')?;
                return Ok(1);
            }

            let utf8_len = self.utf8_len(rem);
            let cp: u32 = match utf8_len {
                Utf8Len::One => {
                    if self.ascii_printable_only {
                        self.rand.int_range_at_most_biased(21, 0x20, 0x7E) as u32
                    } else {
                        self.rand.int_range_at_most_biased(21, 0x00, 0x7F) as u32
                    }
                }
                Utf8Len::Two => self.rand.int_range_at_most_biased(21, 0x80, 0x7FF) as u32,
                Utf8Len::Three => self.rand.int_range_at_most_biased(21, 0x800, 0xFFFF) as u32,
                Utf8Len::Four => {
                    self.rand.int_range_at_most_biased(21, 0x10000, 0x10FFFF) as u32
                }
            };

            let mut buf = [0u8; 4];
            match encode_utf8(cp, &mut buf) {
                Some(l) => {
                    writer.write_all(&buf[..l])?;
                    return Ok(l);
                }
                // Surrogate halves cannot be encoded; redo the loop encoding
                // nothing (upstream `error.Utf8CannotEncodeSurrogateHalf`).
                None => continue,
            }
        }
    }

    fn choose_wide(&mut self) -> bool {
        let total = self.p_wide + self.length_weight();
        self.rand.float64() * total < self.p_wide
    }

    fn length_weight(&self) -> f64 {
        self.p_length.iter().sum()
    }

    fn utf8_len(&mut self, rem: usize) -> Utf8Len {
        let idx = self.rand.weighted_index(&self.p_length);
        let mut utf8_len = Utf8Len::ALL[idx];
        assert!(rem > 0);
        while (utf8_len.as_bits() as usize) > rem {
            utf8_len = Utf8Len::ALL[(utf8_len.as_bits() - 2) as usize];
        }
        utf8_len
    }

    fn invalid_sequence(&mut self, rem: usize) -> Option<InvalidSequence> {
        let valid: Vec<usize> = INVALID_SEQUENCES
            .iter()
            .enumerate()
            .filter_map(|(i, c)| if (c.len as usize) <= rem { Some(i) } else { None })
            .collect();
        if valid.is_empty() {
            return None;
        }
        let idx = self.rand.uint_less_than(64, valid.len() as u64) as usize;
        Some(INVALID_SEQUENCES[valid[idx]])
    }
}

impl Default for Utf8 {
    fn default() -> Self {
        Utf8 {
            rand: Random::init(0),
            min_len: 1,
            max_len: usize::MAX,
            p_length: [1.0; 4],
            ascii_printable_only: false,
            invalid_rate: 0.0,
            p_wide: 0.0,
            space_rate: 0.0,
        }
    }
}

impl Generate for Utf8 {
    fn next(&mut self, writer: &mut dyn Writer, max_len: usize) -> Result<(), Error> {
        Utf8::next(self, writer, max_len)
    }
}

/// Mirrors `std.unicode.utf8Encode`: returns None for surrogate halves.
fn encode_utf8(cp: u32, buf: &mut [u8; 4]) -> Option<usize> {
    let ch = char::from_u32(cp)?;
    let encoded = ch.encode_utf8(buf);
    Some(encoded.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::writer::FixedWriter;

    // Upstream test: "utf8".
    #[test]
    fn utf8() {
        let mut buf = [0u8; 256];
        let len = buf.len();
        let mut writer = FixedWriter::new(&mut buf);
        let mut v = Utf8 {
            rand: Random::init(0),
            min_len: len,
            max_len: len,
            ..Utf8::default()
        };
        let mut gen = v.generator();
        gen.next(&mut writer, len).unwrap();
        let result = writer.buffered();
        assert_eq!(256, result.len());
        assert!(std::str::from_utf8(result).is_ok());
    }

    // Upstream test: "utf8 printable ascii only".
    #[test]
    fn utf8_printable_ascii_only() {
        let mut buf = [0u8; 256];
        let len = buf.len();
        let mut writer = FixedWriter::new(&mut buf);
        let mut v = Utf8 {
            rand: Random::init(0),
            min_len: len,
            max_len: len,
            ascii_printable_only: true,
            ..Utf8::default()
        };
        v.set(Utf8Len::One, 1.0);
        v.set(Utf8Len::Two, 0.0);
        v.set(Utf8Len::Three, 0.0);
        v.set(Utf8Len::Four, 0.0);

        let mut gen = v.generator();
        gen.next(&mut writer, len).unwrap();
        let result = writer.buffered();
        assert_eq!(256, result.len());
        assert!(std::str::from_utf8(result).is_ok());
        for c in result {
            assert!(c.is_ascii_graphic() || *c == b' ');
        }
    }

    // Upstream test: "utf8 wide codepoints and spaces".
    #[test]
    fn utf8_wide_codepoints_and_spaces() {
        let mut buf = [0u8; 1024];
        let len = buf.len();
        let mut writer = FixedWriter::new(&mut buf);
        let mut v = Utf8 {
            rand: Random::init(0),
            min_len: len,
            max_len: len,
            p_wide: 1.0,
            space_rate: 0.5,
            p_length: [0.0; 4],
            ..Utf8::default()
        };
        let mut gen = v.generator();
        gen.next(&mut writer, len).unwrap();
        let result = writer.buffered();
        assert_eq!(len, result.len());
        let text = std::str::from_utf8(result).unwrap();

        let mut wide: usize = 0;
        let mut spaces: usize = 0;
        for cp in text.chars() {
            if cp == ' ' {
                spaces += 1;
            } else {
                assert!((cp as u32) >= 0x4E00 && (cp as u32) <= 0x9FFF);
                wide += 1;
            }
        }
        assert!(wide > 200);
        assert!(spaces > 50);
        assert!(spaces < wide);
    }

    // Upstream test: "utf8 malformed output".
    #[test]
    fn utf8_malformed_output() {
        let mut buf = [0u8; 256];
        let len = buf.len();
        let mut writer = FixedWriter::new(&mut buf);
        let mut v = Utf8 {
            rand: Random::init(0),
            min_len: len,
            max_len: len,
            invalid_rate: 1.0,
            ..Utf8::default()
        };
        let mut gen = v.generator();
        gen.next(&mut writer, len).unwrap();
        let result = writer.buffered();
        assert_eq!(256, result.len());
        assert!(std::str::from_utf8(result).is_err());
    }
}
