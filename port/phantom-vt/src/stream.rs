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
// Port date: 2026-11-28
//! Byte-in/action-out parser seam (T-0100).

// ---- Parser.zig ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParserState {
    Ground, Escape, EscapeIntermediate, CsiEntry, CsiIntermediate, CsiParam, CsiIgnore,
    DcsEntry, DcsParam, DcsIntermediate, DcsPassthrough, DcsIgnore, OscString, SosPmApcString,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionAction {
    None, Ignore, Print, Execute, Collect, Param, EscDispatch, CsiDispatch, Put, OscPut, ApcPut,
}

pub const MAX_INTERMEDIATE: usize = 4;
pub const MAX_PARAMS: usize = 24;

#[derive(Debug, Clone)]
pub struct Csi {
    pub intermediates: Vec<u8>,
    pub params: Vec<u16>,
    pub params_sep: Vec<Sep>,
    pub final_byte: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sep {
    Semicolon,
    Colon,
}

#[derive(Debug, Clone)]
pub struct Esc {
    pub intermediates: Vec<u8>,
    pub final_byte: u8,
}

#[derive(Debug, Clone)]
pub struct Dcs {
    pub intermediates: Vec<u8>,
    pub params: Vec<u16>,
    pub final_byte: u8,
}

/// `pub const Action = union(enum)` from Parser.zig.
#[derive(Debug, Clone)]
pub enum ParserAction {
    Print(u32),
    Execute(u8),
    CsiDispatch(Csi),
    EscDispatch(Esc),
    OscDispatch(crate::osc::Command),
    DcsHook(Dcs),
    DcsPut(u8),
    DcsUnhook,
    ApcStart,
    ApcPut(u8),
    ApcEnd,
}

pub struct Parser {
    pub state: ParserState,
    pub intermediates: [u8; MAX_INTERMEDIATE],
    pub intermediates_idx: u8,
    pub params: [u16; MAX_PARAMS],
    pub params_idx: u8,
    pub param_acc: u16,
    pub param_acc_idx: u8,
    pub osc_parser: crate::osc::Parser,
}

impl Parser {
    pub fn init() -> Parser {
        todo!()
    }
    pub fn deinit(&mut self) {
        todo!()
    }
    /// Up to three actions: state exit, transition, entry.
    pub fn next(&mut self, c: u8) -> [Option<ParserAction>; 3] {
        todo!()
    }
}

// ---- csi.zig / ansi.zig ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EraseDisplay {
    Below = 0,
    Above = 1,
    Complete = 2,
    Scrollback = 3,
    ScrollComplete = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EraseLine {
    Right = 0,
    Left = 1,
    Complete = 2,
    RightUnlessPendingWrap = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TabClear {
    Current = 0,
    All = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeReportStyle {
    Csi,
    Xtwinops,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorStyle {
    Default,
    Block,
    BlinkBlock,
    Underline,
    BlinkUnderline,
    Bar,
    BlinkBar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModifyKeyFormat {
    Default,
    CsiU,
    Kitty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtectedMode {
    Off,
    Iso,
    Dec,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusDisplay {
    Auto,
    Show,
    Hide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusLineType {
    None,
    Sync,
    Partial,
    Full,
}

// ---- charsets.zig ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Charset {
    Ascii = 0,
    Uk = 1,
    DecSpecialGraphics = 2,
    Utf8 = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharsetSlot {
    G0,
    G1,
    G2,
    G3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharsetActiveSlot {
    G0,
    G1,
}

pub const charsetTable: [[u32; 128]; 4] = [[0; 128]; 4];

// ---- modes.zig ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub enum Mode {
    ApplicationCursorKeys,
    ApplicationKeypad,
    Origin,
    Autowrap,
    Insert,
    ReverseVideo,
    VisibleCursor,
    MouseClick,
    MouseTracking,
    MouseSgr,
    AlternateScreen,
    BracketedPaste,
    FocusEvents,
    SynchronizedOutput,
    KittyKeyboard,
    GraphemeClusters,
    Unknown(u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModePacked(pub u64);

#[derive(Debug, Clone, Copy)]
pub struct ModeState {
    pub values: ModePacked,
    pub defaults: ModePacked,
    pub saved: ModePacked,
}

impl ModeState {
    pub fn reset(&mut self) {
        todo!()
    }
    pub fn set(&mut self, mode: Mode, value: bool) {
        todo!()
    }
    pub fn setDefault(&mut self, mode: Mode, value: bool) {
        todo!()
    }
    pub fn get(&self, mode: Mode) -> bool {
        todo!()
    }
    pub fn getDefault(&self, mode: Mode) -> bool {
        todo!()
    }
    pub fn save(&mut self, mode: Mode) {
        todo!()
    }
    pub fn restore(&mut self, mode: Mode) -> bool {
        todo!()
    }
}

pub fn modeFromInt(v: u16, ansi: bool) -> Option<Mode> {
    todo!()
}
pub fn defaultConfigurable(mode: Mode) -> bool {
    todo!()
}

// ---- sgr.zig ----

#[derive(Debug, Clone)]
pub struct UnknownAttribute {
    pub params: Vec<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Underline {
    None,
    Single,
    Double,
    Curly,
    Dotted,
    Dashed,
}

/// Upstream `pub const Underline = enum(u3)` nested in `Attribute`.
#[derive(Debug, Clone)]
pub enum Attribute {
    Unset,
    Unknown(UnknownAttribute),
    Bold,
    ResetBold,
    Italic,
    ResetItalic,
    Faint,
    Underline(Underline),
    UnderlineColor(crate::screen::Rgb),
    Underline256(u8),
    ResetUnderlineColor,
    Overline,
    ResetOverline,
    Blink,
    ResetBlink,
    Inverse,
    ResetInverse,
    Invisible,
    ResetInvisible,
    Strikethrough,
    ResetStrikethrough,
    DirectColorFg(crate::screen::Rgb),
    DirectColorBg(crate::screen::Rgb),
    Fg8(crate::screen::ColorName),
    Bg8(crate::screen::ColorName),
    ResetFg,
    ResetBg,
    BrightFg8(crate::screen::ColorName),
    BrightBg8(crate::screen::ColorName),
    Fg256(u8),
    Bg256(u8),
}

pub struct SgrParser {
    pub params: Vec<u16>,
}

impl SgrParser {
    pub fn next(&mut self) -> Option<Attribute> {
        todo!()
    }
}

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
    pub attributes: Vec<Attribute>,
}
#[derive(Debug, Clone)]
pub struct ApcPutSlice {
    pub bytes: Vec<u8>,
}
#[derive(Debug, Clone, Copy)]
pub struct ApcEnd {
    pub terminator: u8,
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
    pub slot: CharsetSlot,
    pub set: Charset,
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

pub struct Stream<H> {
    pub parser: Parser,
    pub handler: H,
}

impl<H: Handler> Stream<H> {
    pub fn init(handler: H) -> Self {
        todo!()
    }
    pub fn deinit(&mut self) {
        todo!()
    }
    pub fn write(&mut self, bytes: &[u8]) -> Result<usize, H::Error> {
        todo!()
    }
    pub fn writeSlice(&mut self, bytes: &[u8]) -> Result<usize, H::Error> {
        todo!()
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

#[derive(Debug, Clone)]
pub struct BoundarySet {
    pub boundaries: Vec<Boundary>,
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

#[derive(Debug)]
pub enum ValidateError {
    InvalidUtf8,
    IncompleteSequence,
}

pub fn validate(bytes: &[u8]) -> Result<(), ValidateError> {
    todo!()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pending {
    Vt,
    Utf8,
}

pub struct Tracker {
    pub pending: Pending,
    pub max_bytes: usize,
}

impl Tracker {
    pub fn init(max_bytes: usize) -> Tracker {
        todo!()
    }
    pub fn deinit(self) {
        todo!()
    }
    pub fn reset(&mut self) {
        todo!()
    }
    pub fn append(&mut self, pending: Pending, input: &[u8]) {
        todo!()
    }
    pub fn write(&mut self, input: &[u8]) -> Result<usize, ValidateError> {
        todo!()
    }
}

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
