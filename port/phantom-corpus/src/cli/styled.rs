// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/cli/Styled.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Generates styled terminal content: printable lines interspersed with SGR,
//! multi-byte UTF-8, combining marks and OSC 8 hyperlinks.

use crate::prng::Random;
use crate::writer::{Error, Writer};

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub seed: Option<u64>,
    pub line_min: usize,
    pub line_max: usize,
    pub style_rate: f64,
    pub sgr_attrs: u8,
    pub run_min: usize,
    pub run_max: usize,
    pub weight_one: f64,
    pub weight_two: f64,
    pub weight_three: f64,
    pub weight_four: f64,
    pub grapheme_rate: f64,
    pub osc8_rate: f64,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            seed: None,
            line_min: 40,
            line_max: 80,
            style_rate: 0.0,
            sgr_attrs: 1,
            run_min: 4,
            run_max: 16,
            weight_one: 1.0,
            weight_two: 0.0,
            weight_three: 0.0,
            weight_four: 0.0,
            grapheme_rate: 0.0,
            osc8_rate: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidValue;

#[derive(Debug, Clone, PartialEq)]
pub struct Styled {
    pub opts: Options,
}

#[derive(Debug, Default, Clone, Copy)]
struct State {
    styled: bool,
    link: bool,
}

impl Styled {
    pub fn create(opts: Options) -> Result<Styled, InvalidValue> {
        for rate in [opts.style_rate, opts.grapheme_rate, opts.osc8_rate] {
            if !(0.0..=1.0).contains(&rate) {
                return Err(InvalidValue);
            }
        }
        let weights = [
            opts.weight_one,
            opts.weight_two,
            opts.weight_three,
            opts.weight_four,
        ];
        let mut weight_sum: f64 = 0.0;
        for weight in weights {
            if weight < 0.0 {
                return Err(InvalidValue);
            }
            weight_sum += weight;
        }
        if weight_sum <= 0.0 {
            return Err(InvalidValue);
        }
        if opts.line_min == 0 || opts.run_min == 0 {
            return Err(InvalidValue);
        }
        if !(1..=4).contains(&opts.sgr_attrs) {
            return Err(InvalidValue);
        }
        Ok(Styled { opts })
    }

    pub fn destroy(self) {}

    pub fn run(&self, writer: &mut dyn Writer, rand: Random) -> Result<(), Error> {
        let gen_rand = match self.opts.seed {
            Some(seed) => Random::init(seed),
            None => rand,
        };
        let mut state = State::default();
        loop {
            if self.write_line(writer, &gen_rand, &mut state).is_err() {
                return Ok(());
            }
        }
    }

    fn write_line(
        &self,
        writer: &mut dyn Writer,
        rand: &Random,
        state: &mut State,
    ) -> Result<(), Error> {
        let line_min = self.opts.line_min;
        let line_max = line_min.max(self.opts.line_max);
        let run_min = self.opts.run_min;
        let run_max = run_min.max(self.opts.run_max);

        let line_len = rand.int_range_at_most_biased(64, line_min as u64, line_max as u64);
        let mut remaining = line_len;
        while remaining > 0 {
            if self.opts.style_rate > 0.0 && rand.float64() < self.opts.style_rate {
                write_sgr(writer, rand, self.opts.sgr_attrs, state)?;
            }
            if self.opts.osc8_rate > 0.0 && rand.float64() < self.opts.osc8_rate {
                toggle_link(writer, rand, state)?;
            }

            let run_len = remaining.min(rand.int_range_at_most_biased(64, run_min as u64, run_max as u64));
            for _ in 0..run_len {
                self.write_char(writer, rand)?;
            }
            remaining -= run_len;
        }

        if state.styled {
            writer.write_all(b"\x1b[0m")?;
            state.styled = false;
        }
        if state.link {
            writer.write_all(b"\x1b]8;;\x1b\\")?;
            state.link = false;
        }
        writer.write_all(b"\r\n")?;
        Ok(())
    }

