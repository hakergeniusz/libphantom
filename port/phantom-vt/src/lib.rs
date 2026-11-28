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
/// T-0121 moved the pure encoders to `phantom_util::input`; the same public
/// names are re-exported here so the vt C ABI has a single source of truth.
pub mod input {
    pub use phantom_util::input::{
        key::{Key, KeyEvent},
        key_encode::{self, Error as PasteError},
        key_mods::Mods as KeyMods,
        mouse::{Action as MouseAction, Button as MouseButton},
        paste::{self, is_safe as isSafePaste},
        Action,
    };

    /// Upstream `focus.max_encode_size` (vt-owned, not an input encoder).
    pub const max_focus_encode_size: usize = 3;
    /// Upstream `input/paste.zig:max_frame_size`.
    pub const max_paste_frame_size: usize = paste::MAX_FRAME_SIZE;

    /// Upstream `terminal.focus.Event`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum FocusEvent {
        Focused,
        Unfocused,
    }

    /// Encode a focus event (upstream `focus.encode`). Bytes are unchanged from
    /// the T-0006 stub contract; the encoder itself is vt-owned.
    pub fn encodeFocus(event: FocusEvent, buf: &mut [u8]) -> usize {
        let bytes: &[u8] = match event {
            FocusEvent::Focused => b"\x1b[I",
            FocusEvent::Unfocused => b"\x1b[O",
        };
        let n = bytes.len().min(buf.len());
        buf[..n].copy_from_slice(&bytes[..n]);
        n
    }

    /// Encode paste data (upstream `input/paste.zig:encode`).
    pub fn encodePaste(bytes: &[u8], buf: &mut [u8]) -> Result<usize, PasteError> {
        let out = paste::encode(bytes, paste::Options { bracketed: false })
            .map_err(|_| PasteError::InvalidInput)?;
        let n = out.len().min(buf.len());
        buf[..n].copy_from_slice(&out[..n]);
        Ok(n)
    }

    /// Encode a key event (upstream `input/key_encode.zig:encode`).
    pub fn encodeKey(event: &KeyEvent, buf: &mut [u8]) -> Result<usize, PasteError> {
        let mut out = Vec::new();
        key_encode::encode(&mut out, event, key_encode::Options::default())?;
        let n = out.len().min(buf.len());
        buf[..n].copy_from_slice(&out[..n]);
        Ok(n)
    }

    /// Encode a mouse event (upstream `input/mouse_encode.zig:encode`).
    pub fn encodeMouse(action: MouseAction, button: MouseButton, buf: &mut [u8]) -> usize {
        use phantom_util::input::mouse_encode as me;
        let size = me::Size {
            screen: me::ScreenSize { width: 1000, height: 1000 },
            cell: me::CellSize { width: 1, height: 1 },
            padding: me::Padding::default(),
        };
        let mut opts = me::Options::new(me::MouseEvent::Any, me::MouseFormat::Sgr, size);
        let event = me::Event {
            action,
            button: Some(button),
            mods: phantom_util::input::Mods::default(),
            pos: me::Pos::default(),
        };
        let mut out = Vec::new();
        me::encode(&mut out, event, &mut opts);
        let n = out.len().min(buf.len());
        buf[..n].copy_from_slice(&out[..n]);
        n
    }
}

/// Unicode utilities re-exported at `lib_vt.zig:163-169`.
pub use unicode::{codepointWidth, graphemeWidth};
