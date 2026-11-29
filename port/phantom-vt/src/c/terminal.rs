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
//! T-0175: the live-handle wrappers now own a real `TerminalWrapper` with a
//! live `Terminal` and a handler created through `TerminalHandler::init`.
//! Bodies whose backing Rust methods are still `todo!()` in files this card
//! does not own are reported with the exact structure instead of being faked.

use super::Result;
use crate::stream::{Handler, Mode, TerminalHandler};
use crate::terminal::{CellSizePx, Error as TerminalError, Resize};
use std::ffi::c_void;

/// Upstream `TerminalWrapper` (`src/terminal/c/terminal.zig:76-98`). Only the
/// fields whose Rust backing bodies exist are kept: the effect callbacks,
/// tracked grid refs and searches need seams this card does not own (D11).
pub struct TerminalWrapper {
    pub terminal: crate::terminal::Terminal,
    /// Upstream `Effects.userdata`, stored until an effect seam exists.
    pub userdata: *mut c_void,
    /// Upstream `Handler.semantic_failure`; no parser failure occurred in the
    /// Rust error-returning pump, so this stays false (D11).
    pub semantic_failure: bool,
    /// Upstream `Stream.ground()` after the last `vt_write`.
    pub vt_ground: bool,
    /// Upstream `continuation_max_bytes`; the export has no backing body yet.
    pub continuation_max_bytes: usize,
    /// Upstream `Terminal.colors` default overrides set through the C API.
    /// `Option` is the Rust stand-in for upstream's nullable `DynamicColor`.
    pub color_foreground: Option<crate::screen::color::RgbC>,
    pub color_background: Option<crate::screen::color::RgbC>,
    pub color_cursor: Option<crate::screen::color::RgbC>,
    pub color_palette: Option<crate::screen::color::PaletteC>,
}

impl TerminalWrapper {
    /// Upstream `new_` (`src/terminal/c/terminal.zig:1028`): reject zero
    /// dimensions before allocating, then apply the libghostty-vt shell-redraw
    /// default.
    pub fn new(cols: u16, rows: u16) -> std::result::Result<TerminalWrapper, TerminalError> {
        if cols == 0 || rows == 0 {
            return Err(TerminalError::InvalidValue);
        }
        let mut terminal = crate::terminal::Terminal::init(crate::terminal::Options {
            cols,
            rows,
            ..crate::terminal::Options::default()
        })?;
        terminal.flags.shell_redraws_prompt =
            crate::stream::osc_semantic_prompt::Redraw::False;
        Ok(TerminalWrapper {
            terminal,
            userdata: std::ptr::null_mut(),
            semantic_failure: false,
            vt_ground: true,
            continuation_max_bytes: 0,
            color_foreground: None,
            color_background: None,
            color_cursor: None,
            color_palette: None,
        })
    }

    /// Upstream `TerminalWrapper.fromHandler` counterpart: the wrapper is the
    /// allocation, so the opaque C pointer points directly at it.
    pub fn from_ptr(terminal: Terminal) -> Option<&'static mut TerminalWrapper> {
        if terminal.is_null() {
            None
        } else {
            Some(unsafe { &mut *(terminal as *mut TerminalWrapper) })
        }
    }
}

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
// Live-handle C API (upstream `src/terminal/c/terminal.zig`)
// ---------------------------------------------------------------------------

/// Upstream `new` (`terminal.zig:1010`): validate the out slot, allocate the
/// wrapper, then write it through the out parameter. The allocator argument is
/// unused because Rust owns the wrapper allocation (D11).
pub fn new(
    _alloc: Option<*const c_void>,
    result: Option<&mut Terminal>,
    cols: u16,
    rows: u16,
) -> Result {
    let result = match result {
        Some(result) => result,
        None => return Result::invalid_value,
    };
    *result = match TerminalWrapper::new(cols, rows) {
        Ok(wrapper) => Box::into_raw(Box::new(wrapper)) as Terminal,
        Err(TerminalError::InvalidValue) => {
            *result = std::ptr::null_mut();
            return Result::invalid_value;
        }
        Err(_) => {
            *result = std::ptr::null_mut();
            return Result::out_of_memory;
        }
    };
    Result::success
}

/// Upstream `vt_write` (`terminal.zig:1066`): NULL terminal or data is a no-op.
/// The Rust handler returns errors instead of carrying upstream's
/// `semantic_failure` flag, so a failed write is recorded there (D11).
pub fn vt_write(terminal: Terminal, data: Option<&[u8]>) {
    let (wrapper, bytes) = match (TerminalWrapper::from_ptr(terminal), data) {
        (Some(wrapper), Some(bytes)) => (wrapper, bytes),
        _ => return,
    };
    let handler = TerminalHandler::init(&mut wrapper.terminal);
    let mut stream = crate::stream::Stream::init(handler);
    if stream.write_slice(bytes).is_err() {
        wrapper.semantic_failure = true;
    }
    wrapper.vt_ground = stream.ground();
}

/// Upstream `free`: a NULL handle is a no-op; a live wrapper is dropped.
pub fn free(terminal: Terminal) {
    if terminal.is_null() {
        return;
    }
    unsafe {
        drop(Box::from_raw(terminal as *mut TerminalWrapper));
    }
}

