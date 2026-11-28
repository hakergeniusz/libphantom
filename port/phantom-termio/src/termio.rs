// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/termio/Termio.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/termio/Options.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/termio/backend.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/termio/mailbox.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/termio/message.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/termio/Exec.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/termio/Thread.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/termio/stream_handler.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/pty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Read/write/exec IO threads and pty glue (D1).

/// D1 seam: libxev callbacks -> tokio tasks/channels; mio/rustix remain a
/// possible syscall backend. W1 adds the tokio 1.54.1 dependency here.
pub trait IoSeam {
    type Error;
    fn spawn(&mut self, task: Box<dyn FnOnce() + Send>) -> Result<(), Self::Error>;
    fn notify(&mut self) {}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    Exec,
}

#[derive(Debug, Clone)]
pub enum BackendConfig {
    Exec(ExecConfig),
}

#[derive(Debug, Clone)]
pub enum Backend {
    Exec(Exec),
}

impl Backend {
    pub fn deinit(&mut self) {
        todo!()
    }
    pub fn initTerminal(&mut self, t: &mut phantom_vt::Terminal) {
        todo!()
    }
    pub fn threadEnter(&mut self, td: &mut ThreadData) -> Result<(), Error> {
        todo!()
    }
    pub fn threadExit(&mut self, td: &mut ThreadData) {
        todo!()
    }
    pub fn queueWrite(&mut self, data: &[u8]) -> Result<(), Error> {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub enum ThreadData {
    Exec(ExecThreadData),
}

impl ThreadData {
    pub fn deinit(&mut self, alloc: phantom_util::Allocator) {
        todo!()
    }
    pub fn changeConfig(&mut self, config: &DerivedConfig) {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub struct ExecConfig {
    pub argv: Vec<String>,
    pub cwd: Option<String>,
    pub env: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
pub struct Exec {
    pub config: ExecConfig,
}

#[derive(Debug, Clone)]
pub struct ExecThreadData {
    pub writes: Vec<Vec<u8>>,
}

pub struct Mailbox {
    pub queue: Vec<Message>,
    pub capacity: usize,
}

impl Mailbox {
    pub fn initSPSC(capacity: usize) -> Result<Mailbox, Error> {
        todo!()
    }
    pub fn deinit(self, alloc: phantom_util::Allocator) {
        todo!()
    }
    pub fn send(&mut self, msg: Message) -> Result<(), Error> {
        todo!()
    }
    pub fn notify(&self) {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    WriteReq(Vec<u8>),
    Resize { cols: u16, rows: u16 },
    FocusGained(bool),
    ColorSchemeReport { force: bool },
    SizeReport(phantom_vt::SizeReportStyle),
    KittyClipboardGrant(String),
    ResetSynchronizedOutput,
    ClearScreen { history: bool },
    ScrollViewport { delta: isize },
    JumpToPrompt { delta: isize },
    VisibilityReport { visible: bool },
    ProcessOutput(Vec<u8>),
}

pub struct Options {
    pub size: phantom_render::Size,
    pub full_config: *const phantom_core::config::Config,
    pub config: DerivedConfig,
    pub backend: Backend,
    pub mailbox: Mailbox,
    pub renderer_state: *mut phantom_render::State,
    pub surface_mailbox: Vec<phantom_core::surface::Message>,
}

pub struct DerivedConfig {
    pub font_size: f32,
    pub scrollback_lines: usize,
}

impl DerivedConfig {
    pub fn init(config: &phantom_core::config::Config) -> DerivedConfig {
        todo!()
    }
    pub fn deinit(self) {
        todo!()
    }
}

pub struct StreamHandler {
    pub terminal: *mut phantom_vt::Terminal,
}

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
    Io,
    InvalidConfig,
    BackendUnavailable,
}

pub struct Termio {
    pub mailbox: Mailbox,
    pub backend: Backend,
}

pub fn init(self_: &mut Termio, alloc: phantom_util::Allocator, opts: Options) -> Result<(), Error> {
    todo!()
}
pub fn deinit(self_: &mut Termio) {
    todo!()
}
pub fn threadEnter(self_: &mut Termio) -> Result<ThreadData, Error> {
    todo!()
}
pub fn threadExit(self_: &mut Termio, data: &mut ThreadData) {
    todo!()
}
pub fn queueMessage(self_: &mut Termio, td: &mut ThreadData, msg: Message) -> Result<(), Error> {
    todo!()
}
pub fn changeConfig(self_: &mut Termio, td: &mut ThreadData, config: &DerivedConfig) -> Result<(), Error> {
    todo!()
}
pub fn resize(self_: &mut Termio, td: &mut ThreadData, cols: u16, rows: u16) -> Result<(), Error> {
    todo!()
}
pub fn processOutput(self_: &mut Termio, buf: &[u8]) {
    todo!()
}
pub fn focusGained(self_: &mut Termio, td: &mut ThreadData, focused: bool) -> Result<(), Error> {
    todo!()
}
pub fn clearScreen(self_: &mut Termio, td: &mut ThreadData, history: bool) -> Result<(), Error> {
    todo!()
}
pub fn scrollViewport(self_: &mut Termio, delta: isize) -> Result<(), Error> {
    todo!()
}
pub fn jumpToPrompt(self_: &mut Termio, delta: isize) -> Result<(), Error> {
    todo!()
}
pub fn sizeReport(self_: &mut Termio, td: &mut ThreadData, style: phantom_vt::SizeReportStyle) -> Result<(), Error> {
    todo!()
}

pub struct Thread {
    pub termio: Termio,
}

impl Thread {
    pub fn init(alloc: phantom_util::Allocator, opts: Options) -> Result<Thread, Error> {
        todo!()
    }
    pub fn deinit(&mut self) {
        todo!()
    }
    pub fn threadMain(&mut self, io: &mut Termio) {
        todo!()
    }
}
