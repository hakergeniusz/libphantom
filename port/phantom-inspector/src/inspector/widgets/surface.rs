// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/widgets/surface.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Surface wrapper widget (`upstream/src/inspector/widgets/surface.zig`).
//!
//! DEFERRAL: imgui-rs cannot be pinned (D10 glow conflict); imgui bodies stay stubs.

use super::{key, renderer, terminal, termio};
use crate::inspector::seam::{Pin, Surface};
use crate::inspector::Result;

/// The top-level GUI state (`surface.zig:22-46`). Field order mirrors upstream.
pub struct Inspector {
    pub surface_info: Info,
    pub key_stream: key::Stream,
    pub terminal_info: terminal::Info,
    pub vt_stream: termio::Stream,
    pub renderer_info: renderer::Info,
    pub show_demo_window: bool,
}

impl Inspector {
    /// Mirror `surface.zig:31-40` (all sub-widgets empty, demo window on).
    /// DEFERRAL: needs imgui-rs context for the streams.
    pub fn init(alloc: phantom_util::Allocator) -> Result<Inspector> {
        let _ = alloc;
        todo!()
    }

    /// Mirror `surface.zig:42-46`.
    pub fn deinit(&mut self, alloc: phantom_util::Allocator) {
        let _ = alloc;
        todo!()
    }

    /// Build the "Main Dockspace", dock the six windows, then draw each
    /// (`surface.zig:48-196`). DEFERRAL: needs imgui-rs with `docking`.
    pub fn draw(&mut self, surface: &mut Surface, mouse: Mouse) {
        let _ = (surface, mouse);
        todo!()
    }
}

/// Extra mouse state tracked by the inspector (`surface.zig:198-205`).
#[derive(Debug, Default, Clone, Copy)]
pub struct Mouse {
    pub last_xpos: f64,
    pub last_ypos: f64,
    pub last_point: Option<Pin>,
}

/// Surface information widget (`surface.zig:208-224`).
pub struct Info;

impl Info {
    /// Mirror `surface.zig:209`.
    #[allow(non_upper_case_globals)]
    pub const empty: Info = Info;

    /// DEFERRAL: needs imgui-rs context.
    pub fn draw(&self, open: bool, surface: &Surface, mouse: Mouse) {
        let _ = (open, surface, mouse);
        todo!()
    }
}
