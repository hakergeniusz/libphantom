// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/crc32c.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! CRC32C (iSCSI / Castagnoli) ported from upstream/src/crc32c.zig.
//!
//! Upstream selects a hardware backend (aarch64 CRC / x86_64 SSE4.2) at
//! comptime and falls back to a slicing-by-16 software backend. The result is
//! identical across backends. Per "correctness first" (perf cards are W3),
//! this port implements the software backend in full; the hardware step is
//! intentionally not wired up here. The reference used by the upstream tests
//! (`std.hash.crc.Generic`) is mirrored by the scalar bitwise implementation
//! below, which computes the same parameter set.

const REFLECTED_POLY: u32 = 0x82F6_3B78;
const SLICES: usize = 16;
const MULTI_STREAM_THRESHOLD: usize = 4096;

/// Streaming CRC32C with the same interface shape as `std.hash.crc` types.
pub struct Crc32c {
    pub crc: u32,
}

impl Crc32c {
    pub fn init() -> Crc32c {
        Crc32c { crc: 0xFFFF_FFFF }
    }

    pub fn update(&mut self, bytes: &[u8]) {
        self.crc = Software::update(self.crc, bytes);
    }

    pub fn r#final(self) -> u32 {
        self.crc ^ 0xFFFF_FFFF
    }

    pub fn hash(bytes: &[u8]) -> u32 {
        let mut c = Crc32c::init();
        c.update(bytes);
        c.r#final()
    }
}

/// The portable software backend (upstream `const Software`).
pub struct Software;

impl Software {
    const fn make_tables() -> [[u32; 256]; SLICES] {
        let mut result = [[0u32; 256]; SLICES];
        let mut n = 0;
        while n < 256 {
            let mut crc = n as u32;
            let mut i = 0;
            while i < 8 {
                crc = (crc >> 1) ^ (REFLECTED_POLY.wrapping_mul(crc & 1));
                i += 1;
            }
            result[0][n] = crc;
            n += 1;
        }
        let mut i = 1;
        while i < SLICES {
            let mut n = 0;
            while n < 256 {
                let prev = result[i - 1][n];
                result[i][n] = (prev >> 8) ^ result[0][(prev & 0xFF) as usize];
                n += 1;
            }
            i += 1;
        }
        result
    }

    const fn mat_times_vec(mat: &[u32; 32], vec: u32) -> u32 {
        let mut sum = 0u32;
        let mut v = vec;
        let mut i = 0;
        while v != 0 {
            if v & 1 != 0 {
                sum ^= mat[i];
            }
            v >>= 1;
            i += 1;
        }
        sum
    }

    const fn make_matrices() -> [[u32; 32]; 32] {
        let mut matrices = [[0u32; 32]; 32];
        let mut previous = [0u32; 32];
        let mut i = 0;
        while i < 32 {
            let unit: u32 = 1 << i;
            previous[i] = (unit >> 8) ^ TABLES[0][(unit & 0xFF) as usize];
            i += 1;
        }
        matrices[0] = previous;
        let mut k = 1;
        while k < 64 {
            let mut squared = [0u32; 32];
            let mut i = 0;
            while i < 32 {
                squared[i] = Self::mat_times_vec(&previous, previous[i]);
                i += 1;
            }
            previous = squared;
            if k % 2 == 0 {
                matrices[k / 2] = squared;
            }
            k += 1;
        }
        matrices
    }

    const fn fold_block(words: &[u32; 4]) -> u32 {
        let mut crc = 0u32;
        let mut w = 0;
        while w < 4 {
            let word = words[w];
            let base = SLICES - 1 - w * 4;
            crc ^= TABLES[base][(word & 0xFF) as usize]
                ^ TABLES[base - 1][((word >> 8) & 0xFF) as usize]
                ^ TABLES[base - 2][((word >> 16) & 0xFF) as usize]
                ^ TABLES[base - 3][(word >> 24) as usize];
            w += 1;
        }
        crc
    }

