// SPDX-License-Identifier: MIT
// Upstream: src/terminal/charsets.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Supported charsets and their ASCII mapping tables.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Charset {
    Utf8 = 0,
    Ascii = 1,
    British = 2,
    DecSpecial = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharsetSlot { G0, G1, G2, G3 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharsetActiveSlot { GL, GR }

pub const TABLE_LEN: usize = 256;

const fn init_table() -> [u16; TABLE_LEN] {
    let mut result = [0u16; TABLE_LEN];
    let mut i = 0;
    while i < TABLE_LEN { result[i] = i as u16; i += 1; }
    result
}

pub const ASCII_TABLE: [u16; TABLE_LEN] = init_table();

const fn british_table() -> [u16; TABLE_LEN] {
    let mut tbl = init_table();
    tbl[0x23] = 0x00a3;
    tbl
}
pub const BRITISH_TABLE: [u16; TABLE_LEN] = british_table();

const fn dec_special_table() -> [u16; TABLE_LEN] {
    let mut tbl = init_table();
    tbl[0x60] = 0x25C6;
    tbl[0x61] = 0x2592;
    tbl[0x62] = 0x2409;
    tbl[0x63] = 0x240C;
    tbl[0x64] = 0x240D;
    tbl[0x65] = 0x240A;
    tbl[0x66] = 0x00B0;
    tbl[0x67] = 0x00B1;
    tbl[0x68] = 0x2424;
    tbl[0x69] = 0x240B;
    tbl[0x6a] = 0x2518;
    tbl[0x6b] = 0x2510;
    tbl[0x6c] = 0x250C;
    tbl[0x6d] = 0x2514;
    tbl[0x6e] = 0x253C;
    tbl[0x6f] = 0x23BA;
    tbl[0x70] = 0x23BB;
    tbl[0x71] = 0x2500;
    tbl[0x72] = 0x23BC;
    tbl[0x73] = 0x23BD;
    tbl[0x74] = 0x251C;
    tbl[0x75] = 0x2524;
    tbl[0x76] = 0x2534;
    tbl[0x77] = 0x252C;
    tbl[0x78] = 0x2502;
    tbl[0x79] = 0x2264;
    tbl[0x7a] = 0x2265;
    tbl[0x7b] = 0x03C0;
    tbl[0x7c] = 0x2260;
    tbl[0x7d] = 0x00A3;
    tbl[0x7e] = 0x00B7;
    tbl
}
pub const DEC_SPECIAL_TABLE: [u16; TABLE_LEN] = dec_special_table();

/// Mirrors upstream `table(set)`; `Utf8` has no table and panics when asked.
pub fn table(set: Charset) -> &'static [u16; TABLE_LEN] {
    match set {
        Charset::British => &BRITISH_TABLE,
        Charset::DecSpecial => &DEC_SPECIAL_TABLE,
        Charset::Ascii => &ASCII_TABLE,
        Charset::Utf8 => unreachable!("utf8 has no charset table"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: anonymous test (all non-utf8 tables are 256 entries)
    #[test]
    fn charset_tables_are_256_entries() {
        for set in [Charset::Utf8, Charset::Ascii, Charset::British, Charset::DecSpecial] {
            if set == Charset::Utf8 { continue; }
            assert_eq!(table(set).len(), 256);
        }
    }
}
