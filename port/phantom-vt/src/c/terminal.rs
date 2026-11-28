// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/c/terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Ports the self-contained NULL-argument validation prefix of the libghostty-vt C
//! terminal handle API. Every non-NULL path past these checks needs the full
//! `Terminal` object and is deliberately not duplicated here. W2 owns the real
//! `extern "C"` exports; this module mirrors the Zig signatures and the exact
//! early-return results up to that seam.
//!
//! T-0165 exact blockers for the live paths (all `todo!()`, owned by other cards):
//! `terminal.rs:1174 Terminal::init`, `terminal.rs:1177 deinit`,
//! `terminal.rs:1183 vtHandler`, `terminal.rs:1427 fullReset`,
//! `terminal.rs:1225 resize`, `terminal.rs:1421 plainString`,
//! `stream.rs:398 TerminalHandler::init`, `stream.rs:404 resize`,
//! `stream.rs:415 TerminalHandler::vt`. A live `TerminalWrapper` cannot be built
//! from these seams, so no live-handle C body is implemented here.

use super::Result;
use std::ffi::c_void;

/// Upstream `Terminal = ?*TerminalWrapper`; NULL is `std::ptr::null_mut()`.
pub type Terminal = *mut super::GhosttyTerminal;

// ---------------------------------------------------------------------------
// C-facing enums (verbatim values from upstream `Option` / `TerminalData`)
// ---------------------------------------------------------------------------

/// `GhosttyTerminalOption`: `enum(c_int)` with a non-exhaustive tail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct OptionKey(pub i32);

impl OptionKey {
    pub const INVALID: Self = Self(0);
    pub const USERDATA: Self = Self(1);
    pub const WRITE_PTY: Self = Self(2);
    pub const BELL: Self = Self(3);
    pub const ENQUIRY: Self = Self(4);
    pub const XTVERSION: Self = Self(5);
    pub const TITLE_CHANGED: Self = Self(6);
    pub const SIZE_CB: Self = Self(7);
    pub const COLOR_SCHEME: Self = Self(8);
    pub const DEVICE_ATTRIBUTES: Self = Self(9);
    pub const TITLE: Self = Self(10);
    pub const PWD: Self = Self(11);
    pub const COLOR_FOREGROUND: Self = Self(12);
    pub const COLOR_BACKGROUND: Self = Self(13);
    pub const COLOR_CURSOR: Self = Self(14);
    pub const COLOR_PALETTE: Self = Self(15);
    pub const KITTY_IMAGE_STORAGE_LIMIT: Self = Self(16);
    pub const KITTY_IMAGE_MEDIUM_FILE: Self = Self(17);
    pub const KITTY_IMAGE_MEDIUM_TEMP_FILE: Self = Self(18);
    pub const KITTY_IMAGE_MEDIUM_SHARED_MEM: Self = Self(19);
    pub const APC_MAX_BYTES: Self = Self(20);
    pub const APC_MAX_BYTES_KITTY: Self = Self(21);
    pub const SELECTION: Self = Self(22);
    pub const DEFAULT_CURSOR_STYLE: Self = Self(23);
    pub const DEFAULT_CURSOR_BLINK: Self = Self(24);
    pub const GLYPH_PROTOCOL: Self = Self(25);
    pub const PWD_CHANGED: Self = Self(26);
    pub const CLIPBOARD_WRITE: Self = Self(27);
    pub const SCROLLBACK_MAX_BYTES: Self = Self(28);
    pub const SCROLLBACK_MAX_LINES: Self = Self(29);
    pub const DESKTOP_NOTIFICATION: Self = Self(30);
    pub const PROGRESS_REPORT: Self = Self(31);
    pub const CONTINUATION_MAX_BYTES: Self = Self(32);
    pub const TITLE_REPORT: Self = Self(33);
    pub const MODE_DEFAULT: Self = Self(34);
    pub const MODE: Self = Self(35);
    pub const UNKNOWN_SEQUENCE: Self = Self(36);
    pub const UNKNOWN_MAX_BYTES: Self = Self(37);
    pub const TERMINFO_NAME: Self = Self(38);
    pub const CLIPBOARD_READ: Self = Self(39);
    pub const CLIPBOARD_WRITE_MAX_BYTES: Self = Self(40);
    pub const RESIZE_PULL_SCROLLBACK: Self = Self(41);
    pub const RENDER_HOLD: Self = Self(42);
    pub const SEMANTIC_PROMPT: Self = Self(43);
    pub const RESET: Self = Self(44);
    pub const XT_CHECKSUM_REPORT: Self = Self(45);
    pub const XT_CHECKSUM_EXTENSION: Self = Self(46);
    pub const PROGRAM_STATUS: Self = Self(47);
    pub const RESIZE_WINDOW: Self = Self(48);
}

