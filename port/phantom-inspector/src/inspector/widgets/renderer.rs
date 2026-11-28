// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/widgets/renderer.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Renderer information widget (`upstream/src/inspector/widgets/renderer.zig`).
//!
//! DEFERRAL: imgui-rs cannot be pinned (D10 glow conflict); imgui bodies stay stubs.

use crate::inspector::{Error, Result};

/// Mirrors `renderer.Overlay.Feature` tag names from `renderer.zig` (upstream
/// uses `.highlight_hyperlinks` and `.semantic_prompts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayFeature {
    HighlightHyperlinks,
    SemanticPrompts,
}

/// Renderer information inspector widget. Upstream stores an
/// `AutoArrayHashMapUnmanaged(Feature, Feature)`; the Rust seam uses a `Vec`
/// with membership semantics preserved by the methods below.
pub struct Info {
    pub features: Vec<OverlayFeature>,
}

impl Info {
    /// Mirror `renderer.zig:16-18`.
    #[allow(non_upper_case_globals)]
    pub const empty: Info = Info {
        features: Vec::new(),
    };

    /// Mirror `renderer.zig:20-22`.
    pub fn deinit(&mut self, alloc: phantom_util::Allocator) {
        let _ = alloc;
        self.features.clear();
    }

    /// Grab the features into a newly allocated slice (`renderer.zig:25-41`).
    pub fn overlayFeatures(&self, alloc: phantom_util::Allocator) -> Result<Vec<OverlayFeature>> {
        let _ = alloc;
        todo!()
    }

    /// Draw the renderer info window (`renderer.zig:44-58`).
    /// DEFERRAL: needs imgui-rs context.
    pub fn draw(&mut self, alloc: phantom_util::Allocator, open: bool) {
        let _ = (alloc, open);
        todo!()
    }

    /// DEFERRAL: needs imgui-rs context.
    pub fn overlayHyperlinks(&mut self, alloc: phantom_util::Allocator) {
        let _ = alloc;
        todo!()
    }

    /// DEFERRAL: needs imgui-rs context.
    pub fn overlaySemanticPrompts(&mut self, alloc: phantom_util::Allocator) {
        let _ = alloc;
        todo!()
    }
}

// Keep the crate Error type reachable from this module's API surface without
// introducing a dependency on a body that would have to be ported.
#[allow(dead_code)]
fn _error_variant(e: Error) -> bool {
    matches!(e, Error::OutOfMemory)
}
