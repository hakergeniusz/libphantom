// SPDX-License-Identifier: MIT
// Upstream: src/renderer/Options.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Renderer options (upstream/src/renderer/Options.zig).

use super::Size;

/// Options used to initialize a surface renderer.
pub struct Options {
    pub device: *mut super::opengl::Device,
    pub config: DerivedConfig,
    pub font_grid: *mut phantom_font::SharedGrid,
    pub size: Size,
}

/// The renderer-side derived configuration. Upstream's `Renderer.DerivedConfig`
/// is built from the app `Config`; the payload wiring is T-0122.
#[derive(Debug, Clone, Copy)]
pub struct DerivedConfig {
    pub antialiasing: bool,
}