/// `GhosttyTerminalData`: `enum(c_int)` with a non-exhaustive tail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct TerminalData(pub i32);

impl TerminalData {
    pub const INVALID: Self = Self(0);
    pub const COLS: Self = Self(1);
    pub const ROWS: Self = Self(2);
    pub const CURSOR_X: Self = Self(3);
    pub const CURSOR_Y: Self = Self(4);
    pub const CURSOR_PENDING_WRAP: Self = Self(5);
    pub const ACTIVE_SCREEN: Self = Self(6);
    pub const CURSOR_VISIBLE: Self = Self(7);
    pub const KITTY_KEYBOARD_FLAGS: Self = Self(8);
    pub const SCROLLBAR: Self = Self(9);
    pub const CURSOR_SGR_STYLE: Self = Self(10);
    pub const MOUSE_TRACKING: Self = Self(11);
    pub const TITLE: Self = Self(12);
    pub const PWD: Self = Self(13);
    pub const TOTAL_ROWS: Self = Self(14);
    pub const SCROLLBACK_ROWS: Self = Self(15);
    pub const WIDTH_PX: Self = Self(16);
    pub const HEIGHT_PX: Self = Self(17);
    pub const COLOR_FOREGROUND: Self = Self(18);
    pub const COLOR_BACKGROUND: Self = Self(19);
    pub const COLOR_CURSOR: Self = Self(20);
    pub const COLOR_PALETTE: Self = Self(21);
    pub const COLOR_FOREGROUND_DEFAULT: Self = Self(22);
    pub const COLOR_BACKGROUND_DEFAULT: Self = Self(23);
    pub const COLOR_CURSOR_DEFAULT: Self = Self(24);
    pub const COLOR_PALETTE_DEFAULT: Self = Self(25);
    pub const KITTY_IMAGE_STORAGE_LIMIT: Self = Self(26);
    pub const KITTY_IMAGE_MEDIUM_FILE: Self = Self(27);
    pub const KITTY_IMAGE_MEDIUM_TEMP_FILE: Self = Self(28);
    pub const KITTY_IMAGE_MEDIUM_SHARED_MEM: Self = Self(29);
    pub const KITTY_GRAPHICS: Self = Self(30);
    pub const SELECTION: Self = Self(31);
    pub const VIEWPORT_ACTIVE: Self = Self(32);
    pub const VT_PROCESSING_ERROR: Self = Self(33);
    pub const SCROLLBACK_MAX_BYTES: Self = Self(34);
    pub const SCROLLBACK_MAX_LINES: Self = Self(35);
    pub const CONTINUATION_MAX_BYTES: Self = Self(36);
    pub const MODE: Self = Self(37);
    pub const VT_GROUND: Self = Self(38);
    pub const CURSOR_AT_PROMPT: Self = Self(39);
    pub const CLIPBOARD_WRITE_MAX_BYTES: Self = Self(40);
    pub const MOUSE_SHAPE: Self = Self(41);
    pub const MEMORY_USAGE: Self = Self(42);
}

// ---------------------------------------------------------------------------
// Small C structs exercised by the portable null-check cases
// ---------------------------------------------------------------------------

/// Upstream `point.Tag` C values: active, viewport, screen, history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum PointTag {
    Active = 0,
    Viewport = 1,
    Screen = 2,
    History = 3,
}

/// Upstream `point.Coordinate`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Coordinate {
    pub x: u16,
    pub y: u32,
}

/// Upstream `point.Point.C` (tagged C union stand-in).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Point {
    pub tag: PointTag,
    pub coordinate: Coordinate,
}

/// Opaque `grid_ref_c.CGridRef` output slot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(C)]
pub struct CGridRef {
    pub raw: [u8; 24],
}

