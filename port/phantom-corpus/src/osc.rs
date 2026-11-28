// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/Osc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Generates random terminal OSC requests (upstream `Osc.zig`).

use std::sync::LazyLock;

use crate::bytes::{generate_alphabet, Bytes};
use crate::generator::{Error, Generate, Generator};
use crate::prng::Random;
use crate::url_encoding::url_percent_encode;
use crate::writer::Writer;

/// Valid OSC request kinds (upstream `ValidKind`, order preserved).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidKind {
    ChangeWindowTitle,
    PromptStart,
    PromptEnd,
    EndOfInput,
    EndOfCommand,
    RxvtNotify,
    MouseShape,
    ClipboardOperation,
    ReportPwd,
    HyperlinkStart,
    HyperlinkEnd,
    ConemuProgress,
    Iterm2Notification,
}

impl ValidKind {
    const ALL: [ValidKind; 13] = [
        ValidKind::ChangeWindowTitle,
        ValidKind::PromptStart,
        ValidKind::PromptEnd,
        ValidKind::EndOfInput,
        ValidKind::EndOfCommand,
        ValidKind::RxvtNotify,
        ValidKind::MouseShape,
        ValidKind::ClipboardOperation,
        ValidKind::ReportPwd,
        ValidKind::HyperlinkStart,
        ValidKind::HyperlinkEnd,
        ValidKind::ConemuProgress,
        ValidKind::Iterm2Notification,
    ];
}

/// Invalid OSC request kinds (upstream `InvalidKind`, order preserved).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidKind {
    /// Literally random bytes. Might even be valid, but probably not.
    Random,
    /// A good prefix, but ultimately invalid format.
    GoodPrefix,
}

impl InvalidKind {
    const ALL: [InvalidKind; 2] = [InvalidKind::Random, InvalidKind::GoodPrefix];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Validity {
    Valid,
    Invalid,
}

fn check_kv_alphabet(c: u8) -> bool {
    !matches!(c, 0x1B | 0x07 | b';' | b'=') && c.is_ascii_graphic()
}

fn check_osc_alphabet(c: u8) -> bool {
    !matches!(c, 0x1B | 0x07)
}

/// Alphabet for OSC key/value pairs (omitting ESC, BEL, ';', '=').
pub static KV_ALPHABET: LazyLock<Vec<u8>> =
    LazyLock::new(|| generate_alphabet(check_kv_alphabet));
/// Alphabet for random OSC bytes (omitting ESC and BEL).
pub static OSC_ALPHABET: LazyLock<Vec<u8>> =
    LazyLock::new(|| generate_alphabet(check_osc_alphabet));
pub static ASCII_ALPHABET: LazyLock<Vec<u8>> =
    LazyLock::new(|| generate_alphabet(|c| c.is_ascii_graphic()));
pub static ALPHABETIC_ALPHABET: LazyLock<Vec<u8>> =
    LazyLock::new(|| generate_alphabet(|c| c.is_ascii_alphabetic()));
pub static ALPHANUMERIC_ALPHABET: LazyLock<Vec<u8>> =
    LazyLock::new(|| generate_alphabet(|c| c.is_ascii_alphanumeric()));

#[derive(Debug, Clone)]
pub struct Osc {
    pub rand: Random,
    pub p_valid: f64,
    pub p_valid_kind: [f64; 13],
    pub p_invalid_kind: [f64; 2],
}

impl Osc {
    pub fn generator(&mut self) -> Generator<'_> {
        Generator::init(self)
    }

    /// Prefix `ESC ]` and terminator `BEL`.
    pub fn next(&mut self, writer: &mut dyn Writer, max_len: usize) -> Result<(), Error> {
        assert!(max_len >= 3);
        writer.write_all(b"\x1b]")?;
        self.next_unwrapped(writer, max_len - 3)?;
        writer.write_all(b"\x07")?;
        Ok(())
    }

    fn next_unwrapped(&mut self, writer: &mut dyn Writer, max_len: usize) -> Result<(), Error> {
        match self.choose_validity() {
            Validity::Valid => {
                let idx = self.rand.weighted_index(&self.p_valid_kind);
                self.next_unwrapped_valid_exact(writer, ValidKind::ALL[idx], max_len)
            }
            Validity::Invalid => {
                let idx = self.rand.weighted_index(&self.p_invalid_kind);
                self.next_unwrapped_invalid_exact(writer, InvalidKind::ALL[idx], max_len)
            }
        }
    }

