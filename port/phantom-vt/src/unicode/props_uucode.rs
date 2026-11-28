// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/unicode/props_uucode.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Property lookup from the pinned uucode data plus the table generator.
//! Mirrors upstream `src/unicode/props_uucode.zig`.

use super::lut::{self, Context, Generator};
use super::props::{GraphemeBreakNoControl, Properties};

/// Raw fixture data dumped from uucode 0.2.0 at the pinned commit using
/// Ghostty's `src/build/uucode_config.zig`. See `data/FIXTURE.md`.
pub(crate) mod fixture {
    use super::GraphemeBreakNoControl;

    const N: usize = 0x110000;
    static DATA: &[u8] = include_bytes!("data/uucode_fixtures.bin");

    #[inline]
    fn field(cp: u32, offset: usize) -> u8 {
        DATA[offset + cp as usize]
    }

    #[inline]
    pub(crate) fn width(cp: u32) -> u8 {
        field(cp, 0)
    }

    #[inline]
    pub(crate) fn is_symbol(cp: u32) -> bool {
        field(cp, N) != 0
    }

    #[inline]
    pub(crate) fn wcwidth_zero_in_grapheme(cp: u32) -> bool {
        field(cp, N * 2) != 0
    }

    #[inline]
    pub(crate) fn grapheme_break(cp: u32) -> GraphemeBreakNoControl {
        GraphemeBreakNoControl::from_u8(field(cp, N * 3))
    }

    #[inline]
    pub(crate) fn is_emoji_vs_base(cp: u32) -> bool {
        field(cp, N * 4) != 0
    }

    /// Ghostty's precomputed grapheme-break values, byte-identical to the
    /// `uucode.grapheme.computeGraphemeBreakNoControl` output.
    #[inline]
    pub(crate) fn precompute(index: usize) -> u8 {
        DATA[N * 5 + index]
    }
}

/// `props_uucode.zig:8-36`.
pub fn get(cp: u32) -> Properties {
    if cp > 0x10FFFF {
        return Properties::new(1, true, GraphemeBreakNoControl::Other, false);
    }

    let grapheme_break = fixture::grapheme_break(cp);
    Properties::new(
        fixture::width(cp),
        // uucode marks the skin tone modifiers (U+1F3FB..U+1F3FF) as zero
        // width inside a cluster; Ghostty clears the flag so
        // `graphemeWidthEffect` widens the cluster (props_uucode.zig:19-30).
        fixture::wcwidth_zero_in_grapheme(cp) && grapheme_break != GraphemeBreakNoControl::EmojiModifier,
        grapheme_break,
        fixture::is_emoji_vs_base(cp),
    )
}

struct Gen;

impl Context<Properties> for Gen {
    fn get(&self, cp: u32) -> Result<Properties, lut::Error> {
        Ok(get(cp))
    }

    fn eql(a: &Properties, b: &Properties) -> bool {
        Properties::eql(*a, *b)
    }
}

/// `props_uucode.zig:38-76`: the `props-unigen` binary, writing the generated
/// Zig table to `out` (stdout upstream).
pub fn main(out: &mut impl std::io::Write) -> std::io::Result<()> {
    let gen = Generator::<Properties, Gen>::new(Gen);
    let t = gen
        .generate()
        .map_err(|e| std::io::Error::other(format!("table generation failed: {e:?}")))?;
    t.write_zig(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unicode::props_table;

    // upstream test: "unicode props: tables match uucode"
    // (props_uucode.zig:78-97). The upstream `valgrind` skip is an environment
    // guard only; the comparison cases and bounds are ported 1:1.
    #[test]
    fn unicode_props_tables_match_uucode() {
        let table = props_table::TABLE;

        const MIN: u32 = 0xFF + 1; // start outside ascii
        const MAX: u32 = 0x10FFFF + 1;
        for cp in MIN..MAX {
            let t = table.get(cp).width();
            let uu = if cp > 0x10FFFF {
                1
            } else {
                fixture::width(cp)
            };
            assert_eq!(t, uu, "mismatch cp=U+{:x} t={} uu={}", cp, t, uu);
        }
    }
}
