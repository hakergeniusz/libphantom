// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/c/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/types.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/key_encode.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/osc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/render.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! vt C ABI seam (W2 owns the real ABI; W0 only freezes the signatures).
//! `#[repr(C)]` is required where a type crosses the C ABI (D11 section 1).

use std::ffi::{c_char, c_int, c_void};

#[repr(C)]
pub struct GhosttyTerminal {
    _opaque: [u8; 0],
    _marker: std::marker::PhantomData<(*mut u8, std::marker::PhantomPinned)>,
}

#[repr(C)]
pub struct GhosttyKeyEvent {
    _opaque: [u8; 0],
    _marker: std::marker::PhantomData<(*mut u8, std::marker::PhantomPinned)>,
}

#[repr(C)]
pub struct GhosttyOsc {
    _opaque: [u8; 0],
    _marker: std::marker::PhantomData<(*mut u8, std::marker::PhantomPinned)>,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GhosttyAction {
    Press,
    Release,
    Repeat,
}

pub const GHOSTTY_SUCCESS: c_int = 0;
pub const GHOSTTY_INVALID_VALUE: c_int = 1;
pub const GHOSTTY_OUT_OF_MEMORY: c_int = 2;

/// `ghostty_terminal_new` / `ghostty_terminal_free` etc.
pub unsafe extern "C" fn terminal_new(cols: u16, rows: u16) -> *mut GhosttyTerminal {
    todo!()
}
pub unsafe extern "C" fn terminal_free(terminal: *mut GhosttyTerminal) {
    todo!()
}
pub unsafe extern "C" fn terminal_reset(terminal: *mut GhosttyTerminal) {
    todo!()
}
pub unsafe extern "C" fn terminal_resize(terminal: *mut GhosttyTerminal, cols: u16, rows: u16) -> c_int {
    todo!()
}
pub unsafe extern "C" fn terminal_vt_write(
    terminal: *mut GhosttyTerminal,
    data: *const u8,
    len: usize,
) -> usize {
    todo!()
}

pub unsafe extern "C" fn key_event_new() -> *mut GhosttyKeyEvent {
    todo!()
}
pub unsafe extern "C" fn key_event_free(event: *mut GhosttyKeyEvent) {
    todo!()
}
pub unsafe extern "C" fn key_event_set_action(event: *mut GhosttyKeyEvent, action: GhosttyAction) {
    todo!()
}
pub unsafe extern "C" fn key_event_get_action(event: *const GhosttyKeyEvent) -> GhosttyAction {
    todo!()
}

pub unsafe extern "C" fn osc_new() -> *mut GhosttyOsc {
    todo!()
}
pub unsafe extern "C" fn osc_free(osc: *mut GhosttyOsc) {
    todo!()
}
pub unsafe extern "C" fn osc_next(osc: *mut GhosttyOsc) -> c_int {
    todo!()
}
pub unsafe extern "C" fn osc_command_data(
    osc: *const GhosttyOsc,
    out: *mut *const c_char,
    len: *mut usize,
) {
    todo!()
}

pub unsafe extern "C" fn unicode_codepoint_width(cp: u32) -> u8 {
    todo!()
}
pub unsafe extern "C" fn unicode_grapheme_width(data: *const u32, len: usize) -> u8 {
    todo!()
}
pub unsafe extern "C" fn version(out: *mut [c_char; 64]) -> c_int {
    todo!()
}
pub unsafe extern "C" fn sized_init(size: usize) -> *mut c_void {
    todo!()
}