    #[allow(clippy::too_many_lines)]
    fn next_unwrapped_valid_exact(
        &mut self,
        writer: &mut dyn Writer,
        k: ValidKind,
        max_len: usize,
    ) -> Result<(), Error> {
        match k {
            ValidKind::ChangeWindowTitle => {
                if max_len < 3 {
                    return Ok(());
                }
                writer.write_all(b"0;")?;
                self.bytes().at_most(max_len - 3).format(writer)?;
            }

            ValidKind::PromptStart => {
                if max_len < 4 {
                    return Ok(());
                }
                let mut remaining = max_len;
                writer.write_all(b"133;A")?;
                remaining -= 4; // upstream subtracts 4, not the string length

                if self.rand.boolean() {
                    if remaining < 6 {
                        return Ok(());
                    }
                    writer.write_all(b";aid=")?;
                    remaining -= 5;
                    let written = self
                        .bytes()
                        .new_alphabet(Some(KV_ALPHABET.as_slice()))
                        .at_most(16.min(remaining))
                        .write(writer)?;
                    remaining -= written;
                }

                if self.rand.boolean() {
                    if remaining < 9 {
                        return Ok(());
                    }
                    writer.write_all(b";redraw=")?;
                    writer.write_all(if self.rand.boolean() { b"1" } else { b"0" })?;
                    remaining -= 9;
                }
                let _ = remaining;
            }

            ValidKind::PromptEnd => {
                if max_len < 4 {
                    return Ok(());
                }
                writer.write_all(b"133;B")?;
            }

            ValidKind::EndOfInput => {
                if max_len < 5 {
                    return Ok(());
                }
                let mut remaining = max_len;
                writer.write_all(b"133;C")?;
                remaining -= 5;
                if self.rand.boolean() {
                    let prefix = b";cmdline_url=";
                    if remaining < prefix.len() + 1 {
                        return Ok(());
                    }
                    writer.write_all(prefix)?;
                    remaining -= prefix.len();
                    let mut buf = [0u8; 128];
                    let len = buf.len();
                    let mut w = crate::writer::FixedWriter::new(&mut buf);
                    self.bytes()
                        .new_alphabet(Some(ASCII_ALPHABET.as_slice()))
                        .at_most(remaining.min(len))
                        .format(&mut w)?;
                    let written = w.buffered();
                    url_percent_encode(writer, written)?;
                    remaining -= written.len();
                }
                let _ = remaining;
            }

            ValidKind::EndOfCommand => {
                if max_len < 4 {
                    return Ok(());
                }
                writer.write_all(b"133;D")?;
                if self.rand.boolean() {
                    if max_len < 7 {
                        return Ok(());
                    }
                    let code = self.rand.int_range_at_most(8, 0, u8::MAX as u64) as u8;
                    writer.write_fmt(format_args!(";{}", code))?;
                }
            }

            ValidKind::MouseShape => {
                if max_len < 4 {
                    return Ok(());
                }
                writer.write_all(b"22;")?;
                let bytes = self
                    .bytes()
                    .new_alphabet(Some(ALPHABETIC_ALPHABET.as_slice()))
                    .at_most(32.min(max_len - 3));
                bytes.format(writer)?;
            }

            ValidKind::RxvtNotify => {
                let prefix = b"777;notify;";
                if max_len < prefix.len() {
                    return Ok(());
                }
                let mut remaining = max_len;
                writer.write_all(prefix)?;
                remaining -= prefix.len();
                let written = self
                    .bytes()
                    .new_alphabet(Some(KV_ALPHABET.as_slice()))
                    .at_most((remaining - 2).min(32))
                    .write(writer)?;
                remaining -= written;
                writer.write_byte(b';')?;
                remaining -= 1;
                let written = self
                    .bytes()
                    .new_alphabet(Some(OSC_ALPHABET.as_slice()))
                    .at_most(remaining)
                    .write(writer)?;
                remaining -= written;
                let _ = remaining;
            }

            ValidKind::ClipboardOperation => {
                writer.write_all(b"52;")?;
                let mut remaining = max_len - 3;
                if self.rand.boolean() {
                    let written = self
                        .bytes()
                        .new_alphabet(Some(ALPHABETIC_ALPHABET.as_slice()))
                        .at_most(1)
                        .write(writer)?;
                    remaining -= written;
                }
                writer.write_byte(b';')?;
                remaining -= 1;
                if self.rand.boolean() {
                    let written = self
                        .bytes()
                        .new_alphabet(Some(OSC_ALPHABET.as_slice()))
                        .at_most(remaining)
                        .write(writer)?;
                    remaining -= written;
                }
                let _ = remaining;
            }

            ValidKind::ReportPwd => {
                let prefix = b"7;file://localhost";
                if max_len < prefix.len() {
                    return Ok(());
                }
                let mut remaining = max_len;
                writer.write_all(prefix)?;
                remaining -= prefix.len();
                let count = self.rand.int_range_at_most(64, 2, 5);
                for _ in 0..count {
                    writer.write_byte(b'/')?;
                    remaining -= 1;
                    let written = self
                        .bytes()
                        .new_alphabet(Some(ALPHANUMERIC_ALPHABET.as_slice()))
                        .at_most(16.min(remaining))
                        .write(writer)?;
                    remaining -= written;
                }
            }

            ValidKind::HyperlinkStart => {
                writer.write_all(b"8;")?;
                if self.rand.boolean() {
                    writer.write_all(b"id=")?;
                    self.bytes()
                        .new_alphabet(Some(ALPHANUMERIC_ALPHABET.as_slice()))
                        .at_most(16)
                        .format(writer)?;
                }
                writer.write_all(b";https://localhost")?;
                let count = self.rand.int_range_at_most(64, 2, 5);
                for _ in 0..count {
                    writer.write_byte(b'/')?;
                    self.bytes()
                        .new_alphabet(Some(ALPHANUMERIC_ALPHABET.as_slice()))
                        .at_most(16)
                        .format(writer)?;
                }
            }

            ValidKind::HyperlinkEnd => {
                if max_len < 3 {
                    return Ok(());
                }
                writer.write_all(b"8;;")?;
            }

            ValidKind::ConemuProgress => {
                writer.write_all(b"9;")?;
                let c = self.rand.int_range_at_most(3, 0, 4);
                match c {
                    0 | 3 => writer.write_fmt(format_args!(";{}", c))?,
                    1 | 2 | 4 => {
                        if self.rand.boolean() {
                            writer.write_fmt(format_args!(";{}", c))?;
                        } else {
                            let p = self.rand.int_range_at_most(8, 0, 100);
                            writer.write_fmt(format_args!(";{};{}", c, p))?;
                        }
                    }
                    _ => unreachable!(),
                }
            }

            ValidKind::Iterm2Notification => {
                if max_len < 3 {
                    return Ok(());
                }
                writer.write_all(b"9;_")?;
                self.bytes()
                    .new_alphabet(Some(ASCII_ALPHABET.as_slice()))
                    .at_most(max_len - 3)
                    .format(writer)?;
            }
        }
        Ok(())
    }

