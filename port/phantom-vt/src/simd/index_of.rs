// SPDX-License-Identifier: MIT
// Upstream: src/simd/index_of.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Scalar `indexOf`, ported 1:1 from upstream `src/simd/index_of.zig`.

/// Upstream C++ kernel extern (D8: not ported in v1):
/// ```zig
/// extern "c" fn ghostty_simd_index_of(needle: u8, input: [*]const u8, count: usize) usize;
/// if (comptime options.simd) {
///     const result = ghostty_simd_index_of(needle, input.ptr, input.len);
///     return if (result == input.len) null else result;
/// }
/// ```
pub fn indexOf(input: &[u8], needle: u8) -> Option<usize> {
    indexOfScalar(input, needle)
}

fn indexOfScalar(input: &[u8], needle: u8) -> Option<usize> {
    // `std.mem.indexOfScalar(u8, input, needle)`.
    input.iter().position(|&b| b == needle)
}

#[cfg(test)]
mod tests {
    // upstream test: "indexOf" (@ c4b980b)
    #[test]
    fn indexOf() {
        assert!(super::indexOf(b"hello", b' ').is_none());
        assert_eq!(Some(2), super::indexOf(b"hi lo", b' '));
        assert_eq!(
            Some(5),
            super::indexOf(
                b"XXXXX XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX\nXXXXXXXXXXXX XXXXXXXXXXX XXXXXXXXXXXXXXX",
                b' ',
            )
        );
        assert_eq!(
            Some(53),
            super::indexOf(
                b"XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX\nXXXXXXXXXXXX XXXXXXXXXXX XXXXXXXXXXXXXXX",
                b' ',
            )
        );
    }
}
