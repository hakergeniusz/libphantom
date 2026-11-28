// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/simd/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/simd/vt.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/simd/base64.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/simd/base64_scalar.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/simd/codepoint_width.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/simd/index_of.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! SIMD parser seam, scalar-first (D8). Upstream `src/simd/main.zig`:
//! with `build_options.simd = false` the API still works via pure scalar
//! implementations. The vendored C++ kernels (base64.cpp,
//! codepoint_width.cpp, index_of.cpp/.h, vt.cpp/.h) are staged for a later
//! optimization card, not ported here.

pub mod base64;
pub mod base64_scalar;
pub mod codepoint_width;
pub mod index_of;
pub mod vt;

// Upstream `main.zig:6-10` imports/re-exports.
pub use codepoint_width::codepointWidth;
pub use index_of::indexOf;

/// The number of vector lanes to use for manually vectorized hot loops
/// operating on elements of type `T`, or `None` if the target has no usable
/// SIMD support. This is twice the native vector width so that each
/// iteration works two vector registers, giving better instruction-level
/// parallelism.
///
/// Upstream uses `std.simd.suggestVectorLength(T) orelse return null;`
/// followed by `native * 2`. Stable Rust has no `suggestVectorLength`;
/// the baseline native vector on x86_64 (SSE2) and aarch64 (NEON) is
/// 16 bytes, matching upstream's `* 2` lane count (32 for u8, 8 for u32).
pub fn lanes<T>() -> Option<usize> {
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    {
        const NATIVE_BYTES: usize = 16;
        let size = std::mem::size_of::<T>();
        if size == 0 || NATIVE_BYTES % size != 0 {
            return None;
        }
        Some((NATIVE_BYTES / size) * 2)
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test {} (@ c4b980b): `std.testing.refAllDecls(@This())`.
    // Rust has no equivalent; naming every public item keeps the same
    // compile-time API-surface check.
    #[test]
    fn refAllDecls() {
        let _ = std::mem::size_of::<base64::Padding>();
        let _ = std::mem::size_of::<base64::Error>();
        let _ = std::mem::size_of::<base64::Streaming>();
        let _ = std::mem::size_of::<base64_scalar::Base64Decoder>();
        let _ = std::mem::size_of::<base64_scalar::ScalarError>();
        let _ = std::mem::size_of::<vt::DecodeResult>();
        let _ = codepoint_width::codepointWidth as fn(u32) -> i8;
        let _ = base64::maxLen as fn(&[u8]) -> usize;
        let _ =
            base64::decode as for<'a> fn(&[u8], &'a mut [u8]) -> Result<&'a [u8], base64::Error>;
        let _ = base64::decodeStrict
            as for<'a> fn(&[u8], &'a mut [u8], base64::Padding) -> Result<&'a [u8], base64::Error>;
        let _ = base64_scalar::is_alphabet_char as fn(u8) -> bool;
        let _ = codepointWidth as fn(u32) -> i8;
        let _ = indexOf as fn(&[u8], u8) -> Option<usize>;
        let _ = vt::utf8DecodeUntilControlSeq as fn(&[u8], &mut [u32]) -> vt::DecodeResult;
        let _ = lanes::<u8> as fn() -> Option<usize>;
    }
}