    fn write_char(&self, writer: &mut dyn Writer, rand: &Random) -> Result<(), Error> {
        let weights = [
            self.opts.weight_one,
            self.opts.weight_two,
            self.opts.weight_three,
            self.opts.weight_four,
        ];
        let cp: u32 = match rand.weighted_index(&weights) {
            0 => {
                if rand.float64() < 0.15 {
                    b' ' as u32
                } else {
                    rand.int_range_at_most_biased(21, 0x21, 0x7E) as u32
                }
            }
            1 => rand.int_range_at_most_biased(21, 0xC0, 0x24F) as u32,
            2 => {
                if rand.boolean() {
                    rand.int_range_at_most_biased(21, 0x3041, 0x30FE) as u32
                } else {
                    rand.int_range_at_most_biased(21, 0x4E00, 0x9FFF) as u32
                }
            }
            3 => rand.int_range_at_most_biased(21, 0x1F600, 0x1F64F) as u32,
            _ => unreachable!(),
        };
        write_codepoint(writer, cp)?;

        if self.opts.grapheme_rate > 0.0 && rand.float64() < self.opts.grapheme_rate {
            let mark = rand.int_range_at_most_biased(21, 0x300, 0x36F) as u32;
            write_codepoint(writer, mark)?;
        }
        Ok(())
    }
}

fn write_codepoint(writer: &mut dyn Writer, cp: u32) -> Result<(), Error> {
    let ch = char::from_u32(cp).expect("generated codepoint is valid");
    let mut buf = [0u8; 4];
    let encoded = ch.encode_utf8(&mut buf);
    writer.write_all(encoded.as_bytes())
}

fn write_sgr(
    writer: &mut dyn Writer,
    rand: &Random,
    sgr_attrs: u8,
    state: &mut State,
) -> Result<(), Error> {
    writer.write_all(b"\x1b[")?;
    for i in 0..sgr_attrs {
        if i > 0 {
            writer.write_byte(b';')?;
        }
        let styled = write_sgr_attr(writer, rand, i == 0)?;
        state.styled = if i == 0 { styled } else { styled || state.styled };
    }
    writer.write_byte(b'm')?;
    Ok(())
}

/// Returns false if the attribute was a reset (style at default).
fn write_sgr_attr(writer: &mut dyn Writer, rand: &Random, allow_reset: bool) -> Result<bool, Error> {
    let kind = if allow_reset {
        rand.uint_less_than(8, 8) as u8
    } else {
        rand.int_range_at_most_biased(8, 1, 7) as u8
    };

    match kind {
        0 => {
            writer.write_all(b"0")?;
            return Ok(false);
        }
        1 => {
            let base = if rand.boolean() { 30 } else { 90 };
            writer.write_fmt(format_args!("{}", base + rand.uint_less_than(8, 8) as u8))?;
        }
        2 => {
            let base = if rand.boolean() { 40 } else { 100 };
            writer.write_fmt(format_args!("{}", base + rand.uint_less_than(8, 8) as u8))?;
        }
        3 => writer.write_fmt(format_args!("38;5;{}", rand.uint_less_than(8, 256)))?,
        4 => writer.write_fmt(format_args!("48;5;{}", rand.uint_less_than(8, 256)))?,
        5 | 6 => {
            let layer = if kind == 5 { 38 } else { 48 };
            writer.write_fmt(format_args!(
                "{};2;{};{};{}",
                layer,
                rand.uint_less_than(8, 6) as u8 * 51,
                rand.uint_less_than(8, 6) as u8 * 51,
                rand.uint_less_than(8, 6) as u8 * 51,
            ))?;
        }
        7 => {
            let attrs = [1u8, 3, 4, 7, 9];
            let idx = rand.uint_less_than(64, attrs.len() as u64) as usize;
            writer.write_fmt(format_args!("{}", attrs[idx]))?;
        }
        _ => unreachable!(),
    }
    Ok(true)
}

fn toggle_link(writer: &mut dyn Writer, rand: &Random, state: &mut State) -> Result<(), Error> {
    if state.link {
        writer.write_all(b"\x1b]8;;\x1b\\")?;
        state.link = false;
        return Ok(());
    }
    let id = rand.uint_less_than(16, 1024);
    writer.write_fmt(format_args!("\x1b]8;;http://example.com/{}\x1b\\", id))?;
    state.link = true;
    Ok(())
}

#[cfg(test)]
fn split_sequence<'a>(data: &'a [u8], sep: &[u8]) -> Vec<&'a [u8]> {
    let mut parts = Vec::new();
    let mut start = 0;
    while let Some(rel) = find_subslice(&data[start..], sep) {
        parts.push(&data[start..start + rel]);
        start += rel + sep.len();
    }
    parts.push(&data[start..]);
    parts
}

#[cfg(test)]
fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    (0..=haystack.len() - needle.len())
        .find(|&i| &haystack[i..i + needle.len()] == needle)
}

