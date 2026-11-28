// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/fastprint.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Ported from upstream/src/fastprint.zig. The Zig `switch (T)` over `u8`/`u21`
//! becomes a sealed trait with one impl per supported type (D11 section 3).

/// Types supported by `printDecimal`, mirroring upstream's `switch (T)` arms.
pub trait Decimal {
    fn print_decimal(self, buf: &mut [u8]) -> usize;
}

impl Decimal for u8 {
    fn print_decimal(self, buf: &mut [u8]) -> usize {
        let v = self;
        if v >= 100 {
            buf[0] = b'0' + v / 100;
            let rem = v % 100;
            buf[1] = b'0' + rem / 10;
            buf[2] = b'0' + rem % 10;
            return 3;
        }
        if v >= 10 {
            buf[0] = b'0' + v / 10;
            buf[1] = b'0' + v % 10;
            return 2;
        }
        buf[0] = b'0' + v;
        1
    }
}

impl Decimal for u21 {
    fn print_decimal(self, buf: &mut [u8]) -> usize {
        // Maximum u21 is 2097151: at most 7 digits.
        let mut tmp = [0u8; 7];
        let mut val: u32 = self.0;
        let mut i = tmp.len();
        loop {
            i -= 1;
            tmp[i] = b'0' + (val % 10) as u8;
            val /= 10;
            if val == 0 {
                break;
            }
        }
        let n = tmp.len() - i;
        buf[..n].copy_from_slice(&tmp[i..]);
        n
    }
}

/// Newtype for Zig's `u21` (21-bit unsigned integer). The name is kept
/// verbatim from upstream rather than renamed to `U21`.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct u21(pub u32);

impl u21 {
    pub const MAX: u32 = 0x1F_FFFF;
}

/// Print a decimal value into `buf` and return the number of bytes written.
/// The buffer must be large enough (upstream contract).
pub fn printDecimal<T: Decimal>(buf: &mut [u8], v: T) -> usize {
    v.print_decimal(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "printDecimal" (bare-identifier form) @ pinned sha
    #[test]
    fn printDecimal() {
        let mut buf = [0u8; 16];

        // u8: exercise 1, 2, and 3 digit values including boundaries.
        const U8_CASES: [u8; 7] = [0, 1, 9, 10, 99, 100, 255];
        for v in U8_CASES {
            let expected = v.to_string();
            let len = super::printDecimal(&mut buf, v);
            assert_eq!(expected.as_bytes(), &buf[0..len]);
        }

        // u21: exercise digit count boundaries up to the maximum.
        const U21_CASES: [u32; 7] = [0, 9, 10, 128, 65535, 1114111, u21::MAX];
        for v in U21_CASES {
            let expected = v.to_string();
            let len = super::printDecimal(&mut buf, u21(v));
            assert_eq!(expected.as_bytes(), &buf[0..len]);
        }
    }
}
