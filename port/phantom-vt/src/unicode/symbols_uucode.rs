// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/unicode/symbols_uucode.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `is_symbol` generator and table parity test.
//! Mirrors upstream `src/unicode/symbols_uucode.zig`.

use super::lut::{self, Context, Generator};
use super::props_uucode::fixture;

/// `symbols_uucode.zig:5-46` (`uucode.get(.is_symbol, cp)`).
pub fn get(cp: u32) -> bool {
    if cp > 0x10FFFF {
        false
    } else {
        fixture::is_symbol(cp)
    }
}

struct Gen;

impl Context<bool> for Gen {
    fn get(&self, cp: u32) -> Result<bool, lut::Error> {
        Ok(get(cp))
    }

    fn eql(a: &bool, b: &bool) -> bool {
        a == b
    }
}

/// `symbols_uucode.zig:6-46`: the `symbols-unigen` binary.
pub fn main(out: &mut impl std::io::Write) -> std::io::Result<()> {
    let gen = Generator::<bool, Gen>::new(Gen);
    let t = gen
        .generate()
        .map_err(|e| std::io::Error::other(format!("table generation failed: {e:?}")))?;
    t.write_zig(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unicode::symbols_table;

    // upstream test: "unicode symbols: tables match uucode"
    // (symbols_uucode.zig:48-66). Same loop bound (0..maxInt(u21)) and cases.
    #[test]
    fn unicode_symbols_tables_match_uucode() {
        let table = symbols_table::TABLE;

        for cp in 0..0x10FFFFu32 {
            let t = table.get(cp);
            let uu = if cp > 0x10FFFF {
                false
            } else {
                fixture::is_symbol(cp)
            };
            assert_eq!(t, uu, "mismatch cp=U+{:x} t={} uu={}", cp, t, uu);
        }
    }
}
