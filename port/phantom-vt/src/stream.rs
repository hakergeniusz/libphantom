// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/stream.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/Parser.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/parse_table.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/ansi.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/csi.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/sgr.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/charsets.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/modes.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/focus.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/paste.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/device_attributes.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/device_status.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/xt_checksum.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/stream_terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/stream_continuation.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// T-140: OSC/iTerm2/ConEmu/Kitty-notification/clipboard-command and glyph APC parsers.
// Upstream: src/terminal/osc/parsers/iterm2.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/parsers/osc9.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/parsers/kitty_desktop_notification.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/clipboard_command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/apc/glyph/request.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/apc/glyph/execute.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Byte-in/action-out parser seam (T-0100).

pub mod parse_table;
pub mod parser;
pub mod osc_parser;
pub mod utf8_decoder;
pub mod charsets;
pub mod modes;
pub mod sgr;
pub mod xt_checksum;
pub mod device_attributes;
pub mod device_status;
pub mod focus;
pub mod csi;
pub mod ansi;
pub mod dcs;
pub mod apc;
pub mod paste;
pub mod clipboard;
pub mod continuation;
pub mod engine;
// T-130 backfill: self-contained payload parsers (upstream files listed in the
// provenance header of each module).
pub mod osc_semantic_prompt;
pub mod osc_hierarchical_context;
pub mod osc_kitty_clipboard;
pub mod kitty_clipboard_write;
pub mod apc_handler;
// T-140 backfill: focused sub-batch of T-131 (provenance on each module).
pub mod osc_iterm2;
pub mod osc9;
pub mod osc_kitty_desktop_notification;
pub mod kitty_clipboard_command;
pub mod apc_glyph_request;
pub mod apc_glyph_execute;
// T-141 backfill: focused sub-batch of T-131 (provenance on each module).
pub mod osc_test_support;
pub mod osc_change_window_title;
pub mod osc_hyperlink;
pub mod osc_clipboard_operation;
pub mod osc_kitty_text_sizing;
pub mod osc_kitty_dnd;
pub mod osc_kitty_color;
pub mod osc_color;
pub mod osc_program_status;
pub mod apc_glyph_response;
pub mod apc_glyph_glossary;
pub mod osc_core;

pub use engine::Stream;

// ---- Parser.zig ----

pub use parser::{
    Csi, Dcs, Esc, MAX_INTERMEDIATE, MAX_PARAMS, Parser, ParserAction, ParserState, Sep, SepList,
    TransitionAction,
};

// ---- csi.zig / ansi.zig ----

pub use csi::{EraseDisplay, EraseLine, Op, SizeReportStyle, TabClear, TitlePushPop};
pub use ansi::{C0, CursorStyle, ModifyKeyFormat, ProtectedMode, RenditionAspect, StatusDisplay, StatusLineType};

// ---- charsets.zig ----

pub use charsets::{
    table as charsetTableFn, Charset, CharsetActiveSlot, CharsetSlot, ASCII_TABLE, BRITISH_TABLE,
    DEC_SPECIAL_TABLE,
};

// ---- modes.zig ----

pub use modes::{
    default_configurable, mode_from_int, Mode, ModePacked, ModeState, Report, ReportState,
    ReportTag,
};

// ---- sgr.zig ----

pub use sgr::{Attribute, ColorName, Rgb, SgrParser, Underline, UnknownAttribute};

// ---- stream.zig payload structs and Action ----

#[derive(Debug, Clone)]
pub struct Print {
    pub codepoint: u32,
    pub width: u8,
}
#[derive(Debug, Clone)]
pub struct PrintSlice {
    pub codepoints: Vec<u32>,
}
#[derive(Debug, Clone)]
pub struct SetAttributes {
    pub params: Vec<u16>,
    pub params_sep: SepList,
}

