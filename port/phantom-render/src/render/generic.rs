// SPDX-License-Identifier: MIT
// Upstream: src/renderer/generic.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! The generic renderer (upstream/src/renderer/generic.zig).
//!
//! Upstream's 3693-line backend-agnostic renderer is wired here as a seam:
//! the public types follow upstream signatures, while the frame pipeline
//! bodies are deferred to a follow-up card. This card (T-0111) focuses on the
//! OpenGL backend, packed uniform structs, GLSL assets and test blocks.

use super::{Options, Size};

/// The derived config for the generic renderer (upstream
/// `Renderer.DerivedConfig`).
#[derive(Debug, Clone, Copy)]
pub struct DerivedConfig {
    pub antialiasing: bool,
}

impl DerivedConfig {
    pub fn init(config: &super::RendererDerivedConfig) -> Self {
        Self { antialiasing: config.antialiasing }
    }
    pub fn deinit(self) {}
}

/// The generic renderer over a graphics API.
pub struct Renderer<G> {
    pub options: Options,
    pub size: Size,
    pub graphics: core::marker::PhantomData<G>,
}

impl<G> Renderer<G> {
    /// Mirror of upstream `Renderer.init(alloc, options)`.
    pub fn init(_alloc: phantom_util::Allocator, options: Options) -> Result<Self, super::Error> {
        Ok(Self {
            size: options.size,
            options,
            graphics: core::marker::PhantomData,
        })
    }

    pub fn deinit(self) {}

    /// Apply a derived configuration update.
    pub fn changeConfig(&mut self, _config: &DerivedConfig) -> Result<(), super::Error> {
        // Wired when the W2 app assembles config -> renderer.
        Ok(())
    }
}
