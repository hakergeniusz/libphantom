// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/math.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Ported from upstream/src/math.zig. `F32x4` is `@Vector(4, f32)` upstream;
//! a fixed array is the stable-Rust equivalent (D8: no std::simd in v1).

pub type F32x4 = [f32; 4];
pub type Mat = [F32x4; 4];

/// 2D orthographic projection matrix (upstream math.zig:6-15).
pub fn ortho2d(left: f32, right: f32, bottom: f32, top: f32) -> Mat {
    let w = right - left;
    let h = top - bottom;
    [
        [2.0 / w, 0.0, 0.0, 0.0],
        [0.0, 2.0 / h, 0.0, 0.0],
        [0.0, 0.0, -1.0, 0.0],
        [-(right + left) / w, -(top + bottom) / h, 0.0, 1.0],
    ]
}
