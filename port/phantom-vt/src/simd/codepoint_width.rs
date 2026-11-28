// SPDX-License-Identifier: MIT
// Upstream: src/simd/codepoint_width.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Scalar codepoint width, ported 1:1 from upstream
//! `src/simd/codepoint_width.zig`.

#[path = "codepoint_width_data.rs"]
mod width_data;

use width_data::WIDTH_RANGES;

/// Upstream C++ kernel extern (D8: not ported in v1):
/// `extern "c" fn ghostty_simd_codepoint_width(u32) i8;`
///
/// Upstream body:
/// ```zig
/// if (comptime options.simd) return ghostty_simd_codepoint_width(cp);
/// const uucode = @import("uucode");
/// if (cp > uucode.config.max_code_point) return 1;
/// return @import("uucode").get(.width, @intCast(cp));
/// ```
pub fn codepointWidth(cp: u32) -> i8 {
    // Above uucode's max code point upstream returns 1.
    if cp > 0x10FFFF {
        return 1;
    }
    // Binary search over the exact uucode `.width` values (generated from
    // the pinned oracle; see width_data.rs for data provenance).
    let mut lo = 0usize;
    let mut hi = WIDTH_RANGES.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if WIDTH_RANGES[mid].0 <= cp {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    WIDTH_RANGES[lo - 1].1 as i8
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "codepointWidth basic" (@ c4b980b)
    #[test]
    fn codepointWidth_basic() {
        assert_eq!(1, codepointWidth('a' as u32));
        assert_eq!(1, codepointWidth(0x100)); // Ā
        assert_eq!(2, codepointWidth(0x3400)); // 㐀
        assert_eq!(2, codepointWidth(0x2E3A)); // ⸺
        assert_eq!(2, codepointWidth(0x1F1E6)); // 🇦
        assert_eq!(2, codepointWidth(0x4E00)); // 一
        assert_eq!(2, codepointWidth(0xF900)); // 豈
        assert_eq!(2, codepointWidth(0x20000)); // 𠀀
        assert_eq!(2, codepointWidth(0x30000)); // 𠀀
                                                // Upstream has a commented-out assertion here:
                                                // try testing.expectEqual(@as(i8, 1), @import("uucode").get(.width, 0x100));
    }

    // Upstream test "codepointWidth matches uucode" is commented out
    // (`codepoint_width.zig:30-52`, "IMPORTANT: UNCOMMENT THIS WHENEVER
    // MAKING CODEPOINTWIDTH CHANGES"), so it is not a real test block and
    // is not part of the 31-block denominator.
}