    fn next_unwrapped_invalid_exact(
        &mut self,
        writer: &mut dyn Writer,
        k: InvalidKind,
        max_len: usize,
    ) -> Result<(), Error> {
        match k {
            InvalidKind::Random => self.bytes().at_most(max_len).format(writer)?,
            InvalidKind::GoodPrefix => {
                writer.write_all(b"133;")?;
                self.bytes().at_most(max_len - 4).format(writer)?;
            }
        }
        Ok(())
    }

    fn bytes(&self) -> Bytes {
        Bytes {
            rand: self.rand.clone(),
            min_len: 1,
            max_len: usize::MAX,
            alphabet: Some(OSC_ALPHABET.as_slice()),
        }
    }

    fn choose_validity(&mut self) -> Validity {
        if self.rand.float64() > self.p_valid {
            Validity::Invalid
        } else {
            Validity::Valid
        }
    }
}

impl Default for Osc {
    fn default() -> Self {
        Osc {
            rand: Random::init(0),
            p_valid: 1.0,
            p_valid_kind: [1.0; 13],
            p_invalid_kind: [1.0; 2],
        }
    }
}

impl Generate for Osc {
    fn next(&mut self, writer: &mut dyn Writer, max_len: usize) -> Result<(), Error> {
        Osc::next(self, writer, max_len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prng::Prng;
    use crate::writer::FixedWriter;

    const TEST_SEED: u64 = 0xC0FF_EEEE_EEEE_EEEE;

    // Upstream test: "OSC generator".
    #[test]
    fn osc_generator() {
        let mut v = Osc {
            rand: Random::init(TEST_SEED),
            ..Osc::default()
        };
        let mut buf = [0u8; 256];
        let len = buf.len();
        let mut gen = v.generator();
        for _ in 0..50 {
            let mut writer = FixedWriter::new(&mut buf);
            gen.next(&mut writer, len).unwrap();
            assert!(!writer.buffered().is_empty());
        }
        let _ = Prng::init(TEST_SEED);
    }

    // Upstream test: "OSC generator valid".
    // The assertion uses `terminal.osc.Parser`, whose W0 body is `todo!()`;
    // un-ignore when T-0118 fills the parser body.
    #[test]
    #[ignore = "phantom-vt::osc::Parser body is todo!() until T-0118 lands"]
    fn osc_generator_valid() {
        let mut gen = Osc {
            rand: Random::init(TEST_SEED),
            p_valid: 1.0,
            ..Osc::default()
        };
        let mut buf = [0u8; 256];
        let len = buf.len();
        for _ in 0..50 {
            let mut writer = FixedWriter::new(&mut buf);
            gen.next(&mut writer, len).unwrap();
            let seq = writer.buffered();
            let mut parser = phantom_vt::osc::Parser::init(false);
            for c in &seq[2..seq.len() - 1] {
                parser.next(*c);
            }
            assert!(parser.end(None).is_some());
        }
    }

    // Upstream test: "OSC generator invalid".
    #[test]
    #[ignore = "phantom-vt::osc::Parser body is todo!() until T-0118 lands"]
    fn osc_generator_invalid() {
        let mut gen = Osc {
            rand: Random::init(TEST_SEED),
            p_valid: 0.0,
            ..Osc::default()
        };
        let mut buf = [0u8; 256];
        let len = buf.len();
        for _ in 0..50 {
            let mut writer = FixedWriter::new(&mut buf);
            gen.next(&mut writer, len).unwrap();
            let seq = writer.buffered();
            let mut parser = phantom_vt::osc::Parser::init(false);
            for c in &seq[2..seq.len() - 1] {
                parser.next(*c);
            }
            assert!(parser.end(None).is_none());
        }
    }
}