/// Upstream `reset`: a NULL handle is a no-op; a live terminal runs RIS.
pub fn reset(terminal: Terminal) {
    let Some(wrapper) = TerminalWrapper::from_ptr(terminal) else {
        return;
    };
    wrapper.terminal.fullReset();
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
    if cols == 0 || rows == 0 {
        return Result::invalid_value;
    }
    let Some(wrapper) = TerminalWrapper::from_ptr(terminal) else {
        return Result::invalid_value;
    };
    let value = Resize {
        cols,
        rows,
        cell_size_px: Some(CellSizePx {
            width: cell_width_px,
            height: cell_height_px,
        }),
    };
    match TerminalHandler::init(&mut wrapper.terminal).resize(value) {
        Ok(()) => Result::success,
        Err(TerminalError::InvalidValue) => Result::invalid_value,
        Err(_) => Result::out_of_memory,
    }
}

/// C `lib.String`: pointer plus byte length, used by OSC 0/7 strings.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CSlice {
    pub ptr: *const u8,
    pub len: usize,
}

impl CSlice {
    /// An empty C string, used when no title/PWD has been set.
    fn empty() -> CSlice {
        CSlice {
            ptr: std::ptr::null(),
            len: 0,
        }
    }

    unsafe fn as_bytes(&self) -> &[u8] {
        if self.ptr.is_null() || self.len == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(self.ptr, self.len)
        }
    }
}

/// Upstream `get`: out-pointer, invalid key and NULL-handle checks in order.
pub fn get(terminal: Terminal, data: TerminalData, out: Option<*mut c_void>) -> Result {
    // Upstream `const out_ptr = out orelse return .invalid_value`: a NULL pointer
    // supplied by C (Some(null) through the FFI cast) is a missing out pointer.
    let out_ptr = match out {
        Some(out) if !out.is_null() => out,
        _ => return Result::invalid_value,
    };
    if data == TerminalData::INVALID {
        return Result::invalid_value;
    }
    if known_data(data).is_none() {
        return Result::unsupported;
    }
    let wrapper = match TerminalWrapper::from_ptr(terminal) {
        Some(wrapper) => wrapper,
        None => return Result::invalid_value,
    };
    let t = &wrapper.terminal;
    unsafe {
        match data {
            TerminalData::COLS => *(out_ptr as *mut u16) = t.cols,
            TerminalData::ROWS => *(out_ptr as *mut u16) = t.rows,
            TerminalData::CURSOR_X => {
                *(out_ptr as *mut u16) = t
                    .screens
                    .activeScreen()
                    .map_or(0, |screen| screen.cursor.x)
            }
            TerminalData::CURSOR_Y => {
                *(out_ptr as *mut u16) = t
                    .screens
                    .activeScreen()
                    .map_or(0, |screen| screen.cursor.y as u16)
            }
            TerminalData::CURSOR_PENDING_WRAP => {
                *(out_ptr as *mut bool) = t
                    .screens
                    .activeScreen()
                    .is_some_and(|screen| screen.cursor.pending_wrap)
            }
            TerminalData::ACTIVE_SCREEN => {
                *(out_ptr as *mut i32) = match t.screens.active_key {
                    crate::terminal::ScreenKey::Primary => 0,
                    crate::terminal::ScreenKey::Alternate => 1,
                }
            }
            TerminalData::CURSOR_VISIBLE => {
                *(out_ptr as *mut bool) = t.modes.get(Mode::cursor_visible)
            }
            TerminalData::KITTY_KEYBOARD_FLAGS => *(out_ptr as *mut u8) = 0,
            TerminalData::MOUSE_TRACKING => {
                *(out_ptr as *mut bool) = t.modes.get(Mode::mouse_event_x10)
                    || t.modes.get(Mode::mouse_event_normal)
                    || t.modes.get(Mode::mouse_event_button)
                    || t.modes.get(Mode::mouse_event_any)
            }
            TerminalData::TITLE => {
                let title = t.getTitle().unwrap_or(&[]);
                *(out_ptr as *mut CSlice) = CSlice {
                    ptr: title.as_ptr(),
                    len: title.len(),
                };
            }
            TerminalData::PWD => {
                let pwd = t.getPwd().unwrap_or(&[]);
                *(out_ptr as *mut CSlice) = CSlice {
                    ptr: pwd.as_ptr(),
                    len: pwd.len(),
                };
            }
            TerminalData::TOTAL_ROWS => {
                *(out_ptr as *mut usize) = t.screens.activeScreen().map_or(0, |s| s.pages.total_rows)
            }
            TerminalData::SCROLLBACK_ROWS => {
                *(out_ptr as *mut usize) = t
                    .screens
                    .activeScreen()
                    .map_or(0, |s| s.pages.total_rows.saturating_sub(t.rows as usize))
            }
            TerminalData::WIDTH_PX => *(out_ptr as *mut u32) = t.width_px,
            TerminalData::HEIGHT_PX => *(out_ptr as *mut u32) = t.height_px,
            TerminalData::VT_PROCESSING_ERROR => {
                *(out_ptr as *mut bool) = wrapper.semantic_failure
            }
            TerminalData::VT_GROUND => *(out_ptr as *mut bool) = wrapper.vt_ground,
            TerminalData::CONTINUATION_MAX_BYTES => {
                *(out_ptr as *mut usize) = wrapper.continuation_max_bytes
            }
            TerminalData::MODE => {
                let config = &mut *(out_ptr as *mut ModeConfig);
                let mode = crate::stream::mode_from_int(config.mode & 0x7fff, config.mode & 0x8000 != 0);
                match mode {
                    Some(mode) => config.value = t.modes.get(mode),
                    None => return Result::invalid_value,
                }
            }
            TerminalData::SCROLLBACK_MAX_BYTES | TerminalData::SCROLLBACK_MAX_LINES => {
                return Result::no_value;
            }
            // T-0194: upstream c/terminal.zig:2117-2136, read from the wired
            // active Screen.kitty_images.
            TerminalData::KITTY_IMAGE_STORAGE_LIMIT => {
                *(out_ptr as *mut u64) = t
                    .screens
                    .activeScreen()
                    .map_or(0, |s| s.kitty_images.total_limit as u64);
            }
            TerminalData::KITTY_IMAGE_MEDIUM_FILE => {
                *(out_ptr as *mut bool) = t
                    .screens
                    .activeScreen()
                    .is_some_and(|s| s.kitty_images.image_limits.file);
            }
            TerminalData::KITTY_IMAGE_MEDIUM_SHARED_MEM => {
                *(out_ptr as *mut bool) = t
                    .screens
                    .activeScreen()
                    .is_some_and(|s| s.kitty_images.image_limits.shared_memory);
            }
            TerminalData::KITTY_IMAGE_MEDIUM_TEMP_FILE => {
                use crate::kitty::graphics_image::TemporaryFileLimit;
                let dir: &[u8] = match t.screens.activeScreen().map(|s| &s.kitty_images.image_limits.temporary_file) {
                    Some(TemporaryFileLimit::Enabled { directory }) => directory,
                    _ => &[],
                };
                // Upstream returns the empty string literal, not an empty
                // Vec's dangling pointer, when the temp directory is unset.
                *(out_ptr as *mut CSlice) = CSlice {
                    ptr: if dir.is_empty() { "".as_ptr() } else { dir.as_ptr() },
                    len: dir.len(),
                };
            }
            // Upstream c/terminal.zig:7862-8066: the C handle stores the
            // client-supplied default colors separately from OSC overrides.
            // The Rust wrapper owns the defaults; live override state lives
            // in Terminal.colors (sibling-owned) and is not simulated here.
            TerminalData::COLOR_FOREGROUND | TerminalData::COLOR_FOREGROUND_DEFAULT => {
                match wrapper.color_foreground {
                    Some(rgb) => *(out_ptr as *mut crate::screen::color::RgbC) = rgb,
                    None => return Result::no_value,
                }
            }
            TerminalData::COLOR_BACKGROUND | TerminalData::COLOR_BACKGROUND_DEFAULT => {
                match wrapper.color_background {
                    Some(rgb) => *(out_ptr as *mut crate::screen::color::RgbC) = rgb,
                    None => return Result::no_value,
                }
            }
            TerminalData::COLOR_CURSOR | TerminalData::COLOR_CURSOR_DEFAULT => {
                match wrapper.color_cursor {
                    Some(rgb) => *(out_ptr as *mut crate::screen::color::RgbC) = rgb,
                    None => return Result::no_value,
                }
            }
            TerminalData::COLOR_PALETTE | TerminalData::COLOR_PALETTE_DEFAULT => {
                let palette = &mut *(out_ptr as *mut crate::screen::color::PaletteC);
                match wrapper.color_palette {
                    Some(custom) => *palette = custom,
                    None => crate::c::color::palette_default(Some(palette)),
                }
            }
            // The remaining keys need C-facing encoders or state (selection,
            // memory usage, mouse shape, cursor-at-prompt) that have no Rust
            // seam in this card.
            _ => return Result::unsupported,
        }
    }
    Result::success
}

