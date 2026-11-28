// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/ScreenSet.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/mouse.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/size_report.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/dnd.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/sys.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/build_options.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/lib_vt.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Terminal object + vt façade (T-0102): upstream `src/terminal/main.zig`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceAttributeReq {
    Primary,
    Secondary,
    Tertiary,
    KittyKeyboard,
    ModeReport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MouseShape {
    Default,
    Text,
    Pointer,
    Crosshair,
    NotAllowed,
    Grab,
    Grabbing,
    Wait,
    Progress,
    Help,
    Cell,
    Custom(String),
}

#[derive(Debug, Clone, Copy)]
pub enum SizeReportStyle {
    Csi,
    Xtwinops,
}

#[derive(Debug, Clone, Copy)]
pub struct Colors {
    pub palette: crate::screen::Palette,
}

#[derive(Debug, Clone, Copy)]
pub struct TerminalCursor {
    pub is_default: bool,
    pub default_style: crate::screen::CursorStyle,
    pub default_blink: Option<bool>,
}

#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub cols: crate::page::CellCountInt,
    pub rows: crate::page::CellCountInt,
    pub max_scrollback_bytes: Option<usize>,
    pub max_scrollback_lines: Option<usize>,
    pub colors: Colors,
    pub default_modes: crate::stream::ModePacked,
    pub default_cursor_style: crate::screen::CursorStyle,
    pub default_cursor_blink: Option<bool>,
    pub kitty_image_storage_limit: usize,
}

impl Default for Options {
    fn default() -> Self {
        todo!()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Dirty(pub u64);

#[derive(Debug, Clone, Copy)]
pub struct ScrollingRegion {
    pub top: usize,
    pub bottom: usize,
    pub left: usize,
    pub right: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Resize {
    pub cols: crate::page::CellCountInt,
    pub rows: crate::page::CellCountInt,
}

#[derive(Debug)]
pub enum Error {
    InvalidValue,
    OutOfMemory,
    Io,
}

pub struct PasteRequest {
    pub data: Vec<u8>,
    pub source: PasteSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteSource {
    Clipboard,
    Selection,
}

#[derive(Debug, Clone, Copy)]
pub struct PasteError;

#[derive(Debug, Clone)]
pub enum SemanticPrompt {
    None,
    Prompt(String),
    Suggestion(String),
}

#[derive(Debug, Clone)]
pub struct UnknownSequence {
    pub name: String,
    pub params: Vec<u16>,
}

#[derive(Debug, Clone, Copy)]
pub struct XtChecksumRequest {
    pub page: u16,
    pub rows: u16,
}

pub struct Terminal {
    pub cols: crate::page::CellCountInt,
    pub rows: crate::page::CellCountInt,
    pub screens: ScreenSet,
    pub cursor: TerminalCursor,
    pub modes: crate::stream::ModeState,
    pub scrolling_region: ScrollingRegion,
}

impl Terminal {
    pub fn init(opts: Options) -> Result<Terminal, Error> {
        todo!()
    }
    pub fn deinit(&mut self) {
        todo!()
    }
    pub fn vtStream(&mut self) -> TerminalStream<'_> {
        todo!()
    }
    pub fn vtHandler(&mut self) -> crate::stream::TerminalHandler<'_> {
        todo!()
    }
    pub fn print(&mut self, c: u32) -> Result<(), Error> {
        todo!()
    }
    pub fn printString(&mut self, str: &str) -> Result<(), Error> {
        todo!()
    }
    pub fn printRepeat(&mut self, count: usize) -> Result<(), Error> {
        todo!()
    }
    pub fn printSlice(&mut self, cps: &[u32]) -> Result<(), Error> {
        todo!()
    }
    pub fn carriageReturn(&mut self) {
        todo!()
    }
    pub fn linefeed(&mut self) -> Result<(), Error> {
        todo!()
    }
    pub fn backspace(&mut self) {
        todo!()
    }
    pub fn cursorUp(&mut self, count: usize) {
        todo!()
    }
    pub fn cursorDown(&mut self, count: usize) {
        todo!()
    }
    pub fn cursorRight(&mut self, count: usize) {
        todo!()
    }
    pub fn cursorLeft(&mut self, count: usize) {
        todo!()
    }
    pub fn saveCursor(&mut self) {
        todo!()
    }
    pub fn restoreCursor(&mut self) {
        todo!()
    }
    pub fn resize(&mut self, size: Resize) -> Result<(), Error> {
        todo!()
    }
    pub fn setScrollbackMaxBytes(&mut self, max: Option<usize>) {
        todo!()
    }
    pub fn setScrollbackMaxLines(&mut self, max: Option<usize>) {
        todo!()
    }
    pub fn setCursorStyle(&mut self, value: crate::screen::CursorStyle) {
        todo!()
    }
}

pub type Paste = PasteRequest;

/// `pub const TerminalStream = stream_terminal.Stream`.
pub type TerminalStream<'a> = crate::stream::Stream<crate::stream::TerminalHandler<'a>>;

// ---- ScreenSet.zig ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenKey {
    Primary,
    Alternate,
}

pub struct ScreenSet {
    pub screens: Vec<Option<crate::screen::Screen>>,
    pub active: ScreenKey,
}

impl ScreenSet {
    pub fn get(&self, key: ScreenKey) -> Option<&crate::screen::Screen> {
        todo!()
    }
    pub fn generation(&self, key: ScreenKey) -> usize {
        todo!()
    }
    pub fn getInit(&mut self, key: ScreenKey) -> &mut crate::screen::Screen {
        todo!()
    }
    pub fn remove(&mut self, key: ScreenKey) {
        todo!()
    }
    pub fn switchTo(&mut self, key: ScreenKey) {
        todo!()
    }
}

// ---- terminal/sys.zig: runtime-swappable embedder hooks ----

pub mod sys {
    #[derive(Debug)]
    pub enum DecodeError {
        Unsupported,
        InvalidData,
    }

    pub type DecodePng = fn(&[u8]) -> Result<Image, DecodeError>;

    pub struct Image {
        pub width: u32,
        pub height: u32,
        pub pixels: Vec<u8>,
    }

    pub struct Sys {
        pub decode_png: Option<DecodePng>,
        pub log_stderr: Option<fn(&str)>,
    }

    /// Re-exported as `ghostty-vt.sys` (`lib_vt.zig:39`).
    pub const instance: Sys = Sys {
        decode_png: None,
        log_stderr: None,
    };
}
