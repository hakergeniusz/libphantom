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

pub struct TerminalHandler<'a> {
    pub terminal: &'a mut crate::terminal::Terminal,
}

impl<'a> TerminalHandler<'a> {
    pub fn init(terminal: &'a mut crate::terminal::Terminal) -> TerminalHandler<'a> {
        todo!()
    }
    pub fn deinit(&mut self) {
        todo!()
    }
    pub fn resize(&mut self, value: crate::terminal::Resize) -> Result<(), crate::terminal::Error> {
        todo!()
    }
    pub fn paste(&mut self, req: crate::terminal::PasteRequest) -> Result<bool, crate::terminal::Error> {
        todo!()
    }
}

impl Handler for TerminalHandler<'_> {
    type Error = crate::terminal::Error;
    fn vt(&mut self, action: Action) -> Result<(), Self::Error> {
        todo!()
    }
}