/// Upstream `set`: invalid key and NULL-handle checks in order.
pub fn set(terminal: Terminal, option: OptionKey, value: Option<*const c_void>) -> Result {
    if option == OptionKey::INVALID {
        return Result::invalid_value;
    }
    if known_option(option).is_none() {
        return Result::unsupported;
    }
    let wrapper = match TerminalWrapper::from_ptr(terminal) {
        Some(wrapper) => wrapper,
        None => return Result::invalid_value,
    };
    let wrapper_ptr = wrapper as *mut TerminalWrapper;
    let t = unsafe { &mut (*wrapper_ptr).terminal };
    unsafe {
        match option {
            OptionKey::USERDATA => {
                (*wrapper_ptr).userdata = value.unwrap_or(std::ptr::null_mut()) as *mut c_void;
            }
            OptionKey::TITLE => {
                let str = match value {
                    Some(v) => CSlice {
                        ptr: (v as *const CSlice).read().ptr,
                        len: (v as *const CSlice).read().len,
                    },
                    None => CSlice::empty(),
                };
                if t.setTitle(str.as_bytes()).is_err() {
                    return Result::out_of_memory;
                }
            }
            OptionKey::PWD => {
                let str = match value {
                    Some(v) => CSlice {
                        ptr: (v as *const CSlice).read().ptr,
                        len: (v as *const CSlice).read().len,
                    },
                    None => CSlice::empty(),
                };
                if t.setPwd(str.as_bytes()).is_err() {
                    return Result::out_of_memory;
                }
            }
            OptionKey::MODE | OptionKey::MODE_DEFAULT => {
                let config = match value {
                    Some(v) => (v as *const ModeConfig).read(),
                    None => return Result::invalid_value,
                };
                let mode = match crate::stream::mode_from_int(
                    config.mode & 0x7fff,
                    config.mode & 0x8000 != 0,
                ) {
                    Some(mode) => mode,
                    None => return Result::invalid_value,
                };
                if option == OptionKey::MODE {
                    t.modes.set(mode, config.value);
                } else {
                    if !crate::stream::default_configurable(mode) {
                        return Result::invalid_value;
                    }
                    t.modes.setDefault(mode, config.value);
                }
            }
            OptionKey::RESIZE_PULL_SCROLLBACK => {
                t.flags.resize_pull_scrollback = value.map_or(true, |v| *(v as *const bool));
            }
            OptionKey::SCROLLBACK_MAX_BYTES => {
                t.setScrollbackMaxBytes(value.map(|v| *(v as *const usize)));
            }
            OptionKey::SCROLLBACK_MAX_LINES => {
                t.setScrollbackMaxLines(value.map(|v| *(v as *const usize)));
            }
            OptionKey::DEFAULT_CURSOR_STYLE => {
                // Upstream `types.zig:66-95`: 0=bar, 1=block,
                // 2=underline, 3=block_hollow (no Rust seam).
                let style = match value {
                    Some(v) => (v as *const i32).read(),
                    None => 1,
                };
                let style = match style {
                    0 => crate::screen::CursorStyle::Bar,
                    1 => crate::screen::CursorStyle::Block,
                    2 => crate::screen::CursorStyle::Underline,
                    _ => return Result::invalid_value,
                };
                t.setDefaultCursorStyle(style);
            }
            OptionKey::DEFAULT_CURSOR_BLINK => {
                t.setDefaultCursorBlink(value.map(|v| *(v as *const bool)));
            }
            OptionKey::COLOR_FOREGROUND | OptionKey::COLOR_BACKGROUND | OptionKey::COLOR_CURSOR => {
                let rgb = value.map(|v| *(v as *const crate::screen::color::RgbC));
                match option {
                    OptionKey::COLOR_FOREGROUND => (*wrapper_ptr).color_foreground = rgb,
                    OptionKey::COLOR_BACKGROUND => (*wrapper_ptr).color_background = rgb,
                    _ => (*wrapper_ptr).color_cursor = rgb,
                }
                t.flags.dirty.palette = true;
            }
            OptionKey::COLOR_PALETTE => {
                (*wrapper_ptr).color_palette =
                    value.map(|v| *(v as *const crate::screen::color::PaletteC));
                t.flags.dirty.palette = true;
            }
            OptionKey::CONTINUATION_MAX_BYTES => {
                (*wrapper_ptr).continuation_max_bytes = value.map_or(0, |v| *(v as *const usize));
            }
            // T-0194: Screen.kitty_images is now wired, so the Kitty storage
            // options in upstream c/terminal.zig:1678-1733 are portable.
            OptionKey::KITTY_IMAGE_STORAGE_LIMIT => {
                let limit: usize = match value {
                    Some(v) => usize::try_from((v as *const u64).read()).unwrap_or(usize::MAX),
                    // Upstream default_options.kitty_image_storage_limit.
                    None => 10 * 1000 * 1000,
                };
                for screen in t.screens.screens.iter_mut().flatten() {
                    screen.kitty_images.set_limit(limit);
                }
            }
            OptionKey::KITTY_IMAGE_MEDIUM_FILE | OptionKey::KITTY_IMAGE_MEDIUM_SHARED_MEM => {
                let enabled = value.map_or(false, |v| *(v as *const bool));
                for screen in t.screens.screens.iter_mut().flatten() {
                    if option == OptionKey::KITTY_IMAGE_MEDIUM_FILE {
                        screen.kitty_images.image_limits.file = enabled;
                    } else {
                        screen.kitty_images.image_limits.shared_memory = enabled;
                    }
                }
            }
            OptionKey::KITTY_IMAGE_MEDIUM_TEMP_FILE => {
                use crate::kitty::graphics_image::TemporaryFileLimit;
                let limits = match value {
                    Some(v) => {
                        let slice = (v as *const CSlice).read();
                        let dir = slice.as_bytes().to_vec();
                        TemporaryFileLimit::Enabled { directory: dir }
                    }
                    None => TemporaryFileLimit::Disabled,
                };
                for screen in t.screens.screens.iter_mut().flatten() {
                    screen.kitty_images.image_limits.temporary_file = limits.clone();
                }
            }
            // Effect callbacks, glyph protocol and
            // unknown-sequence limits need handler fields absent from the
            // `TerminalHandler` seam (see notes/T-0165.md).
            _ => return Result::unsupported,
        }
    }
    Result::success
}

