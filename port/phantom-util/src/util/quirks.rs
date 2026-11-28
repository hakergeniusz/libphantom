// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/quirks.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Target/font quirks shared by vt and app (124 incoming upstream edges).

//! Upstream takes `*const font.Face`; the concrete type lives in phantom-font,
//! so the seam is generic here to keep phantom-util dependency-free.
pub fn disableDefaultFontFeatures<F>(_face: &F) -> bool {
    todo!()
}

pub fn inlineAssert(condition: bool) {
    todo!()
}
