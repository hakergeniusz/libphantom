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
    /// Upstream `Handler.kitty_clipboard_write_max_bytes` (stream_terminal.zig:106).
    pub clipboard_write_max_bytes: usize,
    /// Upstream `Handler.kitty_clipboard_write` / `kitty_clipboard_grants`.
    /// Taken and put back around each write so an OSC 5522 transaction split
    /// across C writes completes once (T-0177 parser-state decision, applied
    /// to the handler-owned clipboard state inside this owned wrapper).
    pub kitty_clipboard_write: Option<crate::stream::kitty_clipboard_write::WriteState>,
    pub kitty_clipboard_grants: crate::stream::clipboard_io::Grants,
    /// Upstream `Terminal.colors` default overrides set through the C API.
    /// `Option` is the Rust stand-in for upstream's nullable `DynamicColor`.
    pub color_foreground: Option<crate::screen::color::RgbC>,
    pub color_background: Option<crate::screen::color::RgbC>,
    pub color_cursor: Option<crate::screen::color::RgbC>,
    pub color_palette: Option<crate::screen::color::PaletteC>,
    /// Upstream `TerminalWrapper.stream` parser state. T-0177's decision is
    /// applied to this handle exactly as upstream's owned `Stream` field is:
    /// the parser, UTF-8 decoder and continuation tracker live with the
    /// handle, so a C string split across `vt_write` calls parses once.
    pub vt_state: VtParserState,
    /// Upstream `TerminalWrapper.effects` (c/terminal.zig:340-360). Raw
    /// addresses stand in for the C function pointers because `set` receives
    /// them through `*const c_void` (D11 section 1).
    pub c_effects: CEffects,
    /// Upstream `Handler.apc_unknown_max_bytes` / `osc_unknown_max_bytes`.
    pub unknown_max_bytes: usize,
    /// Upstream `Handler.terminfo_name` (stream_terminal.zig:160-165), copied
    /// out of the caller's `lib.String` by `set` (c/terminal.zig:1650).
    pub terminfo_name: Option<Vec<u8>>,
    /// Upstream `Screen.kitty_keyboard` current flags, restored on each write.
    pub kitty_keyboard_flags: u8,
    /// Upstream `Handler.title_report` / `xt_checksum_report` opt-in gates.
    pub title_report: bool,
    pub xt_checksum_report: bool,
}

/// Upstream `Stream(Handler)` parser state owned by the C wrapper. Mirrors the
/// T-0177 `VtParserState` decision without a `RefCell`: this handle is always
/// reached through `&mut`, so the state is taken and put back by each write.
pub struct VtParserState {
    pub parser: crate::stream::parser::Parser,
    pub utf8decoder: crate::stream::utf8_decoder::UTF8Decoder,
    pub continuation: Option<crate::stream::Tracker>,
    // Upstream Handler APC capture state must survive split `vt_write`
    // calls just like parser/utf8/continuation state.
    pub apc_active: bool,
    pub apc_buf: Vec<u8>,
    pub apc_unknown_truncated: bool,
}

impl Default for VtParserState {
    fn default() -> Self {
        VtParserState {
            parser: crate::stream::parser::Parser::init(),
            utf8decoder: crate::stream::utf8_decoder::UTF8Decoder::default(),
            continuation: None,
            apc_active: false,
            apc_buf: Vec::new(),
            apc_unknown_truncated: false,
        }
    }
}

/// Upstream `c/terminal.zig:340-360` C callback state. The `*const c_void`
/// slots hold the caller's `extern "C"` function addresses; a `None` slot is
/// upstream's `null` callback and suppresses the effect.
#[derive(Clone, Copy)]
pub struct CEffects {
    pub userdata: *mut c_void,
    pub write_pty: Option<*const c_void>,
    pub bell: Option<*const c_void>,
    pub enquiry: Option<*const c_void>,
    pub xtversion: Option<*const c_void>,
    pub title_changed: Option<*const c_void>,
    pub pwd_changed: Option<*const c_void>,
    pub render_hold: Option<*const c_void>,
    pub reset: Option<*const c_void>,
    pub desktop_notification: Option<*const c_void>,
    pub resize_window: Option<*const c_void>,
    pub progress_report: Option<*const c_void>,
    pub semantic_prompt: Option<*const c_void>,
    pub size_cb: Option<*const c_void>,
    pub device_attributes: Option<*const c_void>,
    pub clipboard_write: Option<*const c_void>,
    pub clipboard_read: Option<*const c_void>,
    pub unknown_sequence: Option<*const c_void>,
}

impl Default for CEffects {
    fn default() -> Self {
        CEffects {
            userdata: std::ptr::null_mut(),
            write_pty: None,
            bell: None,
            enquiry: None,
            xtversion: None,
            title_changed: None,
            pwd_changed: None,
            render_hold: None,
            reset: None,
            desktop_notification: None,
            resize_window: None,
            progress_report: None,
            semantic_prompt: None,
            size_cb: None,
            device_attributes: None,
            clipboard_write: None,
            clipboard_read: None,
            unknown_sequence: None,
        }
    }
}

// Upstream `Effects.WritePtyFn`, `BellFn`, `EnquiryFn`, `XtversionFn`,
// `TitleChangedFn`, `PwdChangedFn`, `RenderHoldFn` and `ResetFn`
// (c/terminal.zig:369-430). The Rust side transmutes the stored address at
// call time rather than at `set`, so the C ABI stays a plain opaque pointer.
type WritePtyFn = unsafe extern "C" fn(Terminal, *mut c_void, *const u8, usize);
type BellFn = unsafe extern "C" fn(Terminal, *mut c_void);
type StringFn = unsafe extern "C" fn(Terminal, *mut c_void) -> CSlice;
type BoolFn = unsafe extern "C" fn(Terminal, *mut c_void, bool);
type DesktopNotificationFn =
    unsafe extern "C" fn(Terminal, *mut c_void, *const CDesktopNotification);
type ResizeWindowFn = unsafe extern "C" fn(Terminal, *mut c_void, *const CResizeWindow);
type ProgressReportFn = unsafe extern "C" fn(Terminal, *mut c_void, *const CProgressReport);
type SemanticPromptFn = unsafe extern "C" fn(Terminal, *mut c_void, *const CSemanticPrompt);
type SizeFn = unsafe extern "C" fn(Terminal, *mut c_void, *mut CSize) -> bool;
type DeviceAttributesFn = unsafe extern "C" fn(Terminal, *mut c_void, *mut CDeviceAttributes) -> bool;

/// Upstream `c/terminal.zig:451-471` `Effects.CDeviceAttributes`, field order
/// and widths preserved so a C caller sees the frozen ABI layout.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CPrimaryAttributes {
    pub conformance_level: u16,
    pub features: [u16; 64],
    pub num_features: usize,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CSecondaryAttributes {
    pub device_type: u16,
    pub firmware_version: u16,
    pub rom_cartridge: u16,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CTertiaryAttributes {
    pub unit_id: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CDeviceAttributes {
    pub primary: CPrimaryAttributes,
    pub secondary: CSecondaryAttributes,
    pub tertiary: CTertiaryAttributes,
}

impl Default for CDeviceAttributes {
    fn default() -> Self {
        CDeviceAttributes {
            primary: CPrimaryAttributes {
                conformance_level: 0,
                features: [0; 64],
                num_features: 0,
            },
            secondary: CSecondaryAttributes {
                device_type: 0,
                firmware_version: 0,
                rom_cartridge: 0,
            },
            tertiary: CTertiaryAttributes { unit_id: 0 },
        }
    }
}

/// Upstream `src/terminal/size_report.zig:20` `Size` (`lib.Struct` = C struct).
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct CSize {
    pub rows: u16,
    pub columns: u16,
    pub cell_width: u32,
    pub cell_height: u32,
}

/// Upstream `c/terminal.zig:236-243` `SemanticPrompt`. Field order and the
/// enum discriminants match `stream_terminal.Handler.SemanticPrompt` exactly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSemanticPrompt {
    pub kind: i32,
    pub prompt_kind: i32,
    pub has_exit_code: bool,
    pub exit_code: i32,
    pub command: CSlice,
    pub error: CSlice,
}

/// Upstream `c/terminal.zig:192-195` `ProgressReport` (`state: c_int`,
/// `progress: i8`). Rust stores progress in a `u8`; a zero value stands for the
/// upstream `null` progress and is reported to C as the `-1` sentinel.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CProgressReport {
    pub state: i32,
    pub progress: i8,
}

/// Upstream `c/terminal.zig:181-184` `DesktopNotification` (`lib.String`
/// fields become the C slice encoder used everywhere in this module).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CDesktopNotification {
    pub title: CSlice,
    pub body: CSlice,
}

/// Upstream `c/terminal.zig:248-270` `ResizeWindow.C`: a tagged union whose
/// first variant is `grid`. The payload keeps the two `u16` fields of
/// `ResizeWindowGrid` in upstream order (rows, columns).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CResizeWindow {
    pub tag: i32,
    pub grid_rows: u16,
    pub grid_columns: u16,
}

/// Upstream `include/ghostty/vt/terminal.h` `GhosttyTerminalScrollbar`.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct CScrollbar {
    pub total: u64,
    pub offset: u64,
    pub len: u64,
}

/// Upstream `Terminal.ScrollViewport.C` tagged union (Terminal.zig:3516).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CScrollViewport {
    pub tag: i32,
    pub value: [u64; 2],
}

/// Upstream `c/terminal.zig:103` `ClipboardContent` (`GhosttyClipboardContent`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CClipboardContent {
    pub mime: CSlice,
    pub data: CSlice,
}

/// Upstream `c/terminal.zig:113` `ClipboardWrite` (`GhosttyClipboardWrite`).
/// `ctx` carries the Rust `Reply<WriteResult>` address and `reply` is the
/// C reply function pointer (D11: no self-referential struct).
#[repr(C)]
pub struct CClipboardWrite {
    pub location: i32,
    pub contents: *const CClipboardContent,
    pub contents_len: usize,
    pub name: CSlice,
    pub granted: bool,
    pub can_remember: bool,
    pub ctx: *const c_void,
    pub reply: Option<*const c_void>,
}

/// Upstream `c/terminal.zig:128` `ClipboardWriteReply` (sized struct).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CClipboardWriteReply {
    pub size: usize,
    pub result: i32,
    pub remember: bool,
}

/// Upstream `c/terminal.zig:160` `ClipboardRead` (`GhosttyClipboardRead`).
#[repr(C)]
pub struct CClipboardRead {
    pub location: i32,
    pub mimes: *const CSlice,
    pub mimes_len: usize,
    pub list: bool,
    pub name: CSlice,
    pub granted: bool,
    pub can_remember: bool,
    pub ctx: *const c_void,
    pub reply: Option<*const c_void>,
}

/// Upstream `c/terminal.zig:144` `ClipboardReadReply` (sized struct).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CClipboardReadReply {
    pub size: usize,
    pub result: i32,
    pub contents: *const CClipboardContent,
    pub contents_len: usize,
    pub available: *const CSlice,
    pub available_len: usize,
    pub remember: bool,
}

/// Upstream `c/terminal.zig:277` `UnknownStringSequence`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CUnknownStringSequence {
    pub truncated: bool,
    pub content: CSlice,
}

/// Upstream `osc.zig:249` `Unknown.C` (`GhosttyTerminalUnknownOscSequence`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CUnknownOscSequence {
    pub truncated: bool,
    pub content: CSlice,
    pub terminator: i32,
}

/// Upstream `c/terminal.zig:298` tagged union value: a 128-byte payload with
/// the two known variants overlaid (D11: `lib.TaggedUnion` -> repr(C) union).
#[repr(C)]
#[derive(Clone, Copy)]
pub union CUnknownSequenceValue {
    pub apc: CUnknownStringSequence,
    pub osc: CUnknownOscSequence,
    pub padding: [u64; 16],
}

/// Upstream `c/terminal.zig:291` `UnknownSequence.C`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CUnknownSequence {
    pub tag: i32,
    pub value: CUnknownSequenceValue,
}

// Upstream `TerminalWrapper.fromHandler(handler)` (c/terminal.zig:100): the
// trampolines need the wrapper that is currently feeding the parser. A short
// thread-local scope around each `vt_write`/`reset` supplies it; no C ABI
// signature, handler field or self-referential struct is introduced (T-0177).
std::thread_local! {
    static ACTIVE_WRAPPER: std::cell::Cell<*mut TerminalWrapper> =
        std::cell::Cell::new(std::ptr::null_mut());
}

fn active_wrapper() -> Option<*mut TerminalWrapper> {
    let ptr = ACTIVE_WRAPPER.get();
    if ptr.is_null() { None } else { Some(ptr) }
}

/// Upstream `Effects.writePtyTrampoline` (c/terminal.zig:473-477).
fn trampoline_write_pty(_handler: &mut TerminalHandler<'_>, bytes: &[u8]) {
    let Some(wrapper) = active_wrapper() else { return };
    unsafe {
        if let Some(cb) = (*wrapper).c_effects.write_pty {
            let f: WritePtyFn = std::mem::transmute(cb);
            f(wrapper as Terminal, (*wrapper).c_effects.userdata, bytes.as_ptr(), bytes.len());
        }
    }
}

/// Upstream `Effects.bellTrampoline` (c/terminal.zig:479-483).
fn trampoline_bell(_handler: &mut TerminalHandler<'_>) {
    let Some(wrapper) = active_wrapper() else { return };
    unsafe {
        if let Some(cb) = (*wrapper).c_effects.bell {
            let f: BellFn = std::mem::transmute(cb);
            f(wrapper as Terminal, (*wrapper).c_effects.userdata);
        }
    }
}

fn c_string(response: CSlice) -> String {
    unsafe { String::from_utf8_lossy(response.as_bytes()).into_owned() }
}

/// Upstream `Effects.enquiryTrampoline` (c/terminal.zig:696-700).
fn trampoline_enquiry(_handler: &mut TerminalHandler<'_>) -> String {
    let Some(wrapper) = active_wrapper() else { return String::new() };
    unsafe {
        match (*wrapper).c_effects.enquiry {
            Some(cb) => {
                let f: StringFn = std::mem::transmute(cb);
                c_string(f(wrapper as Terminal, (*wrapper).c_effects.userdata))
            }
            None => String::new(),
        }
    }
}

/// Upstream `Effects.xtversionTrampoline` (c/terminal.zig:704-708).
fn trampoline_xtversion(_handler: &mut TerminalHandler<'_>) -> String {
    let Some(wrapper) = active_wrapper() else { return String::new() };
    unsafe {
        match (*wrapper).c_effects.xtversion {
            Some(cb) => {
                let f: StringFn = std::mem::transmute(cb);
                c_string(f(wrapper as Terminal, (*wrapper).c_effects.userdata))
            }
            None => String::new(),
        }
    }
}

/// Upstream `Effects.titleChangedTrampoline` (c/terminal.zig:712-715).
fn trampoline_title_changed(_handler: &mut TerminalHandler<'_>) {
    let Some(wrapper) = active_wrapper() else { return };
    unsafe {
        if let Some(cb) = (*wrapper).c_effects.title_changed {
            let f: BellFn = std::mem::transmute(cb);
            f(wrapper as Terminal, (*wrapper).c_effects.userdata);
        }
    }
}

/// Upstream `Effects.pwdChangedTrampoline` (c/terminal.zig:724-727).
fn trampoline_pwd_changed(_handler: &mut TerminalHandler<'_>) {
    let Some(wrapper) = active_wrapper() else { return };
    unsafe {
        if let Some(cb) = (*wrapper).c_effects.pwd_changed {
            let f: BellFn = std::mem::transmute(cb);
            f(wrapper as Terminal, (*wrapper).c_effects.userdata);
        }
    }
}

