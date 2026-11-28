// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/quirks.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Target/font quirks shared by vt and app (124 incoming upstream edges).
//! Ported from upstream/src/quirks.zig. Upstream takes `*const font.Face`;
//! the concrete type lives in phantom-font, so this seam stays generic to
//! keep phantom-util dependency-free (as the W0 seam did).

/// If true, the default font features should be disabled for the given face.
/// Upstream currently always returns `false` (the logic was folded into the
/// shaping algorithm); the commented-out name-probe is preserved in the
/// upstream file for future quirks.
pub fn disableDefaultFontFeatures<F>(_face: &F) -> bool {
    false
}

/// Our own assert, marked inline upstream so it is not left as a call in
/// ReleaseFast hot loops. Rust `assert!` is the closest stable equivalent;
/// in optimized builds it keeps the panic-only-on-failure behavior.
#[inline(always)]
pub fn inlineAssert(condition: bool) {
    assert!(condition);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quirks_behavior_matches_upstream() {
        assert!(!disableDefaultFontFeatures(&0u8));
        inlineAssert(true);
    }
}