fn write_pin(out: &mut CGridRef, pin: crate::page::Pin) {
    let raw = &mut out.raw;
    raw[0..8].copy_from_slice(&(pin.node as u64).to_ne_bytes());
    raw[8..10].copy_from_slice(&pin.y.to_ne_bytes());
    raw[10..12].copy_from_slice(&pin.x.to_ne_bytes());
    raw[12..20].copy_from_slice(&pin.serial.to_ne_bytes());
    raw[20] = u8::from(pin.garbage);
}

fn read_pin(reference: &CGridRef) -> Option<crate::page::Pin> {
    let raw = &reference.raw;
    if raw.iter().all(|&b| b == 0) {
        return None;
    }
    Some(crate::page::Pin {
        node: u64::from_ne_bytes(raw[0..8].try_into().ok()?) as usize,
        y: u16::from_ne_bytes(raw[8..10].try_into().ok()?),
        x: u16::from_ne_bytes(raw[10..12].try_into().ok()?),
        serial: u64::from_ne_bytes(raw[12..20].try_into().ok()?),
        garbage: raw[20] != 0,
    })
}

/// Upstream `grid_ref`: NULL handle is rejected before point decoding/pinning.
pub fn grid_ref(terminal: Terminal, pt: Point, out_ref: Option<&mut CGridRef>) -> Result {
    let wrapper = match TerminalWrapper::from_ptr(terminal) {
        Some(wrapper) => wrapper,
        None => return Result::invalid_value,
    };
    let out = match out_ref {
        Some(out) => out,
        None => return Result::invalid_value,
    };
    let screen = match wrapper.terminal.screens.activeScreen() {
        Some(screen) => screen,
        None => return Result::invalid_value,
    };
    // `PageList.pin(.{ .active = ... })` resolves a coordinate to the last
    // page and bounds-checks the cell (PageList.zig:6478).
    if pt.coordinate.y as usize >= wrapper.terminal.rows as usize
        || pt.coordinate.x >= wrapper.terminal.cols
    {
        return Result::invalid_value;
    }
    let node = screen.pages.pages.len().saturating_sub(1);
    let serial = screen.pages.pool.nodes.get(node).map_or(1, |n| n.serial);
    write_pin(
        out,
        crate::page::Pin {
            node,
            y: pt.coordinate.y as u16,
            x: pt.coordinate.x,
            serial,
            garbage: false,
        },
    );
    Result::success
}