/// Upstream `Effects.renderHoldTrampoline` (c/terminal.zig:718-721).
fn trampoline_render_hold(_handler: &mut TerminalHandler<'_>, held: bool) {
    let Some(wrapper) = active_wrapper() else { return };
    unsafe {
        if let Some(cb) = (*wrapper).c_effects.render_hold {
            let f: BoolFn = std::mem::transmute(cb);
            f(wrapper as Terminal, (*wrapper).c_effects.userdata, held);
        }
    }
}

/// Upstream `Effects.resetTrampoline` (c/terminal.zig:790-793).
fn trampoline_reset(_handler: &mut TerminalHandler<'_>) {
    let Some(wrapper) = active_wrapper() else { return };
    unsafe {
        if let Some(cb) = (*wrapper).c_effects.reset {
            let f: BellFn = std::mem::transmute(cb);
            f(wrapper as Terminal, (*wrapper).c_effects.userdata);
        }
    }
}

/// Upstream `Effects.desktopNotificationTrampoline` (c/terminal.zig:642-652).
fn trampoline_desktop_notification(
    _handler: &mut TerminalHandler<'_>,
    notification: &crate::stream::ShowDesktopNotification,
) {
    let Some(wrapper) = active_wrapper() else { return };
    unsafe {
        if let Some(cb) = (*wrapper).c_effects.desktop_notification {
            let c_notification = CDesktopNotification {
                title: CSlice { ptr: notification.title.as_ptr(), len: notification.title.len() },
                body: CSlice { ptr: notification.body.as_ptr(), len: notification.body.len() },
            };
            let f: DesktopNotificationFn = std::mem::transmute(cb);
            f(wrapper as Terminal, (*wrapper).c_effects.userdata, &c_notification);
        }
    }
}

/// Upstream `Effects.resizeWindowTrampoline` (c/terminal.zig:798-809).
fn trampoline_resize_window(_handler: &mut TerminalHandler<'_>, request: crate::stream::ResizeWindow) {
    let Some(wrapper) = active_wrapper() else { return };
    unsafe {
        if let Some(cb) = (*wrapper).c_effects.resize_window {
            let c_request = CResizeWindow {
                tag: 0, // upstream `ResizeWindow.Tag.grid`
                grid_rows: request.rows,
                grid_columns: request.cols,
            };
            let f: ResizeWindowFn = std::mem::transmute(cb);
            f(wrapper as Terminal, (*wrapper).c_effects.userdata, &c_request);
        }
    }
}

/// Upstream `Effects.progressReportTrampoline` (c/terminal.zig:732-740).
fn trampoline_progress_report(_handler: &mut TerminalHandler<'_>, report: &crate::osc::ProgressReport) {
    let Some(wrapper) = active_wrapper() else { return };
    unsafe {
        if let Some(cb) = (*wrapper).c_effects.progress_report {
            let c_report = CProgressReport {
                state: report.state as i32,
                progress: if report.progress == 0 { -1 } else { report.progress as i8 },
            };
            let f: ProgressReportFn = std::mem::transmute(cb);
            f(wrapper as Terminal, (*wrapper).c_effects.userdata, &c_report);
        }
    }
}

/// Upstream `Effects.semanticPromptTrampoline` (c/terminal.zig:775-788).
fn trampoline_semantic_prompt(
    _handler: &mut TerminalHandler<'_>,
    event: crate::stream::SemanticPromptEvent,
) {
    let Some(wrapper) = active_wrapper() else { return };
    unsafe {
        if let Some(cb) = (*wrapper).c_effects.semantic_prompt {
            let c_event = CSemanticPrompt {
                kind: event.kind as i32,
                prompt_kind: event.prompt_kind as i32,
                has_exit_code: event.exit_code.is_some(),
                exit_code: event.exit_code.unwrap_or(0),
                command: CSlice { ptr: event.command.as_ptr(), len: event.command.len() },
                error: CSlice { ptr: event.err.as_ptr(), len: event.err.len() },
            };
            let f: SemanticPromptFn = std::mem::transmute(cb);
            f(wrapper as Terminal, (*wrapper).c_effects.userdata, &c_event);
        }
    }
}

/// Upstream `Effects.sizeTrampoline` (c/terminal.zig:828-836).
fn trampoline_size(
    _handler: &mut TerminalHandler<'_>,
) -> Option<crate::terminal::size_report::Size> {
    let Some(wrapper) = active_wrapper() else { return None };
    unsafe {
        let cb = (*wrapper).c_effects.size_cb?;
        let f: SizeFn = std::mem::transmute(cb);
        let mut c_size = CSize::default();
        if !f(wrapper as Terminal, (*wrapper).c_effects.userdata, &mut c_size) {
            return None;
        }
        Some(crate::terminal::size_report::Size {
            rows: c_size.rows,
            columns: c_size.columns,
            cell_width: c_size.cell_width,
            cell_height: c_size.cell_height,
        })
    }
}

/// Upstream `Effects.deviceAttributesTrampoline` (c/terminal.zig:664-693).
fn trampoline_device_attributes(
    _handler: &mut TerminalHandler<'_>,
) -> crate::stream::device_attributes::Attributes {
    use crate::stream::device_attributes::{
        Attributes, ConformanceLevel, DeviceType, Feature, Primary, Secondary, Tertiary,
    };
    let Some(wrapper) = active_wrapper() else { return Attributes::default() };
    unsafe {
        let Some(cb) = (*wrapper).c_effects.device_attributes else {
            return Attributes::default();
        };
        let f: DeviceAttributesFn = std::mem::transmute(cb);
        let mut c = CDeviceAttributes::default();
        if !f(wrapper as Terminal, (*wrapper).c_effects.userdata, &mut c) {
            return Attributes::default();
        }
        let level = match c.primary.conformance_level {
            1 => ConformanceLevel::Vt100,
            4 => ConformanceLevel::Vt132,
            6 => ConformanceLevel::Vt102,
            7 => ConformanceLevel::Vt131,
            12 => ConformanceLevel::Vt125,
            62 => ConformanceLevel::Level2,
            63 => ConformanceLevel::Level3,
            64 => ConformanceLevel::Level4,
            65 => ConformanceLevel::Level5,
            _ => ConformanceLevel::VT220,
        };
        let features = c.primary.features[..c.primary.num_features.min(64)]
            .iter()
            .filter_map(|&v| match v {
                1 => Some(Feature::Columns132),
                2 => Some(Feature::Printer),
                3 => Some(Feature::Regis),
                4 => Some(Feature::Sixel),
                6 => Some(Feature::SelectiveErase),
                8 => Some(Feature::UserDefinedKeys),
                9 => Some(Feature::NationalReplacement),
                15 => Some(Feature::TechnicalCharacters),
                16 => Some(Feature::Locator),
                17 => Some(Feature::TerminalState),
                18 => Some(Feature::Windowing),
                21 => Some(Feature::HorizontalScrolling),
                22 => Some(Feature::AnsiColor),
                28 => Some(Feature::RectangularEditing),
                29 => Some(Feature::AnsiTextLocator),
                52 => Some(Feature::Clipboard),
                _ => None,
            })
            .collect();
        let device_type = match c.secondary.device_type {
            0 => DeviceType::Vt100,
            1 => DeviceType::Vt220,
            2 => DeviceType::Vt240,
            18 => DeviceType::Vt330,
            19 => DeviceType::Vt340,
            24 => DeviceType::Vt320,
            32 => DeviceType::Vt382,
            41 => DeviceType::Vt420,
            61 => DeviceType::Vt510,
            64 => DeviceType::Vt520,
            65 => DeviceType::Vt525,
            _ => DeviceType::Vt220,
        };
        Attributes {
            primary: Primary { conformance_level: level, features },
            secondary: Secondary {
                device_type,
                firmware_version: c.secondary.firmware_version,
                rom_cartridge: c.secondary.rom_cartridge,
            },
            tertiary: Tertiary { unit_id: c.tertiary.unit_id },
        }
    }
}

// Upstream Effects.clipboardWriteFn / ClipboardWriteReplyFn and their
// read counterparts (c/terminal.zig:734-790). Addresses are stored as opaque
// pointers by set and transmuted only at call time (D11).
type ClipboardWriteFn = unsafe extern "C" fn(Terminal, *mut c_void, *const CClipboardWrite);
type ClipboardWriteReplyFn = unsafe extern "C" fn(*const CClipboardWrite, *const CClipboardWriteReply);
type ClipboardReadFn = unsafe extern "C" fn(Terminal, *mut c_void, *const CClipboardRead);
type ClipboardReadReplyFn = unsafe extern "C" fn(*const CClipboardRead, *const CClipboardReadReply);

fn c_clipboard_location(location: crate::stream::clipboard_io::Location) -> i32 {
    use crate::stream::clipboard_io::Location;
    match location { Location::Standard => 0, Location::Selection => 1, Location::Primary => 2 }
}

/// Upstream ClipboardWrite.reply trampoline: the C reply struct is decoded
/// into the Rust WriteResult and stored through the opaque reply context.
unsafe extern "C" fn c_clipboard_write_reply(
    request: *const CClipboardWrite,
    reply: *const CClipboardWriteReply,
) {
    use crate::stream::clipboard_io::{Reply, WriteResult};
    let Some(request) = request.as_ref() else { return };
    let Some(reply) = reply.as_ref() else { return };
    if reply.size < std::mem::size_of::<CClipboardWriteReply>() { return; }
    if request.ctx.is_null() { return; }
    let ctx = &*(request.ctx as *const Reply<WriteResult>);
    let result = match reply.result {
        1 => WriteResult::Denied,
        2 => WriteResult::Unsupported,
        3 => WriteResult::Busy,
        4 => WriteResult::InvalidData,
        5 => WriteResult::IoError,
        _ => WriteResult::Success { remember: reply.remember },
    };
    ctx.set_once(result);
}

/// Upstream Effects.clipboardWriteTrampoline (c/terminal.zig:734-762).
fn trampoline_clipboard_write(
    _handler: &mut TerminalHandler<'_>,
    request: &crate::stream::clipboard_io::Write<'_>,
) {
    use crate::stream::clipboard_io::Location;
    let Some(wrapper) = active_wrapper() else { return };
    let contents: Vec<CClipboardContent> = request.contents.iter().map(|c| CClipboardContent {
        mime: CSlice { ptr: c.mime.as_ptr(), len: c.mime.len() },
        data: CSlice { ptr: c.data.as_ptr(), len: c.data.len() },
    }).collect();
    let location = match request.location {
        Location::Standard => 0, Location::Selection => 1, Location::Primary => 2,
    };
    let c_request = CClipboardWrite {
        location,
        contents: if contents.is_empty() { std::ptr::null() } else { contents.as_ptr() },
        contents_len: contents.len(),
        name: CSlice { ptr: request.name.as_ptr(), len: request.name.len() },
        granted: request.granted,
        can_remember: request.can_remember,
        ctx: request.reply as *const _ as *const c_void,
        reply: Some(c_clipboard_write_reply as *const c_void),
    };
    unsafe {
        let Some(cb) = (*wrapper).c_effects.clipboard_write else { return };
        let f: ClipboardWriteFn = std::mem::transmute(cb);
        f(wrapper as Terminal, (*wrapper).c_effects.userdata, &c_request);
    }
}

/// Upstream ClipboardRead.reply trampoline (c/terminal.zig:770-789).
unsafe extern "C" fn c_clipboard_read_reply(
    request: *const CClipboardRead,
    reply: *const CClipboardReadReply,
) {
    use crate::stream::clipboard_io::{Content, ReadResult, Reply};
    let Some(request) = request.as_ref() else { return };
    let Some(reply) = reply.as_ref() else { return };
    if reply.size < std::mem::size_of::<CClipboardReadReply>() { return; }
    // Upstream sizedCheck rejects a nonzero sentinel at the last declared
    // byte when the caller passes a larger sized struct.
    if reply.size > std::mem::size_of::<CClipboardReadReply>() {
        let tail = *(reply as *const CClipboardReadReply as *const u8).add(reply.size - 1);
        if tail != 0 { return; }
    }
    if request.ctx.is_null() { return; }
    let ctx = &*(request.ctx as *const Reply<ReadResult>);
    let result = match reply.result {
        1 => ReadResult::Denied,
        2 => ReadResult::Unsupported,
        3 => ReadResult::Busy,
        4 => ReadResult::IoError,
        _ => {
            let mut contents = Vec::new();
            if !reply.contents.is_null() {
                for c in std::slice::from_raw_parts(reply.contents, reply.contents_len) {
                    contents.push(Content {
                        mime: String::from_utf8_lossy(c.mime.as_bytes()).into_owned(),
                        data: c.data.as_bytes().to_vec(),
                    });
                }
            }
            let mut available = Vec::new();
            if !reply.available.is_null() {
                for s in std::slice::from_raw_parts(reply.available, reply.available_len) {
                    available.push(String::from_utf8_lossy(s.as_bytes()).into_owned());
                }
            }
            ReadResult::Success { contents, available, remember: reply.remember }
        }
    };
    ctx.set_once(result);
}

/// Upstream Effects.clipboardReadTrampoline (c/terminal.zig:764-789).
fn trampoline_clipboard_read(
    _handler: &mut TerminalHandler<'_>,
    request: &crate::stream::clipboard_io::Read<'_>,
) {
    let Some(wrapper) = active_wrapper() else { return };
    let mimes: Vec<CSlice> = request.mimes.iter().map(|m| CSlice {
        ptr: m.as_ptr(), len: m.len(),
    }).collect();
    let c_request = CClipboardRead {
        location: c_clipboard_location(request.location),
        mimes: if mimes.is_empty() { std::ptr::null() } else { mimes.as_ptr() },
        mimes_len: mimes.len(),
        list: request.list,
        name: CSlice { ptr: request.name.as_ptr(), len: request.name.len() },
        granted: request.granted,
        can_remember: request.can_remember,
        ctx: request.reply as *const _ as *const c_void,
        reply: Some(c_clipboard_read_reply as *const c_void),
    };
    unsafe {
        let Some(cb) = (*wrapper).c_effects.clipboard_read else { return };
        let f: ClipboardReadFn = std::mem::transmute(cb);
        f(wrapper as Terminal, (*wrapper).c_effects.userdata, &c_request);
    }
}
// Upstream Effects.UnknownSequenceFn (c/terminal.zig:810-826).
type UnknownSequenceFn = unsafe extern "C" fn(Terminal, *mut c_void, *const CUnknownSequence);

/// Upstream Effects.unknownSequenceTrampoline (c/terminal.zig:810-826):
/// the Rust UnknownSequenceEvent variants map onto the upstream tagged C
/// union, including the OSC terminator (st=0, bel=1).
fn trampoline_unknown_sequence(
    _handler: &mut TerminalHandler<'_>,
    event: &crate::stream::UnknownSequenceEvent,
) {
    let Some(wrapper) = active_wrapper() else { return };
    let value = match event {
        crate::stream::UnknownSequenceEvent::Apc { content, truncated } => CUnknownSequence {
            tag: 0, // apc
            value: CUnknownSequenceValue {
                apc: CUnknownStringSequence {
                    truncated: *truncated,
                    content: CSlice { ptr: content.as_ptr(), len: content.len() },
                },
            },
        },
        crate::stream::UnknownSequenceEvent::Osc { content, bel, truncated } => CUnknownSequence {
            tag: 1, // osc
            value: CUnknownSequenceValue {
                osc: CUnknownOscSequence {
                    truncated: *truncated,
                    content: CSlice { ptr: content.as_ptr(), len: content.len() },
                    terminator: i32::from(*bel),
                },
            },
        },
    };
    unsafe {
        let Some(cb) = (*wrapper).c_effects.unknown_sequence else { return };
        let f: UnknownSequenceFn = std::mem::transmute(cb);
        f(wrapper as Terminal, (*wrapper).c_effects.userdata, &value);
    }
}

