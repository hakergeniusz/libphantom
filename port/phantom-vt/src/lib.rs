// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/lib_vt.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
#![allow(dead_code, unused_variables, non_snake_case)]
//! Public vt root: upstream `src/lib_vt.zig` (NOT `src/lib/`). The terminal
//! root is `upstream/src/terminal/main.zig`; `src/terminal.zig` does not exist
//! at this pin.
//!
//! HARD BOUNDARY: this crate must never import `phantom_util::util::global`
//! (app-only; upstream/src/global.zig:22-23 hard-guards libghostty-vt).

pub mod c;
pub mod kitty;
pub mod osc;
pub mod page;
pub mod screen;
pub mod simd;
pub mod stream;
pub mod terminal;
pub mod terminfo;
pub mod tmux;
pub mod unicode;

// Facade re-exports mirroring `lib_vt.zig:39-121`.
pub use page::{Cell, Coordinate, Page, PageList, Pin, Point};
pub use screen::{Cursor, CursorStyle, RenderState, Screen, Selection, SelectionGesture};
pub use stream::{
    Action as StreamAction, Attribute, Boundary, Charset, CharsetActiveSlot, CharsetSlot, EraseDisplay,
    EraseLine, Mode, ModePacked, Parser, Stream, TabClear,
};
pub use terminal::{
    DeviceAttributeReq, MouseShape, Paste, PasteError, PasteSource, ScreenSet, SizeReportStyle, Terminal,
    TerminalStream, UnknownSequence,
};

/// Targeted input encoders are part of the vt public API (`lib_vt.zig:123-161`).
/// The full `input` area lives in `phantom-core::input`; cross-crate wiring of
/// the re-export is deferred to an orchestrator card (see notes/T-0006.md).
pub mod input {
    pub const max_focus_encode_size: usize = 3;
    pub const max_paste_frame_size: usize = 4096;

    pub enum FocusEvent {
        Focused,
        Unfocused,
    }
    pub struct Key {
        pub code: u32,
    }
    pub struct KeyEvent {
        pub key: Key,
    }
    pub struct KeyMods {
        pub bits: u16,
    }
    pub struct MouseAction {
        pub kind: u8,
    }
    pub struct MouseButton {
        pub kind: u8,
    }

    pub fn encodeFocus(event: FocusEvent, buf: &mut [u8]) -> usize {
        todo!()
    }
    pub fn isSafePaste(bytes: &[u8]) -> bool {
        todo!()
    }
    pub fn encodePaste(bytes: &[u8], buf: &mut [u8]) -> Result<usize, PasteError> {
        todo!()
    }
    pub fn encodeKey(event: &KeyEvent, buf: &mut [u8]) -> Result<usize, PasteError> {
        todo!()
    }
    pub fn encodeMouse(action: MouseAction, button: MouseButton, buf: &mut [u8]) -> usize {
        todo!()
    }

    /// Mirrors `input/paste.zig:Error` / `input/key_encode.zig` error set.
    #[derive(Debug)]
    pub enum PasteError {
        InvalidUtf8,
        NoSpaceLeft,
    }
}

/// Unicode utilities re-exported at `lib_vt.zig:163-169`.
pub use unicode::{codepointWidth, graphemeWidth};
