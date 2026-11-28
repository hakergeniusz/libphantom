// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/widgets/key.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Keyboard event stream widgets (`upstream/src/inspector/widgets/key.zig`).
//!
//! DEFERRAL: imgui-rs cannot be pinned (D10 glow conflict); imgui bodies stay stubs.

use crate::inspector::seam::{BindingAction, InputKeyEvent};
use crate::inspector::Result;

/// Circular buffer of key events. Upstream uses `CircBuf(Event, undefined)`;
/// the seam uses a `Vec` until the shared datastruct crate is wired in W2.
pub type EventRing = Vec<Event>;

/// State for the inspector GUI; do not set unless you are the inspector.
#[derive(Debug, Default, Clone, Copy)]
pub struct ImguiState {
    pub selected: bool,
}

/// A recorded keyboard event (`key.zig:11-26`).
#[derive(Debug, Default)]
pub struct Event {
    /// The input event.
    pub event: InputKeyEvent,
    /// Bindings triggered as a result of this event (chaining is possible).
    pub binding: Vec<BindingAction>,
    /// Data sent to the pty as a result of this event; allocated by the inspector.
    pub pty: Vec<u8>,
    /// Inspector GUI state.
    pub imgui_state: ImguiState,
}

impl Event {
    /// Mirror `key.zig:28-33`: copy the event, clear `utf8`, then duplicate it
    /// into the inspector allocator when non-empty.
    pub fn init(alloc: phantom_util::Allocator, ev: InputKeyEvent) -> Result<Event> {
        let _ = (alloc, ev);
        todo!()
    }

    /// Mirror `key.zig:35-39`: free `binding`, `event.utf8` and `pty`.
    pub fn deinit(&self, alloc: phantom_util::Allocator) {
        let _ = alloc;
        todo!()
    }

    /// Null-terminated label for C APIs (`key.zig:43-73`). The seam returns an
    /// owned `String` so no lifetime is tied to the caller's buffer.
    pub fn label(&self, buf: &mut [u8]) -> Result<String> {
        let _ = buf;
        todo!()
    }

    /// Draw the event (`key.zig:74-258`). DEFERRAL: needs imgui-rs context.
    pub fn render(&self) {
        todo!()
    }
}

/// Keyboard event stream inspector widget (`key.zig:261-282`).
#[derive(Debug, Default)]
pub struct Stream {
    pub events: EventRing,
}

impl Stream {
    /// Mirror `key.zig:264-268`: ring initialized with capacity 2.
    pub fn init(alloc: phantom_util::Allocator) -> Result<Stream> {
        let _ = alloc;
        todo!()
    }

    /// Mirror `key.zig:270-274`: deinit every event then the ring.
    pub fn deinit(&mut self, alloc: phantom_util::Allocator) {
        let _ = alloc;
        todo!()
    }

    /// DEFERRAL: needs imgui-rs context.
    pub fn draw(&mut self, open: bool, alloc: phantom_util::Allocator) {
        let _ = (open, alloc);
        todo!()
    }
}
