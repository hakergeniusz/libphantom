// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/quirks_memset.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Ported from upstream/src/quirks_memset.zig (the C `memset` override).
//!
//! Upstream only exports its hand-vectorized `memset` on targets without a
//! fast libc (not x86_64/Darwin/glibc), and on aarch64 adds a `dc zva` path
//! for large zero fills. On this Linux/x86_64 host the upstream export is
//! disabled entirely and glibc's `memset` is used, so the Rust port uses
//! `std::ptr::write_bytes` (identical observable semantics: low byte of the
//! fill value, null destination allowed when len == 0). The aarch64-only
//! `dc zva` accelerated loop is intentionally not wired up; correctness is
//! unchanged and perf work belongs to a W3 card.

/// `min(128, 2 * std.simd.suggestVectorLength(u8))` at baseline (16-byte SIMD)
/// used by upstream's small/vector path boundary.
const VEC_BYTES: usize = 32;

/// Upstream `zva_threshold`: only used by the aarch64 `dc zva` path.
const ZVA_THRESHOLD: usize = 16_384;

/// Fill `len` bytes at `dst` with `value`, returning the original pointer.
/// Mirrors the C ABI shape kept by the W0 seam; W2 owns the actual export.
pub fn memset(dst: *mut u8, len: usize, value: u8) -> *mut u8 {
    // SAFETY: caller supplies a writable region of at least `len` bytes,
    // matching the C memset contract. `write_bytes` is the same operation.
    unsafe {
        if len != 0 {
            std::ptr::write_bytes(dst, value, len);
        }
    }
    dst
}

/// Model of the C `memset` entry point whose fill argument is an `int`;
/// only its low byte is used, matching upstream's `@truncate(@as(c_uint, @bitCast(c)))`.
pub fn memset_c(dst: *mut u8, c: i32, len: usize) -> *mut u8 {
    memset(dst, len, (c as u32) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "memset"
    #[test]
    fn memset() {
        // A buffer larger than anything the small/vector paths special case,
        // with room for offset (alignment) variations. Guard bytes around
        // the fill region must remain untouched.
        let mut buf = [0u8; 4 * VEC_BYTES + 33];
        for offset in 0..=VEC_BYTES {
            for len in 0..buf.len() - offset {
                for c in [0x00u8, 0x5C, 0xFF] {
                    buf.fill(0xAA);
                    {
                        let region = &mut buf[offset..offset + len];
                        let ret = super::memset(region.as_mut_ptr(), len, c);
                        assert_eq!(region.as_ptr(), ret);
                    }
                    assert!(buf[0..offset].iter().all(|&b| b == 0xAA));
                    assert!(buf[offset..offset + len].iter().all(|&b| b == c));
                    assert!(buf[offset + len..].iter().all(|&b| b == 0xAA));
                }
            }
        }

        // Zero length must not touch memory and must tolerate null.
        assert_eq!(super::memset(std::ptr::null_mut(), 0, 0x11), std::ptr::null_mut());
        let mut one = [0xAAu8];
        super::memset(one.as_mut_ptr(), 0, 0x11);
        assert_eq!(one[0], 0xAA);
    }

    // upstream test: "memset truncates C int fill value"
    #[test]
    fn memset_truncates_c_int_fill_value() {
        let mut buf = [0u8; 4];
        memset_c(buf.as_mut_ptr(), -1, buf.len());
        assert!(buf.iter().all(|&b| b == 0xFF));

        memset_c(buf.as_mut_ptr(), 0x1234, buf.len());
        assert!(buf.iter().all(|&b| b == 0x34));
    }

    // upstream test: "memset large zero fills (dc zva path)"
    #[test]
    fn memset_large_zero_fills_dc_zva_path() {
        // Sizes at and around the ZVA threshold, with a guard byte on each
        // side and every offset within a cacheline.
        let mut buf = vec![0u8; 2 * ZVA_THRESHOLD + 66];
        for len in [
            ZVA_THRESHOLD - 1,
            ZVA_THRESHOLD,
            ZVA_THRESHOLD + 63,
            2 * ZVA_THRESHOLD,
        ] {
            for offset in 0..65 {
                buf.fill(0xAA);
                let start = 1 + offset;
                super::memset(buf[start..].as_mut_ptr(), len, 0x00);
                assert!(buf[0..start].iter().all(|&b| b == 0xAA));
                assert!(buf[start..start + len].iter().all(|&b| b == 0));
                assert!(buf[start + len..].iter().all(|&b| b == 0xAA));
            }
        }

        // Nonzero fills of ZVA-eligible sizes must not take the ZVA path
        // (it can only write zeroes).
        buf.fill(0xAA);
        super::memset(buf[1..].as_mut_ptr(), ZVA_THRESHOLD, 0x5C);
        assert_eq!(buf[0], 0xAA);
        assert!(buf[1..1 + ZVA_THRESHOLD].iter().all(|&b| b == 0x5C));
        assert_eq!(buf[1 + ZVA_THRESHOLD], 0xAA);
    }
}
