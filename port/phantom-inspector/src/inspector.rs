// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/inspector/Inspector.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Root of the imgui-based inspector (A14), behind the default-off `inspector` feature (D10).
//!
//! DEFERRAL: imgui-rs cannot be pinned in this card because its renderer requires
//! glow ^0.14 while D9 pins glow 0.18.0. Signatures are ported from upstream;
//! every imgui-touching body stays a `todo!()` stub (see notes/coverage/T-0115.md).

pub mod units;
pub mod widgets;

/// Opaque stand-ins for types owned by other W1 areas. These exist only so the
/// upstream signatures can be expressed without a cross-crate dependency; a W2
/// orchestrator card wires the real types (SEAM-FIRST, see notes/T-0006.md).
pub mod seam {
    // SPDX-License-Identifier: MIT
    // Copyright (c) 2026 libphantom contributors (MIT)

    #[derive(Debug, Default, Clone, Copy)]
    pub struct Surface;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct Terminal;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct Screen;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct PageList;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct Page;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct Row;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct Cell;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct Pin;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct Point;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct ScreenCursor;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct SemanticPrompt;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct Style;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct StyleColor;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct Palette;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct DynamicPalette;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct KittyImageStorage;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct InputKeyEvent;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct BindingAction;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct ParserAction;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct ArenaState;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct ScrollingRegion;
    #[derive(Debug, Default, Clone, Copy)]
    pub struct TextFilter;

    /// Mirrors `terminal.ScreenSet.Key` (upstream has primary/alternate).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ScreenKey {
        Primary,
        Alternate,
    }

    /// Mirrors `terminal.point.Tag`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PointTag {
        Viewport,
        Page,
    }

    /// Mirrors `terminal.point.Coordinate`.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    pub struct Coordinate {
        pub x: usize,
        pub y: usize,
    }

    /// Mirrors `terminal.size.CellCountInt`.
    pub type CellCountInt = usize;

    /// Mirrors `cimgui.c.ImGuiID` (upstream `u32`).
    pub type ImGuiID = u32;
}

use seam::{Surface, Terminal};

/// Mirrors `main.zig`: `pub const KeyEvent = widgets.key.Event`.
pub type KeyEvent = widgets::key::Event;

/// Mirrors `Inspector.zig`: the Inspector owns extra mouse state plus the GUI state.
pub struct Inspector {
    /// Mouse state we track in addition to the mouse state Ghostty always knows.
    pub mouse: widgets::surface::Mouse,
    /// ImGui state (surface wrapper).
    pub gui: widgets::surface::Inspector,
}

/// Rust mapping of the upstream error sets used by the inspector (`Allocator.Error`,
/// `!Inspector`, `!void`). OOM aborts in Rust; `GuiUnavailable` covers the deferred
/// imgui backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OutOfMemory,
    GuiUnavailable,
}

pub type Result<T> = std::result::Result<T, Error>;

/// Set up the ImGui state; requires an ImGui context to be set.
/// DEFERRAL: needs a pinned imgui-rs `Context` (D10).
pub fn setup() {
    todo!()
}

/// Mirror `Inspector.zig:58-62`: `errdefer gui.deinit(alloc)` is expressed by
/// constructing the GUI last so a failure drops it automatically.
/// DEFERRAL: needs imgui-rs / pinned renderer (D10).
pub fn init(alloc: phantom_util::Allocator) -> Result<Inspector> {
    let _ = alloc;
    todo!()
}

/// Mirror `Inspector.zig:64-66`.
/// DEFERRAL: needs imgui-rs / pinned renderer (D10).
pub fn deinit(self_: &mut Inspector, alloc: phantom_util::Allocator) {
    let _ = (self_, alloc);
    todo!()
}

impl Inspector {
    /// Convenience accessor for the renderer info panel (`Inspector.zig:70-72`).
    pub fn rendererInfo(&mut self) -> &mut widgets::renderer::Info {
        todo!()
    }

    /// Record a keyboard event. Upstream uses a 50-event ring with grow/evict
    /// on OOM (`Inspector.zig:75-96`).
    /// DEFERRAL: needs imgui-rs / pinned renderer (D10).
    pub fn recordKeyEvent(
        &mut self,
        alloc: phantom_util::Allocator,
        ev: KeyEvent,
    ) -> Result<()> {
        let _ = (alloc, ev);
        todo!()
    }

    /// Forward data read from the pty to the VT stream (`Inspector.zig:99-110`).
    /// DEFERRAL: needs imgui-rs / pinned renderer (D10).
    pub fn recordPtyRead(
        &mut self,
        alloc: phantom_util::Allocator,
        t: &mut Terminal,
        data: &[u8],
    ) -> Result<()> {
        let _ = (alloc, t, data);
        todo!()
    }

