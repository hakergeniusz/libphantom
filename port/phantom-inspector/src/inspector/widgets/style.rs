// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/widgets/style.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Style table widgets (`upstream/src/inspector/widgets/style.zig`).
//!
//! DEFERRAL: imgui-rs cannot be pinned (D10 glow conflict); imgui bodies stay stubs.

use crate::inspector::seam::{Palette, Style, StyleColor};

/// Render a style as a two-column table (`style.zig:7-77`).
/// The seven flag rows (bold, italic, faint, blink, inverse, invisible,
/// strikethrough) are emitted only when the matching flag is set.
pub fn table(st: Style, palette: Option<&Palette>) {
    let _ = (st, palette);
    todo!()
}

/// Render a style color (`style.zig:80-125`): `.none`, `.palette(idx)` or `.rgb`.
pub fn color(id: &str, c: StyleColor, palette: Option<&Palette>) {
    let _ = (id, c, palette);
    todo!()
}