impl SetAttributes {
    /// Mirrors upstream `SetAttributes.parser()`.
    pub fn parser(&self) -> SgrParser {
        SgrParser { params: self.params.clone(), params_sep: self.params_sep, idx: 0 }
    }
}
#[derive(Debug, Clone)]
pub struct ApcPutSlice {
    pub bytes: Vec<u8>,
}
#[derive(Debug, Clone, Copy)]
pub struct ApcEnd {
    pub terminated: bool,
}
#[derive(Debug, Clone)]
pub struct CursorMovement {
    pub n: usize,
}
#[derive(Debug, Clone, Copy)]
pub struct CursorPos {
    pub x: usize,
    pub y: usize,
}
#[derive(Debug, Clone)]
pub struct RawMode {
    pub params: Vec<u16>,
}
#[derive(Debug, Clone, Copy)]
pub struct Margin {
    pub first: usize,
    pub second: usize,
}
#[derive(Debug, Clone, Copy)]
pub struct ResizeWindow {
    pub cols: u16,
    pub rows: u16,
}
#[derive(Debug, Clone)]
pub struct XtChecksumExtension {
    pub params: Vec<u16>,
}
#[derive(Debug, Clone, Copy)]
pub struct KittyKeyboardFlags {
    pub flags: u16,
}
#[derive(Debug, Clone)]
pub struct WindowTitle {
    pub title: String,
}
#[derive(Debug, Clone)]
pub struct ReportPwd {
    pub uri: String,
}
#[derive(Debug, Clone)]
pub struct ShowDesktopNotification {
    pub title: String,
    pub body: String,
}
#[derive(Debug, Clone)]
pub struct StartHyperlink {
    pub id: Option<String>,
    pub uri: String,
}
#[derive(Debug, Clone)]
pub struct ClipboardContents {
    pub kind: u8,
    pub data: String,
}
#[derive(Debug, Clone)]
pub struct ConfigureCharset {
    pub slot: CharsetActiveSlot,
    pub set: CharsetSlot,
}
#[derive(Debug, Clone)]
pub struct ColorOperation {
    pub op: u16,
    pub requests: Vec<u16>,
}
#[derive(Debug, Clone)]
pub struct DeviceStatus {
    pub kind: u8,
}
#[derive(Debug, Clone)]
pub struct OscMode {
    pub kind: u16,
    pub value: u16,
}

/// `pub const Action = union(Key)` from stream.zig (payload variants preserved).
#[derive(Debug, Clone)]
pub enum Action {
    Print(Print),
    PrintSlice(PrintSlice),
    PrintRepeat(usize),
    Bell,
    Backspace,
    HorizontalTab(u16),
    HorizontalTabBack(u16),
    Linefeed,
    CarriageReturn,
    Enquiry,
    InvokeCharset(ConfigureCharset),
    CursorUp(CursorMovement),
    CursorDown(CursorMovement),
    CursorLeft(CursorMovement),
    CursorRight(CursorMovement),
    CursorCol(CursorMovement),
    CursorRow(CursorMovement),
    CursorColRelative(CursorMovement),
    CursorRowRelative(CursorMovement),
    CursorPos(CursorPos),
    CursorStyle(CursorStyle),
    EraseDisplayBelow(bool),
    EraseDisplayAbove(bool),
    EraseDisplayComplete(bool),
    EraseDisplayScrollback(bool),
    EraseDisplayScrollComplete(bool),
    EraseLineRight(bool),
    EraseLineLeft(bool),
    EraseLineComplete(bool),
    EraseLineRightUnlessPendingWrap(bool),
    DeleteChars(usize),
    EraseChars(usize),
    InsertLines(usize),
    InsertBlanks(usize),
    DeleteLines(usize),
    ScrollUp(usize),
    ScrollDown(usize),
    TabClearCurrent,
    TabClearAll,
    TabSet,
    TabReset,
    Index,
    NextLine,
    ReverseIndex,
    FullReset,
    SetMode(Mode),
    ResetMode(Mode),
    SaveMode(Mode),
    RestoreMode(Mode),
    RequestMode(Mode),
    RequestModeUnknown(RawMode),
    TopAndBottomMargin(Margin),
    LeftAndRightMargin(Margin),
    LeftAndRightMarginAmbiguous,
    SaveCursor,
    RestoreCursor,
    ModifyKeyFormat(ModifyKeyFormat),
    MouseShiftCapture(bool),
    ProtectedModeOff,
    ProtectedModeIso,
    ProtectedModeDec,
    SizeReport(SizeReportStyle),
    TitlePush(u16),
    TitlePop(u16),
    Xtversion,
    DeviceAttributes(crate::terminal::DeviceAttributeReq),
    DeviceStatus(DeviceStatus),
    KittyKeyboardQuery,
    KittyKeyboardPush(KittyKeyboardFlags),
    KittyKeyboardPop(u16),
    KittyKeyboardSet(KittyKeyboardFlags),
    KittyKeyboardSetOr(KittyKeyboardFlags),
    KittyKeyboardSetNot(KittyKeyboardFlags),
    DcsHook(Dcs),
    DcsPut(u8),
    DcsUnhook,
    ApcStart,
    ApcEnd(ApcEnd),
    ApcPut(u8),
    ApcPutSlice(ApcPutSlice),
    EndHyperlink,
    ActiveStatusDisplay(StatusDisplay),
    Decaln,
    WindowTitle(WindowTitle),
    ReportPwd(ReportPwd),
    ShowDesktopNotification(ShowDesktopNotification),
    ProgressReport(crate::osc::ProgressReport),
    StartHyperlink(StartHyperlink),
    ClipboardContents(ClipboardContents),
    MouseShape(crate::terminal::MouseShape),
    ConfigureCharset(ConfigureCharset),
    SetAttributes(SetAttributes),
    KittyColorReport(crate::kitty::color::Osc),
    ColorOperation(ColorOperation),
    SemanticPrompt(crate::osc::SemanticPrompt),
    KittyClipboard(crate::osc::KittyClipboardProtocol),
    KittyDnd(crate::osc::KittyDndProtocol),
    ResizeWindow(ResizeWindow),
    OscUnknown(crate::osc::Unknown),
    MouseShapeReset,
    RequestXtChecksum(crate::terminal::XtChecksumRequest),
    XtChecksumExtension(XtChecksumExtension),
    ProgramStatus(crate::osc::ProgramStatus),
    SoftReset,
    BackIndex,
    ForwardIndex,
    InsertColumns(usize),
    DeleteColumns(usize),
}

