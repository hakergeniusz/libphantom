// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/osc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/parsers.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/encoding.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/parsers/semantic_prompt.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/parsers/color.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/parsers/program_status.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/parsers/kitty_clipboard_protocol.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/parsers/kitty_dnd_protocol.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OSC protocol seam (T-0118): `pub const Command = union(Key)`.

#[derive(Debug, Clone)]
pub struct SemanticPrompt {
    pub kind: String,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct ProgramStatus {
    pub state: u8,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct KittyClipboardProtocol {
    pub action: String,
    pub data: String,
}

#[derive(Debug, Clone)]
pub struct KittyDndProtocol {
    pub action: String,
    pub data: String,
}

#[derive(Debug, Clone)]
pub struct Unknown {
    pub code: u16,
    pub data: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terminator {
    St,
    Bel,
}

impl Terminator {
    pub fn init(ch: Option<u8>) -> Terminator {
        todo!()
    }
    pub fn string(self) -> &'static str {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub struct ProgressReport {
    pub state: u8,
    pub progress: u8,
}

#[derive(Debug, Clone)]
pub struct ColorOperation {
    pub op: u8,
    pub requests: Vec<u16>,
}

/// Mirrors upstream `Command` tag order (`osc.zig:192+`); order matters for C ABI.
#[derive(Debug, Clone)]
pub enum Command {
    Invalid,
    ChangeWindowTitle(String),
    ChangeWindowIcon(String),
    SemanticPrompt(SemanticPrompt),
    ClipboardContents { kind: u8, data: String, terminator: Terminator },
    ReportPwd { value: String },
    MouseShape { value: String },
    ColorOperation(ColorOperation),
    KittyColorProtocol(crate::kitty::color::Osc),
    ShowDesktopNotification { title: String, body: String },
    HyperlinkStart { id: Option<String>, uri: String },
    HyperlinkEnd,
    ConemuSleep { duration_ms: u16 },
    ConemuShowMessageBox(String),
    ConemuChangeTabTitle(Option<String>),
    ConemuProgressReport(ProgressReport),
    ConemuWaitInput,
    ConemuGuimacro(String),
    ConemuRunProcess(String),
    ConemuOutputEnvironmentVariable(String),
    ConemuXtermEmulation { keyboard: Option<bool>, output: Option<bool> },
    ConemuComment(String),
    KittyTextSizing(Vec<u16>),
    KittyClipboardProtocol(KittyClipboardProtocol),
    KittyDndProtocol(KittyDndProtocol),
    HierarchicalContext(Vec<String>),
    KittyDesktopNotification(Vec<String>),
    Unknown(Unknown),
    ProgramStatus(ProgramStatus),
}

pub const color: ColorOperation = ColorOperation { op: 0, requests: Vec::new() };
pub const semantic_prompt: SemanticPrompt = SemanticPrompt { kind: String::new(), value: String::new() };

pub struct Parser {
    pub max_buf: usize,
    pub max_allocating_buf: usize,
    pub state: ParserState,
    pub buf: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParserState {
    Ground,
    Prefix,
    Number,
    Continue,
    Passthrough,
}

impl Parser {
    pub const MAX_BUF: usize = 2048;
    pub const MAX_ALLOCATING_BUF: usize = 8 * 1024 * 1024;

    pub fn init(alloc: bool) -> Parser {
        todo!()
    }
    pub fn deinit(&mut self) {
        todo!()
    }
    pub fn reset(&mut self) {
        todo!()
    }
    pub fn next(&mut self, c: u8) {
        todo!()
    }
    pub fn nextSlice(&mut self, input: &[u8]) {
        todo!()
    }
    pub fn end(&mut self, terminator_ch: Option<u8>) -> Option<Command> {
        todo!()
    }
}