/// Upstream `Effects.handler()` (c/terminal.zig:860-900): the C trampolines
/// are installed on every live handler; each checks its own callback slot.
fn c_handler_effects(wrapper: &TerminalWrapper) -> crate::stream::Effects {
    crate::stream::Effects {
        write_pty: Some(trampoline_write_pty),
        bell: Some(trampoline_bell),
        enquiry: Some(trampoline_enquiry),
        xtversion: Some(trampoline_xtversion),
        title_changed: Some(trampoline_title_changed),
        pwd_changed: Some(trampoline_pwd_changed),
        render_hold: Some(trampoline_render_hold),
        reset: Some(trampoline_reset),
        desktop_notification: Some(trampoline_desktop_notification),
        resize_window: Some(trampoline_resize_window),
        progress_report: Some(trampoline_progress_report),
        semantic_prompt: Some(trampoline_semantic_prompt),
        size: Some(trampoline_size),
        device_attributes: Some(trampoline_device_attributes),
        // Upstream installs these only while the C callback slot is set.
        clipboard_write: if wrapper.c_effects.clipboard_write.is_some() {
            Some(trampoline_clipboard_write)
        } else {
            None
        },
        clipboard_read: if wrapper.c_effects.clipboard_read.is_some() {
            Some(trampoline_clipboard_read)
        } else {
            None
        },
        unknown_sequence: if wrapper.c_effects.unknown_sequence.is_some() {
            Some(trampoline_unknown_sequence)
        } else {
            None
        },
        ..crate::stream::Effects::readonly()
    }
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
            clipboard_write_max_bytes: 64 * 1024 * 1024,
            kitty_clipboard_write: None,
            kitty_clipboard_grants: crate::stream::clipboard_io::Grants::default(),
            color_foreground: None,
            color_background: None,
            color_cursor: None,
            color_palette: None,
            vt_state: VtParserState::default(),
            c_effects: CEffects::default(),
            terminfo_name: None,
            unknown_max_bytes: 0,
            kitty_keyboard_flags: 0,
            title_report: false,
            xt_checksum_report: false,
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
    let wrapper_ptr = wrapper as *mut TerminalWrapper;
    // Upstream feeds one persistent `wrapper.stream`; take/put back here so
    // the handler can borrow `wrapper.terminal` for the duration of a write.
    let state = std::mem::take(&mut wrapper.vt_state);
    let terminfo_name = wrapper.terminfo_name.take();
    let kitty_keyboard_flags = wrapper.kitty_keyboard_flags;
    let title_report = wrapper.title_report;
    let xt_checksum_report = wrapper.xt_checksum_report;
    let clipboard_write_max_bytes = wrapper.clipboard_write_max_bytes;
    let kitty_clipboard_write = wrapper.kitty_clipboard_write.take();
    let kitty_clipboard_grants = std::mem::take(&mut wrapper.kitty_clipboard_grants);
    let unknown_max_bytes = wrapper.unknown_max_bytes;
    let effects = c_handler_effects(wrapper);
    let mut handler = TerminalHandler::init(&mut wrapper.terminal);
    handler.effects = effects;
    handler.terminfo_name = terminfo_name;
    handler.kitty_keyboard.set(1, kitty_keyboard_flags);
    handler.title_report = title_report;
    handler.xt_checksum_report = xt_checksum_report;
    handler.kitty_clipboard_write_max_bytes = clipboard_write_max_bytes;
    handler.kitty_clipboard_write = kitty_clipboard_write;
    handler.kitty_clipboard_grants = kitty_clipboard_grants;
    handler.apc_unknown_max_bytes = unknown_max_bytes;
    handler.osc_unknown_max_bytes = unknown_max_bytes;
    handler.apc_active = state.apc_active;
    handler.apc_buf = state.apc_buf;
    handler.apc_unknown_truncated = state.apc_unknown_truncated;
    let mut stream = crate::stream::Stream {
        parser: state.parser,
        handler,
        utf8decoder: state.utf8decoder,
        continuation: state.continuation,
    };
    // Upstream Parser shares one unknown-capture limit with the handler.
    stream.parser.osc_parser.unknown_max_bytes = unknown_max_bytes;
    let prev = ACTIVE_WRAPPER.replace(wrapper_ptr);
    let result = stream.write_slice(bytes);
    ACTIVE_WRAPPER.set(prev);
    let crate::stream::Stream { parser, mut handler, utf8decoder, continuation } = stream;
    let apc_active = handler.apc_active;
    let apc_buf = std::mem::take(&mut handler.apc_buf);
    let apc_unknown_truncated = handler.apc_unknown_truncated;
    let semantic_failure = handler.semantic_failure || result.is_err();
    let terminfo_name = handler.terminfo_name.take();
    let kitty_keyboard_flags = handler.kitty_keyboard.current();
    let title_report = handler.title_report;
    let xt_checksum_report = handler.xt_checksum_report;
    let clipboard_write_max_bytes = handler.kitty_clipboard_write_max_bytes;
    let kitty_clipboard_write = handler.kitty_clipboard_write.take();
    let kitty_clipboard_grants = std::mem::take(&mut handler.kitty_clipboard_grants);
    let unknown_max_bytes = handler.osc_unknown_max_bytes;
    drop(handler);
    let vt_ground = parser.state == crate::stream::parser::ParserState::Ground
        && utf8decoder.state == 0;
    wrapper.vt_state = VtParserState {
        parser, utf8decoder, continuation, apc_active, apc_buf, apc_unknown_truncated,
    };
    wrapper.terminfo_name = terminfo_name;
    wrapper.kitty_keyboard_flags = kitty_keyboard_flags;
    wrapper.title_report = title_report;
    wrapper.xt_checksum_report = xt_checksum_report;
    wrapper.clipboard_write_max_bytes = clipboard_write_max_bytes;
    wrapper.kitty_clipboard_write = kitty_clipboard_write;
    wrapper.kitty_clipboard_grants = kitty_clipboard_grants;
    wrapper.unknown_max_bytes = unknown_max_bytes;
    wrapper.semantic_failure = semantic_failure;
    wrapper.vt_ground = vt_ground;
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
    // Upstream `reset` runs RIS through the same handler, so the reset,
    // render-hold and progress-removal effects fire here too.
    let prev = ACTIVE_WRAPPER.replace(wrapper as *mut TerminalWrapper);
    let effects = c_handler_effects(wrapper);
    let mut handler = TerminalHandler::init(&mut wrapper.terminal);
    handler.effects = effects;
    let _ = handler.vt(crate::stream::Action::FullReset);
    let semantic_failure = handler.semantic_failure;
    let kitty_keyboard_flags = handler.kitty_keyboard.current();
    drop(handler);
    ACTIVE_WRAPPER.set(prev);
    wrapper.semantic_failure = semantic_failure;
    wrapper.kitty_keyboard_flags = kitty_keyboard_flags;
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
    let prev = ACTIVE_WRAPPER.replace(wrapper as *mut TerminalWrapper);
    let effects = c_handler_effects(wrapper);
    let mut handler = TerminalHandler::init(&mut wrapper.terminal);
    handler.effects = effects;
    let result = handler.resize(value);
    drop(handler);
    ACTIVE_WRAPPER.set(prev);
    match result {
        Ok(()) => Result::success,
        Err(TerminalError::InvalidValue) => Result::invalid_value,
        Err(_) => Result::out_of_memory,
    }
}


/// Upstream c/terminal.zig:1433-1453 compression_activity / compress
/// invalid-argument prefix. The Rust Terminal has compressionActivity
/// (constant 0) but no compress body, so a valid compress request reports
/// unsupported instead of inventing compression semantics.
pub fn compression_activity(terminal: Terminal, out: Option<*mut u64>) -> Result {
    let wrapper = match TerminalWrapper::from_ptr(terminal) {
        Some(wrapper) => wrapper,
        None => return Result::invalid_value,
    };
    let out = match out {
        Some(out) if !out.is_null() => out,
        _ => return Result::invalid_value,
    };
    unsafe { *out = wrapper.terminal.compressionActivity() };
    Result::success
}

pub fn compress(terminal: Terminal, mode: i32, out: Option<*mut i32>) -> Result {
    let out = match out {
        Some(out) if !out.is_null() => out,
        _ => return Result::invalid_value,
    };
    if TerminalWrapper::from_ptr(terminal).is_none() {
        return Result::invalid_value;
    }
    if !(0..=1).contains(&mode) {
        return Result::invalid_value;
    }
    // No Rust compress body on this seam; CompressionResult.unsupported = 0.
    unsafe { *out = 0 };
    Result::unsupported
}

