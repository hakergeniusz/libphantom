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
pub mod clipboard_io;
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
// T-0180: upstream stream_terminal.zig blocks unlocked by the B1 seams.
#[cfg(test)]
mod b1_effects_tests;
// T-0324/T-0325/T-0326: response-delivery and continuation blocks.
#[cfg(test)]
mod b2_response_tests;
// T-0323/T-0324/T-0325: upstream stream_terminal.zig clipboard blocks.
#[cfg(test)]
mod clipboard_effects_tests;
// W7 wave-2: upstream stream_terminal.zig paste and fault-injection blocks.
#[cfg(test)]
mod paste_effects_tests;
// W7 wave 3: upstream unknown APC/OSC effect callbacks.
#[cfg(test)]
mod unknown_effects_tests;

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
    default_configurable, mode_from_int, Mode, ModePacked, ModeState, ModeTag, Report,
    ReportState, ReportTag,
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
    /// Upstream `stream_terminal.request_mode_unknown.ansi`: false for the
    /// `CSI ? Ps $ p` (DEC) namespace, true for `CSI Ps $ p` (ANSI).
    pub ansi: bool,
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
    /// Upstream carries the OSC terminator so responses echo it (T-0324).
    pub bel: bool,
}

// ---- Upstream paste.zig request seam (stream_terminal.zig:584) ----

/// Upstream `clipboard.Content` as carried by a paste request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasteContent { pub mime: String, pub data: Vec<u8> }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteLocation { Standard, Selection, Primary }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteSource { Clipboard(PasteLocation), Text }

/// Upstream `paste.Request.contents`: in-memory representations or an
/// on-demand MIME reader. The reader is an fn pointer (D11); tests keep
/// their state in a thread-local, as upstream keeps it in a captured ctx.
#[derive(Debug, Clone)]
pub enum PasteContents {
    Memory(Vec<PasteContent>),
    Reader { mimes: Vec<String>, read: fn(&str) -> Result<Vec<u8>, ()> },
}

#[derive(Debug, Clone)]
pub struct PasteRequest {
    pub source: PasteSource,
    pub contents: PasteContents,
    pub allow_unsafe: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteError { NoWritePty, UnsafePaste, ReadFailed, EntropyUnavailable }

impl PasteContents {
    fn len(&self) -> usize {
        match self {
            PasteContents::Memory(v) => v.len(),
            PasteContents::Reader { mimes, .. } => mimes.len(),
        }
    }
    fn mime(&self, idx: usize) -> &str {
        match self {
            PasteContents::Memory(v) => &v[idx].mime,
            PasteContents::Reader { mimes, .. } => &mimes[idx],
        }
    }
}

/// Upstream `Handler.UnknownSequence` (stream_terminal.zig:2529/2579).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnknownSequenceEvent {
    Apc { content: Vec<u8>, truncated: bool },
    Osc { content: Vec<u8>, bel: bool, truncated: bool },
}

/// Upstream stream.Action.osc_unknown, with the OSC terminator carried.
#[derive(Debug, Clone)]
pub struct OscUnknown {
    pub content: String,
    pub bel: bool,
    pub truncated: bool,
}

/// Upstream stream.Action.kitty_clipboard plus its OSC terminator.
#[derive(Debug, Clone)]
pub struct KittyClipboardRequest {
    pub protocol: crate::osc::KittyClipboardProtocol,
    pub bel: bool,
}
#[derive(Debug, Clone)]
pub struct ConfigureCharset {
    pub slot: CharsetActiveSlot,
    pub set: CharsetSlot,
    /// T-0180: upstream `stream.ConfigureCharset.charset` (the Charset value
    /// missing from the old seam). `InvokeCharset` carries no value and sets
    /// this to `Utf8`.
    pub charset: Charset,
}
#[derive(Debug, Clone)]
pub struct ColorOperation {
    pub op: u16,
    pub requests: Vec<u16>,
}
#[derive(Debug, Clone, Copy)]
pub struct DeviceStatus {
    /// T-0180: the CSI numeric parameter (5, 6, 996, 998).
    pub kind: u16,
    /// T-0180: true for the private (`CSI ?`) form (DECXCPR / DSR queries).
    pub private: bool,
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
    KittyClipboard(KittyClipboardRequest),
    KittyDnd(crate::osc::KittyDndProtocol),
    ResizeWindow(ResizeWindow),
    OscUnknown(OscUnknown),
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

// ---- T-0180: stream_terminal.Handler effect trampolines ----
// Upstream: src/terminal/stream_terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Rust uses `fn` pointers instead of Zig's `*const fn` callbacks; every field
// is optional so the default handler remains read-only like upstream's
// `Effects.readonly` (D11 translation, not redesign).

/// Mirrors upstream `stream_terminal.Handler.SemanticPrompt.Kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticPromptKind {
    Invalid,
    PromptStart,
    InputStart,
    OutputStart,
    CommandEnd,
}

/// Mirrors upstream `stream_terminal.Handler.SemanticPrompt.PromptKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticPromptPromptKind {
    Primary,
    Right,
    Continuation,
    Secondary,
}

/// Mirrors upstream `stream_terminal.Handler.SemanticPrompt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticPromptEvent {
    pub kind: SemanticPromptKind,
    pub prompt_kind: SemanticPromptPromptKind,
    pub exit_code: Option<i32>,
    pub command: String,
    pub err: String,
}

impl SemanticPromptEvent {
    /// T-0180: convert the parser's `osc::SemanticPrompt` into the effect
    /// event. Upstream carries a typed `Command`; the Rust OSC seam stores
    /// the action name and its raw option string, so the typed action is
    /// recovered here with the same `osc/parsers/semantic_prompt` helpers.
    pub fn from_osc(prompt: &crate::osc::SemanticPrompt) -> SemanticPromptEvent {
        use crate::stream::osc_semantic_prompt::{Action as A, Command, PromptOption};
        let Some(cmd) = crate::stream::osc_semantic_prompt::parse_command(prompt) else {
            return SemanticPromptEvent {
                kind: SemanticPromptKind::Invalid,
                prompt_kind: SemanticPromptPromptKind::Primary,
                exit_code: None,
                command: String::new(),
                err: String::new(),
            };
        };
        let action = cmd.action;
        let kind = match action {
            A::FreshLine => return SemanticPromptEvent {
                kind: SemanticPromptKind::Invalid,
                prompt_kind: SemanticPromptPromptKind::Primary,
                exit_code: None,
                command: String::new(),
                err: String::new(),
            }, // layout only, never reported upstream
            A::FreshLineNewPrompt | A::NewCommand | A::PromptStart => SemanticPromptKind::PromptStart,
            A::EndPromptStartInput | A::EndPromptStartInputTerminateEol => SemanticPromptKind::InputStart,
            A::EndInputStartOutput => SemanticPromptKind::OutputStart,
            A::EndCommand => SemanticPromptKind::CommandEnd,
        };
        let prompt_kind = match cmd.read_prompt_kind() {
            Some(crate::stream::osc_semantic_prompt::PromptKind::Right) => SemanticPromptPromptKind::Right,
            Some(crate::stream::osc_semantic_prompt::PromptKind::Continuation) => SemanticPromptPromptKind::Continuation,
            Some(crate::stream::osc_semantic_prompt::PromptKind::Secondary) => SemanticPromptPromptKind::Secondary,
            _ => SemanticPromptPromptKind::Primary,
        };
        let command = cmd.write_command_line().unwrap_or_default();
        let err = cmd.read_str(PromptOption::Err).unwrap_or_default();
        SemanticPromptEvent { kind, prompt_kind, exit_code: cmd.read_exit_code(), command, err }
    }
}

