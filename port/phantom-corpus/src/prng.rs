// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Port date: 2026-11-28
//! Support module: Rust mirror of Zig 0.17 `std.Random.DefaultPrng`
//! (Xoshiro256++ seeded by SplitMix64) at the pinned upstream sha.
//! Kept here so seeded synthetic corpora are byte-identical to upstream.
//! Upstream references: `std/Random/Xoshiro256.zig`, `std/Random/SplitMix64.zig`,
//! `std/Random.zig` from the pinned Zig 0.17 toolchain.

/// Mirrors `std.Random.DefaultPrng` (Xoshiro256++).
#[derive(Debug, Clone)]
pub struct Prng {
    s: [u64; 4],
}

impl Prng {
    /// `std.Random.DefaultPrng.init(seed)`.
    pub fn init(seed: u64) -> Prng {
        let mut splitmix = SplitMix64 { s: seed };
        Prng {
            s: [
                splitmix.next(),
                splitmix.next(),
                splitmix.next(),
                splitmix.next(),
            ],
        }
    }

    /// Xoshiro256++ next output.
    pub fn next_u64(&mut self) -> u64 {
        let result = self.s[0].wrapping_add(self.s[3]).rotate_left(23).wrapping_add(self.s[0]);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    /// `std.Random.bytes`: complete 8-byte segments use little-endian bytes,
    /// the tail cuts the stream (one extra output for fewer than 8 bytes).
    pub fn bytes(&mut self, buf: &mut [u8]) {
        let mut i = 0;
        let aligned_len = buf.len() - (buf.len() & 7);
        while i < aligned_len {
            let mut n = self.next_u64();
            for j in 0..8 {
                buf[i + j] = n as u8;
                n >>= 8;
            }
            i += 8;
        }
        if i != buf.len() {
            let mut n = self.next_u64();
            while i < buf.len() {
                buf[i] = n as u8;
                n >>= 8;
                i += 1;
            }
        }
    }

    fn mask(bits: u32) -> u64 {
        if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 }
    }

    /// `std.Random.int(T)` for an unsigned `bits`-wide integer.
    fn int_bits(&mut self, bits: u32) -> u64 {
        let nbytes = ((bits + 7) / 8) as usize;
        let mut raw = [0u8; 8];
        self.bytes(&mut raw[..nbytes]);
        u64::from_le_bytes(raw) & Self::mask(bits)
    }

    /// `std.Random.boolean` == `int(u1) != 0`.
    pub fn boolean(&mut self) -> bool {
        self.int_bits(1) != 0
    }

    /// `std.Random.float(f64)`: 52-bit mantissa with an unbiased exponent.
    pub fn float64(&mut self) -> f64 {
        let rand = self.next_u64();
        let mut rand_lz = rand.leading_zeros() as u64;
        if rand_lz >= 12 {
            rand_lz = 12;
            loop {
                let addl = self.next_u64().leading_zeros() as u64;
                rand_lz += addl;
                if addl != 64 {
                    break;
                }
                if rand_lz >= 1022 {
                    rand_lz = 1022;
                    break;
                }
            }
        }
        let mantissa = rand & 0xF_FFFF_FFFF_FFFF;
        let exponent = (1022 - rand_lz) << 52;
        f64::from_bits(exponent | mantissa)
    }

    /// `std.Random.uintLessThanBiased(T, less_than)`.
    fn uint_less_than_biased_bits(&mut self, bits: u32, less_than: u64) -> u64 {
        assert!(less_than > 0);
        (((self.int_bits(bits) as u128) * (less_than as u128)) >> bits) as u64
    }

    /// `std.Random.uintLessThan(T, less_than)` (Lemire with Zig's tweak).
    fn uint_less_than_bits(&mut self, bits: u32, less_than: u64) -> u64 {
        assert!(less_than > 0);
        let mask = Self::mask(bits);
        let mut x = self.int_bits(bits);
        let mut m = (x as u128) * (less_than as u128);
        let mut l = (m as u64) & mask;
        if l < less_than {
            let mut t = less_than.wrapping_neg() & mask;
            if t >= less_than {
                t = (t - less_than) & mask;
                if t >= less_than {
                    t %= less_than;
                }
            }
            while l < t {
                x = self.int_bits(bits);
                m = (x as u128) * (less_than as u128);
                l = (m as u64) & mask;
            }
        }
        ((m >> bits) as u64) & mask
    }