/// `pub fn Stream(comptime H: type) type` -> generic struct + trait seam (D11).
pub trait Handler {
    type Error;
    fn vt(&mut self, action: Action) -> Result<(), Self::Error>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Boundary {
    Ground,
    ApcStart,
    ApcEnd,
    DcsStart,
    DcsEnd,
    OscStart,
    OscEnd,
}

#[derive(Debug, Clone, Default)]
pub struct BoundarySet {
    pub boundaries: Vec<Boundary>,
}

impl BoundarySet {
    pub fn empty() -> BoundarySet { BoundarySet { boundaries: Vec::new() } }
    pub fn one(b: Boundary) -> BoundarySet { BoundarySet { boundaries: vec![b] } }
    pub fn insert(&mut self, b: Boundary) {
        if !self.reached(b) { self.boundaries.push(b); }
    }
    pub fn reached(&self, b: Boundary) -> bool { self.boundaries.contains(&b) }
    pub fn is_empty(&self) -> bool { self.boundaries.is_empty() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringKind {
    Apc,
    Dcs,
    Osc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Introducer {
    Esc,
    C1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndReason {
    StEsc,
    StC1,
    Cancelled,
    Aborted,
    Bel,
}

#[derive(Debug, Clone)]
pub struct Stop {
    pub consumed: usize,
    pub reached: BoundarySet,
    pub introducer: Introducer,
    pub end_reason: EndReason,
}

// ---- stream_continuation.zig ----

pub use continuation::{validate, Pending, Tracker, ValidateError};

// ---- stream_terminal.zig ----

/// `stream_terminal.Handler`. The Rust seam keeps only the terminal borrow;
/// the upstream effect callbacks, `semantic_failure` flag, APC/DCS handlers
/// and Kitty clipboard state have no field here (D11). Effect-only actions
/// are therefore read-only no-ops, matching upstream `Effects.readonly`.
pub struct TerminalHandler<'a> {
    pub terminal: &'a mut crate::terminal::Terminal,
}

impl<'a> TerminalHandler<'a> {
    /// Upstream `Handler.init` (stream_terminal.zig:510).
    pub fn init(terminal: &'a mut crate::terminal::Terminal) -> TerminalHandler<'a> {
        TerminalHandler { terminal }
    }

    /// Upstream `Handler.deinit` (stream_terminal.zig:516). The Kitty
    /// clipboard transaction, grants, APC and DCS buffers do not exist in
    /// the Rust seam; owned buffers simply drop with the handler (D11).
    pub fn deinit(&mut self) {}

    /// Upstream `Handler.resize` (stream_terminal.zig:529). Resize always
    /// turns off synchronized output. Mode 2048 / render-hold reports need
    /// `effects.write_pty` / `effects.render_hold`, absent from this seam.
    pub fn resize(&mut self, value: crate::terminal::Resize) -> Result<(), crate::terminal::Error> {
        let sync = self.terminal.modes.get(Mode::synchronized_output);
        self.terminal.resize(value)?;
        let _ = sync; // renderHold(false): no effects field in TerminalHandler
        Ok(())
    }

    /// Upstream `Handler.resize` mode-2048 tail (stream_terminal.zig:535-555).
    /// Kept as a pure function because the Rust `TerminalHandler` seam has no
    /// `effects.write_pty` field to deliver the bytes: the report is produced
    /// exactly as upstream encodes it, and the caller owns delivery (D11).
    pub fn in_band_size_report(
        value: crate::terminal::Resize,
        in_band_size_reports: bool,
    ) -> Option<Vec<u8>> {
        let cell_size = value.cell_size_px?;
        if !in_band_size_reports {
            return None;
        }
        let report = crate::terminal::size_report::encode(
            crate::terminal::size_report::Style::Mode2048,
            crate::terminal::size_report::Size {
                rows: value.rows,
                columns: value.cols,
                cell_width: cell_size.width,
                cell_height: cell_size.height,
            },
        );
        let mut bytes = report.into_bytes();
        // Upstream reserves the final byte for the callback's sentinel.
        bytes.push(0);
        Some(bytes)
    }

    /// Upstream `Handler.paste` (stream_terminal.zig:584). Without a
    /// `write_pty` effect there is nowhere to stream the pasted bytes, so
    /// nothing is written; `Ok(false)` is the Rust seam equivalent of
    /// upstream's `error.NoWritePty` short circuit.
    pub fn paste(&mut self, _req: crate::terminal::PasteRequest) -> Result<bool, crate::terminal::Error> {
        Ok(false)
    }

    /// Upstream `ansi.CursorStyle` -> `screen.CursorStyle` (Terminal.zig:459-478).
    /// The `.default` case is applied inline in `vt` because it needs the
    /// private `apply_default_cursor_style` helper of `Terminal` (D11).
    fn cursor_style(value: CursorStyle) -> crate::screen::CursorStyle {
        use crate::screen::CursorStyle as S;
        match value {
            CursorStyle::Default | CursorStyle::SteadyBlock => S::Block,
            CursorStyle::BlinkingBlock => S::BlinkBlock,
            CursorStyle::SteadyUnderline => S::Underline,
            CursorStyle::BlinkingUnderline => S::BlinkUnderline,
            CursorStyle::SteadyBar => S::Bar,
            CursorStyle::BlinkingBar => S::BlinkBar,
        }
    }

    /// Upstream `mouse.Shape` as carried by the stream action vs. the
    /// terminal-owned `mouse::Shape` field (D11 seam narrowing).
    fn mouse_shape(value: crate::terminal::MouseShape) -> crate::terminal::mouse::Shape {
        use crate::terminal::MouseShape as M;
        use crate::terminal::mouse::Shape as S;
        match value {
            M::Default => S::Default,
            M::Text => S::Text,
            M::Pointer => S::Pointer,
            M::Crosshair => S::Crosshair,
            M::NotAllowed => S::NotAllowed,
            M::Grab => S::Grab,
            M::Grabbing => S::Grabbing,
            M::Wait => S::Wait,
            M::Progress => S::Progress,
            M::Help => S::Help,
            M::Cell => S::Cell,
            M::Custom(name) => S::from_string(&name).unwrap_or(S::Text),
        }
    }

    /// Upstream `Handler.setMode` (stream_terminal.zig:2027).
    fn set_mode(&mut self, mode: Mode, enabled: bool) -> Result<(), crate::terminal::Error> {
        // Synchronized output is reported as a render hold. A set during a
        // hold must not be reported again, and no effects seam exists here.
        if mode == Mode::synchronized_output {
            if self.terminal.modes.get(mode) == enabled {
                return Ok(());
            }
            self.terminal.modes.set(mode, enabled);
            return Ok(());
        }

        self.terminal.modes.set(mode, enabled);
        match mode {
            Mode::origin => self.terminal.setCursorPos(1, 1),
            Mode::enable_left_and_right_margin => {
                if !enabled {
                    self.terminal.scrolling_region.left = 0;
                    self.terminal.scrolling_region.right =
                        usize::from(self.terminal.cols.saturating_sub(1));
                }
            }
            Mode::alt_screen_legacy => {
                self.terminal.switchScreenMode(crate::terminal::SwitchScreenMode::Mode47, enabled)?;
            }
            Mode::alt_screen => {
                self.terminal.switchScreenMode(crate::terminal::SwitchScreenMode::Mode1047, enabled)?;
            }
            Mode::alt_screen_save_cursor_clear_enter => {
                self.terminal.switchScreenMode(crate::terminal::SwitchScreenMode::Mode1049, enabled)?;
            }
            Mode::save_cursor => {
                if enabled {
                    self.terminal.saveCursor();
                } else {
                    self.terminal.restoreCursor();
                }
            }
            Mode::mouse_event_x10 => {
                self.terminal.flags.mouse_event = if enabled {
                    crate::terminal::mouse::Event::X10
                } else {
                    crate::terminal::mouse::Event::None
                };
            }
            Mode::mouse_event_normal => {
                self.terminal.flags.mouse_event = if enabled {
                    crate::terminal::mouse::Event::Normal
                } else {
                    crate::terminal::mouse::Event::None
                };
            }
            Mode::mouse_event_button => {
                self.terminal.flags.mouse_event = if enabled {
                    crate::terminal::mouse::Event::Button
                } else {
                    crate::terminal::mouse::Event::None
                };
            }
            Mode::mouse_event_any => {
                self.terminal.flags.mouse_event = if enabled {
                    crate::terminal::mouse::Event::Any
                } else {
                    crate::terminal::mouse::Event::None
                };
            }
            Mode::mouse_format_utf8 => {
                self.terminal.flags.mouse_format = if enabled {
                    crate::terminal::mouse::Format::Utf8
                } else {
                    crate::terminal::mouse::Format::X10
                };
            }
            Mode::mouse_format_sgr => {
                self.terminal.flags.mouse_format = if enabled {
                    crate::terminal::mouse::Format::Sgr
                } else {
                    crate::terminal::mouse::Format::X10
                };
            }
            Mode::mouse_format_urxvt => {
                self.terminal.flags.mouse_format = if enabled {
                    crate::terminal::mouse::Format::Urxvt
                } else {
                    crate::terminal::mouse::Format::X10
                };
            }
            Mode::mouse_format_sgr_pixels => {
                self.terminal.flags.mouse_format = if enabled {
                    crate::terminal::mouse::Format::SgrPixels
                } else {
                    crate::terminal::mouse::Format::X10
                };
            }
            // Effect-driven reports (mode 2048, visibility), DECCOL and
            // the no-op modes have no extra state in the Rust seam.
            _ => {}
        }
        Ok(())
    }
}

impl Handler for TerminalHandler<'_> {
    type Error = crate::terminal::Error;

    /// Upstream `Handler.vt` / `vtFallible` (stream_terminal.zig:623-840).
    /// Errors are returned to the caller instead of being swallowed by a
    /// `semantic_failure` field the Rust seam does not carry.
    fn vt(&mut self, action: Action) -> Result<(), Self::Error> {
        match action {
            Action::Print(p) => self.terminal.print(p.codepoint),
            Action::PrintSlice(p) => self.terminal.printSlice(&p.codepoints),
            Action::PrintRepeat(n) => self.terminal.printRepeat(n),
            Action::Bell => Ok(()),
            Action::Backspace => {
                self.terminal.backspace();
                Ok(())
            }
            Action::HorizontalTab(n) => {
                for _ in 0..n {
                    let before = self.terminal.screens.activeScreen().map(|s| s.cursor.x);
                    self.terminal.horizontalTab();
                    let after = self.terminal.screens.activeScreen().map(|s| s.cursor.x);
                    if before == after {
                        break;
                    }
                }
                Ok(())
            }
            Action::HorizontalTabBack(n) => {
                for _ in 0..n {
                    let before = self.terminal.screens.activeScreen().map(|s| s.cursor.x);
                    self.terminal.horizontalTabBack();
                    let after = self.terminal.screens.activeScreen().map(|s| s.cursor.x);
                    if before == after {
                        break;
                    }
                }
                Ok(())
            }
            Action::Linefeed => self.terminal.linefeed(),
            Action::CarriageReturn => {
                self.terminal.carriageReturn();
                Ok(())
            }
            Action::Enquiry => Ok(()),
            Action::InvokeCharset(c) => {
                // Upstream's `locking` flag has no field in the Rust
                // `ConfigureCharset` seam; invoke non-locking (D11).
                self.terminal.invokeCharset(c.slot, c.set, false);
                Ok(())
            }
            // `stream::ConfigureCharset` carries an active slot plus a slot
            // but no `charsets::Charset` value, which `Terminal::configureCharset`
            // needs. No faithful dispatch exists on this seam (D11).
            Action::ConfigureCharset(_) => Ok(()),
            Action::SetAttributes(attrs) => self.terminal.setAttributes(attrs.parser()),
            Action::CursorUp(v) => {
                self.terminal.cursorUp(v.n);
                Ok(())
            }
            Action::CursorDown(v) => {
                self.terminal.cursorDown(v.n);
                Ok(())
            }
            Action::CursorLeft(v) => {
                self.terminal.cursorLeft(v.n);
                Ok(())
            }
            Action::CursorRight(v) => {
                self.terminal.cursorRight(v.n);
                Ok(())
            }
            Action::CursorCol(v) => {
                self.terminal.setCursorCol(v.n);
                Ok(())
            }
            Action::CursorRow(v) => {
                self.terminal.setCursorRow(v.n);
                Ok(())
            }
            Action::CursorColRelative(v) => {
                self.terminal.cursorColRelative(v.n);
                Ok(())
            }
            Action::CursorRowRelative(v) => {
                self.terminal.cursorRowRelative(v.n);
                Ok(())
            }
            Action::CursorPos(p) => {
                self.terminal.setCursorPos(p.y, p.x);
                Ok(())
            }
            Action::CursorStyle(s) => {
                if s == CursorStyle::Default {
                    // Terminal.setCursorStyle(.default) selects the configured
                    // defaults. Mirrored here via public seam fields because
                    // `screen::CursorStyle` has no `Default` variant (T-0171).
                    self.terminal.cursor.is_default = true;
                    let blink = self.terminal.cursor.default_blink.unwrap_or(true);
                    self.terminal.modes.set(Mode::cursor_blinking, blink);
                    let style = self.terminal.cursor.default_style;
                    if let Some(screen) = self.terminal.screens.activeScreenMut() {
                        screen.cursor.style = style;
                    }
                } else {
                    self.terminal.setCursorStyle(Self::cursor_style(s));
                }
                Ok(())
            }
            Action::EraseDisplayBelow(p) => {
                self.terminal.eraseDisplay(EraseDisplay::Below, p);
                Ok(())
            }
            Action::EraseDisplayAbove(p) => {
                self.terminal.eraseDisplay(EraseDisplay::Above, p);
                Ok(())
            }
            Action::EraseDisplayComplete(p) => {
                self.terminal.eraseDisplay(EraseDisplay::Complete, p);
                Ok(())
            }
            Action::EraseDisplayScrollback(p) => {
                self.terminal.eraseDisplay(EraseDisplay::Scrollback, p);
                Ok(())
            }
            Action::EraseDisplayScrollComplete(p) => {
                self.terminal.eraseDisplay(EraseDisplay::ScrollComplete, p);
                Ok(())
            }
            Action::EraseLineRight(p) => {
                self.terminal.eraseLine(EraseLine::Right, p);
                Ok(())
            }
            Action::EraseLineLeft(p) => {
                self.terminal.eraseLine(EraseLine::Left, p);
                Ok(())
            }
            Action::EraseLineComplete(p) => {
                self.terminal.eraseLine(EraseLine::Complete, p);
                Ok(())
            }
            Action::EraseLineRightUnlessPendingWrap(p) => {
                self.terminal.eraseLine(EraseLine::RightUnlessPendingWrap, p);
                Ok(())
            }
            Action::DeleteChars(n) => {
                self.terminal.deleteChars(n);
                Ok(())
            }
            Action::EraseChars(n) => {
                self.terminal.eraseChars(n);
                Ok(())
            }
            Action::InsertLines(n) => {
                self.terminal.insertLines(n);
                Ok(())
            }
            Action::InsertBlanks(n) => {
                self.terminal.insertBlanks(n);
                Ok(())
            }
            Action::InsertColumns(n) => {
                self.terminal.insertColumns(n);
                Ok(())
            }
            Action::DeleteColumns(n) => {
                self.terminal.deleteColumns(n);
                Ok(())
            }
            Action::DeleteLines(n) => {
                self.terminal.deleteLines(n);
                Ok(())
            }
            Action::ScrollUp(n) => self.terminal.scrollUp(n),
            Action::ScrollDown(n) => {
                self.terminal.scrollDown(n);
                Ok(())
            }
            Action::TabClearCurrent => {
                self.terminal.tabClear(TabClear::Current);
                Ok(())
            }
            Action::TabClearAll => {
                self.terminal.tabClear(TabClear::All);
                Ok(())
            }
            Action::TabSet => {
                self.terminal.tabSet();
                Ok(())
            }
            Action::TabReset => {
                self.terminal.tabReset();
                Ok(())
            }
            Action::Index => self.terminal.index(),
            Action::NextLine => {
                self.terminal.index()?;
                self.terminal.carriageReturn();
                Ok(())
            }
            Action::ReverseIndex => {
                self.terminal.reverseIndex();
                Ok(())
            }
            Action::BackIndex => {
                self.terminal.backIndex();
                Ok(())
            }
            Action::ForwardIndex => {
                self.terminal.forwardIndex();
                Ok(())
            }
            Action::FullReset => {
                let sync = self.terminal.modes.get(Mode::synchronized_output);
                self.terminal.fullReset();
                let _ = sync; // renderHold(false): no effects field
                // Full reset also clears Kitty clipboard grants and the
                // progress/program status records, none of which the Rust
                // handler owns (D11).
                Ok(())
            }
            Action::SetMode(m) => self.set_mode(m, true),
            Action::ResetMode(m) => self.set_mode(m, false),
            Action::SaveMode(m) => {
                self.terminal.modes.save(m);
                Ok(())
            }
            Action::RestoreMode(m) => {
                let prev = self.terminal.modes.get(m);
                let value = self.terminal.modes.restore(m);
                if m == Mode::synchronized_output {
                    // Restore writes directly; put the old value back so
                    // set_mode can see a real render-hold transition.
                    self.terminal.modes.set(m, prev);
                }
                self.set_mode(m, value)
            }
            Action::RequestMode(_) | Action::RequestModeUnknown(_) => Ok(()),
            Action::TopAndBottomMargin(m) => {
                self.terminal.setTopAndBottomMargin(m.first, m.second);
                Ok(())
            }
            Action::LeftAndRightMargin(m) => {
                self.terminal.setLeftAndRightMargin(m.first, m.second);
                Ok(())
            }
            Action::LeftAndRightMarginAmbiguous => {
                if self.terminal.modes.get(Mode::enable_left_and_right_margin) {
                    self.terminal.setLeftAndRightMargin(0, 0);
                } else {
                    self.terminal.saveCursor();
                }
                Ok(())
            }
            Action::SaveCursor => {
                self.terminal.saveCursor();
                Ok(())
            }
            Action::RestoreCursor => {
                self.terminal.restoreCursor();
                Ok(())
            }
            Action::ModifyKeyFormat(f) => {
                self.terminal.flags.modify_other_keys_2 =
                    matches!(f, ModifyKeyFormat::OtherKeysNumeric);
                Ok(())
            }
            Action::MouseShiftCapture(v) => {
                self.terminal.flags.mouse_shift_capture = if v {
                    crate::terminal::MouseShiftCapture::True
                } else {
                    crate::terminal::MouseShiftCapture::False
                };
                Ok(())
            }
            Action::ProtectedModeOff => {
                self.terminal.setProtectedMode(ProtectedMode::Off);
                Ok(())
            }
            Action::ProtectedModeIso => {
                self.terminal.setProtectedMode(ProtectedMode::Iso);
                Ok(())
            }
            Action::ProtectedModeDec => {
                self.terminal.setProtectedMode(ProtectedMode::Dec);
                Ok(())
            }
            Action::XtChecksumExtension(_) => Ok(()), // xt_checksum_report absent
            Action::KittyKeyboardPush(_)
            | Action::KittyKeyboardPop(_)
            | Action::KittyKeyboardSet(_)
            | Action::KittyKeyboardSetOr(_)
            | Action::KittyKeyboardSetNot(_)
            | Action::KittyKeyboardQuery => Ok(()), // Screen has no kitty_keyboard
            Action::ActiveStatusDisplay(v) => {
                self.terminal.status_display = v;
                Ok(())
            }
            Action::Decaln => self.terminal.decaln(),
            Action::SoftReset => {
                self.terminal.softReset();
                Ok(())
            }
            Action::StartHyperlink(_) | Action::EndHyperlink => Ok(()), // no screen hyperlink seam
            // `Action::SemanticPrompt` carries `crate::osc::SemanticPrompt`,
            // while `Terminal::semanticPrompt` takes
            // `stream::osc_semantic_prompt::Command` (and is a todo!() seam
            // owned by a later card). No faithful conversion exists here.
            Action::SemanticPrompt(_) => Ok(()),
            Action::MouseShape(s) => {
                self.terminal.mouse_shape = Self::mouse_shape(s);
                Ok(())
            }
            Action::MouseShapeReset => {
                self.terminal.mouse_shape = crate::terminal::mouse::Shape::Text;
                Ok(())
            }
            Action::ColorOperation(_)
            | Action::KittyColorReport(_)
            | Action::KittyClipboard(_)
            | Action::KittyDnd(_) => Ok(()), // effect-only protocols
            Action::ApcStart
            | Action::ApcPut(_)
            | Action::ApcPutSlice(_)
            | Action::ApcEnd(_)
            | Action::DcsHook(_)
            | Action::DcsPut(_)
            | Action::DcsUnhook => Ok(()), // no APC/DCS handlers in the Rust seam
            Action::OscUnknown(_) => Ok(()), // unknown_sequence callback absent
            Action::SizeReport(_)
            | Action::TitlePush(_)
            | Action::TitlePop(_)
            | Action::Xtversion
            | Action::DeviceAttributes(_)
            | Action::DeviceStatus(_)
            | Action::ShowDesktopNotification(_)
            | Action::ProgressReport(_)
            | Action::ProgramStatus(_)
            | Action::ResizeWindow(_)
            | Action::RequestXtChecksum(_)
            | Action::ClipboardContents(_) => Ok(()), // write_pty effect absent
            Action::WindowTitle(w) => {
                // Upstream truncates to max_title_len = 1024 (DoS guard).
                const MAX_TITLE_LEN: usize = 1024;
                let title = if w.title.len() > MAX_TITLE_LEN {
                    &w.title[..MAX_TITLE_LEN]
                } else {
                    &w.title
                };
                self.terminal.setTitle(title.as_bytes())
            }
            Action::ReportPwd(p) => {
                // Upstream truncates to max_url_len = 4096 (DoS guard).
                const MAX_URL_LEN: usize = 4096;
                let uri = if p.uri.len() > MAX_URL_LEN {
                    &p.uri[..MAX_URL_LEN]
                } else {
                    &p.uri
                };
                self.terminal.setPwd(uri.as_bytes())
            }
        }
    }
}

#[cfg(test)]
mod dispatch_tests {
    use super::*;
    use crate::terminal::{Options, Terminal};

    fn terminal(cols: u16, rows: u16, wraparound: bool) -> Terminal {
        let mut state = ModeState::default();
        if wraparound {
            state.setDefault(Mode::wraparound, true);
        }
        Terminal::init(Options {
            cols,
            rows,
            default_modes: state.values,
            ..Options::default()
        })
        .expect("Terminal::init with non-zero dimensions")
    }

    // Upstream `stream_terminal.zig:2925` test "modes". Exercises the
    // dispatch pump's private setMode path (CSI ?7l / CSI ?7h).
    #[test]
    fn modes() {
        let mut t = terminal(80, 24, true);
        assert!(t.modes.get(Mode::wraparound));
        let mut stream = Stream::init(TerminalHandler::init(&mut t));
        stream.write_slice(b"\x1b[?7l").unwrap();
        assert!(!stream.handler.terminal.modes.get(Mode::wraparound));
        stream.write_slice(b"\x1b[?7h").unwrap();
        assert!(stream.handler.terminal.modes.get(Mode::wraparound));
    }

    // Upstream `stream_terminal.zig:5715` test "stream: CSI W with
    // intermediate but no params" (AFL++ OOB regression, T-0166).
    #[test]
    fn stream_csi_w_with_intermediate_but_no_params() {
        let mut t = terminal(80, 24, true);
        let mut stream = Stream::init(TerminalHandler::init(&mut t));
        stream.write_slice(b"\x1b[?W").unwrap();
    }

    // Extra parity check (not an upstream block): the setMode helper maps
    // mouse event/format modes onto the terminal flags like upstream's
    // Handler.setMode switch (stream_terminal.zig:2086-2118).
    #[test]
    fn dispatch_set_mode_mouse_state() {
        let mut t = terminal(80, 24, true);
        let mut stream = Stream::init(TerminalHandler::init(&mut t));
        stream.write_slice(b"\x1b[?1002h\x1b[?1006h").unwrap();
        assert_eq!(
            stream.handler.terminal.flags.mouse_event,
            crate::terminal::mouse::Event::Button
        );
        assert_eq!(
            stream.handler.terminal.flags.mouse_format,
            crate::terminal::mouse::Format::Sgr
        );
        stream.write_slice(b"\x1b[?1002l").unwrap();
        assert_eq!(
            stream.handler.terminal.flags.mouse_event,
            crate::terminal::mouse::Event::None
        );
    }

    // Extra parity check (not an upstream block): save/restore mode must
    // route through setMode for synchronized output so a real transition is
    // preserved (stream_terminal.zig:706-718).
    #[test]
    fn dispatch_restore_mode_synchronized_output() {
        let mut t = terminal(80, 24, true);
        let mut stream = Stream::init(TerminalHandler::init(&mut t));
        stream.write_slice(b"\x1b[?2026h\x1b[?2026s\x1b[?2026l\x1b[?2026r").unwrap();
        assert!(stream.handler.terminal.modes.get(Mode::synchronized_output));
    }

    // upstream test: "resize sends in-band size report" (mode-2048 tail)
    #[test]
    fn resize_sends_in_band_size_report() {
        let value = crate::terminal::Resize {
            cols: 100,
            rows: 40,
            cell_size_px: Some(crate::terminal::CellSizePx {
                width: 9,
                height: 18,
            }),
        };
        let report = TerminalHandler::in_band_size_report(value, true).unwrap();
        assert_eq!(b"\x1B[48;40;100;720;900t\0".to_vec(), report);
    }

    // upstream test: "resize no size report without mode 2048"
    #[test]
    fn resize_no_size_report_without_mode_2048() {
        let value = crate::terminal::Resize {
            cols: 100,
            rows: 40,
            cell_size_px: Some(crate::terminal::CellSizePx {
                width: 9,
                height: 18,
            }),
        };
        assert_eq!(None, TerminalHandler::in_band_size_report(value, false));
        assert_eq!(
            None,
            TerminalHandler::in_band_size_report(
                crate::terminal::Resize {
                    cell_size_px: None,
                    ..value
                },
                true
            )
        );
    }
}