    const fn fold_chunk(bytes: &[u8], offset: usize, crc: u32) -> u32 {
        let mut words = [0u32; 4];
        let mut w = 0;
        while w < 4 {
            let j = offset + w * 4;
            words[w] = u32::from_le_bytes([bytes[j], bytes[j + 1], bytes[j + 2], bytes[j + 3]]);
            w += 1;
        }
        words[0] ^= crc;
        Self::fold_block(&words)
    }

    fn zero_shift(state: u32, len: usize) -> u32 {
        let mut s = state;
        let mut remaining = len;
        let mut k = 0;
        while remaining != 0 {
            if remaining & 1 != 0 {
                let mat = &ZERO_SHIFT_MATRICES[k / 2];
                s = Self::mat_times_vec(mat, s);
                if k % 2 != 0 {
                    s = Self::mat_times_vec(mat, s);
                }
            }
            remaining >>= 1;
            k += 1;
        }
        s
    }

    fn update_single(initial: u32, bytes: &[u8]) -> u32 {
        let mut crc = initial;
        let mut i = 0;
        while i + SLICES <= bytes.len() {
            crc = Self::fold_chunk(bytes, i, crc);
            i += SLICES;
        }
        for &byte in &bytes[i..] {
            crc = (crc >> 8) ^ TABLES[0][((crc ^ byte as u32) & 0xFF) as usize];
        }
        crc
    }

    fn update_multi(initial: u32, bytes: &[u8]) -> u32 {
        // Both leading parts are block multiples so the interleaved loop
        // needs no tail handling; the third part absorbs the remainder.
        let part = (bytes.len() / 3) & !(SLICES - 1);
        let p0 = &bytes[0..part];
        let p1 = &bytes[part..2 * part];
        let p2 = &bytes[2 * part..];

        let mut s0 = initial;
        let mut s1 = 0u32;
        let mut s2 = 0u32;
        let mut i = 0;
        while i + SLICES <= part {
            s0 = Self::fold_chunk(p0, i, s0);
            s1 = Self::fold_chunk(p1, i, s1);
            s2 = Self::fold_chunk(p2, i, s2);
            i += SLICES;
        }
        s2 = Self::update_single(s2, &p2[part..]);

        let s01 = s1 ^ Self::zero_shift(s0, p1.len());
        s2 ^ Self::zero_shift(s01, p2.len())
    }

    pub fn update(initial: u32, bytes: &[u8]) -> u32 {
        if bytes.len() >= MULTI_STREAM_THRESHOLD {
            Self::update_multi(initial, bytes)
        } else {
            Self::update_single(initial, bytes)
        }
    }
}

const TABLES: [[u32; 256]; SLICES] = Software::make_tables();
const ZERO_SHIFT_MATRICES: [[u32; 32]; 32] = Software::make_matrices();

/// Bitwise reference for the same parameter set (mirrors upstream's
/// `std.hash.crc.Generic` reference). `update` takes/returns the *internal*
/// state, exactly like the Zig reference's `.crc` field.
struct Reference(u32);

impl Reference {
    // Upstream's `Generic` params use polynomial 0x1edc6f41 with
    // reflect_input=true; the reflected bit order folds with the reversed
    // polynomial 0x82f63b78, which is what the loop below needs.
    const POLY: u32 = REFLECTED_POLY;

    fn init() -> Self {
        Reference(0xFFFF_FFFF)
    }

    fn update(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 ^= byte as u32;
            for _ in 0..8 {
                self.0 = if self.0 & 1 != 0 {
                    (self.0 >> 1) ^ Self::POLY
                } else {
                    self.0 >> 1
                };
            }
        }
    }

    fn hash(bytes: &[u8]) -> u32 {
        let mut r = Reference::init();
        r.update(bytes);
        r.0 ^ 0xFFFF_FFFF
    }
}