/// Mirrors upstream `stream_terminal.Handler.Effects` (all 20 fields). The
/// payload-free D1 protocols (APC/DCS, Kitty clipboard/DND) remain absent:
/// their state machines have no Rust owner on this seam.
#[derive(Clone, Copy)]
pub struct Effects {
    pub write_pty: Option<fn(&mut TerminalHandler<'_>, &[u8])>,
    pub bell: Option<fn(&mut TerminalHandler<'_>)>,
    pub desktop_notification: Option<fn(&mut TerminalHandler<'_>, &ShowDesktopNotification)>,
    pub color_scheme: Option<fn(&mut TerminalHandler<'_>) -> Option<device_status::ColorScheme>>,
    pub device_attributes: Option<fn(&mut TerminalHandler<'_>) -> device_attributes::Attributes>,
    pub enquiry: Option<fn(&mut TerminalHandler<'_>) -> String>,
    pub size: Option<fn(&mut TerminalHandler<'_>) -> Option<crate::terminal::size_report::Size>>,
    pub title_changed: Option<fn(&mut TerminalHandler<'_>)>,
    pub pwd_changed: Option<fn(&mut TerminalHandler<'_>)>,
    pub progress_report: Option<fn(&mut TerminalHandler<'_>, &crate::osc::ProgressReport)>,
    pub program_status: Option<fn(&mut TerminalHandler<'_>, &crate::osc::ProgramStatus)>,
    pub semantic_prompt: Option<fn(&mut TerminalHandler<'_>, SemanticPromptEvent)>,
    pub reset: Option<fn(&mut TerminalHandler<'_>)>,
    pub resize_window: Option<fn(&mut TerminalHandler<'_>, ResizeWindow)>,
    pub xtversion: Option<fn(&mut TerminalHandler<'_>) -> String>,
    pub render_hold: Option<fn(&mut TerminalHandler<'_>, bool)>,
    /// Upstream `Effects.clipboard_write` (stream_terminal.zig:283).
    pub clipboard_write: Option<fn(&mut TerminalHandler<'_>, &clipboard_io::Write<'_>)>,
    /// Upstream `Effects.clipboard_read` (stream_terminal.zig:293).
    pub clipboard_read: Option<fn(&mut TerminalHandler<'_>, &clipboard_io::Read<'_>)>,
    /// Upstream `Effects.unknown_sequence` (stream_terminal.zig:283-302).
    pub unknown_sequence: Option<fn(&mut TerminalHandler<'_>, &UnknownSequenceEvent)>,
}

impl Default for Effects {
    fn default() -> Effects { Effects::readonly() }
}

impl Effects {
    /// Upstream `Effects.readonly`: no side effects beyond terminal state.
    pub fn readonly() -> Effects {
        Effects {
            write_pty: None, bell: None, desktop_notification: None, color_scheme: None,
            device_attributes: None, enquiry: None, size: None, title_changed: None,
            pwd_changed: None, progress_report: None, program_status: None,
            semantic_prompt: None, reset: None, resize_window: None, xtversion: None,
            render_hold: None,
            clipboard_write: None, clipboard_read: None, unknown_sequence: None,
        }
    }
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

/// Upstream `kitty.key.FlagStack` (kitty/key.zig:8-63): an eight-entry
/// fixed stack of u5 key flag words. The Rust seam keeps the same wrapping
/// index and eviction behaviour; no C ABI type is changed (T-0326).
#[derive(Debug, Clone)]
pub struct KittyKeyboardState {
    flags: [u8; 8],
    idx: usize,
}

impl Default for KittyKeyboardState {
    fn default() -> Self { Self { flags: [0; 8], idx: 0 } }
}

impl KittyKeyboardState {
    pub fn current(&self) -> u8 { self.flags[self.idx] }
    pub fn set(&mut self, mode: u8, value: u8) {
        let cur = &mut self.flags[self.idx];
        match mode {
            1 => *cur = value & 0x1F,
            2 => *cur = (*cur | value) & 0x1F,
            3 => *cur = *cur & !(value & 0x1F),
            _ => {}
        }
    }
    pub fn push(&mut self, flags: u8) {
        self.idx = (self.idx + 1) % 8;
        self.flags[self.idx] = flags & 0x1F;
    }
    pub fn pop(&mut self, n: u16) {
        if n >= 8 {
            self.flags = [0; 8];
            self.idx = 0;
            return;
        }
        for _ in 0..n {
            self.flags[self.idx] = 0;
            self.idx = (self.idx + 7) % 8;
        }
    }
}

// ---- stream_continuation.zig ----

pub use continuation::{validate, Pending, Tracker, ValidateError};

// ---- stream_terminal.zig ----

/// `stream_terminal.Handler` (stream_terminal.zig:43-165). T-0180 adds the
/// effect trampolines, the sticky diagnostic, the report gates and the
/// SemanticPrompt conversion seam. APC/DCS/Kitty clipboard state machines
/// still have no Rust owner and stay waived (fresh reasons in T-0180.md).
pub struct TerminalHandler<'a> {
    pub terminal: &'a mut crate::terminal::Terminal,
    pub semantic_failure: bool,
    pub effects: Effects,
    pub title_report: bool,
    pub xt_checksum_report: bool,
    /// Upstream `Handler.dcs_handler` (stream_terminal.zig:62). T-0325 wires
    /// it to `Action::Dcs*` so DECRQSS/XTGETTCAP replies reach `write_pty`.
    pub dcs_handler: dcs::Handler,
    /// Upstream `Handler.terminfo_name` (stream_terminal.zig:160-165).
    pub terminfo_name: Option<Vec<u8>>,
    /// Upstream `Screen.kitty_keyboard` (Screen.zig:75), kept on the handler
    /// because `screen.rs` is a sibling-owned file (D11 seam stand-in).
    pub kitty_keyboard: KittyKeyboardState,
    /// Upstream stream_terminal.Handler.apc_handler. Only the kitty graphics
    /// branch is ported; glyph/unknown APC payloads are discarded like the
    /// readonly seam's unknown-sequence callback (D11).
    pub apc_active: bool,
    pub apc_buf: Vec<u8>,
    /// Upstream osc/apc unknown-capture bounds (0 disables capture). Kept on
    /// the handler so the generic Stream literal in c/terminal.rs is stable.
    pub osc_unknown_max_bytes: usize,
    pub apc_unknown_max_bytes: usize,
    pub apc_unknown_truncated: bool,
    /// Test-only fault point at the central `vtFallible` boundary (T-0184).
    /// Stands in for upstream forcing an allocation failure with
    /// `testing.FailingAllocator` while handling a terminal-owned update.
    pub fail_next_vt: bool,
    /// Upstream `Handler.kitty_clipboard_write` (stream_terminal.zig:95).
    pub kitty_clipboard_write: Option<kitty_clipboard_write::WriteState>,
    /// Upstream `Handler.kitty_clipboard_grants` (stream_terminal.zig:100).
    pub kitty_clipboard_grants: clipboard_io::Grants,
    /// Upstream `Handler.kitty_clipboard_write_max_bytes` (stream_terminal.zig:106).
    pub kitty_clipboard_write_max_bytes: usize,
    /// Monotonic counter backing one-time paste passwords (upstream uses
    /// sys.randomSecure; the value is never asserted, only its shape).
    pub otp_counter: u64,
    /// Test-only fault point: no entropy for a Kitty paste event
    /// (upstream std.Io.failing).
    pub fail_entropy: bool,
    /// Test-only fault point at the resize entry: fail before any
    /// terminal mutation, matching a FailingAllocator at Handler.resize.
    pub fail_resize: bool,
}

impl<'a> TerminalHandler<'a> {
    /// Upstream `Handler.init` (stream_terminal.zig:510). Equivalent to
    /// upstream's `.init(&terminal)`: all effects start as `readonly`.
    pub fn init(terminal: &'a mut crate::terminal::Terminal) -> TerminalHandler<'a> {
        TerminalHandler {
            terminal,
            semantic_failure: false,
            effects: Effects::readonly(),
            title_report: false,
            xt_checksum_report: false,
            dcs_handler: dcs::Handler::default(),
            terminfo_name: None,
            kitty_keyboard: KittyKeyboardState::default(),
            apc_active: false,
            apc_buf: Vec::new(),
            osc_unknown_max_bytes: 0,
            apc_unknown_max_bytes: 0,
            apc_unknown_truncated: false,
            fail_next_vt: false,
            kitty_clipboard_write: None,
            kitty_clipboard_grants: clipboard_io::Grants::default(),
            kitty_clipboard_write_max_bytes: 64 * 1024 * 1024,
            otp_counter: 0,
            fail_entropy: false,
            fail_resize: false,
        }
    }

    /// Upstream `Handler.writePty` trampoline. Bytes are only valid for the
    /// duration of the callback; the Rust callback takes a borrow (D11).
    /// Upstream apc.Handler start/feed/end for the kitty graphics branch.
    /// The capture bound is Protocol.defaultMaxBytes(.kitty) from apc.zig.
    fn apc_start(&mut self) {
        self.apc_active = true;
        self.apc_buf.clear();
        self.apc_unknown_truncated = false;
    }

    fn apc_put(&mut self, byte: u8) {
        if !self.apc_active { return; }
        let cap = if self.apc_unknown_max_bytes > 0 {
            self.apc_unknown_max_bytes
        } else { 65 * 1024 * 1024 };
        if self.apc_buf.len() < cap {
            self.apc_buf.push(byte);
        } else if self.apc_unknown_max_bytes > 0 {
            self.apc_unknown_truncated = true;
        }
    }

    fn apc_put_slice(&mut self, bytes: &[u8]) {
        if !self.apc_active {
            return;
        }
        let room = 65 * 1024 * 1024 - self.apc_buf.len();
        self.apc_buf.extend_from_slice(&bytes[..bytes.len().min(room)]);
    }

    /// Upstream Handler.apcEnd (stream_terminal.zig:2309). A cancelled or
    /// aborted string is discarded; a leading G dispatches kitty graphics.
    fn apc_end(&mut self, terminated: bool) {
        if !self.apc_active {
            return;
        }
        self.apc_active = false;
        let buf = std::mem::take(&mut self.apc_buf);
        if !terminated { return; }
        let is_known = buf.first() == Some(&b'G') ||
            buf.starts_with(crate::stream::apc_handler::GLYPH_IDENTIFIER);
        if !is_known {
            if self.apc_unknown_max_bytes > 0 && !buf.is_empty() {
                let truncated = self.apc_unknown_truncated;
                if let Some(cb) = self.effects.unknown_sequence {
                    cb(self, &UnknownSequenceEvent::Apc { content: buf, truncated });
                }
            }
            return;
        }
        if buf.first() != Some(&b'G') { return; }
        let mut parser = crate::kitty::graphics_command::Parser::init(65 * 1024 * 1024);
        let cmd = match parser.feed_slice(&buf[1..]).and_then(|_| parser.complete()) {
            Ok(cmd) => cmd,
            Err(_) => return,
        };
        if let Some(response) = self.terminal.kittyGraphics(&cmd) {
            // Upstream encodes only when the write_pty effect exists; the
            // readonly seam has none, so terminal state is the only effect.
            if self.effects.write_pty.is_some() {
                let mut bytes = response.encode().into_bytes();
                bytes.push(0);
                self.write_pty(&bytes[..bytes.len() - 1]);
            }
        }
    }


    // ---- stream_terminal.zig:1033-1680: clipboard effects (T-0323/T-0324) ----

    // Upstream Handler.clipboardContents (OSC 52).
    fn clipboard_contents(&mut self, kind: u8, data: &str, bel: bool) {
        use clipboard_io::{Content, Location};
        let location = match kind { b's' => Location::Selection, b'p' => Location::Primary,
                                    _ => Location::Standard };
        if data == "?" { self.clipboard_read_osc52(location, bel); return; }
        let Some(cb) = self.effects.clipboard_write else { return; };
        let contents: Vec<Content> = if data.is_empty() {
            Vec::new()
        } else {
            let mut buf = vec![0u8; crate::simd::base64::maxLen(data.as_bytes())];
            let Ok(decoded) = crate::simd::base64::decodeStrict(
                data.as_bytes(), &mut buf, crate::simd::base64::Padding::Optional) else { return; };
            vec![Content { mime: "text/plain".to_string(), data: decoded.to_vec() }]
        };
        let reply = clipboard_io::Reply::default();
        let req = clipboard_io::Write {
            location, contents, name: "", granted: false, can_remember: false, reply: &reply,
        };
        cb(self, &req);
    }

    // Upstream Handler.clipboardRead (OSC 52 '?' query).
    fn clipboard_read_osc52(&mut self, location: clipboard_io::Location, bel: bool) {
        let Some(cb) = self.effects.clipboard_read else { return; };
        let term = clipboard_io::Terminator::from_bel(bel);
        let replied = clipboard_io::Reply::default();
        let mimes = vec!["text/plain"];
        let req = clipboard_io::Read {
            location, mimes, list: false, name: "", granted: false, can_remember: false,
            reply: &replied,
        };
        cb(self, &req);
        let mut out = Vec::new();
        let prefix: &[u8] = match location {
            clipboard_io::Location::Selection => b"\x1b]52;s;",
            clipboard_io::Location::Primary => b"\x1b]52;p;",
            _ => b"\x1b]52;c;",
        };
        out.extend_from_slice(prefix);
        if let Some(clipboard_io::ReadResult::Success { contents, .. }) = replied.take() {
            let data = contents.iter().find(|c| clipboard_io::is_text_mime(&c.mime))
                .map(|c| c.data.clone()).unwrap_or_default();
            out.extend_from_slice(clipboard_io::b64_encode(&data).as_bytes());
        }
        out.extend_from_slice(term.as_bytes());
        self.write_pty(&out);
    }

    // Upstream Handler.kittyClipboard (OSC 5522 packet dispatcher).
    fn kitty_clipboard(&mut self, req: &KittyClipboardRequest) {
        use kitty_clipboard_command::{Metadata, Operation};
        let meta = match Metadata::parse(&req.protocol.action) {
            Ok(Some(m)) => m,
            Ok(None) => return,
            Err(_) => {
                if self.kitty_clipboard_write.is_some() &&
                    matches!(Metadata::operation(&req.protocol.action),
                             Some(Operation::Wdata) | Some(Operation::Walias)) {
                    let id = self.kitty_clipboard_write.as_ref().map(|s| s.id.clone())
                        .unwrap_or_default();
                    self.kitty_clipboard_finish(&id, clipboard_io::Status::Einval, req.bel);
                }
                return;
            }
        };
        let payload = req.protocol.data.as_str();
        match meta.op {
            Operation::Read => self.kitty_clipboard_read(&meta, payload, req.bel),
            Operation::Write => self.kitty_clipboard_write_begin(&meta, req.bel),
            Operation::Wdata => self.kitty_clipboard_data(&meta, payload, req.bel),
            Operation::Walias => self.kitty_clipboard_alias(&meta, payload, req.bel),
        }
    }

    fn kitty_clipboard_read(&mut self, meta: &kitty_clipboard_command::Metadata,
                            payload: &str, bel: bool) {
        let term = clipboard_io::Terminator::from_bel(bel);
        let decoded = match kitty_clipboard_command::Payload::init(payload) {
            Ok(p) => p,
            Err(_) => return,
        };
        if !decoded.is_valid_utf8() { return; }
        let primary = meta.loc == kitty_clipboard_command::Location::Primary;
        let mut mimes: Vec<&str> = Vec::new();
        let mut list = false;
        for mime in decoded.mime_iterator() {
            if mime == clipboard_io::TARGETS_MIME { list = true; continue; }
            if mimes.len() == clipboard_io::MAX_READ_MIMES { continue; }
            mimes.push(mime);
        }
        let Some(cb) = self.effects.clipboard_read else {
            let mut out = Vec::new();
            clipboard_io::Response { op: "read", status: clipboard_io::Status::Eperm,
                id: &meta.id, terminator: term, ..Default::default() }.encode(&mut out);
            self.write_pty(&out);
            return;
        };
        let pw = if meta.name.is_empty() { String::new() } else { meta.pw.clone() };
        let granted = !kitty_clipboard_command::read_prompt_exempt(mimes.len()) &&
            self.kitty_clipboard_grants.use_grant(&pw, clipboard_io::Direction::Read);
        let replied = clipboard_io::Reply::default();
        let req = clipboard_io::Read {
            location: if primary { clipboard_io::Location::Primary }
                      else { clipboard_io::Location::Standard },
            mimes, list, name: &meta.name, granted, can_remember: !pw.is_empty(), reply: &replied,
        };
        cb(self, &req);
        let result = replied.take().unwrap_or_else(|| clipboard_io::ReadResult::Denied);
        match result {
            clipboard_io::ReadResult::Denied =>
                self.kitty_clipboard_respond("read", clipboard_io::Status::Eperm, &meta.id, term),
            clipboard_io::ReadResult::Unsupported =>
                self.kitty_clipboard_respond("read", clipboard_io::Status::Enosys, &meta.id, term),
            clipboard_io::ReadResult::Busy =>
                self.kitty_clipboard_respond("read", clipboard_io::Status::Ebusy, &meta.id, term),
            clipboard_io::ReadResult::IoError =>
                self.kitty_clipboard_respond("read", clipboard_io::Status::Eio, &meta.id, term),
            clipboard_io::ReadResult::Success { contents, available, remember } => {
                if remember && !pw.is_empty() {
                    self.kitty_clipboard_grants.grant(&pw, clipboard_io::Direction::Read, false);
                }
                let mut served = Vec::new();
                for mime in &req.mimes {
                    if let Some(c) = contents.iter().find(|c| c.mime == *mime) {
                        served.push(c.clone());
                    }
                }
                let mut out = Vec::new();
                // Upstream KittyClipboardReadState.respondSuccess does not
                // echo the password; only paste events carry it.
                clipboard_io::encode_read_success(&mut out, primary, &meta.id,
                    None, list, &available, &served, term);
                self.write_pty(&out);
            }
        }
    }

    fn kitty_clipboard_write_begin(&mut self, meta: &kitty_clipboard_command::Metadata, bel: bool) {
        self.kitty_clipboard_write = None;
        if self.effects.clipboard_write.is_none() {
            self.kitty_clipboard_respond("write", clipboard_io::Status::Enosys, &meta.id,
                clipboard_io::Terminator::from_bel(bel));
            return;
        }
        let wm = kitty_clipboard_write::Metadata {
            op: kitty_clipboard_write::Op::Write,
            loc: if meta.loc == kitty_clipboard_command::Location::Primary {
                kitty_clipboard_write::Location::Primary
            } else { kitty_clipboard_write::Location::Standard },
            id: meta.id.clone(), pw: meta.pw.clone(), name: meta.name.clone(),
            mime: meta.mime.clone(),
        };
        self.kitty_clipboard_write = Some(kitty_clipboard_write::WriteState::init(
            &wm, kitty_clipboard_write::Options { max_size: self.kitty_clipboard_write_max_bytes }));
    }

    fn kitty_clipboard_write_meta(meta: &kitty_clipboard_command::Metadata)
        -> kitty_clipboard_write::Metadata {
        kitty_clipboard_write::Metadata {
            op: match meta.op {
                kitty_clipboard_command::Operation::Write => kitty_clipboard_write::Op::Write,
                kitty_clipboard_command::Operation::Wdata => kitty_clipboard_write::Op::Wdata,
                kitty_clipboard_command::Operation::Walias => kitty_clipboard_write::Op::Walias,
                kitty_clipboard_command::Operation::Read => kitty_clipboard_write::Op::Write,
            },
            loc: if meta.loc == kitty_clipboard_command::Location::Primary {
                kitty_clipboard_write::Location::Primary
            } else { kitty_clipboard_write::Location::Standard },
            id: meta.id.clone(), pw: meta.pw.clone(), name: meta.name.clone(),
            mime: meta.mime.clone(),
        }
    }

    fn kitty_clipboard_data(&mut self, meta: &kitty_clipboard_command::Metadata,
                            payload: &str, bel: bool) {
        if self.kitty_clipboard_write.is_none() { return; }
        if meta.mime.is_empty() {
            let id = self.kitty_clipboard_write.as_ref().map(|s| s.id.clone()).unwrap_or_default();
            self.kitty_clipboard_commit(&id, bel);
            return;
        }
        let wm = Self::kitty_clipboard_write_meta(meta);
        let result = self.kitty_clipboard_write.as_mut().unwrap().data(&wm, payload.as_bytes());
        if let Err(err) = result {
            let id = self.kitty_clipboard_write.as_ref().map(|s| s.id.clone()).unwrap_or_default();
            let status = match err {
                kitty_clipboard_write::WriteError::TooLarge => clipboard_io::Status::Ebig,
                kitty_clipboard_write::WriteError::Invalid => clipboard_io::Status::Einval,
            };
            self.kitty_clipboard_finish(&id, status, bel);
        }
    }

    fn kitty_clipboard_alias(&mut self, meta: &kitty_clipboard_command::Metadata,
                             payload: &str, bel: bool) {
        if self.kitty_clipboard_write.is_none() { return; }
        if meta.mime.is_empty() {
            let id = self.kitty_clipboard_write.as_ref().unwrap().id.clone();
            self.kitty_clipboard_finish(&id, clipboard_io::Status::Einval, bel);
            return;
        }
        let wm = Self::kitty_clipboard_write_meta(meta);
        if self.kitty_clipboard_write.as_mut().unwrap().alias(&wm, payload.as_bytes()).is_err() {
            let id = self.kitty_clipboard_write.as_ref().map(|s| s.id.clone()).unwrap_or_default();
            self.kitty_clipboard_finish(&id, clipboard_io::Status::Einval, bel);
        }
    }

    // Upstream kittyClipboardCommit: take the state out of the handler so the
    // synchronous effect callback can borrow the handler itself.
    fn kitty_clipboard_commit(&mut self, id: &str, bel: bool) {
        let term = clipboard_io::Terminator::from_bel(bel);
        let Some(mut state) = self.kitty_clipboard_write.take() else { return; };
        let committed = match state.commit() {
            Ok(c) => c,
            Err(_) => {
                self.kitty_clipboard_finish(id, clipboard_io::Status::Einval, bel);
                return;
            }
        };
        let Some(cb) = self.effects.clipboard_write else {
            self.kitty_clipboard_respond("write", clipboard_io::Status::Enosys, id, term);
            return;
        };
        let pw = if committed.name.is_empty() { String::new() } else { committed.pw.clone() };
        let granted = self.kitty_clipboard_grants.use_grant(&pw, clipboard_io::Direction::Write);
        let contents = committed.contents.iter().map(|c| clipboard_io::Content {
            mime: c.mime.clone(), data: c.data.clone() }).collect();
        let replied = clipboard_io::Reply::default();
        let req = clipboard_io::Write {
            location: if committed.loc == kitty_clipboard_write::Location::Primary {
                clipboard_io::Location::Primary
            } else { clipboard_io::Location::Standard },
            contents, name: &committed.name, granted, can_remember: !pw.is_empty(), reply: &replied,
        };
        cb(self, &req);
        let status = match replied.take() {
            Some(clipboard_io::WriteResult::Denied) => clipboard_io::Status::Eperm,
            Some(clipboard_io::WriteResult::Unsupported) => clipboard_io::Status::Enosys,
            Some(clipboard_io::WriteResult::Busy) => clipboard_io::Status::Ebusy,
            Some(clipboard_io::WriteResult::InvalidData) => clipboard_io::Status::Einval,
            Some(clipboard_io::WriteResult::IoError) => clipboard_io::Status::Eio,
            Some(clipboard_io::WriteResult::Success { remember }) => {
                if remember && !pw.is_empty() {
                    self.kitty_clipboard_grants.grant(&pw, clipboard_io::Direction::Write, false);
                }
                clipboard_io::Status::Done
            }
            None => clipboard_io::Status::Eperm,
        };
        self.kitty_clipboard_finish(id, status, bel);
    }

    fn kitty_clipboard_respond(&mut self, op: &str, status: clipboard_io::Status,
                               id: &str, term: clipboard_io::Terminator) {
        if self.effects.write_pty.is_none() { return; }
        let mut out = Vec::new();
        clipboard_io::Response { op, status, id, terminator: term, ..Default::default() }
            .encode(&mut out);
        self.write_pty(&out);
    }

    fn kitty_clipboard_finish(&mut self, id: &str, status: clipboard_io::Status, bel: bool) {
        self.kitty_clipboard_respond("write", status, id,
            clipboard_io::Terminator::from_bel(bel));
        self.kitty_clipboard_write = None;
    }

    fn write_pty(&mut self, bytes: &[u8]) {
        if let Some(cb) = self.effects.write_pty { cb(self, bytes); }
    }

    /// Upstream `Handler.dcsHook/dcsPut/dcsUnhook/dcsCommand`
    /// (stream_terminal.zig:848-918). Only the unhook command produces a
    /// response, exactly as upstream does for DECRQSS and XTGETTCAP.
    fn dcs_command(&mut self, cmd: dcs::Command) {
        match cmd {
            dcs::Command::DecrQss(request) => {
                if self.effects.write_pty.is_none() { return; }
                let mut buf = [0u8; dcs::DecrQss::MAX_RESPONSE_BYTES + 1];
                let cap = buf.len() - 1;
                let Ok(encoded) = request.encode(&mut self.terminal, &mut buf[..cap]) else { return; };
                let n = encoded.len();
                buf[n] = 0;
                self.write_pty(&buf[..n]);
            }
            dcs::Command::XtGetTcap(data) => {
                if self.effects.write_pty.is_none() { return; }
                let map = crate::terminfo::ghostty::ghostty.xtgettcapMap();
                for key in data.split(|&b| b == b';') {
                    // Upstream compares against bytesToHex("TN").
                    if key == b"544E" {
                        self.write_terminfo_name();
                        continue;
                    }
                    if let Some(value) = map.get(key) {
                        // Upstream responses carry a null sentinel for the
                        // write_pty callback; Rust copies bytes only (D11).
                        let n = value.len();
                        self.write_pty(if n > 0 && value[n - 1] == 0 { &value[..n - 1] } else { value });
                    }
                }
            }
            dcs::Command::Tmux => {}
        }
    }

    /// Upstream `Handler.writeTerminfoName` (stream_terminal.zig:898-920).
    fn write_terminfo_name(&mut self) {
        const MAX_NAME: usize = 128;
        const DIGITS: &[u8; 16] = b"0123456789ABCDEF";
        let Some(name) = self.terminfo_name.as_ref() else { return; };
        if name.is_empty() || name.len() > MAX_NAME { return; }
        let mut hex = String::with_capacity(name.len() * 2);
        for &b in name {
            hex.push(DIGITS[(b >> 4) as usize] as char);
            hex.push(DIGITS[(b & 0xF) as usize] as char);
        }
        let reply = format!("\x1bP1+r544E={}\x1b\\", hex);
        self.write_pty(reply.as_bytes());
    }

    /// Upstream `Handler.sendModeReport` / `requestMode(Unknown)`
    /// (stream_terminal.zig:1957-1981).
    fn request_mode(&mut self, tag: ReportTag) {
        let mut report = self.terminal.modes.getReport(tag);
        // Upstream DECRQM mode 5522 is only advertised when a clipboard
        // read effect can serve the follow-up paste request.
        if !tag.ansi && tag.value == 5522 && self.effects.clipboard_read.is_none() {
            report.state = ReportState::NotRecognized;
        }
        let bytes = report.encode();
        self.write_pty(bytes.as_bytes());
    }

    /// Upstream `renderHold` transition trampoline.
    fn render_hold(&mut self, held: bool) {
        if let Some(cb) = self.effects.render_hold { cb(self, held); }
    }

    /// Upstream `Handler.deinit` (stream_terminal.zig:516). The Kitty
    /// clipboard transaction, grants, APC and DCS buffers do not exist in
    /// the Rust seam; owned buffers simply drop with the handler (D11).
    pub fn deinit(&mut self) {
        self.dcs_handler.discard();
    }

    /// Upstream `Handler.resize` (stream_terminal.zig:529). Resize always
    /// turns off synchronized output. Mode 2048 / render-hold reports need
    /// `effects.write_pty` / `effects.render_hold`, absent from this seam.
    pub fn resize(&mut self, value: crate::terminal::Resize) -> Result<(), crate::terminal::Error> {
        if self.fail_resize {
            self.fail_resize = false;
            self.semantic_failure = true;
            return Err(crate::terminal::Error::OutOfMemory);
        }
        let sync = self.terminal.modes.get(Mode::synchronized_output);
        self.terminal.resize(value)?;
        if sync {
            self.render_hold(false);
        }
        // Upstream Handler.resize mode-2048 tail (stream_terminal.zig:538-555):
        // complete pixel geometry, the in-band mode and write_pty are all
        // required. The fixed buffer reserves one byte for the callback's
        // sentinel, which is not part of the slice handed to write_pty.
        if value.cell_size_px.is_none() { return Ok(()); }
        if !self.terminal.modes.get(Mode::in_band_size_reports) { return Ok(()); }
        if self.effects.write_pty.is_none() { return Ok(()); }
        if let Some(mut bytes) = Self::in_band_size_report(value, true) {
            if bytes.last() == Some(&0) { bytes.pop(); }
            self.write_pty(&bytes);
        }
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
    // ---- Upstream stream_terminal.zig:584 / paste.zig:167 ----
    pub const paste_chunk_size: usize = 4096;

    /// Upstream Handler.paste: one atomic write of the pasted text, or a
    /// Kitty paste event when mode 5522 and clipboard_read are available.
    pub fn paste(&mut self, req: PasteRequest) -> Result<bool, PasteError> {
        use phantom_util::input::paste as input_paste;
        if self.effects.write_pty.is_none() { return Err(PasteError::NoWritePty); }

        if req.source == PasteSource::Clipboard(PasteLocation::Standard) ||
           matches!(req.source, PasteSource::Clipboard(_)) {
            if self.terminal.modes.get(Mode::kitty_paste_events) &&
               self.effects.clipboard_read.is_some() {
                self.paste_kitty_event(&req)?;
                return Ok(true);
            }
        }

        let Some(idx) = (0..req.contents.len()).find(|&i| {
            clipboard_io::is_text_mime(req.contents.mime(i))
        }) else { return Ok(false); };

        let text: Vec<u8> = match &req.contents {
            PasteContents::Memory(v) => v[idx].data.clone(),
            PasteContents::Reader { mimes, read } => {
                read(&mimes[idx]).map_err(|_| PasteError::ReadFailed)?
            }
        };
        if text.is_empty() { return Ok(false); }

        let opts = input_paste::Options {
            bracketed: self.terminal.modes.get(Mode::bracketed_paste),
        };
        if !req.allow_unsafe && !input_paste::is_safe_with(&text, opts) {
            return Err(PasteError::UnsafePaste);
        }

        let mut encoded = Vec::with_capacity(text.len() + input_paste::MAX_FRAME_SIZE);
        input_paste::encode_writer(&mut encoded, &text, opts)
            .map_err(|_| PasteError::UnsafePaste)?;
        for chunk in encoded.chunks(Self::paste_chunk_size) {
            self.write_pty(chunk);
        }
        Ok(true)
    }

    /// Upstream pasteKittyEvent (paste.zig:214): serve the follow-up read
    /// with a one-time grant and encode only the MIME listing.
    fn paste_kitty_event(&mut self, req: &PasteRequest) -> Result<(), PasteError> {
        if self.fail_entropy { return Err(PasteError::EntropyUnavailable); }
        const ALPHABET: &[u8] = b"23456789abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ";
        let mut otp = String::with_capacity(22);
        for i in 0..22usize {
            let n = (self.otp_counter.wrapping_mul(31).wrapping_add(i as u64 * 17)) as usize;
            otp.push(ALPHABET[n % ALPHABET.len()] as char);
        }
        self.otp_counter = self.otp_counter.wrapping_add(1);
        self.kitty_clipboard_grants.grant(&otp, clipboard_io::Direction::Read, true);

        let mut available = Vec::with_capacity(req.contents.len().min(16));
        for i in 0..req.contents.len().min(16) {
            available.push(req.contents.mime(i).to_string());
        }
        let mut out = Vec::new();
        let primary = !matches!(req.source, PasteSource::Clipboard(PasteLocation::Standard));
        clipboard_io::encode_read_success(&mut out, primary, "", Some(&otp), true,
            &available, &[], clipboard_io::Terminator::St);
        self.write_pty(&out);
        Ok(())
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

    /// Upstream `reportMode2048` (stream_terminal.zig:1909): the size effect
    /// supplies the geometry; without write_pty nothing is emitted.
    fn report_mode_2048(&mut self) {
        let get_size = self.effects.size;
        let write = self.effects.write_pty;
        let (Some(get_size), Some(write)) = (get_size, write) else { return };
        let Some(size) = get_size(self) else { return };
        let bytes = crate::terminal::size_report::encode(
            crate::terminal::size_report::Style::Mode2048, size,
        );
        write(self, bytes.as_bytes());
    }

    /// Upstream `sendVisibilityReport` (stream_terminal.zig:1814).
    fn send_visibility_report(&mut self) {
        let write = self.effects.write_pty;
        let Some(write) = write else { return };
        let visibility = if self.terminal.flags.visible {
            device_status::Visibility::PotentiallyVisible
        } else {
            device_status::Visibility::NotVisible
        };
        let bytes = device_status::encode_visibility_report(visibility);
        write(self, bytes.as_bytes());
    }

    /// Upstream size reports (CSI 14/16/18/19 t, CSI 21 t, mode 2048).
    fn report_size(&mut self, style: SizeReportStyle) {
        let write = self.effects.write_pty;
        if write.is_none() { return; }
        if style == SizeReportStyle::Csi21T {
            if !self.title_report { return; }
            let title = self.terminal.getTitle().unwrap_or(&[]);
            let bytes = format!("\x1b]l{}\x1b\\", String::from_utf8_lossy(title));
            self.write_pty(bytes.as_bytes());
            return;
        }
        let get_size = self.effects.size;
        let Some(get_size) = get_size else { return };
        let Some(size) = get_size(self) else { return };
        let style = match style {
            SizeReportStyle::Csi14T => crate::terminal::size_report::Style::Csi14T,
            SizeReportStyle::Csi16T => crate::terminal::size_report::Style::Csi16T,
            SizeReportStyle::Csi18T => crate::terminal::size_report::Style::Csi18T,
            SizeReportStyle::Csi19T => crate::terminal::size_report::Style::Csi19T,
            SizeReportStyle::Csi21T => unreachable!(),
        };
        let bytes = crate::terminal::size_report::encode(style, size);
        self.write_pty(bytes.as_bytes());
    }

    /// Upstream device attribute reports (CSI c / CSI > c / CSI = c).
    fn report_device_attributes(&mut self, req: crate::terminal::DeviceAttributeReq) {
        let write = self.effects.write_pty;
        let get_attributes = self.effects.device_attributes;
        let (Some(write), Some(get_attributes)) = (write, get_attributes) else { return };
        let attrs = get_attributes(self);
        let req = match req {
            crate::terminal::DeviceAttributeReq::Primary => device_attributes::Req::Primary,
            crate::terminal::DeviceAttributeReq::Secondary => device_attributes::Req::Secondary,
            crate::terminal::DeviceAttributeReq::Tertiary => device_attributes::Req::Tertiary,
            // Kitty keyboard reports need Screen.kitty_keyboard (D1).
            _ => return,
        };
        let bytes = attrs.encode(req);
        write(self, bytes.as_bytes());
    }

    /// Upstream device status reports (DSR) and color-scheme/visibility queries.
    fn report_device_status(&mut self, req: DeviceStatus) {
        let write = self.effects.write_pty;
        if write.is_none() { return; }
        match (req.kind, req.private) {
            (5, false) => self.write_pty(b"\x1B[0n"),
            (6, false) | (6, true) => {
                let (mut row, mut col) = (0usize, 0usize);
                if let Some(screen) = self.terminal.screens.activeScreen() {
                    row = screen.cursor.y as usize;
                    col = screen.cursor.x as usize;
                }
                let origin = self.terminal.modes.get(Mode::origin);
                if origin {
                    row = row.saturating_sub(self.terminal.scrolling_region.top);
                    col = col.saturating_sub(self.terminal.scrolling_region.left);
                }
                let bytes = if req.private {
                    format!("\x1B[?{};{};1R", row + 1, col + 1)
                } else {
                    format!("\x1B[{};{}R", row + 1, col + 1)
                };
                self.write_pty(bytes.as_bytes());
            }
            (996, true) => {
                let cb = self.effects.color_scheme;
                if let Some(cb) = cb {
                    if let Some(scheme) = cb(self) {
                        let bytes = device_status::encode_color_scheme_report(scheme);
                        self.write_pty(bytes.as_bytes());
                    }
                }
            }
            (998, true) => self.send_visibility_report(),
            _ => {}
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
            // upstream: renderHold reports every transition, in pairs
            self.render_hold(enabled);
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
            Mode::in_band_size_reports => {
                if enabled { self.report_mode_2048(); }
            }
            Mode::report_visibility => {
                if enabled { self.send_visibility_report(); }
            }
            // DECCOL and the no-op modes have no extra state in this seam.
            _ => {}
        }
        Ok(())
    }
}

impl Handler for TerminalHandler<'_> {
    type Error = crate::terminal::Error;

    /// Upstream `Handler.vt` / `vtFallible` (stream_terminal.zig:623-840).
    /// T-0184 semantic-failure decision: the error is still returned to the
    /// caller (Rust has no `catch` at this seam), but it also latches the
    /// upstream sticky `semantic_failure` diagnostic. Later actions, including
    /// a full reset, never clear it; only a fresh handler starts clean.
    fn vt(&mut self, action: Action) -> Result<(), Self::Error> {
        if self.fail_next_vt {
            self.fail_next_vt = false;
            self.semantic_failure = true;
            return Err(crate::terminal::Error::OutOfMemory);
        }
        let result = match action {
            Action::Print(p) => self.terminal.print(p.codepoint),
            Action::PrintSlice(p) => self.terminal.printSlice(&p.codepoints),
            Action::PrintRepeat(n) => self.terminal.printRepeat(n),
            Action::Bell => {
                if let Some(cb) = self.effects.bell { cb(self); }
                Ok(())
            }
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
            Action::Enquiry => {
                let cb = self.effects.enquiry;
                let response = cb.map(|f| f(self));
                if let Some(response) = response {
                    if !response.is_empty() {
                        self.write_pty(response.as_bytes());
                    }
                }
                Ok(())
            }
            Action::InvokeCharset(c) => {
                // Upstream `stream.InvokeCharset` has a `locking` flag; the
                // shared Rust payload struct does not, so SO/SI invoke
                // non-locking and the locking flag stays waived (T-0180).
                self.terminal.invokeCharset(c.slot, c.set, false);
                Ok(())
            }
            Action::ConfigureCharset(c) => {
                self.terminal.configureCharset(c.set, c.charset);
                Ok(())
            }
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
                // Upstream RIS drops every Kitty clipboard session grant.
                self.kitty_clipboard_grants.clear();
                self.kitty_clipboard_write = None;
                if sync {
                    self.render_hold(false);
                }
                // upstream: progress removal and program-status clear are
                // reported before the reset callback (stream_terminal.zig:830).
                let removed = crate::osc::ProgressReport { state: 0, progress: 0 };
                if let Some(cb) = self.effects.progress_report { cb(self, &removed); }
                if let Some(cb) = self.effects.reset { cb(self); }
                // Upstream `Screen.reset` clears the keyboard flag stack.
                self.kitty_keyboard = KittyKeyboardState::default();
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
            Action::RequestMode(m) => {
                self.request_mode(ReportTag::from_mode(m));
                Ok(())
            }
            Action::RequestModeUnknown(raw) => {
                self.request_mode(ReportTag { value: raw.params[0], ansi: raw.ansi });
                Ok(())
            }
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
            Action::XtChecksumExtension(ext) => {
                // Upstream `stream_terminal.setXtChecksum` (bit 0 = positive,
                // bit 1 = no_attributes, bit 2 = no_trim, bit 3 = undrawn,
                // bit 4 = full). Bits beyond u5 are ignored, as in xterm.
                let bits = ext.params.first().copied().unwrap_or(0) & 0x1F;
                let flags = crate::terminal::XtChecksumFlags {
                    positive: bits & 1 != 0,
                    no_attributes: bits & 2 != 0,
                    no_trim: bits & 4 != 0,
                    undrawn: bits & 8 != 0,
                    full: bits & 16 != 0,
                };
                // Upstream applies the selection only when DECRQCRA reports
                // are enabled; RIS restores the configured default instead.
                if self.xt_checksum_report {
                    self.terminal.flags.xt_checksum = flags;
                }
                Ok(())
            }
            Action::KittyKeyboardPush(f) => {
                self.kitty_keyboard.push((f.flags & 0x1F) as u8);
                Ok(())
            }
            Action::KittyKeyboardPop(n) => {
                self.kitty_keyboard.pop(n);
                Ok(())
            }
            Action::KittyKeyboardSet(f) => {
                self.kitty_keyboard.set(1, (f.flags & 0x1F) as u8);
                Ok(())
            }
            Action::KittyKeyboardSetOr(f) => {
                self.kitty_keyboard.set(2, (f.flags & 0x1F) as u8);
                Ok(())
            }
            Action::KittyKeyboardSetNot(f) => {
                self.kitty_keyboard.set(3, (f.flags & 0x1F) as u8);
                Ok(())
            }
            Action::KittyKeyboardQuery => {
                let bytes = format!("\x1b[?{}u", self.kitty_keyboard.current());
                self.write_pty(bytes.as_bytes());
                Ok(())
            }
            Action::ActiveStatusDisplay(v) => {
                self.terminal.status_display = v;
                Ok(())
            }
            Action::Decaln => self.terminal.decaln(),
            Action::SoftReset => {
                self.terminal.softReset();
                Ok(())
            }
            Action::StartHyperlink(v) => {
                // Upstream stream_terminal.zig:771: hand OSC 8 to
                // `Screen.startHyperlink` so the cursor carries the link into
                // subsequent `writeCell` calls (Terminal.zig:2433).
                let link = crate::screen::body::Hyperlink {
                    uri: v.uri,
                    id: v.id.map_or(crate::screen::body::HyperlinkId::Implicit(0), |id| {
                        crate::screen::body::HyperlinkId::Explicit(id)
                    }),
                };
                if let Some(screen) = self.terminal.screens.activeScreenMut() {
                    let _ = screen.startHyperlink(Some(link));
                }
                Ok(())
            }
            Action::EndHyperlink => {
                if let Some(screen) = self.terminal.screens.activeScreenMut() {
                    screen.endHyperlink();
                }
                Ok(())
            }
            Action::SemanticPrompt(prompt) => {
                // T-0180: convert the parser payload into the typed effect
                // event, apply it to terminal state first, then report it.
                let event = SemanticPromptEvent::from_osc(&prompt);
                // Upstream stream_terminal.zig:765 hands the typed command to
                // `Terminal.semanticPrompt`; the effect event below is the
                // embedder report and must not replace state application.
                if let Some(cmd) = crate::stream::osc_semantic_prompt::parse_command(&prompt) {
                    let _ = self.terminal.semanticPromptCommand(&cmd);
                } else {
                    let _ = self.terminal.semanticPrompt(&event);
                }
                if event.kind != SemanticPromptKind::Invalid {
                    if let Some(cb) = self.effects.semantic_prompt { cb(self, event); }
                }
                Ok(())
            }
            Action::MouseShape(s) => {
                self.terminal.mouse_shape = Self::mouse_shape(s);
                Ok(())
            }
            Action::MouseShapeReset => {
                self.terminal.mouse_shape = crate::terminal::mouse::Shape::Text;
                Ok(())
            }
            Action::ShowDesktopNotification(n) => {
                if let Some(cb) = self.effects.desktop_notification { cb(self, &n); }
                Ok(())
            }
            Action::ProgressReport(p) => {
                if let Some(cb) = self.effects.progress_report { cb(self, &p); }
                Ok(())
            }
            Action::ProgramStatus(p) => {
                // Upstream answers the `?` support query through write_pty
                // only when the program_status effect is installed; a query
                // is never reported as a record.
                let has_cb = self.effects.program_status.is_some();
                if p.message == "?" {
                    if has_cb {
                        let reply = "\x1B]7501;?:states=idle,working,done,blocked,error:kinds=permission,question,auth";
                        // The Rust OSC seam does not carry the query's
                        // terminator, so ST is used (fresh waiver P2).
                        self.write_pty(format!("{}\x1B\\", reply).as_bytes());
                    }
                } else if has_cb {
                    if let Some(cb) = self.effects.program_status { cb(self, &p); }
                }
                Ok(())
            }
            Action::ResizeWindow(r) => {
                if let Some(cb) = self.effects.resize_window { cb(self, r); }
                Ok(())
            }
            Action::Xtversion => {
                let version = match self.effects.xtversion {
                    Some(cb) => cb(self),
                    None => "libghostty".to_string(),
                };
                let version = if version.is_empty() { "libghostty".to_string() } else { version };
                self.write_pty(format!("\x1bP>|{}\x1b\\", version).as_bytes());
                Ok(())
            }
            Action::SizeReport(style) => {
                self.report_size(style);
                Ok(())
            }
            Action::TitlePush(_) | Action::TitlePop(_) => Ok(()), // no screen title stack seam
            Action::DeviceAttributes(req) => {
                self.report_device_attributes(req);
                Ok(())
            }
            Action::DeviceStatus(req) => {
                self.report_device_status(req);
                Ok(())
            }
            Action::RequestXtChecksum(_)
            | Action::ColorOperation(_)
            | Action::KittyColorReport(_)
            | Action::KittyDnd(_) => Ok(()), // handled below where encoders exist
            Action::ClipboardContents(c) => {
                self.clipboard_contents(c.kind, &c.data, c.bel);
                Ok(())
            }
            Action::KittyClipboard(req) => {
                self.kitty_clipboard(&req);
                Ok(())
            }
            // T-0194: kitty graphics APC is dispatched through
            // Terminal.kittyGraphics against Screen.kitty_images. Other APC
            // and all DCS protocols have no Rust owner on this seam.
            Action::ApcStart => {
                self.apc_start();
                Ok(())
            }
            Action::ApcPut(byte) => {
                self.apc_put(byte);
                Ok(())
            }
            Action::ApcPutSlice(slice) => {
                self.apc_put_slice(&slice.bytes);
                Ok(())
            }
            Action::ApcEnd(end) => {
                self.apc_end(end.terminated);
                Ok(())
            }
            Action::DcsHook(dcs) => {
                // Upstream `dcsHook` only feeds state; the reply is produced
                // at unhook, so the hook's command is intentionally dropped.
                let _ = self.dcs_handler.hook(&dcs);
                Ok(())
            }
            Action::DcsPut(byte) => {
                let _ = self.dcs_handler.put(byte);
                Ok(())
            }
            Action::DcsUnhook => {
                if let Some(cmd) = self.dcs_handler.unhook() { self.dcs_command(cmd); }
                Ok(())
            }
            Action::OscUnknown(u) => {
                if self.osc_unknown_max_bytes > 0 {
                    if let Some(cb) = self.effects.unknown_sequence {
                        let mut content = u.content.into_bytes();
                        content.truncate(self.osc_unknown_max_bytes);
                        cb(self, &UnknownSequenceEvent::Osc { content, bel: u.bel, truncated: u.truncated });
                    }
                }
                Ok(())
            }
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
            | Action::RequestXtChecksum(_) => Ok(()), // write_pty effect absent
            Action::WindowTitle(w) => {
                // Upstream truncates to max_title_len = 1024 (DoS guard).
                const MAX_TITLE_LEN: usize = 1024;
                let title = if w.title.len() > MAX_TITLE_LEN {
                    &w.title[..MAX_TITLE_LEN]
                } else {
                    &w.title
                };
                self.terminal.setTitle(title.as_bytes())?;
                if let Some(cb) = self.effects.title_changed { cb(self); }
                Ok(())
            }
            Action::ReportPwd(p) => {
                // Upstream truncates to max_url_len = 4096 (DoS guard).
                const MAX_URL_LEN: usize = 4096;
                let uri = if p.uri.len() > MAX_URL_LEN {
                    &p.uri[..MAX_URL_LEN]
                } else {
                    &p.uri
                };
                self.terminal.setPwd(uri.as_bytes())?;
                if let Some(cb) = self.effects.pwd_changed { cb(self); }
                Ok(())
            }
        };
        if result.is_err() {
            self.semantic_failure = true;
        }
        result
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

    // upstream test: "semantic failure is sticky while processing continues"
    // (stream_terminal.zig:2838). The allocation failure is injected at the
    // central vt boundary instead of via `FailingAllocator` (T-0184 decision).
    #[test]
    fn semantic_failure_is_sticky_while_processing_continues() {
        let mut t = terminal(10, 2, true);
        {
            let mut handler = TerminalHandler::init(&mut t);
            assert!(!handler.semantic_failure);

            handler.fail_next_vt = true;
            assert!(handler
                .vt(Action::WindowTitle(WindowTitle {
                    title: "unavailable".into()
                }))
                .is_err());
            assert!(handler.semantic_failure);

            // Later input and RIS stay best-effort and never clear the diagnostic.
            for cp in "ignored".chars() {
                let _ = handler.vt(Action::Print(Print {
                    codepoint: cp as u32,
                    width: 1,
                }));
            }
            let _ = handler.vt(Action::FullReset);
            for cp in "OK".chars() {
                let _ = handler.vt(Action::Print(Print {
                    codepoint: cp as u32,
                    width: 1,
                }));
            }
            assert!(handler.semantic_failure);
            assert!(handler.terminal.plainString().unwrap().contains("OK"));
        }

        // A fresh handler does not inherit the diagnostic.
        let fresh = TerminalHandler::init(&mut t);
        assert!(!fresh.semantic_failure);
    }
}