/// Upstream `ModeConfig` (`.mode` is a packed u15+ansi `ModeTag.Backing`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ModeConfig {
    pub mode: u16,
    pub value: bool,
}

// ---------------------------------------------------------------------------
// Validation prefix of the C API (same early returns as upstream)
// ---------------------------------------------------------------------------

/// Upstream `free`: a NULL handle is a no-op.
pub fn free(terminal: Terminal) {
    if terminal.is_null() {
        return;
    }
    // Full teardown needs the live Terminal object (T-147 seam).
    todo!()
}

/// Upstream `reset`: a NULL handle is a no-op.
pub fn reset(terminal: Terminal) {
    if terminal.is_null() {
        return;
    }
    // `fullReset` + render-hold effects need the Terminal object (T-147 seam).
    todo!()
}

/// Upstream `resize`: NULL terminates with `invalid_value` before any body work.
pub fn resize(
    terminal: Terminal,
    cols: u16,
    rows: u16,
    cell_width_px: u32,
    cell_height_px: u32,
) -> Result {
    if terminal.is_null() {
        return Result::invalid_value;
    }
    let _ = (cols, rows, cell_width_px, cell_height_px);
    // `stream.handler.resize` needs the Terminal object (T-147 seam).
    todo!()
}

/// Upstream `get`: out-pointer, invalid key and NULL-handle checks in order.
pub fn get(terminal: Terminal, data: TerminalData, out: Option<*mut c_void>) -> Result {
    // Upstream `const out_ptr = out orelse return .invalid_value`: a NULL pointer
    // supplied by C (Some(null) through the FFI cast) is a missing out pointer.
    if out.map_or(true, |p| p.is_null()) {
        return Result::invalid_value;
    }
    if data == TerminalData::INVALID {
        return Result::invalid_value;
    }
    match known_data(data) {
        Some(_) => {
            if terminal.is_null() {
                Result::invalid_value
            } else {
                // `getTyped` needs the Terminal object (T-0165 blocker above).
                todo!()
            }
        }
        None => Result::unsupported,
    }
}

/// Upstream `set`: invalid key and NULL-handle checks in order.
pub fn set(terminal: Terminal, option: OptionKey, value: Option<*const c_void>) -> Result {
    if option == OptionKey::INVALID {
        return Result::invalid_value;
    }
    match known_option(option) {
        Some(_) => {
            if terminal.is_null() {
                Result::invalid_value
            } else {
                // `setTyped` needs the Terminal object (T-147 seam).
                let _ = value;
                todo!()
            }
        }
        None => Result::unsupported,
    }
}

/// Upstream `grid_ref`: NULL handle is rejected before point decoding/pinning.
pub fn grid_ref(terminal: Terminal, pt: Point, out_ref: Option<&mut CGridRef>) -> Result {
    if terminal.is_null() {
        return Result::invalid_value;
    }
    let _ = (pt, out_ref);
    // Point pinning needs the live screen/pages (T-147 seam).
    todo!()
}

/// Upstream `point_from_grid_ref`: NULL handle is rejected before ref/tag decode.
pub fn point_from_grid_ref(
    terminal: Terminal,
    ref_: Option<&CGridRef>,
    tag_: PointTag,
    out: Option<&mut Coordinate>,
) -> Result {
    if terminal.is_null() {
        return Result::invalid_value;
    }
    let _ = (ref_, tag_, out);
    // Pin resolution needs the live screen/pages (T-147 seam).
    todo!()
}

/// Upstream `get_multi`: NULL keys/values are rejected before any `get` call.
pub fn get_multi(
    terminal: Terminal,
    count: usize,
    keys: Option<&[TerminalData]>,
    values: Option<&mut [*mut c_void]>,
    out_written: Option<&mut usize>,
) -> Result {
    let keys = match keys {
        Some(k) => k,
        None => return Result::invalid_value,
    };
    let values = match values {
        Some(v) => v,
        None => return Result::invalid_value,
    };
    for i in 0..count {
        let result = get(terminal, keys[i], Some(values[i]));
        if result != Result::success {
            if let Some(w) = out_written {
                *w = i;
            }
            return result;
        }
    }
    if let Some(w) = out_written {
        *w = count;
    }
    Result::success
}

