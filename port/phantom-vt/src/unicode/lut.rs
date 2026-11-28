// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/unicode/lut.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Three-level lookup table generator and runtime reader.
//! Based on the algorithm described at
//! https://here-be-braces.com/fast-lookup-of-unicode-properties/
//! (upstream `src/unicode/lut.zig:5-6`).

use std::marker::PhantomData;

use super::props::Properties;

#[allow(non_upper_case_globals)]
pub const block_size: usize = 256;
type Block = [u16; block_size];

/// `lut.zig:17-128`: generates a three-level lookup table from a context that
/// maps a codepoint to an element. The generated arrays are normally codegen'd
/// and reloaded (as the `props_table` / `symbols_table` modules do).
pub trait Context<Elem> {
    fn get(&self, cp: u32) -> Result<Elem, Error>;
    fn eql(a: &Elem, b: &Elem) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    BlockTooLarge,
    Stage2TooLarge,
    Lookup,
}

/// Owned result of `Generator::generate`, mirroring `lut.Tables(Elem)` with
/// `[]const u16` / `[]const Elem` slices.
#[derive(Debug, Clone)]
pub struct OwnedTables<Elem> {
    pub stage1: Vec<u16>,
    pub stage2: Vec<u16>,
    pub stage3: Vec<Elem>,
}

impl<Elem: Copy> OwnedTables<Elem> {
    /// `lut.zig:141-145`.
    #[inline]
    pub fn get(&self, cp: u32) -> Elem {
        let high = (cp >> 8) as usize;
        let low = (cp & 0xFF) as usize;
        self.stage3[self.stage2[self.stage1[high] as usize + low] as usize]
    }

    /// `lut.zig:150-186`. Elements with a custom `format` (Properties) are
    /// printed with it, all others with `Display`.
    pub fn write_zig(&self, out: &mut impl std::io::Write) -> std::io::Result<()>
    where
        Elem: FormatElem,
    {
        writeln!(out, "//! This file is auto-generated. Do not edit.\n")?;
        writeln!(out, "pub fn Tables(comptime Elem: type) type {{")?;
        writeln!(out, "    return struct {{")?;
        writeln!(out, "pub const stage1: [{}]u16 = .{{", self.stage1.len())?;
        for entry in &self.stage1 {
            write!(out, "{},", entry)?;
        }
        writeln!(out, "\n}};\n")?;
        writeln!(out, "pub const stage2: [{}]u16 = .{{", self.stage2.len())?;
        for entry in &self.stage2 {
            write!(out, "{},", entry)?;
        }
        writeln!(out, "}};")?;
        writeln!(out, "\npub const stage3: [{}]Elem = .{{", self.stage3.len())?;
        for entry in &self.stage3 {
            write!(out, "{},", entry.format_elem())?;
        }
        writeln!(out, "\n}};\n    }};\n}}")?;
        Ok(())
    }
}

/// How an element is rendered by `write_zig`: Zig uses `Properties.format`
/// for structs that declare it and plain formatting for everything else.
pub trait FormatElem {
    fn format_elem(&self) -> String;
}

impl FormatElem for bool {
    fn format_elem(&self) -> String {
        self.to_string()
    }
}

impl FormatElem for Properties {
    fn format_elem(&self) -> String {
        let mut s = String::new();
        self.format(&mut s).expect("writing to a String cannot fail");
        s
    }
}

pub struct Generator<Elem, Ctx> {
    pub ctx: Ctx,
    _elem: PhantomData<Elem>,
}

impl<Elem, Ctx> Generator<Elem, Ctx> {
    pub const fn new(ctx: Ctx) -> Self {
        Self {
            ctx,
            _elem: PhantomData,
        }
    }
}

impl<Elem: Copy, Ctx: Context<Elem>> Generator<Elem, Ctx> {
    /// `lut.zig:51-126`. Mirror the upstream algorithm exactly: for each of
    /// the 0x110000 codepoints find (or append) a stage3 element, fill the
    /// 256-entry block, deduplicate blocks into stage2, and append the block
    /// index to stage1.
    pub fn generate(&self) -> Result<OwnedTables<Elem>, Error> {
        let mut blocks_map = std::collections::HashMap::<Block, u16>::new();
        let mut stage1: Vec<u16> = Vec::with_capacity(8192);
        let mut stage2: Vec<u16> = Vec::with_capacity(32000);
        let mut stage3: Vec<Elem> = Vec::with_capacity(64);

        let mut block: Block = [0; block_size];
        let mut block_len: usize = 0;
        for cp in 0..=0x10FFFFu32 {
            let elem = self.ctx.get(cp)?;
            let block_idx = if let Some(i) = stage3.iter().position(|item| Ctx::eql(item, &elem)) {
                i
            } else {
                let idx = stage3.len();
                stage3.push(elem);
                idx
            };

            block[block_len] = u16::try_from(block_idx).map_err(|_| Error::BlockTooLarge)?;
            block_len += 1;

            if block_len < block_size && cp != 0x10FFFF {
                continue;
            }
            if block_len < block_size {
                block[block_len..block_size].fill(0);
            }

            let stage2_idx = match blocks_map.get(&block) {
                Some(&idx) => idx,
                None => {
                    let idx = u16::try_from(stage2.len()).map_err(|_| Error::Stage2TooLarge)?;
                    for entry in &block[0..block_len] {
                        stage2.push(*entry);
                    }
                    blocks_map.insert(block, idx);
                    idx
                }
            };
            stage1.push(stage2_idx);
            block_len = 0;
        }

        assert!(stage1.len() <= u16::MAX as usize);
        assert!(stage2.len() <= u16::MAX as usize);
        assert!(stage3.len() <= u16::MAX as usize);

        Ok(OwnedTables {
            stage1,
            stage2,
            stage3,
        })
    }
}

/// `lut.zig:132-188` with fixed-size generated arrays. The static tables are
/// byte-identical copies of the pinned generator output.
#[derive(Debug, Clone, Copy)]
pub struct Tables<'a, Elem: Copy, const S1: usize, const S2: usize, const S3: usize> {
    pub stage1: &'a [u16; S1],
    pub stage2: &'a [u16; S2],
    pub stage3: &'a [Elem; S3],
}

impl<'a, Elem: Copy, const S1: usize, const S2: usize, const S3: usize>
    Tables<'a, Elem, S1, S2, S3>
{
    pub const fn new(
        stage1: &'a [u16; S1],
        stage2: &'a [u16; S2],
        stage3: &'a [Elem; S3],
    ) -> Self {
        Self {
            stage1,
            stage2,
            stage3,
        }
    }

    /// `lut.zig:141-145`: stage3[stage2[stage1[cp >> 8] + (cp & 0xFF)]].
    #[inline]
    pub fn get(&self, cp: u32) -> Elem {
        let high = (cp >> 8) as usize;
        let low = (cp & 0xFF) as usize;
        self.stage3[self.stage2[self.stage1[high] as usize + low] as usize]
    }
}