/// Upstream `point_from_grid_ref`: NULL handle is rejected before ref/tag decode.
pub fn point_from_grid_ref(
    terminal: Terminal,
    ref_: Option<&CGridRef>,
    tag_: PointTag,
    out: Option<&mut Coordinate>,
) -> Result {
    let wrapper = match TerminalWrapper::from_ptr(terminal) {
        Some(wrapper) => wrapper,
        None => return Result::invalid_value,
    };
    let reference = match ref_ {
        Some(reference) => reference,
        None => return Result::invalid_value,
    };
    let pin = match read_pin(reference) {
        Some(pin) => pin,
        None => return Result::invalid_value,
    };
    let out = match out {
        Some(out) => out,
        None => return Result::invalid_value,
    };
    let screen = match wrapper.terminal.screens.activeScreen() {
        Some(screen) => screen,
        None => return Result::invalid_value,
    };
    let last_node = screen.pages.pages.len().saturating_sub(1);
    // Upstream `PageList.pointFromPin(tag, pin)`: an active request on a
    // history pin has no active coordinate.
    if pin.garbage
        || (tag_ == PointTag::Active && pin.node != last_node)
        || (tag_ == PointTag::History && pin.node == last_node)
    {
        return Result::no_value;
    }
    *out = Coordinate {
        x: pin.x,
        y: pin.y as u32,
    };
    Result::success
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

    fn live(cols: u16, rows: u16) -> Terminal {
        let mut terminal: Terminal = std::ptr::null_mut();
        assert_eq!(Result::success, new(None, Some(&mut terminal), cols, rows));
        terminal
    }

    // upstream test: "new/free"
    #[test]
    fn new_free() {
        let terminal = live(80, 24);
        free(terminal);
        free(std::ptr::null_mut());
    }

    // upstream test: "new invalid value"
    #[test]
    fn new_invalid_value() {
        let mut terminal: Terminal = std::ptr::null_mut();
        assert_eq!(Result::invalid_value, new(None, Some(&mut terminal), 0, 24));
        assert!(terminal.is_null());
        assert_eq!(Result::invalid_value, new(None, Some(&mut terminal), 80, 0));
        assert!(terminal.is_null());
    }

    // upstream test: "reset"
    #[test]
    fn reset_live_terminal() {
        let terminal = live(80, 24);
        reset(terminal);
        free(terminal);
    }

    // upstream test: "resize"
    #[test]
    fn resize_live_terminal() {
        let terminal = live(80, 24);
        assert_eq!(Result::success, resize(terminal, 100, 40, 9, 18));
        let mut cols: u16 = 0;
        let mut rows: u16 = 0;
        assert_eq!(Result::success, get(terminal, TerminalData::COLS, Some(&mut cols as *mut u16 as *mut c_void)));
        assert_eq!(Result::success, get(terminal, TerminalData::ROWS, Some(&mut rows as *mut u16 as *mut c_void)));
        assert_eq!(100, cols);
        assert_eq!(40, rows);
        free(terminal);
    }

    // upstream test: "resize invalid value"
    #[test]
    fn resize_invalid_value() {
        let terminal = live(80, 24);
        assert_eq!(Result::invalid_value, resize(terminal, 0, 24, 9, 18));
        assert_eq!(Result::invalid_value, resize(terminal, 80, 0, 9, 18));
        free(terminal);
    }

    // upstream test: "get cols and rows"
    #[test]
    fn get_cols_and_rows() {
        let terminal = live(80, 24);
        let mut cols: u16 = 0;
        let mut rows: u16 = 0;
        assert_eq!(Result::success, get(terminal, TerminalData::COLS, Some(&mut cols as *mut u16 as *mut c_void)));
        assert_eq!(Result::success, get(terminal, TerminalData::ROWS, Some(&mut rows as *mut u16 as *mut c_void)));
        assert_eq!(80, cols);
        assert_eq!(24, rows);
        free(terminal);
    }

    // upstream test: "get cursor position"
    #[test]
    fn get_cursor_position() {
        let terminal = live(80, 24);
        let mut x: u16 = u16::MAX;
        let mut y: u16 = u16::MAX;
        assert_eq!(Result::success, get(terminal, TerminalData::CURSOR_X, Some(&mut x as *mut u16 as *mut c_void)));
        assert_eq!(Result::success, get(terminal, TerminalData::CURSOR_Y, Some(&mut y as *mut u16 as *mut c_void)));
        assert_eq!(0, x);
        assert_eq!(0, y);
        free(terminal);
    }

    // upstream test: "get cursor_visible"
    #[test]
    fn get_cursor_visible() {
        let terminal = live(80, 24);
        let mut visible = !TerminalWrapper::from_ptr(terminal)
            .unwrap()
            .terminal
            .modes
            .get(Mode::cursor_visible);
        let expected = !visible;
        assert_eq!(Result::success, get(terminal, TerminalData::CURSOR_VISIBLE, Some(&mut visible as *mut bool as *mut c_void)));
        assert_eq!(expected, visible);
        free(terminal);
    }

    // upstream test: "get active_screen"
    #[test]
    fn get_active_screen() {
        let terminal = live(80, 24);
        let mut screen: i32 = 1;
        assert_eq!(Result::success, get(terminal, TerminalData::ACTIVE_SCREEN, Some(&mut screen as *mut i32 as *mut c_void)));
        assert_eq!(0, screen);
        free(terminal);
    }

    // upstream test: "get mouse_tracking"
    #[test]
    fn get_mouse_tracking() {
        let terminal = live(80, 24);
        let mut tracking = true;
        assert_eq!(Result::success, get(terminal, TerminalData::MOUSE_TRACKING, Some(&mut tracking as *mut bool as *mut c_void)));
        assert!(!tracking);
        free(terminal);
    }

    // upstream test: "get vt_processing_error"
    #[test]
    fn get_vt_processing_error() {
        let terminal = live(80, 24);
        let mut error = true;
        assert_eq!(Result::success, get(terminal, TerminalData::VT_PROCESSING_ERROR, Some(&mut error as *mut bool as *mut c_void)));
        assert!(!error);
        free(terminal);
    }

    // upstream tests: "set and get mode", "set mode default updates current and reset value"
    #[test]
    fn set_and_get_mode() {
        let terminal = live(80, 24);
        let mut config = ModeConfig { mode: 25, value: true };
        assert_eq!(Result::success, set(terminal, OptionKey::MODE, Some(&config as *const ModeConfig as *const c_void)));
        assert_eq!(Result::success, get(terminal, TerminalData::MODE, Some(&mut config as *mut ModeConfig as *mut c_void)));
        assert!(config.value);
        config.value = false;
        assert_eq!(Result::success, set(terminal, OptionKey::MODE, Some(&config as *const ModeConfig as *const c_void)));
        assert_eq!(Result::success, get(terminal, TerminalData::MODE, Some(&mut config as *mut ModeConfig as *mut c_void)));
        assert!(!config.value);
        free(terminal);
    }

    // upstream test: "set resize pull scrollback"
    #[test]
    fn set_resize_pull_scrollback() {
        let terminal = live(80, 24);
        let mut value = false;
        assert_eq!(Result::success, set(terminal, OptionKey::RESIZE_PULL_SCROLLBACK, Some(&value as *const bool as *const c_void)));
        assert_eq!(
            false,
            TerminalWrapper::from_ptr(terminal).unwrap().terminal.flags.resize_pull_scrollback
        );
        free(terminal);
    }

    // upstream test: "set default cursor style and blink"
    #[test]
    fn set_default_cursor_style_and_blink() {
        let terminal = live(80, 24);
        let style: i32 = 2; // GHOSTTY_CURSOR_STYLE_UNDERLINE
        let blink = true;
        assert_eq!(Result::success, set(terminal, OptionKey::DEFAULT_CURSOR_STYLE, Some(&style as *const i32 as *const c_void)));
        assert_eq!(Result::success, set(terminal, OptionKey::DEFAULT_CURSOR_BLINK, Some(&blink as *const bool as *const c_void)));
        let cursor = &TerminalWrapper::from_ptr(terminal).unwrap().terminal.cursor;
        assert_eq!(crate::screen::CursorStyle::Underline, cursor.default_style);
        assert_eq!(Some(true), cursor.default_blink);
        free(terminal);
    }

    // upstream test: "set and get title"
    #[test]
    fn set_and_get_title() {
        let terminal = live(80, 24);
        let title = CSlice { ptr: b"hello".as_ptr(), len: 5 };
        assert_eq!(Result::success, set(terminal, OptionKey::TITLE, Some(&title as *const CSlice as *const c_void)));
        let mut out = CSlice::empty();
        assert_eq!(Result::success, get(terminal, TerminalData::TITLE, Some(&mut out as *mut CSlice as *mut c_void)));
        assert_eq!(b"hello", unsafe { out.as_bytes() });
        free(terminal);
    }

    // upstream test: "set and get pwd"
    #[test]
    fn set_and_get_pwd() {
        let terminal = live(80, 24);
        let pwd = CSlice { ptr: b"/home".as_ptr(), len: 5 };
        assert_eq!(Result::success, set(terminal, OptionKey::PWD, Some(&pwd as *const CSlice as *const c_void)));
        let mut out = CSlice::empty();
        assert_eq!(Result::success, get(terminal, TerminalData::PWD, Some(&mut out as *mut CSlice as *mut c_void)));
        assert_eq!(b"/home", unsafe { out.as_bytes() });
        free(terminal);
    }

    // upstream test: "grid_ref"
    #[test]
    fn grid_ref_active() {
        let terminal = live(80, 24);
        let mut reference = CGridRef::default();
        let pt = Point { tag: PointTag::Active, coordinate: Coordinate { x: 3, y: 2 } };
        assert_eq!(Result::success, grid_ref(terminal, pt, Some(&mut reference)));
        let mut coordinate = Coordinate::default();
        assert_eq!(Result::success, point_from_grid_ref(terminal, Some(&reference), PointTag::Active, Some(&mut coordinate)));
        assert_eq!(3, coordinate.x);
        assert_eq!(2, coordinate.y);
        free(terminal);
    }

    // upstream test: "point_from_grid_ref null node"
    #[test]
    fn point_from_grid_ref_null_node() {
        let terminal = live(80, 24);
        let reference = CGridRef::default();
        let mut coordinate = Coordinate::default();
        assert_eq!(Result::invalid_value, point_from_grid_ref(terminal, Some(&reference), PointTag::Active, Some(&mut coordinate)));
        free(terminal);
    }

    // upstream test: "vt_write"
    #[test]
    fn vt_write_applies_handler_state() {
        let terminal = live(80, 24);
        // CSI ?7h is handled by the real TerminalHandler dispatch pump.
        vt_write(terminal, Some(b"\x1b[?7h"));
        assert!(TerminalWrapper::from_ptr(terminal).unwrap().terminal.modes.get(Mode::wraparound));
        free(terminal);
    }

    // upstream test: "get_multi success"
    #[test]
    fn get_multi_success() {
        let terminal = live(80, 24);
        let keys = [TerminalData::COLS, TerminalData::ROWS];
        let mut cols: u16 = 0;
        let mut rows: u16 = 0;
        let mut values = [
            &mut cols as *mut u16 as *mut c_void,
            &mut rows as *mut u16 as *mut c_void,
        ];
        let mut written = usize::MAX;
        assert_eq!(Result::success, get_multi(terminal, 2, Some(&keys), Some(&mut values), Some(&mut written)));
        assert_eq!(2, written);
        assert_eq!(80, cols);
        assert_eq!(24, rows);
        // Upstream's get_multi error path writes the failing index.
        let bad = [TerminalData::COLS, TerminalData::INVALID];
        assert_eq!(Result::invalid_value, get_multi(terminal, 2, Some(&bad), Some(&mut values), Some(&mut written)));
        assert_eq!(1, written);
        free(terminal);
    }

    // ---- T-0194: portable C live-handle Kitty option blocks ------------------

    fn with_terminal(f: impl FnOnce(Terminal)) {
        let mut t: Terminal = std::ptr::null_mut();
        assert_eq!(Result::success, new(None, Some(&mut t), 80, 24));
        f(t);
        free(t);
    }

    #[test] // upstream test: set null restores the defaults new starts with (Kitty subcase)
    fn kitty_image_options_roundtrip() {
        with_terminal(|t| {
            let limit: u64 = 1234;
            assert_eq!(
                Result::success,
                set(
                    t,
                    OptionKey::KITTY_IMAGE_STORAGE_LIMIT,
                    Some(&limit as *const u64 as *const c_void),
                )
            );
            let mut got: u64 = 0;
            assert_eq!(
                Result::success,
                get(
                    t,
                    TerminalData::KITTY_IMAGE_STORAGE_LIMIT,
                    Some(&mut got as *mut u64 as *mut c_void),
                )
            );
            assert_eq!(1234, got);

            let enabled = true;
            for (option, data) in [
                (OptionKey::KITTY_IMAGE_MEDIUM_FILE, TerminalData::KITTY_IMAGE_MEDIUM_FILE),
                (
                    OptionKey::KITTY_IMAGE_MEDIUM_SHARED_MEM,
                    TerminalData::KITTY_IMAGE_MEDIUM_SHARED_MEM,
                ),
            ] {
                assert_eq!(
                    Result::success,
                    set(t, option, Some(&enabled as *const bool as *const c_void))
                );
                let mut got = false;
                assert_eq!(
                    Result::success,
                    get(t, data, Some(&mut got as *mut bool as *mut c_void))
                );
                assert!(got);
            }
        });
    }

    #[test] // extra parity check (not an upstream block): C handle dispatches kitty APC
    fn vt_write_kitty_apc_updates_storage() {
        with_terminal(|t| {
            vt_write(t, Some(b"\x1b_Gf=100,s=1,v=1;\x1b\\"));
            let wrapper = TerminalWrapper::from_ptr(t).unwrap();
            let storage = &wrapper.terminal.screens.activeScreen().unwrap().kitty_images;
            assert_eq!(2_147_483_648, storage.next_image_id);
            assert_eq!(0, storage.images.len());
        });
    }

    #[test] // upstream test: kitty_image_medium_temp_file empty output
    fn kitty_image_medium_temp_file_empty_output() {
        with_terminal(|t| {
            let empty = CSlice::empty();
            assert_eq!(
                Result::success,
                set(
                    t,
                    OptionKey::KITTY_IMAGE_MEDIUM_TEMP_FILE,
                    Some(&empty as *const CSlice as *const c_void),
                )
            );
            let mut result = CSlice {
                ptr: std::ptr::null(),
                len: 99,
            };
            assert_eq!(
                Result::success,
                get(
                    t,
                    TerminalData::KITTY_IMAGE_MEDIUM_TEMP_FILE,
                    Some(&mut result as *mut CSlice as *mut c_void),
                )
            );
            assert_eq!(0, result.len);
            assert_eq!("".as_ptr(), result.ptr);
        });
    }

    // ---- T-0194 W5: upstream c/terminal.zig color blocks 1:1 ------------------

    #[test] // upstream test: set and get color_foreground
    fn set_and_get_color_foreground() {
        with_terminal(|t| {
            let mut rgb = crate::screen::color::RgbC { r: 0, g: 0, b: 0 };
            assert_eq!(Result::no_value, get(t, TerminalData::COLOR_FOREGROUND, Some(&mut rgb as *mut _ as *mut c_void)));
            let fg = crate::screen::color::RgbC { r: 0xAA, g: 0xBB, b: 0xCC };
            assert_eq!(Result::success, set(t, OptionKey::COLOR_FOREGROUND, Some(&fg as *const _ as *const c_void)));
            assert_eq!(Result::success, get(t, TerminalData::COLOR_FOREGROUND, Some(&mut rgb as *mut _ as *mut c_void)));
            assert_eq!(fg, rgb);
            assert_eq!(Result::success, set(t, OptionKey::COLOR_FOREGROUND, None));
            assert_eq!(Result::no_value, get(t, TerminalData::COLOR_FOREGROUND, Some(&mut rgb as *mut _ as *mut c_void)));
        });
    }

    #[test] // upstream test: set and get color_background
    fn set_and_get_color_background() {
        with_terminal(|t| {
            let mut rgb = crate::screen::color::RgbC { r: 0, g: 0, b: 0 };
            assert_eq!(Result::no_value, get(t, TerminalData::COLOR_BACKGROUND, Some(&mut rgb as *mut _ as *mut c_void)));
            let bg = crate::screen::color::RgbC { r: 0x11, g: 0x22, b: 0x33 };
            assert_eq!(Result::success, set(t, OptionKey::COLOR_BACKGROUND, Some(&bg as *const _ as *const c_void)));
            assert_eq!(Result::success, get(t, TerminalData::COLOR_BACKGROUND, Some(&mut rgb as *mut _ as *mut c_void)));
            assert_eq!(bg, rgb);
            assert_eq!(Result::success, set(t, OptionKey::COLOR_BACKGROUND, None));
            assert_eq!(Result::no_value, get(t, TerminalData::COLOR_BACKGROUND, Some(&mut rgb as *mut _ as *mut c_void)));
        });
    }

    #[test] // upstream test: set and get color_cursor
    fn set_and_get_color_cursor() {
        with_terminal(|t| {
            let mut rgb = crate::screen::color::RgbC { r: 0, g: 0, b: 0 };
            assert_eq!(Result::no_value, get(t, TerminalData::COLOR_CURSOR, Some(&mut rgb as *mut _ as *mut c_void)));
            let cur = crate::screen::color::RgbC { r: 0xFF, g: 0x00, b: 0x88 };
            assert_eq!(Result::success, set(t, OptionKey::COLOR_CURSOR, Some(&cur as *const _ as *const c_void)));
            assert_eq!(Result::success, get(t, TerminalData::COLOR_CURSOR, Some(&mut rgb as *mut _ as *mut c_void)));
            assert_eq!(cur, rgb);
            assert_eq!(Result::success, set(t, OptionKey::COLOR_CURSOR, None));
            assert_eq!(Result::no_value, get(t, TerminalData::COLOR_CURSOR, Some(&mut rgb as *mut _ as *mut c_void)));
        });
    }

    #[test] // upstream test: set and get color_palette
    fn set_and_get_color_palette() {
        with_terminal(|t| {
            let mut expected = [crate::screen::color::RgbC { r: 0, g: 0, b: 0 }; 256];
            crate::c::color::palette_default(Some(&mut expected));
            let first = expected[0];
            let mut palette = [crate::screen::color::RgbC { r: 0, g: 0, b: 0 }; 256];
            assert_eq!(Result::success, get(t, TerminalData::COLOR_PALETTE, Some(&mut palette as *mut _ as *mut c_void)));
            assert_eq!(first, palette[0]);
            let mut custom = expected;
            custom[0] = crate::screen::color::RgbC { r: 0x12, g: 0x34, b: 0x56 };
            assert_eq!(Result::success, set(t, OptionKey::COLOR_PALETTE, Some(&custom as *const _ as *const c_void)));
            assert_eq!(Result::success, get(t, TerminalData::COLOR_PALETTE, Some(&mut palette as *mut _ as *mut c_void)));
            assert_eq!(custom[0], palette[0]);
            assert_eq!(Result::success, set(t, OptionKey::COLOR_PALETTE, None));
            assert_eq!(Result::success, get(t, TerminalData::COLOR_PALETTE, Some(&mut palette as *mut _ as *mut c_void)));
            assert_eq!(first, palette[0]);
        });
    }

    #[test] // upstream test: get color default returns no_value when unset
    fn get_color_default_returns_no_value_when_unset() {
        with_terminal(|t| {
            let mut rgb = crate::screen::color::RgbC { r: 0, g: 0, b: 0 };
            for key in [
                TerminalData::COLOR_FOREGROUND_DEFAULT,
                TerminalData::COLOR_BACKGROUND_DEFAULT,
                TerminalData::COLOR_CURSOR_DEFAULT,
            ] {
                assert_eq!(Result::no_value, get(t, key, Some(&mut rgb as *mut _ as *mut c_void)));
            }
        });
    }

    #[test] // upstream test: set color sets dirty flag
    fn set_color_sets_dirty_flag() {
        with_terminal(|t| {
            {
                let wrapper = TerminalWrapper::from_ptr(t).unwrap();
                wrapper.terminal.flags.dirty.palette = false;
            }
            let fg = crate::screen::color::RgbC { r: 0xFF, g: 0xFF, b: 0xFF };
            assert_eq!(Result::success, set(t, OptionKey::COLOR_FOREGROUND, Some(&fg as *const _ as *const c_void)));
            assert!(TerminalWrapper::from_ptr(t).unwrap().terminal.flags.dirty.palette);
        });
    }

}
