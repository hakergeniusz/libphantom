// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/widgets.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Widget namespace and shared helpers (`upstream/src/inspector/widgets.zig`).
//!
//! DEFERRAL: imgui-rs cannot be pinned here (D10: imgui-glow-renderer needs
//! glow ^0.14 while D9 pins glow 0.18.0). Signatures are ported; imgui-touching
//! bodies remain `todo!()` stubs.

pub mod key;
pub mod pagelist;
pub mod page;
pub mod renderer;
pub mod screen;
pub mod style;
pub mod surface;
pub mod terminal;
pub mod termio;

use crate::inspector::seam::ImGuiID;

/// Draws a "(?)" disabled text marker that shows help text on hover
/// (`widgets.zig:15-24`). DEFERRAL: needs a pinned imgui-rs context.
pub fn helpMarker(text: &str) {
    let _ = text;
    todo!()
}

/// Allows rendering a collapsing header that can be detached into its own
/// window (`widgets.zig:28-138`). Field names and defaults mirror upstream.
pub struct DetachableHeader {
    pub detached: bool,
    pub dock: bool,
    pub window_first: bool,
}

impl Default for DetachableHeader {
    fn default() -> Self {
        Self {
            detached: false,
            dock: true,
            window_first: true,
        }
    }
}

impl DetachableHeader {
    /// Mirror `widgets.zig:39-44`: end the window we started.
    pub fn windowEnd(&mut self) {
        todo!()
    }

    /// Mirror `widgets.zig:48-84`: `null` means not detached; otherwise the
    /// return value is whether the window is open. First-show docking uses
    /// `ImGui_DockBuilderSplitNode` at 0.4 to the right.
    pub fn window(&mut self, label: &str) -> Option<bool> {
        let _ = label;
        todo!()
    }

    /// Mirror `widgets.zig:86-137`: returns whether the collapsing header is
    /// open; overlays a ">>##detach" button in the header bar.
    pub fn header(&mut self, label: &str) -> bool {
        let _ = label;
        todo!()
    }
}

/// Kept so the `ImGuiID` seam type is referenced by this module as well as by
/// the widget children; mirrors `cimgui.c.ImGuiID` used by `window`.
#[allow(dead_code)]
fn _imgui_id_width(id: ImGuiID) -> usize {
    std::mem::size_of_val(&id)
}