    /// Draw the frame, then notify the renderer wakeup because inspector edits
    /// can change terminal state (`Inspector.zig:113-129`).
    /// DEFERRAL: needs imgui-rs / pinned renderer (D10).
    pub fn render(&mut self, surface: &mut Surface) {
        let _ = surface;
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upstream test block: anonymous `test { refAllDecls(@This()); }`
    /// (`upstream/src/inspector/main.zig:6-8`). Rust has no `refAllDecls`; the
    /// 1:1 equivalent is a compile-smoke test that names every public item so
    /// the whole API surface must type-check. No `todo!()` body is called.
    #[test]
    fn inspector_api_surface_exists() {
        // main.zig decls: widgets, Inspector, KeyEvent.
        let _ = std::mem::size_of::<Inspector>();
        let _ = std::mem::size_of::<KeyEvent>();
        let _ = std::mem::size_of::<widgets::DetachableHeader>();
        let _ = std::mem::size_of::<widgets::renderer::Info>();
        let _ = std::mem::size_of::<widgets::renderer::OverlayFeature>();
        let _ = std::mem::size_of::<widgets::surface::Inspector>();
        let _ = std::mem::size_of::<widgets::surface::Mouse>();
        let _ = std::mem::size_of::<widgets::surface::Info>();
        let _ = std::mem::size_of::<widgets::key::Event>();
        let _ = std::mem::size_of::<widgets::key::EventRing>();
        let _ = std::mem::size_of::<widgets::key::Stream>();
        let _ = std::mem::size_of::<widgets::termio::Stream>();
        let _ = std::mem::size_of::<widgets::terminal::Info>();
        let _ = std::mem::size_of::<widgets::screen::Info>();
        let _ = std::mem::size_of::<widgets::pagelist::Inspector>();
        let _ = std::mem::size_of::<widgets::pagelist::CellChooser>();
        let _ = std::mem::size_of::<widgets::pagelist::CellInfo>();
        let _ = std::mem::size_of::<widgets::page::TreeNodeState>();
        let _ = std::mem::size_of::<widgets::terminal::ScreenMap>();
        let _ = std::mem::size_of::<widgets::screen::ScreenData>();
        let _ = std::mem::size_of::<widgets::key::ImguiState>();
        let _ = std::mem::size_of::<widgets::termio::VTEvent>();
        let _ = std::mem::size_of::<widgets::termio::VTEventKind>();
        let _ = std::mem::size_of::<widgets::termio::VTHandler>();
        let _ = std::mem::size_of::<widgets::termio::VTHandlerState>();
        let _ = std::mem::size_of::<widgets::termio::VTHandlerStream>();
        let _ = std::mem::size_of::<widgets::termio::ActionTagSet>();
        let _ = std::mem::size_of::<widgets::termio::KeyAction>();
        let _ = std::mem::size_of::<Error>();
        let _ = std::mem::size_of::<seam::Surface>();

        // units.zig.
        assert_eq!(units::toKibiBytes(2048), 2);

        // widgets.zig free functions and methods.
        let _ = widgets::helpMarker as fn(&str);
        let _ = widgets::DetachableHeader::windowEnd as fn(&mut widgets::DetachableHeader);
        let _ = widgets::DetachableHeader::window
            as fn(&mut widgets::DetachableHeader, &str) -> Option<bool>;
        let _ = widgets::DetachableHeader::header as fn(&mut widgets::DetachableHeader, &str) -> bool;

        // Inspector.zig free functions and methods (referenced, never called).
        let _ = setup as fn();
        let _ = init as fn(phantom_util::Allocator) -> Result<Inspector>;
        let _ = deinit as fn(&mut Inspector, phantom_util::Allocator);
        let _ = Inspector::rendererInfo as fn(&mut Inspector) -> &mut widgets::renderer::Info;
        let _ = Inspector::recordKeyEvent
            as fn(&mut Inspector, phantom_util::Allocator, KeyEvent) -> Result<()>;
        let _ = Inspector::recordPtyRead
            as fn(&mut Inspector, phantom_util::Allocator, &mut Terminal, &[u8]) -> Result<()>;
        let _ = Inspector::render as fn(&mut Inspector, &mut Surface);

        // Widget free functions (referenced, never called).
        let _ = widgets::renderer::Info::empty;
        let _ = widgets::surface::Info::empty;
        let _ = widgets::screen::Info::empty;
        let _ = widgets::terminal::Info::empty;
        let _ = widgets::pagelist::Inspector::empty;
        let _ = widgets::pagelist::CellChooser::empty;
        let _ = widgets::pagelist::CellInfo::empty;
        let _ = widgets::style::table as fn(seam::Style, Option<&seam::Palette>);
        let _ = widgets::style::color as fn(&str, seam::StyleColor, Option<&seam::Palette>);
        let _ = widgets::screen::cursorTable as fn(&seam::ScreenCursor);
        let _ = widgets::screen::cursorStyle as fn(&seam::ScreenCursor, Option<&seam::Palette>);
        let _ = widgets::screen::kittyGraphicsTable as fn(&seam::KittyImageStorage);
        let _ = widgets::page::inspector as fn(&seam::Page);
        let _ = widgets::page::managedMemory as fn(&seam::Page);
        let _ = widgets::termio::eventTable as fn(&widgets::termio::VTEventRing);
    }
}