/// Upstream `scroll_viewport` (c/terminal.zig:1820).
pub fn scroll_viewport(terminal: Terminal, behavior: CScrollViewport) -> Result {
    let scroll = match behavior.tag {
        0 => crate::terminal::ScrollViewport::Top,
        1 => crate::terminal::ScrollViewport::Bottom,
        2 => crate::terminal::ScrollViewport::Delta(behavior.value[0] as isize),
        3 => crate::terminal::ScrollViewport::Row(behavior.value[0] as usize),
        4 => crate::terminal::ScrollViewport::DeltaPrompt(behavior.value[0] as isize),
        _ => return Result::invalid_value,
    };
    let wrapper = match TerminalWrapper::from_ptr(terminal) {
        Some(wrapper) => wrapper,
        None => return Result::invalid_value,
    };
    wrapper.terminal.scrollViewport(scroll);
    Result::success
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

/// Upstream terminal colour word packing (screen.rs palette_word): r<<16|g<<8|b.
fn rgb_word_to_c(word: crate::screen::Rgb) -> crate::screen::color::RgbC {
    let word = word.0;
    crate::screen::color::RgbC {
        r: (word >> 16) as u8,
        g: (word >> 8) as u8,
        b: word as u8,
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
            TerminalData::KITTY_KEYBOARD_FLAGS => {
                *(out_ptr as *mut u8) = wrapper.kitty_keyboard_flags
            }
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
                // Upstream total_rows includes the viewport; the thin Rust
                // PageList counts only rows it has grown, so take the max.
                *(out_ptr as *mut usize) = t
                    .screens
                    .activeScreen()
                    .map_or(t.rows as usize, |s| s.pages.total_rows.max(t.rows as usize))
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
            TerminalData::VIEWPORT_ACTIVE => {
                *(out_ptr as *mut bool) = t
                    .screens
                    .activeScreen()
                    .is_some_and(|s| s.pages.viewport == crate::page::Viewport::Active);
            }
            TerminalData::SCROLLBAR => {
                let sb = match t.screens.activeScreen() {
                    Some(s) => s.pages.scrollbar(),
                    None => crate::page::Scrollbar { total: 0, offset: 0, size: 0 },
                };
                *(out_ptr as *mut CScrollbar) = CScrollbar {
                    total: sb.total as u64, offset: sb.offset as u64, len: sb.size as u64,
                };
            }
            // Upstream c/terminal.zig:4321 `get cursor_at_prompt`: the
            // terminal-owned cursorIsAtPrompt body now exists (W8-S2a).
            TerminalData::CURSOR_AT_PROMPT => {
                *(out_ptr as *mut bool) = t.cursorIsAtPrompt();
            }
            // Upstream c/terminal.zig:8146-8184. Shape is enum(c_int) with
            // discriminants identical to the Rust #[repr(i32)] enum.
            TerminalData::MOUSE_SHAPE => {
                *(out_ptr as *mut i32) = t.mouse_shape as i32;
            }
            TerminalData::CONTINUATION_MAX_BYTES => {
                *(out_ptr as *mut usize) = wrapper.continuation_max_bytes
            }
            TerminalData::CLIPBOARD_WRITE_MAX_BYTES => {
                *(out_ptr as *mut usize) = wrapper.clipboard_write_max_bytes
            }
            TerminalData::MODE => {
                let config = &mut *(out_ptr as *mut ModeConfig);
                let mode = crate::stream::mode_from_int(config.mode & 0x7fff, config.mode & 0x8000 != 0);
                match mode {
                    Some(mode) => config.value = t.modes.get(mode),
                    None => return Result::invalid_value,
                }
            }
            // Upstream c/terminal.zig:4470-4487. The default byte limit is
            // installed on PageList at init; an unset line limit reports
            // no_value exactly as upstream does.
            TerminalData::SCROLLBACK_MAX_BYTES | TerminalData::SCROLLBACK_MAX_LINES => {
                let limits = t.screens.activeScreen().map(|s| &s.pages.opts);
                let value = if data == TerminalData::SCROLLBACK_MAX_BYTES {
                    limits.and_then(|o| o.max_size)
                } else {
                    limits.and_then(|o| o.max_lines)
                };
                match value {
                    Some(value) => *(out_ptr as *mut usize) = value,
                    None => return Result::no_value,
                }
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
            // client-supplied default colors separately from live OSC
            // overrides. The _default keys read the wrapper snapshot, while
            // effective keys read Terminal.colors (D11: Option stands in for
            // upstream's nullable DynamicColor).
            TerminalData::COLOR_FOREGROUND | TerminalData::COLOR_FOREGROUND_DEFAULT => {
                let rgb = if data == TerminalData::COLOR_FOREGROUND_DEFAULT {
                    wrapper.color_foreground
                } else {
                    t.colors.foreground.get().map(rgb_word_to_c)
                };
                match rgb {
                    Some(rgb) => *(out_ptr as *mut crate::screen::color::RgbC) = rgb,
                    None => return Result::no_value,
                }
            }
            TerminalData::COLOR_BACKGROUND | TerminalData::COLOR_BACKGROUND_DEFAULT => {
                let rgb = if data == TerminalData::COLOR_BACKGROUND_DEFAULT {
                    wrapper.color_background
                } else {
                    t.colors.background.get().map(rgb_word_to_c)
                };
                match rgb {
                    Some(rgb) => *(out_ptr as *mut crate::screen::color::RgbC) = rgb,
                    None => return Result::no_value,
                }
            }
            TerminalData::COLOR_CURSOR | TerminalData::COLOR_CURSOR_DEFAULT => {
                let rgb = if data == TerminalData::COLOR_CURSOR_DEFAULT {
                    wrapper.color_cursor
                } else {
                    t.colors.cursor.get().map(rgb_word_to_c)
                };
                match rgb {
                    Some(rgb) => *(out_ptr as *mut crate::screen::color::RgbC) = rgb,
                    None => return Result::no_value,
                }
            }
            TerminalData::COLOR_PALETTE | TerminalData::COLOR_PALETTE_DEFAULT => {
                let palette = &mut *(out_ptr as *mut crate::screen::color::PaletteC);
                if data == TerminalData::COLOR_PALETTE_DEFAULT {
                    match wrapper.color_palette {
                        Some(custom) => *palette = custom,
                        None => crate::c::color::palette_default(Some(palette)),
                    }
                } else {
                    crate::screen::color::palette_cval_slice(&t.colors.palette.current, &mut palette[..]);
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
                let ud = value.unwrap_or(std::ptr::null_mut()) as *mut c_void;
                (*wrapper_ptr).userdata = ud;
                (*wrapper_ptr).c_effects.userdata = ud;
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
            // Upstream default_options: a NULL value resets the byte limit
            // to 10,000 and the line limit to maxInt (c/terminal.zig:2722).
            OptionKey::SCROLLBACK_MAX_BYTES => {
                let max = value.map_or(Some(10_000), |v| Some(*(v as *const usize)));
                t.setScrollbackMaxBytes(max);
            }
            OptionKey::SCROLLBACK_MAX_LINES => {
                let max = value.map_or(Some(usize::MAX), |v| Some(*(v as *const usize)));
                t.setScrollbackMaxLines(max);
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
                // Upstream c/terminal.zig:7862-7880 installs the client value
                // as the DynamicRGB default; effective reads then see it even
                // with no OSC override.
                let word = rgb.map(|c| crate::screen::Rgb(
                    ((c.r as u32) << 16) | ((c.g as u32) << 8) | (c.b as u32),
                ));
                match option {
                    OptionKey::COLOR_FOREGROUND => {
                        (*wrapper_ptr).color_foreground = rgb;
                        t.colors.foreground.default = word;
                    }
                    OptionKey::COLOR_BACKGROUND => {
                        (*wrapper_ptr).color_background = rgb;
                        t.colors.background.default = word;
                    }
                    _ => {
                        (*wrapper_ptr).color_cursor = rgb;
                        t.colors.cursor.default = word;
                    }
                }
                t.flags.dirty.palette = true;
            }
            OptionKey::COLOR_PALETTE => {
                let palette = value.map(|v| *(v as *const crate::screen::color::PaletteC));
                if let Some(c) = palette {
                    t.colors.palette.change_default(crate::screen::color::palette_zval(&c));
                } else {
                    t.colors.palette.reset_default();
                }
                (*wrapper_ptr).color_palette = palette;
                t.flags.dirty.palette = true;
            }
            OptionKey::CONTINUATION_MAX_BYTES => {
                (*wrapper_ptr).continuation_max_bytes = value.map_or(0, |v| *(v as *const usize));
            }
            // Upstream c/terminal.zig:6600-6630: the clipboard callbacks and
            // the OSC 5522 write-size limit are plain wrapper slots.
            OptionKey::CLIPBOARD_WRITE => (*wrapper_ptr).c_effects.clipboard_write = value,
            // Upstream c/terminal.zig:1782-1787: one limit for every unknown
            // sequence type; NULL disables capture.
            OptionKey::UNKNOWN_SEQUENCE => (*wrapper_ptr).c_effects.unknown_sequence = value,
            OptionKey::UNKNOWN_MAX_BYTES => {
                (*wrapper_ptr).unknown_max_bytes = value.map_or(0, |v| *(v as *const usize));
            }
            OptionKey::CLIPBOARD_READ => (*wrapper_ptr).c_effects.clipboard_read = value,
            OptionKey::CLIPBOARD_WRITE_MAX_BYTES => {
                (*wrapper_ptr).clipboard_write_max_bytes =
                    value.map_or(64 * 1024 * 1024, |v| *(v as *const usize));
            }
            // Upstream `c/terminal.zig:1588-1604`: effect callbacks are plain
            // function addresses stored on the wrapper. `vt_write` installs
            // the matching C trampolines on the handler.
            OptionKey::WRITE_PTY => (*wrapper_ptr).c_effects.write_pty = value,
            OptionKey::BELL => (*wrapper_ptr).c_effects.bell = value,
            OptionKey::ENQUIRY => (*wrapper_ptr).c_effects.enquiry = value,
            OptionKey::XTVERSION => (*wrapper_ptr).c_effects.xtversion = value,
            OptionKey::TITLE_CHANGED => (*wrapper_ptr).c_effects.title_changed = value,
            OptionKey::PWD_CHANGED => (*wrapper_ptr).c_effects.pwd_changed = value,
            OptionKey::RENDER_HOLD => (*wrapper_ptr).c_effects.render_hold = value,
            OptionKey::RESET => (*wrapper_ptr).c_effects.reset = value,
            OptionKey::DESKTOP_NOTIFICATION => {
                (*wrapper_ptr).c_effects.desktop_notification = value;
            }
            OptionKey::RESIZE_WINDOW => (*wrapper_ptr).c_effects.resize_window = value,
            OptionKey::PROGRESS_REPORT => (*wrapper_ptr).c_effects.progress_report = value,
            OptionKey::SEMANTIC_PROMPT => (*wrapper_ptr).c_effects.semantic_prompt = value,
            OptionKey::SIZE_CB => (*wrapper_ptr).c_effects.size_cb = value,
            OptionKey::DEVICE_ATTRIBUTES => (*wrapper_ptr).c_effects.device_attributes = value,
            OptionKey::TERMINFO_NAME => {
                let name = match value {
                    Some(v) => {
                        let slice = (v as *const CSlice).read();
                        let bytes = slice.as_bytes().to_vec();
                        // Upstream `Handler.max_terminfo_name_bytes` = 128.
                        if bytes.len() > 128 {
                            return Result::invalid_value;
                        }
                        Some(bytes)
                    }
                    None => None,
                };
                (*wrapper_ptr).terminfo_name = name;
            }
            OptionKey::TITLE_REPORT => {
                (*wrapper_ptr).title_report = value.map_or(false, |v| *(v as *const bool));
            }
            OptionKey::XT_CHECKSUM_REPORT => {
                (*wrapper_ptr).xt_checksum_report = value.map_or(false, |v| *(v as *const bool));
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
    // Upstream CGridRef.node is a nullable pointer: encode the page index
    // as index+1 so a valid node 0 is distinguishable from a NULL ref.
    raw[0..8].copy_from_slice(&((pin.node as u64) + 1).to_ne_bytes());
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
        node: u64::from_ne_bytes(raw[0..8].try_into().ok()?)
            .checked_sub(1)? as usize,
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
    // Upstream `PageList.pin(point)`: a Screen-tag row is resolved from
    // the top of the scrollback, not from the active page. The pinned
    // PageList exposes the same ordered rows through `row_pins`.
    let pin = if pt.tag == PointTag::Screen {
        let rows = screen.pages.row_pins(crate::page::Direction::RightDown, crate::page::PointTag::Screen);
        let Some(row) = rows.get(pt.coordinate.y as usize) else {
            return Result::invalid_value;
        };
        let mut pin = *row;
        pin.x = pt.coordinate.x;
        pin
    } else {
        let node = screen.pages.pages.len().saturating_sub(1);
        let serial = screen.pages.pool.nodes.get(node).map_or(1, |n| n.serial);
        crate::page::Pin {
            node,
            y: pt.coordinate.y as u16,
            x: pt.coordinate.x,
            serial,
            garbage: false,
        }
    };
    write_pin(out, pin);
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
    // Upstream c/terminal.zig:2253-2259: `PageList.pointFromPin(tag, pin)`
    // resolves the coord; a missing point is `no_value`. The pinned
    // PageList now supplies every tag (Active/Viewport/Screen/History).
    if pin.garbage {
        return Result::no_value;
    }
    let page_tag = match tag_ {
        PointTag::Active => crate::page::PointTag::Active,
        PointTag::Viewport => crate::page::PointTag::Viewport,
        PointTag::Screen => crate::page::PointTag::Screen,
        PointTag::History => crate::page::PointTag::History,
    };
    let Some(point) = screen.pages.pointFromPin(page_tag, pin) else {
        return Result::no_value;
    };
    let coord = point.coord();
    *out = Coordinate { x: coord.x, y: coord.y };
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

    // ---- C effect trampolines (upstream c/terminal.zig callback blocks) ----
    // The upstream tests capture callback state in static `S` structs; Rust
    // keeps the same per-thread capture, reset before each phase.

    #[derive(Default)]
    struct Capture {
        bytes: Vec<u8>,
        count: usize,
        userdata: *mut c_void,
        bools: Vec<bool>,
        title: Vec<u8>,
        body: Vec<u8>,
        resize_rows: u16,
        resize_cols: u16,
        progress_state: i32,
        progress_value: i8,
        prompt_kind: i32,
        prompt_prompt_kind: i32,
        prompt_has_exit_code: bool,
        prompt_exit_code: i32,
        prompt_command: Vec<u8>,
        prompt_error: Vec<u8>,
        size_arrived: Option<CSize>,
        da_arrived: Option<CDeviceAttributes>,
    }
    std::thread_local! {
        static CAP: std::cell::RefCell<Capture> = const {
            std::cell::RefCell::new(Capture {
                bytes: Vec::new(), count: 0, userdata: std::ptr::null_mut(), bools: Vec::new(),
                title: Vec::new(), body: Vec::new(), resize_rows: 0, resize_cols: 0,
                progress_state: 0, progress_value: -1,
                prompt_kind: 0, prompt_prompt_kind: 0, prompt_has_exit_code: false,
                prompt_exit_code: 0, prompt_command: Vec::new(), prompt_error: Vec::new(),
                size_arrived: None, da_arrived: None,
            })
        };
    }
    fn reset_cap() {
        CAP.with(|c| *c.borrow_mut() = Capture::default());
    }
    unsafe extern "C" fn cb_write(_t: Terminal, ud: *mut c_void, p: *const u8, n: usize) {
        CAP.with(|c| {
            let mut c = c.borrow_mut();
            c.bytes = std::slice::from_raw_parts(p, n).to_vec();
            c.count += 1;
            c.userdata = ud;
        });
    }
    unsafe extern "C" fn cb_void(_t: Terminal, ud: *mut c_void) {
        CAP.with(|c| {
            let mut c = c.borrow_mut();
            c.count += 1;
            c.userdata = ud;
        });
    }
    unsafe extern "C" fn cb_bool(_t: Terminal, ud: *mut c_void, value: bool) {
        CAP.with(|c| {
            let mut c = c.borrow_mut();
            c.bools.push(value);
            c.count += 1;
            c.userdata = ud;
        });
    }
    unsafe extern "C" fn cb_enquiry(_t: Terminal, _ud: *mut c_void) -> CSlice {
        CSlice { ptr: b"OK".as_ptr(), len: 2 }
    }
    unsafe extern "C" fn cb_xtversion(_t: Terminal, _ud: *mut c_void) -> CSlice {
        CSlice { ptr: b"myterm 1.0".as_ptr(), len: 10 }
    }
    unsafe extern "C" fn cb_desktop_notification(
        _t: Terminal,
        ud: *mut c_void,
        notification: *const CDesktopNotification,
    ) {
        let n = &*notification;
        CAP.with(|c| {
            let mut c = c.borrow_mut();
            c.count += 1;
            c.userdata = ud;
            c.title = n.title.as_bytes().to_vec();
            c.body = n.body.as_bytes().to_vec();
        });
    }
    unsafe extern "C" fn cb_resize_window(
        _t: Terminal,
        ud: *mut c_void,
        request: *const CResizeWindow,
    ) {
        let r = &*request;
        CAP.with(|c| {
            let mut c = c.borrow_mut();
            c.count += 1;
            c.userdata = ud;
            c.resize_rows = r.grid_rows;
            c.resize_cols = r.grid_columns;
        });
    }
    unsafe extern "C" fn cb_progress(_t: Terminal, ud: *mut c_void, report: *const CProgressReport) {
        let r = &*report;
        CAP.with(|c| {
            let mut c = c.borrow_mut();
            c.count += 1;
            c.userdata = ud;
            c.progress_state = r.state;
            c.progress_value = r.progress;
        });
    }
    unsafe extern "C" fn cb_semantic_prompt(
        _t: Terminal,
        ud: *mut c_void,
        event: *const CSemanticPrompt,
    ) {
        let e = &*event;
        CAP.with(|c| {
            let mut c = c.borrow_mut();
            c.count += 1;
            c.userdata = ud;
            c.prompt_kind = e.kind;
            c.prompt_prompt_kind = e.prompt_kind;
            c.prompt_has_exit_code = e.has_exit_code;
            c.prompt_exit_code = e.exit_code;
            c.prompt_command = e.command.as_bytes().to_vec();
            c.prompt_error = e.error.as_bytes().to_vec();
        });
    }
    unsafe extern "C" fn cb_size(_t: Terminal, _ud: *mut c_void, out: *mut CSize) -> bool {
        CAP.with(|c| c.borrow_mut().size_arrived = Some(*out));
        *out = CSize { rows: 24, columns: 80, cell_width: 8, cell_height: 16 };
        true
    }
    unsafe extern "C" fn cb_da_primary(
        _t: Terminal,
        _ud: *mut c_void,
        out: *mut CDeviceAttributes,
    ) -> bool {
        CAP.with(|c| c.borrow_mut().da_arrived = Some(*out));
        let mut features = [0u16; 64];
        features[0] = 22;
        features[1] = 52;
        *out = CDeviceAttributes {
            primary: CPrimaryAttributes {
                conformance_level: 64, features, num_features: 2,
            },
            secondary: CSecondaryAttributes {
                device_type: 1, firmware_version: 10, rom_cartridge: 0,
            },
            tertiary: CTertiaryAttributes { unit_id: 0 },
        };
        true
    }
    unsafe extern "C" fn cb_da_secondary(
        _t: Terminal,
        _ud: *mut c_void,
        out: *mut CDeviceAttributes,
    ) -> bool {
        let mut features = [0u16; 64];
        features[0] = 22;
        *out = CDeviceAttributes {
            primary: CPrimaryAttributes {
                conformance_level: 62, features, num_features: 1,
            },
            secondary: CSecondaryAttributes {
                device_type: 1, firmware_version: 10, rom_cartridge: 0,
            },
            tertiary: CTertiaryAttributes { unit_id: 0 },
        };
        true
    }
    unsafe extern "C" fn cb_da_tertiary(
        _t: Terminal,
        _ud: *mut c_void,
        out: *mut CDeviceAttributes,
    ) -> bool {
        *out = CDeviceAttributes {
            primary: CPrimaryAttributes {
                conformance_level: 62, features: [0; 64], num_features: 0,
            },
            secondary: CSecondaryAttributes {
                device_type: 1, firmware_version: 0, rom_cartridge: 0,
            },
            tertiary: CTertiaryAttributes { unit_id: 0xAABBCCDD },
        };
        true
    }
    unsafe extern "C" fn cb_da_false(
        _t: Terminal,
        _ud: *mut c_void,
        _out: *mut CDeviceAttributes,
    ) -> bool {
        false
    }
    fn cap_bytes() -> Vec<u8> { CAP.with(|c| c.borrow().bytes.clone()) }
    fn cap_count() -> usize { CAP.with(|c| c.borrow().count) }
    fn cap_userdata() -> *mut c_void { CAP.with(|c| c.borrow().userdata) }
    fn cap_bools() -> Vec<bool> { CAP.with(|c| c.borrow().bools.clone()) }

    #[test] // upstream test: "write_pty receives DECRQSS response"
    fn write_pty_receives_decrqss_response() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        vt_write(t, Some(b"\x1B[1m\x1BP$qm\x1B\\"));
        assert_eq!(b"\x1BP1$r0;1m\x1B\\".to_vec(), cap_bytes());
        free(t);
    }

    #[test] // upstream test: "set write_pty without callback ignores queries"
    fn set_write_pty_without_callback_ignores_queries() {
        let t = live(80, 24);
        reset_cap();
        vt_write(t, Some(b"\x1B[?7$p"));
        vt_write(t, Some(b"\x1B[4$p"));
        assert_eq!(0, cap_count());
        free(t);
    }

    #[test] // upstream test: "set write_pty null clears callback"
    fn set_write_pty_null_clears_callback() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, None));
        vt_write(t, Some(b"\x1B[?7$p"));
        assert_eq!(0, cap_count());
        free(t);
    }

    #[test] // upstream test: "set bell callback"
    fn set_bell_callback() {
        let t = live(80, 24);
        reset_cap();
        let mut sentinel: u8 = 99;
        assert_eq!(Result::success, set(t, OptionKey::USERDATA, Some(&mut sentinel as *mut u8 as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::BELL, Some(cb_void as *const c_void)));
        vt_write(t, Some(b"\x07"));
        assert_eq!(1, cap_count());
        assert_eq!(&mut sentinel as *mut u8 as *mut c_void, cap_userdata());
        vt_write(t, Some(b"\x07\x07"));
        assert_eq!(3, cap_count());
        free(t);
    }

    #[test] // upstream test: "bell without callback is silent"
    fn bell_without_callback_is_silent() {
        let t = live(80, 24);
        reset_cap();
        vt_write(t, Some(b"\x07"));
        assert_eq!(0, cap_count());
        free(t);
    }

    #[test] // upstream test: "set enquiry callback"
    fn set_enquiry_callback() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::ENQUIRY, Some(cb_enquiry as *const c_void)));
        vt_write(t, Some(b"\x05"));
        assert_eq!(b"OK".to_vec(), cap_bytes());
        free(t);
    }

    #[test] // upstream test: "enquiry without callback is silent"
    fn enquiry_without_callback_is_silent() {
        let t = live(80, 24);
        reset_cap();
        vt_write(t, Some(b"\x05"));
        assert_eq!(0, cap_count());
        free(t);
    }

    #[test] // upstream test: "set xtversion callback"
    fn set_xtversion_callback() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::XTVERSION, Some(cb_xtversion as *const c_void)));
        vt_write(t, Some(b"\x1B[>q"));
        assert_eq!(b"\x1BP>|myterm 1.0\x1B\\".to_vec(), cap_bytes());
        free(t);
    }

    #[test] // upstream test: "xtversion without callback reports default"
    fn xtversion_without_callback_reports_default() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        vt_write(t, Some(b"\x1B[>q"));
        assert_eq!(b"\x1BP>|libghostty\x1B\\".to_vec(), cap_bytes());
        free(t);
    }

    #[test] // upstream test: "set terminfo_name option"
    fn set_terminfo_name_option() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        let query = b"\x1BP+q544E\x1B\\";
        vt_write(t, Some(query));
        assert!(cap_bytes().is_empty());
        let co_query = b"\x1BP+q436F\x1B\\";
        vt_write(t, Some(co_query));
        assert_eq!(b"\x1BP1+r436F=323536\x1B\\".to_vec(), cap_bytes());
        reset_cap();

        let mut name = *b"xterm-256color";
        let value = CSlice { ptr: name.as_ptr(), len: name.len() };
        assert_eq!(Result::success, set(t, OptionKey::TERMINFO_NAME, Some(&value as *const CSlice as *const c_void)));
        name.fill(b'z');
        vt_write(t, Some(query));
        assert_eq!(b"\x1BP1+r544E=787465726D2D323536636F6C6F72\x1B\\".to_vec(), cap_bytes());
        reset_cap();

        assert_eq!(Result::success, set(t, OptionKey::TERMINFO_NAME, None));
        vt_write(t, Some(query));
        assert!(cap_bytes().is_empty());
        let long = [b'a'; 129];
        let long_value = CSlice { ptr: long.as_ptr(), len: long.len() };
        assert_eq!(Result::invalid_value, set(t, OptionKey::TERMINFO_NAME, Some(&long_value as *const CSlice as *const c_void)));
        free(t);
    }

    #[test] // upstream test: "set title_changed callback"
    fn set_title_changed_callback() {
        let t = live(80, 24);
        reset_cap();
        let mut sentinel: u8 = 77;
        assert_eq!(Result::success, set(t, OptionKey::USERDATA, Some(&mut sentinel as *mut u8 as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::TITLE_CHANGED, Some(cb_void as *const c_void)));
        vt_write(t, Some(b"\x1B]2;Hello\x1B\\"));
        assert_eq!(1, cap_count());
        assert_eq!(&mut sentinel as *mut u8 as *mut c_void, cap_userdata());
        vt_write(t, Some(b"\x1B]2;World\x1B\\"));
        assert_eq!(2, cap_count());
        free(t);
    }

    #[test] // upstream test: "title_changed without callback is silent"
    fn title_changed_without_callback_is_silent() {
        let t = live(80, 24);
        reset_cap();
        vt_write(t, Some(b"\x1B]2;Hello\x1B\\"));
        assert_eq!(0, cap_count());
        free(t);
    }

    #[test] // upstream test: "set render_hold callback"
    fn set_render_hold_callback() {
        let t = live(80, 24);
        reset_cap();
        let mut sentinel: u8 = 0;
        assert_eq!(Result::success, set(t, OptionKey::USERDATA, Some(&mut sentinel as *mut u8 as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::RENDER_HOLD, Some(cb_bool as *const c_void)));
        let frame = b"\x1b[?2026h\x1b[?2026hA\x1b[?2026l\x1b[?2026l";
        vt_write(t, Some(frame));
        assert_eq!(vec![true, false], cap_bools());
        assert_eq!(&mut sentinel as *mut u8 as *mut c_void, cap_userdata());

        let begin = b"\x1b[?2026h";
        reset_cap();
        vt_write(t, Some(begin));
        assert_eq!(Result::success, resize(t, 80, 24, 9, 18));
        vt_write(t, Some(begin));
        reset(t);
        reset(t);
        assert_eq!(vec![true, false, true, false], cap_bools());

        reset_cap();
        vt_write(t, Some(begin));
        let off = ModeConfig { mode: 2026, value: false };
        assert_eq!(Result::success, set(t, OptionKey::MODE, Some(&off as *const ModeConfig as *const c_void)));
        assert_eq!(vec![true], cap_bools());

        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::RENDER_HOLD, None));
        vt_write(t, Some(frame));
        assert_eq!(0, cap_count());
        free(t);
    }

    #[test] // upstream test: "set reset callback"
    fn set_reset_callback() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::RESET, Some(cb_void as *const c_void)));
        vt_write(t, Some(b"\x1Bc"));
        assert_eq!(1, cap_count());
        free(t);
    }

    #[test] // upstream test: "set pwd_changed callback"
    fn set_pwd_changed_callback() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::PWD_CHANGED, Some(cb_void as *const c_void)));
        vt_write(t, Some(b"\x1B]7;file:///tmp/x\x1B\\"));
        assert_eq!(1, cap_count());
        free(t);
    }

    #[test] // upstream test: "set desktop_notification callback"
    fn set_desktop_notification_callback() {
        let t = live(80, 24);
        reset_cap();
        let mut sentinel: u8 = 99;
        assert_eq!(Result::success, set(t, OptionKey::USERDATA, Some(&mut sentinel as *mut u8 as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::DESKTOP_NOTIFICATION, Some(cb_desktop_notification as *const c_void)));
        // Split OSC 777 across writes to exercise the persistent VT parser.
        let seq_a = b"\x1B]777;notify;Codex;";
        let seq_b = b"Needs attention\x1B\\";
        vt_write(t, Some(seq_a));
        assert_eq!(0, cap_count());
        vt_write(t, Some(seq_b));
        assert_eq!(1, cap_count());
        assert_eq!(&mut sentinel as *mut u8 as *mut c_void, cap_userdata());
        assert_eq!(b"Codex".to_vec(), CAP.with(|c| c.borrow().title.clone()));
        assert_eq!(b"Needs attention".to_vec(), CAP.with(|c| c.borrow().body.clone()));
        // OSC 9 has no title and preserves its body.
        vt_write(t, Some(b"\x1B]9;Build complete\x07"));
        assert_eq!(2, cap_count());
        assert!(CAP.with(|c| c.borrow().title.is_empty()));
        assert_eq!(b"Build complete".to_vec(), CAP.with(|c| c.borrow().body.clone()));
        assert_eq!(Result::success, set(t, OptionKey::DESKTOP_NOTIFICATION, None));
        vt_write(t, Some(b"\x1B]9;Build complete\x07"));
        assert_eq!(2, cap_count());
        free(t);
    }

    #[test] // upstream test: "set resize_window callback"
    fn set_resize_window_callback() {
        let t = live(80, 24);
        reset_cap();
        let mut sentinel: u8 = 44;
        assert_eq!(Result::success, set(t, OptionKey::USERDATA, Some(&mut sentinel as *mut u8 as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::RESIZE_WINDOW, Some(cb_resize_window as *const c_void)));
        vt_write(t, Some(b"\x1B[8;30;100t"));
        assert_eq!(1, cap_count());
        assert_eq!(&mut sentinel as *mut u8 as *mut c_void, cap_userdata());
        assert_eq!(30, CAP.with(|c| c.borrow().resize_rows));
        assert_eq!(100, CAP.with(|c| c.borrow().resize_cols));
        assert_eq!(Result::success, set(t, OptionKey::RESIZE_WINDOW, None));
        vt_write(t, Some(b"\x1B[8;30;100t"));
        assert_eq!(1, cap_count());
        free(t);
    }

    #[test] // upstream test: "set device_attributes callback primary"
    fn set_device_attributes_callback_primary() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::DEVICE_ATTRIBUTES, Some(cb_da_primary as *const c_void)));
        vt_write(t, Some(b"\x1B[c"));
        assert_eq!(b"\x1b[?64;22;52c".to_vec(), cap_bytes());
        assert_eq!(CDeviceAttributes::default(), CAP.with(|c| c.borrow().da_arrived.unwrap()));
        free(t);
    }

    #[test] // upstream test: "set device_attributes callback secondary"
    fn set_device_attributes_callback_secondary() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::DEVICE_ATTRIBUTES, Some(cb_da_secondary as *const c_void)));
        vt_write(t, Some(b"\x1B[>c"));
        assert_eq!(b"\x1b[>1;10;0c".to_vec(), cap_bytes());
        free(t);
    }

    #[test] // upstream test: "set device_attributes callback tertiary"
    fn set_device_attributes_callback_tertiary() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::DEVICE_ATTRIBUTES, Some(cb_da_tertiary as *const c_void)));
        vt_write(t, Some(b"\x1B[=c"));
        assert_eq!(b"\x1bP!|AABBCCDD\x1b\\".to_vec(), cap_bytes());
        free(t);
    }

    #[test] // upstream test: "device_attributes without callback uses default"
    fn device_attributes_without_callback_uses_default() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        vt_write(t, Some(b"\x1B[c"));
        assert_eq!(b"\x1b[?62;22c".to_vec(), cap_bytes());
        vt_write(t, Some(b"\x1B[>c"));
        assert_eq!(b"\x1b[>1;0;0c".to_vec(), cap_bytes());
        vt_write(t, Some(b"\x1B[=c"));
        assert_eq!(b"\x1bP!|00000000\x1b\\".to_vec(), cap_bytes());
        free(t);
    }

    #[test] // upstream test: "device_attributes callback returns false uses default"
    fn device_attributes_callback_returns_false_uses_default() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::DEVICE_ATTRIBUTES, Some(cb_da_false as *const c_void)));
        vt_write(t, Some(b"\x1B[c"));
        assert_eq!(b"\x1b[?62;22c".to_vec(), cap_bytes());
        free(t);
    }

    #[test] // upstream test: "set size callback"
    fn set_size_callback() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::SIZE_CB, Some(cb_size as *const c_void)));
        vt_write(t, Some(b"\x1B[18t"));
        assert_eq!(b"\x1b[8;24;80t".to_vec(), cap_bytes());
        assert_eq!(CSize::default(), CAP.with(|c| c.borrow().size_arrived.unwrap()));
        free(t);
    }

    #[test] // upstream test: "size without callback is silent"
    fn size_without_callback_is_silent() {
        let t = live(80, 24);
        reset_cap();
        vt_write(t, Some(b"\x1B[18t"));
        assert_eq!(0, cap_count());
        free(t);
    }

    #[test] // upstream test: "mode 2048 enable and disable use C callbacks"
    fn mode_2048_enable_and_disable_use_c_callbacks() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::SIZE_CB, Some(cb_size as *const c_void)));
        let enable = b"\x1B[?2048h";
        vt_write(t, Some(enable));
        vt_write(t, Some(enable));
        assert_eq!(2, cap_count());
        assert_eq!(b"\x1B[48;24;80;384;640t".to_vec(), cap_bytes());
        vt_write(t, Some(b"\x1B[?2048l"));
        assert_eq!(2, cap_count());
        assert!(!TerminalWrapper::from_ptr(t).unwrap().terminal.modes.get(
            crate::stream::Mode::in_band_size_reports
        ));
        free(t);
    }

    #[test] // upstream test: "mode 2048 enable tolerates missing C callbacks"
    fn mode_2048_enable_tolerates_missing_c_callbacks() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        let sequence = b"\x1B[?2048h";
        vt_write(t, Some(sequence));
        assert_eq!(0, cap_count());
        assert!(TerminalWrapper::from_ptr(t).unwrap().terminal.modes.get(
            crate::stream::Mode::in_band_size_reports
        ));
        let no_write = live(80, 24);
        assert_eq!(Result::success, set(no_write, OptionKey::SIZE_CB, Some(cb_size as *const c_void)));
        vt_write(no_write, Some(sequence));
        assert!(CAP.with(|c| c.borrow().size_arrived.is_some()));
        assert!(TerminalWrapper::from_ptr(no_write).unwrap().terminal.modes.get(
            crate::stream::Mode::in_band_size_reports
        ));
        free(no_write);
        free(t);
    }

    #[test] // upstream test: "set semantic_prompt callback"
    fn set_semantic_prompt_callback() {
        let t = live(80, 24);
        reset_cap();
        let mut sentinel: u8 = 100;
        assert_eq!(Result::success, set(t, OptionKey::USERDATA, Some(&mut sentinel as *mut u8 as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::SEMANTIC_PROMPT, Some(cb_semantic_prompt as *const c_void)));
        vt_write(t, Some(b"\x1B]133;P;k=r\x07"));
        assert_eq!(1, cap_count());
        assert_eq!(&mut sentinel as *mut u8 as *mut c_void, cap_userdata());
        assert_eq!(1, CAP.with(|c| c.borrow().prompt_kind)); // prompt_start
        assert_eq!(1, CAP.with(|c| c.borrow().prompt_prompt_kind)); // right
        assert!(!CAP.with(|c| c.borrow().prompt_has_exit_code));

        vt_write(t, Some(b"\x1B]133;B\x07"));
        assert_eq!(2, cap_count());
        assert_eq!(2, CAP.with(|c| c.borrow().prompt_kind)); // input_start
        assert_eq!(0, CAP.with(|c| c.borrow().prompt_prompt_kind)); // primary

        vt_write(t, Some(b"\x1B]133;C;cmdline_url=ls%20-la\x07"));
        assert_eq!(3, cap_count());
        assert_eq!(3, CAP.with(|c| c.borrow().prompt_kind)); // output_start
        assert_eq!(b"ls -la".to_vec(), CAP.with(|c| c.borrow().prompt_command.clone()));

        vt_write(t, Some(b"\x1B]133;D;-1;err=boom\x07"));
        assert_eq!(4, cap_count());
        assert_eq!(4, CAP.with(|c| c.borrow().prompt_kind)); // command_end
        assert!(CAP.with(|c| c.borrow().prompt_has_exit_code));
        assert_eq!(-1, CAP.with(|c| c.borrow().prompt_exit_code));
        assert_eq!(b"boom".to_vec(), CAP.with(|c| c.borrow().prompt_error.clone()));
        assert!(CAP.with(|c| c.borrow().prompt_command.is_empty()));

        vt_write(t, Some(b"\x1B]133;D\x07"));
        assert_eq!(5, cap_count());
        assert!(!CAP.with(|c| c.borrow().prompt_has_exit_code));
        assert_eq!(0, CAP.with(|c| c.borrow().prompt_exit_code));
        assert!(CAP.with(|c| c.borrow().prompt_error.is_empty()));

        assert_eq!(Result::success, set(t, OptionKey::SEMANTIC_PROMPT, None));
        vt_write(t, Some(b"\x1B]133;P;k=r\x07"));
        assert_eq!(5, cap_count());
        free(t);
    }

    #[test] // upstream test: "set progress_report callback"
    fn set_progress_report_callback() {
        let t = live(80, 24);
        reset_cap();
        let mut sentinel: u8 = 100;
        assert_eq!(Result::success, set(t, OptionKey::USERDATA, Some(&mut sentinel as *mut u8 as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::PROGRESS_REPORT, Some(cb_progress as *const c_void)));
        let cases: [(&[u8], i32, i8); 5] = [
            (b"\x1B]9;4;0;\x1B\\", 0, -1),
            (b"\x1B]9;4;1;42\x07", 1, 42),
            (b"\x1B]9;4;2;7\x1B\\", 2, 7),
            (b"\x1B]9;4;3\x1B\\", 3, -1),
            (b"\x1B]9;4;4;75\x1B\\", 4, 75),
        ];
        for (i, (seq, state, progress)) in cases.iter().enumerate() {
            let midpoint = seq.len() / 2;
            vt_write(t, Some(&seq[..midpoint]));
            assert_eq!(i, cap_count());
            vt_write(t, Some(&seq[midpoint..]));
            assert_eq!(i + 1, cap_count());
            assert_eq!(&mut sentinel as *mut u8 as *mut c_void, cap_userdata());
            assert_eq!(*state, CAP.with(|c| c.borrow().progress_state));
            assert_eq!(*progress, CAP.with(|c| c.borrow().progress_value));
        }
        assert_eq!(Result::success, set(t, OptionKey::PROGRESS_REPORT, None));
        vt_write(t, Some(b"\x1B]9;4;1;90\x1B\\"));
        assert_eq!(cases.len(), cap_count());
        free(t);
    }

    #[test] // upstream test: "vt_write split escape sequence"
    fn vt_write_split_escape_sequence() {
        let t = live(80, 24);
        vt_write(t, Some(b"Hello \x1b"));
        vt_write(t, Some(b"[1mBold\x1b[0m"));
        let plain = TerminalWrapper::from_ptr(t).unwrap().terminal.plainString().unwrap();
        assert_eq!("Hello Bold", plain);
        free(t);
    }

    #[test] // upstream test: "title report requires explicit opt in"
    fn title_report_requires_explicit_opt_in() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        vt_write(t, Some(b"\x1B]2;echo vulnerable\x1B\\"));
        vt_write(t, Some(b"\x1B[21t"));
        assert!(cap_bytes().is_empty());
        let enabled = true;
        assert_eq!(Result::success, set(t, OptionKey::TITLE_REPORT, Some(&enabled as *const bool as *const c_void)));
        vt_write(t, Some(b"\x1B[21t"));
        assert_eq!(b"\x1b]lecho vulnerable\x1b\\".to_vec(), cap_bytes());
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::TITLE_REPORT, None));
        vt_write(t, Some(b"\x1B[21t"));
        assert!(cap_bytes().is_empty());
        free(t);
    }
    // ---- W6 wave-2: 1:1 upstream c/terminal.zig get/set blocks ----

    #[test] // upstream test: "get kitty_keyboard_flags"
    fn get_kitty_keyboard_flags() {
        let t = live(80, 24);
        let mut flags: u8 = 0;
        assert_eq!(Result::success, get(t, TerminalData::KITTY_KEYBOARD_FLAGS, Some(&mut flags as *mut u8 as *mut c_void)));
        assert_eq!(0, flags);
        vt_write(t, Some(b"\x1b[>3u"));
        assert_eq!(Result::success, get(t, TerminalData::KITTY_KEYBOARD_FLAGS, Some(&mut flags as *mut u8 as *mut c_void)));
        assert_eq!(3, flags);
        free(t);
    }

    #[test] // upstream test: "get total_rows"
    fn get_total_rows() {
        let t = live(80, 24);
        let mut total: usize = 0;
        assert_eq!(Result::success, get(t, TerminalData::TOTAL_ROWS, Some(&mut total as *mut usize as *mut c_void)));
        assert!(total >= 24);
        free(t);
    }

    #[test] // upstream test: "get configured scrollback limits"
    fn get_configured_scrollback_limits() {
        let t = live(80, 3);
        let mut value: usize = 0;
        assert_eq!(Result::success, get(t, TerminalData::SCROLLBACK_MAX_BYTES, Some(&mut value as *mut usize as *mut c_void)));
        assert_eq!(10_000, value);
        assert_eq!(Result::no_value, get(t, TerminalData::SCROLLBACK_MAX_LINES, Some(&mut value as *mut usize as *mut c_void)));
        free(t);
    }

    #[test] // upstream test: "set scrollback limits"
    fn set_scrollback_limits() {
        let t = live(80, 3);
        let max_bytes: usize = 0;
        assert_eq!(Result::success, set(t, OptionKey::SCROLLBACK_MAX_BYTES, Some(&max_bytes as *const usize as *const c_void)));
        assert_eq!(Some(0), TerminalWrapper::from_ptr(t).unwrap().terminal.screens.activeScreen().unwrap().pages.opts.max_size);
        assert!(TerminalWrapper::from_ptr(t).unwrap().terminal.screens.activeScreen().unwrap().no_scrollback());
        assert_eq!(Result::success, set(t, OptionKey::SCROLLBACK_MAX_BYTES, None));
        assert_eq!(Some(10_000), TerminalWrapper::from_ptr(t).unwrap().terminal.screens.activeScreen().unwrap().pages.opts.max_size);
        assert!(!TerminalWrapper::from_ptr(t).unwrap().terminal.screens.activeScreen().unwrap().no_scrollback());
        let unlimited = usize::MAX;
        assert_eq!(Result::success, set(t, OptionKey::SCROLLBACK_MAX_BYTES, Some(&unlimited as *const usize as *const c_void)));
        assert_eq!(Some(usize::MAX), TerminalWrapper::from_ptr(t).unwrap().terminal.screens.activeScreen().unwrap().pages.opts.max_size);
        let max_lines: usize = 12;
        assert_eq!(Result::success, set(t, OptionKey::SCROLLBACK_MAX_LINES, Some(&max_lines as *const usize as *const c_void)));
        assert_eq!(Some(12), TerminalWrapper::from_ptr(t).unwrap().terminal.screens.activeScreen().unwrap().pages.opts.max_lines);
        assert_eq!(Result::success, set(t, OptionKey::SCROLLBACK_MAX_LINES, None));
        assert_eq!(Some(usize::MAX), TerminalWrapper::from_ptr(t).unwrap().terminal.screens.activeScreen().unwrap().pages.opts.max_lines);
        free(t);
    }

    #[test] // upstream test: "get_multi error sets out_written"
    fn get_multi_error_sets_out_written() {
        let t = live(80, 24);
        let mut cols: u16 = 0;
        let mut written: usize = 99;
        let keys = [TerminalData::COLS, TerminalData::INVALID];
        let ptr = &mut cols as *mut u16 as *mut c_void;
        let mut values = [ptr, ptr];
        assert_eq!(Result::invalid_value, get_multi(t, keys.len(), Some(&keys[..]), Some(&mut values[..]), Some(&mut written)));
        assert_eq!(1, written);
        assert_eq!(80, cols);
        free(t);
    }

    #[test] // upstream test: "get title set via vt_write"
    fn get_title_set_via_vt_write() {
        let t = live(80, 24);
        vt_write(t, Some(b"\x1b]2;VT Title\x1b\\"));
        let mut title = CSlice::empty();
        assert_eq!(Result::success, get(t, TerminalData::TITLE, Some(&mut title as *mut CSlice as *mut c_void)));
        assert_eq!("VT Title".as_bytes(), unsafe { title.as_bytes() });
        free(t);
    }

    #[test] // upstream test: "get color default vs effective with override"
    fn get_color_default_vs_effective_with_override() {
        let t = live(80, 24);
        let rgb_default = |r, g, b| crate::screen::color::RgbC { r, g, b };
        let fg = rgb_default(0xAA, 0xBB, 0xCC);
        let bg = rgb_default(0x11, 0x22, 0x33);
        let cur = rgb_default(0xFF, 0x00, 0x88);
        assert_eq!(Result::success, set(t, OptionKey::COLOR_FOREGROUND, Some(&fg as *const crate::screen::color::RgbC as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::COLOR_BACKGROUND, Some(&bg as *const crate::screen::color::RgbC as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::COLOR_CURSOR, Some(&cur as *const crate::screen::color::RgbC as *const c_void)));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            let rgb = crate::screen::Rgb(0);
            w.terminal.colors.foreground.r#override = Some(rgb);
            w.terminal.colors.background.r#override = Some(rgb);
            w.terminal.colors.cursor.r#override = Some(rgb);
        }
        let mut got = rgb_default(1, 2, 3);
        for key in [TerminalData::COLOR_FOREGROUND, TerminalData::COLOR_BACKGROUND, TerminalData::COLOR_CURSOR] {
            assert_eq!(Result::success, get(t, key, Some(&mut got as *mut crate::screen::color::RgbC as *mut c_void)));
            assert_eq!(rgb_default(0, 0, 0), got);
        }
        for (key, expected) in [
            (TerminalData::COLOR_FOREGROUND_DEFAULT, fg),
            (TerminalData::COLOR_BACKGROUND_DEFAULT, bg),
            (TerminalData::COLOR_CURSOR_DEFAULT, cur),
        ] {
            assert_eq!(Result::success, get(t, key, Some(&mut got as *mut crate::screen::color::RgbC as *mut c_void)));
            assert_eq!(expected, got);
        }
        free(t);
    }

    #[test] // upstream test: "get color_palette_default vs current"
    fn get_color_palette_default_vs_current() {
        let t = live(80, 24);
        let mut custom = crate::screen::color::palette_cval(&crate::screen::color::DEFAULT);
        custom[0] = crate::screen::color::RgbC { r: 0x12, g: 0x34, b: 0x56 };
        assert_eq!(Result::success, set(t, OptionKey::COLOR_PALETTE, Some(&custom as *const crate::screen::color::PaletteC as *const c_void)));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            w.terminal.colors.palette.set(0, crate::screen::color::Rgb { r: 0xFF, g: 0xFF, b: 0xFF });
        }
        let mut palette = [[crate::screen::color::RgbC { r: 0, g: 0, b: 0 }; 256]; 1];
        assert_eq!(Result::success, get(t, TerminalData::COLOR_PALETTE, Some(palette[0].as_mut_ptr() as *mut c_void)));
        assert_eq!(crate::screen::color::RgbC { r: 0xFF, g: 0xFF, b: 0xFF }, palette[0][0]);
        assert_eq!(Result::success, get(t, TerminalData::COLOR_PALETTE_DEFAULT, Some(palette[0].as_mut_ptr() as *mut c_void)));
        assert_eq!(custom[0], palette[0][0]);
        free(t);
    }

    #[test] // upstream test: "resize zero cols"
    fn resize_zero_cols() {
        let t = live(80, 24);
        assert_eq!(Result::invalid_value, resize(t, 0, 40, 9, 18));
        free(t);
    }

    #[test] // upstream test: "resize zero rows"
    fn resize_zero_rows() {
        let t = live(80, 24);
        assert_eq!(Result::invalid_value, resize(t, 100, 0, 9, 18));
        free(t);
    }
    #[test] // upstream test: "pwd_changed without callback is silent"
    fn pwd_changed_without_callback_is_silent() {
        let t = live(80, 24);
        let seq = b"\x1b]7;file:///tmp\x1b\\";
        vt_write(t, Some(seq));
        let pwd = TerminalWrapper::from_ptr(t).unwrap().terminal.getPwd().unwrap();
        assert_eq!(b"file:///tmp".as_slice(), pwd);
        free(t);
    }

    // W7 lane C: portable B1 blocks whose backing bodies already exist in
    // the owned C wrapper. Exact upstream literals and outcomes are kept.

    #[test] // upstream test: "set mode default updates current and reset value"
    fn set_mode_default_updates_current_and_reset_value() {
        let t = live(80, 24);
        // upstream tag: 2027 DEC private -> modes.ModeTag { value=2027, ansi=false }
        let mut config = ModeConfig { mode: 2027u16, value: true };
        assert_eq!(Result::success, set(t, OptionKey::MODE_DEFAULT, Some(&config as *const _ as *const c_void)));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            assert!(w.terminal.modes.get(Mode::grapheme_cluster));
            assert!(w.terminal.modes.getDefault(Mode::grapheme_cluster));
        }
        config.value = false;
        assert_eq!(Result::success, set(t, OptionKey::MODE, Some(&config as *const _ as *const c_void)));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            assert!(!w.terminal.modes.get(Mode::grapheme_cluster));
            assert!(w.terminal.modes.getDefault(Mode::grapheme_cluster));
        }
        config.value = true;
        assert_eq!(Result::success, set(t, OptionKey::MODE_DEFAULT, Some(&config as *const _ as *const c_void)));
        assert!(TerminalWrapper::from_ptr(t).unwrap().terminal.modes.get(Mode::grapheme_cluster));
        config.value = false;
        assert_eq!(Result::success, set(t, OptionKey::MODE, Some(&config as *const _ as *const c_void)));
        vt_write(t, Some(b"\x1bc")); // RIS restores the configured default
        assert!(TerminalWrapper::from_ptr(t).unwrap().terminal.modes.get(Mode::grapheme_cluster));
        config.value = false;
        assert_eq!(Result::success, set(t, OptionKey::MODE_DEFAULT, Some(&config as *const _ as *const c_void)));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            assert!(!w.terminal.modes.get(Mode::grapheme_cluster));
            assert!(!w.terminal.modes.getDefault(Mode::grapheme_cluster));
        }
        free(t);
    }

    #[test] // upstream test: "set mode default validates configuration"
    fn set_mode_default_validates_configuration() {
        let t = live(80, 24);
        assert_eq!(Result::invalid_value, set(t, OptionKey::MODE_DEFAULT, None));
        let mut config = ModeConfig { mode: 9999u16, value: true };
        assert_eq!(Result::invalid_value, set(t, OptionKey::MODE_DEFAULT, Some(&config as *const _ as *const c_void)));
        config.mode = 1047u16; // alt_screen is not default-configurable
        assert_eq!(Result::invalid_value, set(t, OptionKey::MODE_DEFAULT, Some(&config as *const _ as *const c_void)));
        free(t);
    }

    #[test] // upstream test: "set and get mode validate configuration"
    fn set_and_get_mode_validate_configuration() {
        let t = live(80, 24);
        assert_eq!(Result::invalid_value, set(t, OptionKey::MODE, None));
        assert_eq!(Result::invalid_value, get(t, TerminalData::MODE, None));
        let mut config = ModeConfig { mode: 9999u16, value: true };
        assert_eq!(Result::invalid_value, set(t, OptionKey::MODE, Some(&config as *const _ as *const c_void)));
        assert_eq!(Result::invalid_value, get(t, TerminalData::MODE, Some(&mut config as *mut _ as *mut c_void)));
        free(t);
    }

    #[test] // upstream test: "resize updates pixel dimensions"
    fn resize_updates_pixel_dimensions() {
        let t = live(80, 24);
        assert_eq!(Result::success, resize(t, 80, 24, 9, 18));
        let w = TerminalWrapper::from_ptr(t).unwrap();
        assert_eq!(80u32 * 9, w.terminal.width_px);
        assert_eq!(24u32 * 18, w.terminal.height_px);
        free(t);
    }

    #[test] // upstream test: "resize pixel overflow saturates"
    fn resize_pixel_overflow_saturates() {
        let t = live(80, 24);
        assert_eq!(Result::success, resize(t, 100, 40, u32::MAX, u32::MAX));
        let w = TerminalWrapper::from_ptr(t).unwrap();
        assert_eq!(u32::MAX, w.terminal.width_px);
        assert_eq!(u32::MAX, w.terminal.height_px);
        free(t);
    }

    #[test] // upstream test: "resize disables synchronized output"
    fn resize_disables_synchronized_output() {
        let t = live(80, 24);
        TerminalWrapper::from_ptr(t).unwrap().terminal.modes.set(Mode::synchronized_output, true);
        // The terminal-level reset runs even when the grid does not change.
        assert_eq!(Result::success, resize(t, 80, 24, 9, 18));
        assert!(!TerminalWrapper::from_ptr(t).unwrap().terminal.modes.get(Mode::synchronized_output));
        free(t);
    }

    #[test] // upstream test: "resize sends in-band size report"
    fn resize_sends_in_band_size_report() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        TerminalWrapper::from_ptr(t).unwrap().terminal.modes.set(Mode::in_band_size_reports, true);
        assert_eq!(Result::success, resize(t, 100, 40, 9, 18));
        // height_px = 40*18 = 720, width_px = 100*9 = 900.
        assert_eq!(b"\x1B[48;40;100;720;900t".to_vec(), cap_bytes());
        free(t);
    }

    #[test] // upstream test: "resize no size report without mode 2048"
    fn resize_no_size_report_without_mode_2048() {
        let t = live(80, 24);
        reset_cap();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        assert_eq!(Result::success, resize(t, 100, 40, 9, 18));
        assert_eq!(0, cap_count());
        free(t);
    }

    #[test] // upstream test: "resize in-band report without write_pty callback"
    fn resize_in_band_report_without_write_pty_callback() {
        let t = live(80, 24);
        TerminalWrapper::from_ptr(t).unwrap().terminal.modes.set(Mode::in_band_size_reports, true);
        assert_eq!(Result::success, resize(t, 100, 40, 9, 18));
        free(t);
    }

    #[test] // upstream test: "grid_ref out of bounds"
    fn grid_ref_out_of_bounds() {
        let t = live(80, 24);
        let mut out_ref = CGridRef::default();
        assert_eq!(
            Result::invalid_value,
            grid_ref(t, Point { tag: PointTag::Active, coordinate: Coordinate { x: 100, y: 0 } }, Some(&mut out_ref))
        );
        free(t);
    }

    // ---- C clipboard effect trampolines (c/terminal.zig clipboard blocks) ----
    // Upstream captures reply state in a static S struct; Rust keeps a
    // per-thread capture, reset before each case.

    #[derive(Debug, Clone)]
    struct ClipCapture {
        count: usize,
        terminal: Terminal,
        userdata: *mut c_void,
        location: i32,
        contents_null: bool,
        contents_len: usize,
        mimes: Vec<String>,
        datas: Vec<Vec<u8>>,
        name_len: usize,
        granted: bool,
        can_remember: bool,
        next_status: i32,
        remember: bool,
        reply_size: usize,
        reply_tail: u8,
        read_count: usize,
        read_location: i32,
        read_mimes_len: usize,
        read_mime_is_text: bool,
        read_list: bool,
        read_name_len: usize,
        read_granted: bool,
        read_can_remember: bool,
        read_status: i32,
        responses: Vec<u8>,
    }
    impl Default for ClipCapture {
        fn default() -> Self {
            ClipCapture {
                count: 0, terminal: std::ptr::null_mut(), userdata: std::ptr::null_mut(),
                location: 0, contents_null: false, contents_len: 0,
                mimes: Vec::new(), datas: Vec::new(), name_len: 0,
                granted: true, can_remember: true, next_status: 0, remember: false,
                reply_size: std::mem::size_of::<CClipboardWriteReply>(), reply_tail: 0,
                read_count: 0, read_location: 0, read_mimes_len: 0, read_mime_is_text: false,
                read_list: true, read_name_len: 1, read_granted: true, read_can_remember: true,
                read_status: 0,
                responses: Vec::new(),
            }
        }
    }
    std::thread_local! {
        static CLIP: std::cell::RefCell<ClipCapture> =
            std::cell::RefCell::new(ClipCapture::default());
    }
    fn reset_clip() { CLIP.with(|c| *c.borrow_mut() = ClipCapture::default()); }
    fn clip() -> ClipCapture { CLIP.with(|c| c.borrow().clone()) }

    unsafe extern "C" fn cb_clip_write_pty(
        _t: Terminal,
        _ud: *mut c_void,
        ptr: *const u8,
        len: usize,
    ) {
        CLIP.with(|c| c.borrow_mut().responses.extend_from_slice(std::slice::from_raw_parts(ptr, len)));
    }

    unsafe extern "C" fn cb_clip_write(
        terminal_: Terminal,
        ud: *mut c_void,
        request: *const CClipboardWrite,
    ) {
        let r = &*request;
        let status = CLIP.with(|cell| {
            let mut c = cell.borrow_mut();
            c.count += 1;
            c.terminal = terminal_;
            c.userdata = ud;
            c.location = r.location;
            c.contents_null = r.contents.is_null();
            c.contents_len = r.contents_len;
            c.mimes.clear();
            c.datas.clear();
            if !r.contents.is_null() {
                for content in std::slice::from_raw_parts(r.contents, r.contents_len) {
                    c.mimes.push(String::from_utf8_lossy(content.mime.as_bytes()).into_owned());
                    c.datas.push(content.data.as_bytes().to_vec());
                }
            }
            c.name_len = r.name.len;
            c.granted = r.granted;
            c.can_remember = r.can_remember;
            c.next_status
        });
        let remember = CLIP.with(|c| c.borrow().remember);
        let reply = CClipboardWriteReply {
            size: std::mem::size_of::<CClipboardWriteReply>(),
            result: status,
            remember,
        };
        if let Some(f) = r.reply {
            let f: ClipboardWriteReplyFn = std::mem::transmute(f);
            f(request, &reply);
        }
    }

    unsafe extern "C" fn cb_clip_read(
        terminal_: Terminal,
        ud: *mut c_void,
        request: *const CClipboardRead,
    ) {
        let r = &*request;
        CLIP.with(|cell| {
            let mut c = cell.borrow_mut();
            c.read_count += 1;
            c.terminal = terminal_;
            c.userdata = ud;
            c.read_location = r.location;
            c.read_mimes_len = r.mimes_len;
            c.read_mime_is_text = !r.mimes.is_null() && r.mimes_len > 0
                && (*r.mimes).as_bytes() == b"text/plain";
            c.read_list = r.list;
            c.read_name_len = r.name.len;
            c.read_granted = r.granted;
            c.read_can_remember = r.can_remember;
        });
        let (status, reply_size, tail) = CLIP.with(|c| {
            let c = c.borrow();
            (c.read_status, c.reply_size, c.reply_tail)
        });
        let mime = CSlice { ptr: b"text/plain".as_ptr(), len: 10 };
        let data = CSlice { ptr: b"hello".as_ptr(), len: 5 };
        let contents = [CClipboardContent { mime, data }];
        let mut tail_bytes = [0u8; 8];
        tail_bytes[7] = tail;
        let wrapped = (
            CClipboardReadReply {
                size: reply_size,
                result: status,
                contents: contents.as_ptr(),
                contents_len: 1,
                available: std::ptr::null(),
                available_len: 0,
                remember: false,
            },
            tail_bytes,
        );
        if let Some(f) = r.reply {
            let f: ClipboardReadReplyFn = std::mem::transmute(f);
            f(request, &wrapped.0);
        }
    }

    fn clip_effects(wrapper: &TerminalWrapper) -> crate::stream::Effects {
        c_handler_effects(wrapper)
    }

    #[test] // upstream test: "clipboard_write without callback is unsupported and silent"
    fn clipboard_write_without_callback_is_unsupported_and_silent() {
        let t = live(80, 24);
        reset_clip();
        vt_write(t, Some(b"\x1B]52;c;aGVsbG8=\x1B\\"));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            assert!(clip_effects(w).clipboard_write.is_none());
        }
        assert_eq!(0, CLIP.with(|c| c.borrow().count));
        free(t);
    }

    #[test] // upstream test: "set clipboard_write callback"
    fn set_clipboard_write_callback() {
        let t = live(80, 24);
        reset_clip();
        let mut sentinel: u8 = 88;
        assert_eq!(Result::success, set(t, OptionKey::USERDATA, Some(&mut sentinel as *mut u8 as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::CLIPBOARD_WRITE, Some(cb_clip_write as *const c_void)));
        CLIP.with(|c| c.borrow_mut().next_status = 1); // denied

        // Split OSC 52 write with an embedded NUL in the decoded payload.
        vt_write(t, Some(b"\x1B]52;c;aGVs"));
        vt_write(t, Some(b"bG8Ad29ybGQ=\x1B\\"));
        {
            let c = clip();
            assert_eq!(1, c.count);
            assert_eq!(t, c.terminal);
            assert_eq!(&mut sentinel as *mut u8 as *mut c_void, c.userdata);
            assert_eq!(0, c.location);
            assert!(!c.contents_null);
            assert_eq!(1, c.contents_len);
            assert_eq!("text/plain", c.mimes[0]);
            assert_eq!(b"hello\x00world".to_vec(), c.datas[0]);
            assert_eq!(0, c.name_len);
            assert!(!c.granted);
            assert!(!c.can_remember);
        }

        // OSC 52 destinations are normalized, not exposed as wire bytes.
        for (selector, expected) in [(b's', 1), (b'p', 2), (b'q', 0)] {
            let seq = [b'\x1B', b']', b'5', b'2', b';', selector, b';', b'e', b'A', b'=', b'=', b'\x1B', b'\\'];
            vt_write(t, Some(&seq));
            assert_eq!(expected, CLIP.with(|c| c.borrow().location));
        }
        assert_eq!(4, CLIP.with(|c| c.borrow().count));

        // Clearing a clipboard retains a null descriptor.
        vt_write(t, Some(b"\x1B]52;s;\x1B\\"));
        {
            let c = clip();
            assert_eq!(5, c.count);
            assert_eq!(1, c.location);
            assert!(c.contents_null);
            assert_eq!(0, c.contents_len);
        }

        // Read requests and malformed base64 must not reach the callback.
        vt_write(t, Some(b"\x1B]52;c;?\x1B\\"));
        vt_write(t, Some(b"\x1B]52;c;%%%\x1B\\"));
        assert_eq!(5, CLIP.with(|c| c.borrow().count));

        // iTerm2 Copy reaches the same normalized callback.
        vt_write(t, Some(b"\x1B]1337;Copy=:aVRlcm0=\x1B\\"));
        {
            let c = clip();
            assert_eq!(6, c.count);
            assert_eq!(0, c.location);
            assert_eq!("text/plain", c.mimes[0]);
            assert_eq!("iTerm", String::from_utf8_lossy(&c.datas[0]));
        }

        // The direct effect invocation carries every representation and the
        // C reply propagates back through the trampoline.
        CLIP.with(|c| c.borrow_mut().next_status = 3); // busy
        let contents = vec![
            crate::stream::clipboard_io::Content { mime: "text/plain".into(), data: b"plain".to_vec() },
            crate::stream::clipboard_io::Content { mime: "application/octet-stream".into(), data: b"a\x00b".to_vec() },
            crate::stream::clipboard_io::Content { mime: "text/html".into(), data: b"<b>plain</b>".to_vec() },
            crate::stream::clipboard_io::Content { mime: "text/rtf".into(), data: b"{\\rtf1 plain}".to_vec() },
            crate::stream::clipboard_io::Content { mime: "image/png".into(), data: b"\x89PNG".to_vec() },
        ];
        let reply_slot = crate::stream::clipboard_io::Reply::default();
        let request = crate::stream::clipboard_io::Write {
            location: crate::stream::clipboard_io::Location::Primary,
            contents,
            name: "app",
            granted: true,
            can_remember: true,
            reply: &reply_slot,
        };
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            let effects = clip_effects(w);
            let cb = effects.clipboard_write.unwrap();
            let mut handler = TerminalHandler::init(&mut w.terminal);
            let prev = ACTIVE_WRAPPER.replace(t as *mut TerminalWrapper);
            cb(&mut handler, &request);
            ACTIVE_WRAPPER.set(prev);
        }
        assert_eq!(
            Some(crate::stream::clipboard_io::WriteResult::Busy),
            reply_slot.take()
        );
        {
            let c = clip();
            assert_eq!(3, c.name_len);
            assert!(c.granted);
            assert!(c.can_remember);
            assert_eq!(7, c.count);
            assert_eq!(5, c.contents_len);
            assert_eq!("application/octet-stream", c.mimes[1]);
            assert_eq!(b"a\x00b".to_vec(), c.datas[1]);
            assert_eq!("image/png", c.mimes[4]);
            assert_eq!(b"\x89PNG".to_vec(), c.datas[4]);
        }

        // Removing the callback uninstalls the trampoline immediately.
        assert_eq!(Result::success, set(t, OptionKey::CLIPBOARD_WRITE, None));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            assert!(clip_effects(w).clipboard_write.is_none());
        }
        vt_write(t, Some(b"\x1B]52;c;eA==\x1B\\"));
        assert_eq!(7, CLIP.with(|c| c.borrow().count));
        free(t);
    }

    #[test] // upstream test: "kitty clipboard write via C effects"
    fn kitty_clipboard_write_via_c_effects() {
        let t = live(80, 24);
        reset_clip();
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_clip_write_pty as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::CLIPBOARD_WRITE, Some(cb_clip_write as *const c_void)));

        // A full OSC 5522 write transaction split across C writes: begin,
        // chunked data for two representations, commit.
        for seq in [
            b"\x1B]5522;type=write:id=c1\x1B\\".as_slice(),
            b"\x1B]5522;type=wdata:mime=dGV4dC9wbGFpbg==;R2hvc3Q=\x1B\\".as_slice(),
            b"\x1B]5522;type=wdata:mime=dGV4dC9wbGFpbg==;dHk=\x1B\\".as_slice(),
            b"\x1B]5522;type=wdata:mime=dGV4dC9odG1s;PGI+aGk8L2I+\x1B\\".as_slice(),
            b"\x1B]5522;type=wdata\x1B\\".as_slice(),
        ] {
            vt_write(t, Some(seq));
        }
        {
            let c = clip();
            assert_eq!(1, c.count);
            assert_eq!(0, c.location);
            assert_eq!(2, c.contents_len);
            assert_eq!("text/plain", c.mimes[0]);
            assert_eq!("Ghostty", String::from_utf8_lossy(&c.datas[0]));
            assert_eq!("text/html", c.mimes[1]);
            assert_eq!("<b>hi</b>", String::from_utf8_lossy(&c.datas[1]));
            assert!(!c.granted);
            assert!(!c.can_remember);
        }
        assert_eq!(
            b"\x1B]5522;type=write:status=DONE:id=c1\x1B\\".to_vec(),
            clip().responses
        );

        // Password grants round-trip through the C reply: remembering the
        // first grant makes the second commit arrive granted.
        CLIP.with(|c| {
            let mut c = c.borrow_mut();
            c.responses.clear();
            c.remember = true;
        });
        for seq in [
            b"\x1B]5522;type=write:id=g1:pw=c2VjcmV0:name=YXBw\x1B\\".as_slice(),
            b"\x1B]5522;type=wdata\x1B\\".as_slice(),
            b"\x1B]5522;type=write:id=g2:pw=c2VjcmV0:name=YXBw\x1B\\".as_slice(),
            b"\x1B]5522;type=wdata\x1B\\".as_slice(),
        ] {
            vt_write(t, Some(seq));
        }
        {
            let c = clip();
            assert_eq!(3, c.count);
            assert!(c.granted);
            assert!(c.can_remember);
            assert_eq!(
                b"\x1B]5522;type=write:status=DONE:id=g1\x1B\\\
                  \x1B]5522;type=write:status=DONE:id=g2\x1B\\".to_vec(),
                c.responses
            );
        }
        free(t);
    }

    #[test] // upstream test: "set clipboard write max bytes"
    fn set_clipboard_write_max_bytes() {
        let t = live(80, 24);
        reset_clip();
        let mut max: usize = 0;
        assert_eq!(Result::success, get(t, TerminalData::CLIPBOARD_WRITE_MAX_BYTES, Some(&mut max as *mut _ as *mut c_void)));
        assert_eq!(64 * 1024 * 1024, max);
        let limit: usize = 4;
        assert_eq!(Result::success, set(t, OptionKey::CLIPBOARD_WRITE_MAX_BYTES, Some(&limit as *const _ as *const c_void)));
        assert_eq!(Result::success, get(t, TerminalData::CLIPBOARD_WRITE_MAX_BYTES, Some(&mut max as *mut _ as *mut c_void)));
        assert_eq!(4, max);
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_clip_write_pty as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::CLIPBOARD_WRITE, Some(cb_clip_write as *const c_void)));
        for seq in [
            b"\x1B]5522;type=write:id=c1\x1B\\".as_slice(),
            b"\x1B]5522;type=wdata:mime=dGV4dC9wbGFpbg==;SGVsbA==\x1B\\".as_slice(),
            b"\x1B]5522;type=wdata:mime=dGV4dC9wbGFpbg==;bw==\x1B\\".as_slice(),
            b"\x1B]5522;type=wdata\x1B\\".as_slice(),
        ] {
            vt_write(t, Some(seq));
        }
        assert_eq!(0, clip().count);
        assert_eq!(
            b"\x1B]5522;type=write:status=EFBIG:id=c1\x1B\\".to_vec(),
            clip().responses
        );
        assert_eq!(Result::success, set(t, OptionKey::CLIPBOARD_WRITE_MAX_BYTES, None));
        assert_eq!(Result::success, get(t, TerminalData::CLIPBOARD_WRITE_MAX_BYTES, Some(&mut max as *mut _ as *mut c_void)));
        assert_eq!(64 * 1024 * 1024, max);
        free(t);
    }

    #[test] // upstream test: "set clipboard_read callback"
    fn set_clipboard_read_callback() {
        let t = live(80, 24);
        reset_clip();
        CLIP.with(|c| c.borrow_mut().reply_size = std::mem::size_of::<CClipboardReadReply>());
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_clip_write_pty as *const c_void)));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            assert!(clip_effects(w).clipboard_read.is_none());
        }
        let read_st = b"\x1B]52;c;?\x1B\\";
        vt_write(t, Some(read_st));
        assert!(clip().responses.is_empty());

        assert_eq!(Result::success, set(t, OptionKey::CLIPBOARD_READ, Some(cb_clip_read as *const c_void)));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            assert!(clip_effects(w).clipboard_read.is_some());
        }
        vt_write(t, Some(b"\x1B]52;p;?\x07"));
        {
            let c = clip();
            assert_eq!(1, c.read_count);
            assert_eq!(2, c.read_location);
            assert_eq!(1, c.read_mimes_len);
            assert!(c.read_mime_is_text);
            assert!(!c.read_list);
            assert_eq!(0, c.read_name_len);
            assert!(!c.read_granted);
            assert!(!c.read_can_remember);
            assert_eq!(b"\x1B]52;p;aGVsbG8=\x07".to_vec(), c.responses);
        }

        CLIP.with(|c| {
            let mut c = c.borrow_mut();
            c.read_status = 1; // denied
            c.responses.clear();
        });
        vt_write(t, Some(read_st));
        {
            let c = clip();
            assert_eq!(2, c.read_count);
            assert_eq!(b"\x1B]52;c;\x1B\\".to_vec(), c.responses);
        }

        CLIP.with(|c| c.borrow_mut().read_status = 0);
        let size = std::mem::size_of::<CClipboardReadReply>();
        for (reply_size, tail, ok) in [
            (size - 1, 0u8, false),
            (size, 0, true),
            (size + 8, 0, true),
            (size + 8, 1, false),
        ] {
            CLIP.with(|c| {
                let mut c = c.borrow_mut();
                c.responses.clear();
                c.reply_size = reply_size;
                c.reply_tail = tail;
            });
            vt_write(t, Some(read_st));
            let expected = if ok { b"\x1B]52;c;aGVsbG8=\x1B\\".to_vec() } else { b"\x1B]52;c;\x1B\\".to_vec() };
            assert_eq!(expected, clip().responses);
        }

        assert_eq!(Result::success, set(t, OptionKey::CLIPBOARD_READ, None));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            assert!(clip_effects(w).clipboard_read.is_none());
        }
        free(t);
    }


    // ---- unknown_sequence C effect (upstream c/terminal.zig:6160) ----

    #[derive(Debug, Clone, Default)]
    struct UnknownCapture {
        count: usize,
        terminal: Terminal,
        userdata: *mut c_void,
        tag: i32,
        truncated: bool,
        terminator: i32,
        content: Vec<u8>,
    }
    std::thread_local! {
        static UNK: std::cell::RefCell<UnknownCapture> =
            std::cell::RefCell::new(UnknownCapture::default());
    }
    fn reset_unk() {
        UNK.with(|c| *c.borrow_mut() = UnknownCapture::default());
    }
    fn unk() -> UnknownCapture {
        UNK.with(|c| c.borrow().clone())
    }

    unsafe extern "C" fn cb_unknown_sequence(
        terminal_: Terminal,
        ud: *mut c_void,
        sequence: *const CUnknownSequence,
    ) {
        let s = &*sequence;
        let (truncated, terminator, content) = if s.tag == 0 {
            let apc = s.value.apc;
            (apc.truncated, -1, apc.content.as_bytes().to_vec())
        } else {
            let osc = s.value.osc;
            (osc.truncated, osc.terminator, osc.content.as_bytes().to_vec())
        };
        UNK.with(|cell| {
            let mut c = cell.borrow_mut();
            c.count += 1;
            c.terminal = terminal_;
            c.userdata = ud;
            c.tag = s.tag;
            c.truncated = truncated;
            c.terminator = terminator;
            c.content = content;
        });
    }

    #[test] // upstream test: "set write_pty callback DECRQM"
    fn set_write_pty_callback_decrqm() {
        let t = live(80, 24);
        reset_cap();
        let mut sentinel: u8 = 42;
        assert_eq!(Result::success, set(t, OptionKey::USERDATA, Some(&mut sentinel as *mut u8 as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::WRITE_PTY, Some(cb_write as *const c_void)));
        vt_write(t, Some(b"\x1B[?7$p"));
        assert_eq!(b"\x1B[?7;1$y".to_vec(), cap_bytes());
        assert_eq!(1, cap_count());
        assert_eq!(&mut sentinel as *mut u8 as *mut c_void, cap_userdata());
        vt_write(t, Some(b"\x1B[4h\x1B[4$p"));
        assert_eq!(2, cap_count());
        assert_eq!(b"\x1B[4;1$y".to_vec(), cap_bytes());
        assert_eq!(&mut sentinel as *mut u8 as *mut c_void, cap_userdata());
        free(t);
    }

    #[test] // upstream test: "set unknown_sequence callback"
    fn set_unknown_sequence_callback() {
        let t = live(80, 24);
        reset_unk();
        let mut sentinel: u8 = 101;
        assert_eq!(Result::success, set(t, OptionKey::USERDATA, Some(&mut sentinel as *mut u8 as *const c_void)));
        let max_bytes: usize = 8;
        assert_eq!(Result::success, set(t, OptionKey::UNKNOWN_MAX_BYTES, Some(&max_bytes as *const _ as *const c_void)));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            assert_eq!(8, w.unknown_max_bytes);
            assert!(clip_effects(w).unknown_sequence.is_none());
        }

        // A byte limit without a callback performs no external effect.
        vt_write(t, Some(b"\x1B_abc;xy\x1B\\"));
        assert_eq!(0, unk().count);

        assert_eq!(Result::success, set(t, OptionKey::UNKNOWN_SEQUENCE, Some(cb_unknown_sequence as *const c_void)));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            assert!(clip_effects(w).unknown_sequence.is_some());
        }

        // A complete APC split across C writes is reported once.
        vt_write(t, Some(b"\x1B_abc;"));
        assert_eq!(0, unk().count);
        vt_write(t, Some(b"xy\x1B\\"));
        {
            let c = unk();
            assert_eq!(1, c.count);
            assert_eq!(t, c.terminal);
            assert_eq!(&mut sentinel as *mut u8 as *mut c_void, c.userdata);
            assert_eq!(0, c.tag);
            assert!(!c.truncated);
            assert_eq!(b"abc;xy".to_vec(), c.content);
        }

        // Content beyond the limit is omitted and marked truncated.
        vt_write(t, Some(b"\x1B_abcdefghijkl\x1B\\"));
        {
            let c = unk();
            assert_eq!(2, c.count);
            assert!(c.truncated);
            assert_eq!(b"abcdefgh".to_vec(), c.content);
        }

        // CAN aborts the APC and must not invoke the callback.
        vt_write(t, Some(b"\x1B_abcdef\x18"));
        assert_eq!(2, unk().count);

        // Unknown OSCs share the callback and the byte limit.
        vt_write(t, Some(b"\x1B]7400;x\x1B\\"));
        {
            let c = unk();
            assert_eq!(3, c.count);
            assert_eq!(1, c.tag);
            assert!(!c.truncated);
            assert_eq!(0, c.terminator); // st
            assert_eq!(b"7400;x".to_vec(), c.content);
        }
        vt_write(t, Some(b"\x1B]7400;abcdef\x07"));
        {
            let c = unk();
            assert_eq!(4, c.count);
            assert_eq!(1, c.tag);
            assert!(c.truncated);
            assert_eq!(1, c.terminator); // bel
            assert_eq!(b"7400;abc".to_vec(), c.content);
        }

        // Aborted unknown OSCs and supported OSCs are not reported.
        vt_write(t, Some(b"\x1B]7400;x\x18\x1B]2;title\x07"));
        assert_eq!(4, unk().count);

        // Clearing the callback uninstalls the trampoline immediately.
        assert_eq!(Result::success, set(t, OptionKey::UNKNOWN_SEQUENCE, None));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            assert!(clip_effects(w).unknown_sequence.is_none());
        }
        vt_write(t, Some(b"\x1B_abc;xy\x1B\\"));
        vt_write(t, Some(b"\x1B]7400;x\x1B\\"));
        assert_eq!(4, unk().count);

        // A NULL limit disables capture even after reinstalling the callback.
        assert_eq!(Result::success, set(t, OptionKey::UNKNOWN_SEQUENCE, Some(cb_unknown_sequence as *const c_void)));
        assert_eq!(Result::success, set(t, OptionKey::UNKNOWN_MAX_BYTES, None));
        {
            let w = TerminalWrapper::from_ptr(t).unwrap();
            assert_eq!(0, w.unknown_max_bytes);
        }
        vt_write(t, Some(b"\x1B_abc;xy\x1B\\"));
        vt_write(t, Some(b"\x1B]7400;x\x1B\\"));
        assert_eq!(4, unk().count);
        free(t);
    }

    #[test] // upstream test: "get cursor_at_prompt"
    fn get_cursor_at_prompt() {
        let t = live(80, 24);
        let mut at_prompt = true;
        assert_eq!(Result::success, get(t, TerminalData::CURSOR_AT_PROMPT, Some(&mut at_prompt as *mut _ as *mut c_void)));
        assert!(!at_prompt);
        vt_write(t, Some(b"\x1B]133;A\x07"));
        assert_eq!(Result::success, get(t, TerminalData::CURSOR_AT_PROMPT, Some(&mut at_prompt as *mut _ as *mut c_void)));
        assert!(at_prompt);
        vt_write(t, Some(b"\x1B[?1049h"));
        assert_eq!(Result::success, get(t, TerminalData::CURSOR_AT_PROMPT, Some(&mut at_prompt as *mut _ as *mut c_void)));
        assert!(!at_prompt);
        free(t);
    }

    fn scrollbar(t: Terminal) -> CScrollbar {
        let mut out = CScrollbar::default();
        assert_eq!(Result::success, get(t, TerminalData::SCROLLBAR, Some(&mut out as *mut _ as *mut c_void)));
        out
    }
    fn viewport_active(t: Terminal) -> bool {
        let mut out = false;
        assert_eq!(Result::success, get(t, TerminalData::VIEWPORT_ACTIVE, Some(&mut out as *mut _ as *mut c_void)));
        out
    }
    #[test] // upstream test: "scroll_viewport row alt screen"
    fn scroll_viewport_row_alt_screen() {
        let t = live(5, 2);
        vt_write(t, Some(b"\x1b[?1049h"));
        assert_eq!(Result::success, scroll_viewport(t, CScrollViewport { tag: 3, value: [0, 0] }));
        assert!(viewport_active(t));
        assert_eq!(Result::success, scroll_viewport(t, CScrollViewport { tag: 3, value: [9999, 0] }));
        assert!(viewport_active(t));
        assert_eq!(CScrollbar { total: 2, offset: 0, len: 2 }, scrollbar(t));
        free(t);
    }

    #[test] // upstream test: "scroll_viewport invalid arguments"
    fn scroll_viewport_invalid_arguments() {
        assert_eq!(Result::invalid_value, scroll_viewport(std::ptr::null_mut(), CScrollViewport { tag: 0, value: [0; 2] }));
        assert_eq!(Result::invalid_value, scroll_viewport(std::ptr::null_mut(), CScrollViewport { tag: 3, value: [1, 0] }));
        let t = live(5, 2);
        assert_eq!(Result::invalid_value, scroll_viewport(t, CScrollViewport { tag: i32::MAX - 1, value: [0; 2] }));
        assert_eq!(Result::invalid_value, scroll_viewport(std::ptr::null_mut(), CScrollViewport { tag: i32::MAX - 1, value: [0; 2] }));
        free(t);
    }

    #[test] // upstream test: "point_from_grid_ref roundtrip active"
    fn point_from_grid_ref_roundtrip_active() {
        let t = live(80, 24);
        vt_write(t, Some(b"Hello"));
        let mut r = CGridRef::default();
        assert_eq!(Result::success, grid_ref(t, Point { tag: PointTag::Active, coordinate: Coordinate { x: 2, y: 0 } }, Some(&mut r)));
        let mut out = Coordinate::default();
        assert_eq!(Result::success, point_from_grid_ref(t, Some(&r), PointTag::Active, Some(&mut out)));
        assert_eq!(2, out.x);
        assert_eq!(0, out.y);
        free(t);
    }

    #[test] // upstream test: "resize shrinks both axes with cursor at bottom"
    fn resize_shrinks_both_axes_with_cursor_at_bottom() {
        let t = live(80, 24);
        vt_write(t, Some(b"\x1b[24;1H"));
        assert_eq!(Result::success, resize(t, 79, 23, 8, 16));
        let w = TerminalWrapper::from_ptr(t).unwrap();
        assert_eq!(79, w.terminal.cols);
        assert_eq!(23, w.terminal.rows);
        free(t);
    }

    #[test] // upstream test: "point_from_grid_ref roundtrip viewport"
    fn point_from_grid_ref_roundtrip_viewport() {
        let t = live(80, 24);
        vt_write(t, Some(b"Hello"));
        let mut r = CGridRef::default();
        assert_eq!(Result::success, grid_ref(t, Point { tag: PointTag::Viewport, coordinate: Coordinate { x: 0, y: 0 } }, Some(&mut r)));
        let mut out = Coordinate::default();
        assert_eq!(Result::success, point_from_grid_ref(t, Some(&r), PointTag::Viewport, Some(&mut out)));
        assert_eq!(0, out.x);
        assert_eq!(0, out.y);
        free(t);
    }

    #[test] // upstream test: "get invalid"
    fn get_invalid() {
        let t = live(80, 24);
        assert_eq!(Result::invalid_value, get(t, TerminalData::INVALID, None));
        free(t);
    }

    #[test] // upstream test: "compression invalid arguments"
    fn compression_invalid_arguments() {
        let mut activity: u64 = 0;
        let mut result: i32 = -1;
        assert_eq!(Result::invalid_value, compression_activity(std::ptr::null_mut(), Some(&mut activity)));
        assert_eq!(Result::invalid_value, compress(std::ptr::null_mut(), 0, Some(&mut result)));
        let t = live(80, 24);
        assert_eq!(Result::invalid_value, compression_activity(t, None));
        assert_eq!(Result::invalid_value, compress(t, 0, None));
        assert_eq!(Result::invalid_value, compress(t, -1, Some(&mut result)));
        free(t);
    }
}
