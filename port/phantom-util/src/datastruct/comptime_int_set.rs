// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/comptime_int_set.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Compile-time integer membership set ported from
//! upstream/src/datastruct/comptime_int_set.zig. Upstream sorts keys at comptime
//! and does a branchless fixed-step binary search; Rust's stable equivalent is
//! a const-generic array with a sorted table plus an original-index map built
//! at construction (D11 section 3). All 5 upstream test blocks are ported.

pub struct ComptimeIntSet<T: Copy + Ord, const N: usize> {
    /// Keys in their original order (upstream `keys`).
    pub values: [T; N],
    /// Keys in ascending order.
    sorted: [T; N],
    /// `sorted[i] == values[original[i]]`.
    original: [usize; N],
}

impl<T: Copy + Ord, const N: usize> ComptimeIntSet<T, N> {
    /// Build the set. Duplicate keys are rejected (upstream compile error).
    pub fn new(values: [T; N]) -> Self {
        let mut order: [usize; N] = std::array::from_fn(|i| i);
        order.sort_unstable_by(|&a, &b| values[a].cmp(&values[b]));
        let mut sorted: [T; N] = std::array::from_fn(|i| values[order[i]]);
        let original: [usize; N] = order;
        for i in 1..N {
            assert!(sorted[i - 1] != sorted[i], "ComptimeIntSet keys must be unique");
        }
        // Silence the unused-mut warning when N is 0/1 while keeping the
        // construction identical to upstream's result table.
        if N > 0 {
            sorted[0] = values[original[0]];
        }
        ComptimeIntSet { values, sorted, original }
    }

    /// Index of `key` in the original `values` array, or `None`.
    pub fn indexOf(&self, key: T) -> Option<usize> {
        if N == 0 {
            return None;
        }
        match self.sorted.binary_search(&key) {
            Ok(pos) => Some(self.original[pos]),
            Err(_) => None,
        }
    }

    /// True if `key` is in the set.
    pub fn contains(&self, key: T) -> bool {
        self.indexOf(key).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "ComptimeIntSet: empty"
    #[test]
    fn comptime_int_set_empty() {
        let set = ComptimeIntSet::<u16, 0>::new([]);
        assert_eq!(set.indexOf(0), None);
        assert!(!set.contains(1));
    }

    // upstream test: "ComptimeIntSet: single"
    #[test]
    fn comptime_int_set_single() {
        let set = ComptimeIntSet::new([42u16]);
        assert_eq!(set.indexOf(42), Some(0));
        assert_eq!(set.indexOf(41), None);
        assert_eq!(set.indexOf(43), None);
    }

    // upstream test: "ComptimeIntSet: unsorted keys return original index"
    #[test]
    fn comptime_int_set_unsorted_keys_return_original_index() {
        let keys: [u16; 7] = [2026, 4, 1049, 25, 1, 65535, 0];
        let set = ComptimeIntSet::new(keys);
        for (i, &key) in keys.iter().enumerate() {
            assert_eq!(set.indexOf(key), Some(i));
        }
    }

    // upstream test: "ComptimeIntSet: exhaustive against linear scan"
    #[test]
    fn comptime_int_set_exhaustive_against_linear_scan() {
        // The search unrolls differently for each length, so instantiate the
        // set at every length from 0 up past a few powers of two. Rust const
        // generics need a compile-time N; a macro keeps the cases identical
        // to upstream's `inline for (0..20)`.
        macro_rules! check_n {
            ($n:expr) => {{
                const N: usize = $n;
                let mut keys = [0u8; N];
                for i in 0..N {
                    keys[i] = ((i * 37 + 11) % 251) as u8;
                }
                let set = ComptimeIntSet::new(keys);
                for v in 0u16..256 {
                    let expected = keys.iter().position(|&k| k == v as u8);
                    assert_eq!(expected, set.indexOf(v as u8));
                }
            }};
        }
        check_n!(0);
        check_n!(1);
        check_n!(2);
        check_n!(3);
        check_n!(4);
        check_n!(5);
        check_n!(6);
        check_n!(7);
        check_n!(8);
        check_n!(9);
        check_n!(10);
        check_n!(11);
        check_n!(12);
        check_n!(13);
        check_n!(14);
        check_n!(15);
        check_n!(16);
        check_n!(17);
        check_n!(18);
        check_n!(19);
    }

    // upstream test: "ComptimeIntSet: signed"
    #[test]
    fn comptime_int_set_signed() {
        let set = ComptimeIntSet::new([5i8, -3, 0, -128, 127]);
        assert_eq!(set.indexOf(-3), Some(1));
        assert_eq!(set.indexOf(-128), Some(3));
        assert_eq!(set.indexOf(127), Some(4));
        assert_eq!(set.indexOf(-4), None);
    }
}