/// True for every named upstream `TerminalData` key (the enum's `_` tail is
/// reported as `unsupported` by `get`).
fn known_data(data: TerminalData) -> Option<()> {
    const ALL: &[TerminalData] = &[
        TerminalData::COLS,
        TerminalData::ROWS,
        TerminalData::CURSOR_X,
        TerminalData::CURSOR_Y,
        TerminalData::CURSOR_PENDING_WRAP,
        TerminalData::ACTIVE_SCREEN,
        TerminalData::CURSOR_VISIBLE,
        TerminalData::KITTY_KEYBOARD_FLAGS,
        TerminalData::SCROLLBAR,
        TerminalData::CURSOR_SGR_STYLE,
        TerminalData::MOUSE_TRACKING,
        TerminalData::TITLE,
        TerminalData::PWD,
        TerminalData::TOTAL_ROWS,
        TerminalData::SCROLLBACK_ROWS,
        TerminalData::WIDTH_PX,
        TerminalData::HEIGHT_PX,
        TerminalData::COLOR_FOREGROUND,
        TerminalData::COLOR_BACKGROUND,
        TerminalData::COLOR_CURSOR,
        TerminalData::COLOR_PALETTE,
        TerminalData::COLOR_FOREGROUND_DEFAULT,
        TerminalData::COLOR_BACKGROUND_DEFAULT,
        TerminalData::COLOR_CURSOR_DEFAULT,
        TerminalData::COLOR_PALETTE_DEFAULT,
        TerminalData::KITTY_IMAGE_STORAGE_LIMIT,
        TerminalData::KITTY_IMAGE_MEDIUM_FILE,
        TerminalData::KITTY_IMAGE_MEDIUM_TEMP_FILE,
        TerminalData::KITTY_IMAGE_MEDIUM_SHARED_MEM,
        TerminalData::KITTY_GRAPHICS,
        TerminalData::SELECTION,
        TerminalData::VIEWPORT_ACTIVE,
        TerminalData::VT_PROCESSING_ERROR,
        TerminalData::SCROLLBACK_MAX_BYTES,
        TerminalData::SCROLLBACK_MAX_LINES,
        TerminalData::CONTINUATION_MAX_BYTES,
        TerminalData::MODE,
        TerminalData::VT_GROUND,
        TerminalData::CURSOR_AT_PROMPT,
        TerminalData::CLIPBOARD_WRITE_MAX_BYTES,
        TerminalData::MOUSE_SHAPE,
        TerminalData::MEMORY_USAGE,
    ];
    if ALL.contains(&data) {
        Some(())
    } else {
        None
    }
}

