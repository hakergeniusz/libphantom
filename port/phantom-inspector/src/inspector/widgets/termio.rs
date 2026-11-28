// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/widgets/termio.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! VT event stream widgets (`upstream/src/inspector/widgets/termio.zig`).
//!
//! DEFERRAL: imgui-rs cannot be pinned (D10 glow conflict); imgui bodies stay stubs.

use crate::inspector::seam::{
    ArenaState, Palette, ParserAction, ScreenCursor, ScrollingRegion, Surface, Terminal, TextFilter,
};
use crate::inspector::{Error, Result};

/// A captured VT event (`termio.zig:477-503`, private upstream). Kept public so
/// `Stream` and `eventTable` signatures can name it in Rust.
#[derive(Debug)]
pub struct VTEvent {
    pub arena_state: ArenaState,
    pub seq: usize,
    pub kind: VTEventKind,
    pub raw_description: String,
    pub cursor: ScreenCursor,
    pub scrolling_region: ScrollingRegion,
    pub metadata: Vec<(String, String)>,
    pub imgui_selected: bool,
}

/// Mirror `VTEvent.Kind` (`termio.zig:502`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VTEventKind {
    Print,
    Execute,
    Csi,
    Esc,
    Osc,
    Dcs,
    Apc,
}

/// Circular buffer of VT events (`termio.zig:506`).
pub type VTEventRing = Vec<VTEvent>;

impl VTEvent {
    pub const DEFAULT_SEQ: usize = 1;

    /// Mirror `termio.zig:509-541`. DEFERRAL: needs the VT parser handler seam.
    pub fn init(
        alloc_gpa: phantom_util::Allocator,
        t: &Terminal,
        action: ParserAction,
    ) -> Result<VTEvent> {
        let _ = (alloc_gpa, t, action);
        todo!()
    }

    /// Mirror `termio.zig:543-546`.
    pub fn deinit(&mut self, alloc_gpa: phantom_util::Allocator) {
        let _ = alloc_gpa;
        todo!()
    }

    /// Mirror `termio.zig:549-552`. DEFERRAL: needs imgui-rs text filter.
    pub fn passFilter(&self, filter: &TextFilter) -> bool {
        let _ = filter;
        todo!()
    }
}

/// Handler state shared with the VT stream (`termio.zig:794-803`).
pub struct VTHandlerState {
    pub alloc: phantom_util::Allocator,
    pub terminal: Terminal,
    pub events: VTEventRing,
}

/// `std.EnumSet(terminal.Parser.Action.Tag)` seam (`termio.zig:792`).
#[derive(Debug, Default)]
pub struct ActionTagSet {
    pub tags: Vec<u32>,
}

/// VT stream handler (`termio.zig:775-829`, private upstream).
pub struct VTHandler {
    pub state: Option<VTHandlerState>,
    pub paused: bool,
    pub current_seq: usize,
    pub filter_exclude: ActionTagSet,
    pub filter_text: TextFilter,
}

/// Mirror `termio.zig:805-811`.
pub const VT_HANDLER_INIT: VTHandler = VTHandler {
    state: None,
    paused: false,
    current_seq: 1,
    filter_exclude: ActionTagSet { tags: Vec::new() },
    filter_text: TextFilter,
};

impl VTHandler {
    /// Required by the parser stream interface (`termio.zig:813-816`).
    pub fn deinit(&mut self) {}

    /// Mirror `termio.zig:818-825` (comptime action tag in upstream).
    pub fn vt(&mut self, action: ParserAction) {
        let _ = action;
    }

    /// Mirror `termio.zig:828`: return `false` to stop feeding the stream.
    /// DEFERRAL: needs the VT parser handler seam.
    pub fn vtRaw(&mut self, action: ParserAction) -> Result<bool> {
        let _ = action;
        todo!()
    }
}

/// `terminal.Stream(VTHandler)` seam (`termio.zig:790`).
pub struct VTHandlerStream {
    pub handler: VTHandler,
}

/// VT event stream inspector widget (`termio.zig:13-24`).
pub struct Stream {
    pub events: VTEventRing,
    pub parser_stream: VTHandlerStream,
    pub selected_event_seq: Option<u32>,
    pub need_scroll_to_selected: bool,
    pub is_keyboard_selection: bool,
}

impl Stream {
    /// Mirror `termio.zig:26-40` (both rings start at capacity 2).
    /// DEFERRAL: needs the VT parser handler seam.
    pub fn init(alloc: phantom_util::Allocator) -> Result<Stream> {
        let _ = alloc;
        todo!()
    }

    /// Mirror `termio.zig:42-48`.
    pub fn deinit(&mut self, alloc: phantom_util::Allocator) {
        let _ = alloc;
        todo!()
    }

    /// Forward PTY data through the parser stream (`termio.zig:50-63`).
    /// DEFERRAL: needs the VT parser handler seam.
    pub fn recordPtyRead(
        &mut self,
        alloc: phantom_util::Allocator,
        t: &mut Terminal,
        data: &[u8],
    ) -> Result<()> {
        let _ = (alloc, t, data);
        todo!()
    }

    /// DEFERRAL: needs imgui-rs context.
    pub fn draw(&mut self, surface: &mut Surface, palette: &Palette) {
        let _ = (surface, palette);
        todo!()
    }
}

/// `termio.zig:435`. DEFERRAL: needs imgui-rs context.
pub fn eventTable(events: &VTEventRing) {
    let _ = events;
    todo!()
}

/// Keyboard navigation action (`termio.zig:888-892`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    Down,
    None,
    Up,
}

// Keep the upstream `Error` type reachable for the deferred card.
#[allow(dead_code)]
fn _error_variant(e: Error) -> bool {
    matches!(e, Error::GuiUnavailable)
}
