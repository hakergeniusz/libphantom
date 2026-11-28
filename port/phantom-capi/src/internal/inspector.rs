// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: include/ghostty.h @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `ghostty_inspector_*` family (13 functions, ghostty.h:1276-1300). The
//! inspector is deferred behind the default-off `inspector` cargo feature
//! (D10); every symbol stays exported and returns a neutral value on Linux.

use super::types::{InspectorHandlePtr, SurfaceHandlePtr, Text};
use std::ffi::c_char;

/// `ghostty_surface_inspector` (ghostty.h:1276).
#[no_mangle]
pub extern "C" fn ghostty_surface_inspector(_surface: SurfaceHandlePtr) -> InspectorHandlePtr {
    std::ptr::null_mut()
}

/// `ghostty_inspector_free` (ghostty.h:1277): note the upstream signature takes
/// the *surface*, not an inspector handle.
#[no_mangle]
pub extern "C" fn ghostty_inspector_free(_surface: SurfaceHandlePtr) {}

/// `ghostty_inspector_set_focus` (ghostty.h:1278).
#[no_mangle]
pub extern "C" fn ghostty_inspector_set_focus(_inspector: InspectorHandlePtr, _focused: bool) {}

/// `ghostty_inspector_set_content_scale` (ghostty.h:1279).
#[no_mangle]
pub extern "C" fn ghostty_inspector_set_content_scale(
    _inspector: InspectorHandlePtr,
    _x: f64,
    _y: f64,
) {
}

/// `ghostty_inspector_set_size` (ghostty.h:1280).
#[no_mangle]
pub extern "C" fn ghostty_inspector_set_size(
    _inspector: InspectorHandlePtr,
    _width: u32,
    _height: u32,
) {
}

/// `ghostty_inspector_mouse_button` (ghostty.h:1281-1284).
#[no_mangle]
pub extern "C" fn ghostty_inspector_mouse_button(
    _inspector: InspectorHandlePtr,
    _state: i32,
    _button: i32,
    _mods: i32,
) {
}

/// `ghostty_inspector_mouse_pos` (ghostty.h:1285).
#[no_mangle]
pub extern "C" fn ghostty_inspector_mouse_pos(
    _inspector: InspectorHandlePtr,
    _x: f64,
    _y: f64,
) {
}

/// `ghostty_inspector_mouse_scroll` (ghostty.h:1286-1289).
#[no_mangle]
pub extern "C" fn ghostty_inspector_mouse_scroll(
    _inspector: InspectorHandlePtr,
    _x: f64,
    _y: f64,
    _mods: i32,
) {
}

/// `ghostty_inspector_key` (ghostty.h:1290-1293).
#[no_mangle]
pub extern "C" fn ghostty_inspector_key(
    _inspector: InspectorHandlePtr,
    _action: i32,
    _key: i32,
    _mods: i32,
) {
}

/// `ghostty_inspector_text` (ghostty.h:1294).
#[no_mangle]
pub extern "C" fn ghostty_inspector_text(_inspector: InspectorHandlePtr, _text: *const c_char) {}

/// `ghostty_inspector_metal_init` (ghostty.h:1297).
#[no_mangle]
pub extern "C" fn ghostty_inspector_metal_init(
    _inspector: InspectorHandlePtr,
    _device: *mut std::ffi::c_void,
) -> bool {
    todo!("DEFERRED: Metal inspector renderer is macOS-only")
}

/// `ghostty_inspector_metal_render` (ghostty.h:1298).
#[no_mangle]
pub extern "C" fn ghostty_inspector_metal_render(
    _inspector: InspectorHandlePtr,
    _encoder: *mut std::ffi::c_void,
    _view: *mut std::ffi::c_void,
) {
    todo!("DEFERRED: Metal inspector renderer is macOS-only")
}

/// `ghostty_inspector_metal_shutdown` (ghostty.h:1299).
#[no_mangle]
pub extern "C" fn ghostty_inspector_metal_shutdown(_inspector: InspectorHandlePtr) -> bool {
    todo!("DEFERRED: Metal inspector renderer is macOS-only")
}

// Keep `Text` named in this module so the C type inventory is explicit even
// though the inspector never allocates a text buffer on this platform.
#[allow(dead_code)]
fn _text_layout(_: Text) {}