    /// `std.Random.uintAtMostBiased(T, at_most)`.
    fn uint_at_most_biased_bits(&mut self, bits: u32, at_most: u64) -> u64 {
        if at_most == Self::mask(bits) {
            self.int_bits(bits)
        } else {
            self.uint_less_than_biased_bits(bits, at_most + 1)
        }
    }

    /// `std.Random.uintAtMost(T, at_most)`.
    fn uint_at_most_bits(&mut self, bits: u32, at_most: u64) -> u64 {
        if at_most == Self::mask(bits) {
            self.int_bits(bits)
        } else {
            self.uint_less_than_bits(bits, at_most + 1)
        }
    }

    /// `std.Random.intRangeAtMostBiased(T, lo, hi)`.
    pub fn int_range_at_most_biased(&mut self, bits: u32, lo: u64, hi: u64) -> u64 {
        assert!(lo <= hi);
        lo + self.uint_at_most_biased_bits(bits, hi - lo)
    }

    /// `std.Random.intRangeAtMost(T, lo, hi)`.
    pub fn int_range_at_most(&mut self, bits: u32, lo: u64, hi: u64) -> u64 {
        assert!(lo <= hi);
        lo + self.uint_at_most_bits(bits, hi - lo)
    }

    /// `std.Random.uintLessThan(T, less_than)`.
    pub fn uint_less_than(&mut self, bits: u32, less_than: u64) -> u64 {
        self.uint_less_than_bits(bits, less_than)
    }

    /// `std.Random.weightedIndex(f64, proportions)`.
    pub fn weighted_index(&mut self, proportions: &[f64]) -> usize {
        let sum: f64 = proportions.iter().sum();
        let point = f64::min(self.float64() * sum, sum - f64::EPSILON);
        let mut accumulator: f64 = 0.0;
        for (index, p) in proportions.iter().enumerate() {
            accumulator += *p;
            if point < accumulator {
                return index;
            }
        }
        unreachable!()
    }
}

/// Rust mapping of Zig's `std.Random`: a copyable handle to mutable PRNG
/// state. Copying a `Random` shares the stream, just like copying a
/// `std.Random` value (which holds a pointer to the engine).
#[derive(Debug, Clone)]
pub struct Random {
    inner: std::rc::Rc<std::cell::RefCell<Prng>>,
}

impl Random {
    /// Mirrors `std.Random.DefaultPrng.init(seed).random()`.
    pub fn init(seed: u64) -> Random {
        Random {
            inner: std::rc::Rc::new(std::cell::RefCell::new(Prng::init(seed))),
        }
    }

    pub fn next_u64(&self) -> u64 {
        self.inner.borrow_mut().next_u64()
    }

    pub fn bytes(&self, buf: &mut [u8]) {
        self.inner.borrow_mut().bytes(buf)
    }

    pub fn boolean(&self) -> bool {
        self.inner.borrow_mut().boolean()
    }

    pub fn float64(&self) -> f64 {
        self.inner.borrow_mut().float64()
    }

    pub fn int_range_at_most_biased(&self, bits: u32, lo: u64, hi: u64) -> u64 {
        self.inner.borrow_mut().int_range_at_most_biased(bits, lo, hi)
    }

    pub fn int_range_at_most(&self, bits: u32, lo: u64, hi: u64) -> u64 {
        self.inner.borrow_mut().int_range_at_most(bits, lo, hi)
    }

    pub fn uint_less_than(&self, bits: u32, less_than: u64) -> u64 {
        self.inner.borrow_mut().uint_less_than(bits, less_than)
    }

    pub fn weighted_index(&self, proportions: &[f64]) -> usize {
        self.inner.borrow_mut().weighted_index(proportions)
    }
}

/// Mirrors `std.Random.SplitMix64` seed expansion.
struct SplitMix64 {
    s: u64,
}

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.s = self.s.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.s;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

#[cfg(test)]
mod tests {
    use super::Prng;

    // Upstream std/Random/Xoshiro256.zig test "sequence" (first 6 outputs).
    #[test]
    fn xoshiro256_sequence() {
        let mut r = Prng::init(0);
        let expected = [
            0x5317_5d61_490b_23df,
            0x61da_6f3d_c380_d507,
            0x5c0f_df91_ec9a_7bfc,
            0x02ee_bf8c_3bbe_5e1a,
            0x7eca_04eb_af4a_5eea,
            0x0543_c377_57f0_8d9a,
        ];
        for e in expected {
            assert_eq!(r.next_u64(), e);
        }
    }
}
