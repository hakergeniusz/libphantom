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
/// (`generic.zig:585-639`) copies config fields into renderer-owned, plain-Rust
/// values so no `Config` pointer outlives a reload. The subset here is the
/// fields the W0 config seam exposes; T-0122 derives all of them per reload.
#[derive(Debug, Clone, Copy)]
pub struct DerivedConfig {
    pub antialiasing: bool,
    pub font_thicken: bool,
    pub background_opacity: f64,
    pub padding: super::Padding,
}