/// Deterministic PRNG used only by the ported test blocks. It reproduces the
/// shape of upstream's `DefaultPrng` (`SplitMix64` seed + `Xoshiro256**`), so
/// the same byte streams are produced and the tests keep identical cases.
struct Prng {
    s: [u64; 4],
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Prng {
    fn init(seed: u64) -> Self {
        let mut s = seed;
        Prng {
            s: [
                splitmix64(&mut s),
                splitmix64(&mut s),
                splitmix64(&mut s),
                splitmix64(&mut s),
            ],
        }
    }

    fn next_u64(&mut self) -> u64 {
        let result = self.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    fn bytes(&mut self, buf: &mut [u8]) {
        for chunk in buf.chunks_mut(8) {
            let v = self.next_u64().to_le_bytes();
            chunk.copy_from_slice(&v[..chunk.len()]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "software slicing matches the standard library"
    #[test]
    fn software_slicing_matches_the_standard_library() {
        let mut bytes = [0u8; 512 + 19];
        Prng::init(0x511C).bytes(&mut bytes);

        for len in 0..=64 {
            for offset in 0..4 {
                let input = &bytes[offset..offset + len];
                let mut reference = Reference::init();
                reference.update(input);
                assert_eq!(reference.0, Software::update(0xFFFF_FFFF, input));
            }
        }

        let long = &bytes[0..512];
        let mut reference = Reference::init();
        reference.update(long);
        for split in [0usize, 1, 15, 16, 17, 100, 511, 512] {
            let first = Software::update(0xFFFF_FFFF, &long[0..split]);
            assert_eq!(reference.0, Software::update(first, &long[split..]));
        }
    }

    // upstream test: "software multi-stream matches the standard library"
    #[test]
    fn software_multi_stream_matches_the_standard_library() {
        let mut bytes = [0u8; 96 * 1024];
        Prng::init(0x3517_1A3B).bytes(&mut bytes);

        for len in [
            MULTI_STREAM_THRESHOLD - 1,
            MULTI_STREAM_THRESHOLD,
            MULTI_STREAM_THRESHOLD + 1,
            MULTI_STREAM_THRESHOLD + 97,
            12 * 1024,
            64 * 1024 + 31,
            bytes.len(),
        ] {
            let input = &bytes[0..len];
            let mut reference = Reference::init();
            reference.update(input);
            assert_eq!(reference.0, Software::update(0xFFFF_FFFF, input));

            let first = Software::update(0xFFFF_FFFF, &input[0..len / 2]);
            assert_eq!(reference.0, Software::update(first, &input[len / 2..]));
        }
    }

    // upstream test: "matches the check value"
    #[test]
    fn matches_the_check_value() {
        assert_eq!(0xE306_9283, Crc32c::hash(b"123456789"));
    }

    // upstream test: "matches the standard library at every length and split"
    #[test]
    fn matches_the_standard_library_at_every_length_and_split() {
        let mut bytes = [0u8; 259];
        Prng::init(0xC5C3_2C).bytes(&mut bytes);

        for len in 0..=bytes.len() {
            let input = &bytes[0..len];
            assert_eq!(Reference::hash(input), Crc32c::hash(input));

            let mut split = Crc32c::init();
            split.update(&input[0..len / 3]);
            split.update(&input[len / 3..len - len / 3]);
            split.update(&input[len - len / 3..]);
            assert_eq!(Reference::hash(input), split.r#final());
        }
    }

    // upstream test: "matches the standard library at every alignment"
    #[test]
    fn matches_the_standard_library_at_every_alignment() {
        let mut bytes = [0u8; 64 + 16];
        Prng::init(0xA11C).bytes(&mut bytes);

        for offset in 0..16 {
            let input = &bytes[offset..offset + 64];
            assert_eq!(Reference::hash(input), Crc32c::hash(input));
        }
    }
}