/// True for every named upstream `Option` key (the `_` tail is `unsupported`).
fn known_option(option: OptionKey) -> Option<()> {
    const ALL: &[OptionKey] = &[
        OptionKey::USERDATA,
        OptionKey::WRITE_PTY,
        OptionKey::BELL,
        OptionKey::ENQUIRY,
        OptionKey::XTVERSION,
        OptionKey::TITLE_CHANGED,
        OptionKey::SIZE_CB,
        OptionKey::COLOR_SCHEME,
        OptionKey::DEVICE_ATTRIBUTES,
        OptionKey::TITLE,
        OptionKey::PWD,
        OptionKey::COLOR_FOREGROUND,
        OptionKey::COLOR_BACKGROUND,
        OptionKey::COLOR_CURSOR,
        OptionKey::COLOR_PALETTE,
        OptionKey::KITTY_IMAGE_STORAGE_LIMIT,
        OptionKey::KITTY_IMAGE_MEDIUM_FILE,
        OptionKey::KITTY_IMAGE_MEDIUM_TEMP_FILE,
        OptionKey::KITTY_IMAGE_MEDIUM_SHARED_MEM,
        OptionKey::APC_MAX_BYTES,
        OptionKey::APC_MAX_BYTES_KITTY,
        OptionKey::SELECTION,
        OptionKey::DEFAULT_CURSOR_STYLE,
        OptionKey::DEFAULT_CURSOR_BLINK,
        OptionKey::GLYPH_PROTOCOL,
        OptionKey::PWD_CHANGED,
        OptionKey::CLIPBOARD_WRITE,
        OptionKey::SCROLLBACK_MAX_BYTES,
        OptionKey::SCROLLBACK_MAX_LINES,
        OptionKey::DESKTOP_NOTIFICATION,
        OptionKey::PROGRESS_REPORT,
        OptionKey::CONTINUATION_MAX_BYTES,
        OptionKey::TITLE_REPORT,
        OptionKey::MODE_DEFAULT,
        OptionKey::MODE,
        OptionKey::UNKNOWN_SEQUENCE,
        OptionKey::UNKNOWN_MAX_BYTES,
        OptionKey::TERMINFO_NAME,
        OptionKey::CLIPBOARD_READ,
        OptionKey::CLIPBOARD_WRITE_MAX_BYTES,
        OptionKey::RESIZE_PULL_SCROLLBACK,
        OptionKey::RENDER_HOLD,
        OptionKey::SEMANTIC_PROMPT,
        OptionKey::RESET,
        OptionKey::XT_CHECKSUM_REPORT,
        OptionKey::XT_CHECKSUM_EXTENSION,
        OptionKey::PROGRAM_STATUS,
        OptionKey::RESIZE_WINDOW,
    ];
    if ALL.contains(&option) {
        Some(())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "free null"
    #[test]
    fn free_null() {
        free(std::ptr::null_mut());
    }

    // upstream test: "reset null"
    #[test]
    fn reset_null() {
        reset(std::ptr::null_mut());
    }

    // upstream test: "resize null"
    #[test]
    fn resize_null() {
        assert_eq!(
            Result::invalid_value,
            resize(std::ptr::null_mut(), 80, 24, 9, 18)
        );
    }

    // upstream test: "resize null terminal"
    #[test]
    fn resize_null_terminal() {
        assert_eq!(
            Result::invalid_value,
            resize(std::ptr::null_mut(), 100, 40, 9, 18)
        );
    }

    // upstream test: "get null"
    #[test]
    fn get_null() {
        let mut cols: u16 = 0;
        assert_eq!(
            Result::invalid_value,
            get(
                std::ptr::null_mut(),
                TerminalData::COLS,
                Some(&mut cols as *mut u16 as *mut c_void),
            )
        );
    }

    // extra parity check (not an upstream block): upstream `out orelse` rejects a
    // NULL out pointer even when it arrives through the FFI as Some(null).
    #[test]
    fn get_null_out_pointer_slot() {
        assert_eq!(
            Result::invalid_value,
            get(
                std::ptr::null_mut(),
                TerminalData::COLS,
                Some(std::ptr::null_mut()),
            )
        );
    }

    // upstream test: "set and get mode null"
    #[test]
    fn set_and_get_mode_null() {
        // 25 encoded as upstream's packed ModeTag (.value = 25, .ansi = false).
        let mut config = ModeConfig {
            mode: 25,
            value: true,
        };
        assert_eq!(
            Result::invalid_value,
            set(
                std::ptr::null_mut(),
                OptionKey::MODE,
                Some(&config as *const ModeConfig as *const c_void),
            )
        );
        assert_eq!(
            Result::invalid_value,
            get(
                std::ptr::null_mut(),
                TerminalData::MODE,
                Some(&mut config as *mut ModeConfig as *mut c_void),
            )
        );
    }

    // upstream test: "grid_ref null terminal"
    #[test]
    fn grid_ref_null_terminal() {
        let mut out_ref = CGridRef::default();
        let pt = Point {
            tag: PointTag::Active,
            coordinate: Coordinate { x: 0, y: 0 },
        };
        assert_eq!(
            Result::invalid_value,
            grid_ref(std::ptr::null_mut(), pt, Some(&mut out_ref))
        );
    }

    // upstream test: "point_from_grid_ref null terminal"
    #[test]
    fn point_from_grid_ref_null_terminal() {
        let mut out = Coordinate::default();
        let mut reference = CGridRef::default();
        assert_eq!(
            Result::invalid_value,
            point_from_grid_ref(
                std::ptr::null_mut(),
                Some(&mut reference),
                PointTag::Active,
                Some(&mut out),
            )
        );
    }

    // upstream test: "get_multi null keys returns invalid_value"
    #[test]
    fn get_multi_null_keys_returns_invalid_value() {
        let mut cols: u16 = 0;
        let mut values = [&mut cols as *mut u16 as *mut c_void];
        assert_eq!(
            Result::invalid_value,
            get_multi(std::ptr::null_mut(), 1, None, Some(&mut values), None)
        );
    }
}