#[cfg(test)]
fn index_of(haystack: &[u8], needle: u8) -> Option<usize> {
    haystack.iter().position(|b| *b == needle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::writer::FixedWriter;

    // Upstream bare-identifier test: Styled.
    #[test]
    fn styled() {
        let impl_ = Styled::create(Options { seed: Some(1), ..Options::default() }).unwrap();
        let rand = Random::init(1);
        let mut buf = [0u8; 4096];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, rand).unwrap();
        let output = writer.buffered();
        assert!(!output.is_empty());
        for byte in output {
            assert!(*byte == b'\r' || *byte == b'\n' || (0x20..0x7F).contains(byte));
        }
    }

    // Upstream test: "Styled styled output".
    #[test]
    fn styled_styled_output() {
        let impl_ = Styled::create(Options {
            seed: Some(1),
            style_rate: 0.5,
            osc8_rate: 0.2,
            ..Options::default()
        })
        .unwrap();
        let rand = Random::init(1);
        let mut buf = [0u8; 16384];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, rand).unwrap();
        let output = writer.buffered();
        assert!(find_subslice(output, b"\x1b[").is_some());
        assert!(find_subslice(output, b"\x1b]8;;").is_some());
    }

    // Upstream test: "Styled multiple attributes per SGR".
    #[test]
    fn styled_multiple_attributes_per_sgr() {
        for n in [1usize, 3, 4] {
            let impl_ = Styled::create(Options {
                seed: Some(1),
                style_rate: 1.0,
                sgr_attrs: n as u8,
                ..Options::default()
            })
            .unwrap();
            let mut buf = [0u8; 16384];
            let mut writer = FixedWriter::new(&mut buf);
            impl_.run(&mut writer, Random::init(1)).unwrap();
            let output = writer.buffered();

            let mut seqs: usize = 0;
            let parts = split_sequence(output, b"\x1b[");
            for rest in parts.iter().skip(1) {
                let end = match index_of(rest, b'm') {
                    Some(end) => end,
                    None => break, // sequence truncated by end of buffer
                };
                let params = &rest[..end];
                if params == b"0"
                    && end + 1 < rest.len()
                    && rest[end + 1] == b'\r'
                {
                    continue;
                }

                let mut attrs: usize = 0;
                let param_strs: Vec<&[u8]> = params.split(|b| *b == b';').collect();
                let mut p = param_strs.into_iter();
                while let Some(param) = p.next() {
                    let v = std::str::from_utf8(param).unwrap().parse::<u8>().unwrap();
                    if v == 0 {
                        assert_eq!(0, attrs);
                    }
                    if v == 38 || v == 48 {
                        let mode = std::str::from_utf8(p.next().unwrap()).unwrap().parse::<u8>().unwrap();
                        let skip = match mode {
                            5 => 1,
                            2 => 3,
                            _ => panic!("unexpected color mode"),
                        };
                        for _ in 0..skip {
                            let _ = p.next().unwrap();
                        }
                    }
                    attrs += 1;
                }
                assert_eq!(n, attrs);
                seqs += 1;
            }
            assert!(seqs > 100);
        }
    }

    // Upstream test: "Styled unicode output".
    #[test]
    fn styled_unicode_output() {
        let impl_ = Styled::create(Options {
            seed: Some(1),
            weight_two: 1.0,
            weight_three: 1.0,
            weight_four: 1.0,
            grapheme_rate: 0.25,
            ..Options::default()
        })
        .unwrap();
        let rand = Random::init(1);
        let mut buf = [0u8; 16384];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, rand).unwrap();
        let output = writer.buffered();

        assert!(index_of(output, 0x1B).is_none());
        let mut end = output.len();
        while end > 0 && (output[end - 1] & 0xC0) == 0x80 {
            end -= 1;
        }
        if end > 0 && output[end - 1] >= 0xC0 {
            end -= 1;
        }
        assert!(std::str::from_utf8(&output[..end]).is_ok());
    }

    // Upstream test: "Styled invalid options".
    #[test]
    fn styled_invalid_options() {
        assert_eq!(
            Err(InvalidValue),
            Styled::create(Options { style_rate: 1.5, ..Options::default() })
        );
        assert_eq!(
            Err(InvalidValue),
            Styled::create(Options { weight_one: 0.0, ..Options::default() })
        );
        assert_eq!(
            Err(InvalidValue),
            Styled::create(Options { line_min: 0, ..Options::default() })
        );
        assert_eq!(
            Err(InvalidValue),
            Styled::create(Options { sgr_attrs: 0, ..Options::default() })
        );
        assert_eq!(
            Err(InvalidValue),
            Styled::create(Options { sgr_attrs: 5, ..Options::default() })
        );
    }
}
