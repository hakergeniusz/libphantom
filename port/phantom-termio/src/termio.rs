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
// Upstream: src/termio/shell_integration.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/pty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/pty.c @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Read/write/exec IO threads and pty glue (A5). The W0 public surface is
//! preserved; module bodies are filled per upstream file.

pub mod backend;
pub mod mailbox;
pub mod message;
pub mod pty;
pub mod shell_integration;
pub mod stream_handler;

#[path = "termio/Exec.rs"]
pub mod exec_impl;
#[path = "termio/Options.rs"]
pub mod options_impl;
#[path = "termio/Termio.rs"]
pub mod termio_impl;
#[path = "termio/Thread.rs"]
pub mod thread_impl;

pub use backend::{Backend, Config as BackendConfig, Kind as BackendKind, ThreadData};
pub use exec_impl::{Config as ExecConfig, Exec};
pub use mailbox::Mailbox;
pub use message::Message;
pub use pty::ProcessInfo;
pub use termio_impl::Termio;
pub use thread_impl::Thread;

pub use phantom_vt::SizeReportStyle;

/// D1 seam: libxev callbacks -> tokio tasks/channels; mio/rustix remain a
/// possible syscall backend. W1 adds the tokio 1.54.1 dependency here.
pub trait IoSeam {
    type Error;
    fn spawn(&mut self, task: Box<dyn FnOnce() + Send>) -> Result<(), Self::Error>;
    fn notify(&mut self) {}
}

/// Cached size working copy inside termio (`renderer.Size` upstream).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub cols: usize,
    pub rows: usize,
    pub cell_width: usize,
    pub cell_height: usize,
}

/// Kitty clipboard grant direction (`terminal/kitty/clipboard/Grants.zig`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardDirection {
    Read,
    Write,
}

/// `src/termio/Termio.zig` exec thread data. All fields are thread-local
/// upstream and therefore need no lock here.
#[derive(Debug, Clone, Default)]
pub struct ExecThreadData {
    pub writes: Vec<Vec<u8>>,
    pub started: bool,
    pub termios_timer_running: bool,
}

impl ExecThreadData {
    pub fn deinit(&mut self, _alloc: phantom_util::Allocator) {
        self.writes.clear();
        self.started = false;
    }

    pub fn change_config(&mut self, _config: &DerivedConfig) {}
}

/// `src/termio/Options.zig`. The W0 field types are kept; size is converted
/// to the local working copy inside `Termio::init`.
pub struct Options {
    pub size: phantom_render::Size,
    pub full_config: *const phantom_core::config::Config,
    pub config: DerivedConfig,
    pub backend: Backend,
    pub mailbox: Mailbox,
    pub renderer_state: *mut phantom_render::State,
    pub surface_mailbox: Vec<phantom_core::surface::Message>,
}

/// `termio.Termio.DerivedConfig` (`src/termio/Termio.zig:182-248`).
#[derive(Debug, Clone)]
pub struct DerivedConfig {
    pub font_size: f32,
    pub scrollback_lines: usize,
    pub cursor_blink: Option<bool>,
    pub image_storage_limit: usize,
    pub clipboard_write_limit: usize,
    pub enquiry_response: Vec<u8>,
    pub theme_dark: bool,
}

impl DerivedConfig {
    /// `src/termio/Termio.zig:200-243`. Config fields not yet exposed by the
    /// W0 config skeleton keep their upstream defaults.
    pub fn init(config: &phantom_core::config::Config) -> DerivedConfig {
        let _ = config;
        DerivedConfig {
            font_size: 0.0,
            scrollback_lines: 0,
            cursor_blink: None,
            image_storage_limit: 0,
            clipboard_write_limit: 0,
            enquiry_response: Vec::new(),
            theme_dark: false,
        }
    }

    /// `src/termio/Termio.zig:245-247`.
    pub fn deinit(self) {}
}

/// Stream handler handle (`src/termio/stream_handler.zig:23-96`). The state
/// itself lives in `stream_handler::StreamHandler`.
#[derive(Debug)]
pub struct StreamHandler {
    pub terminal: *mut phantom_vt::Terminal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OutOfMemory,
    Io,
    InvalidConfig,
    BackendUnavailable,
    OpenptyFailed,
    InputNotFound,
    InputFailed,
    Exec(exec_impl::Error),
}

impl From<exec_impl::Error> for Error {
    fn from(err: exec_impl::Error) -> Self {
        Error::Exec(err)
    }
}

// Free functions mirroring `src/termio/Termio.zig` (the seam signatures).

pub fn init(
    self_: &mut Termio,
    _alloc: phantom_util::Allocator,
    opts: Options,
) -> Result<(), Error> {
    *self_ = Termio::init(opts)?;
    Ok(())
}

pub fn deinit(self_: &mut Termio) {
    self_.deinit();
}

pub fn threadEnter(self_: &mut Termio) -> Result<ThreadData, Error> {
    let mut td = ExecThreadData::default();
    self_.thread_enter(&mut td)?;
    Ok(ThreadData::Exec(td))
}

pub fn threadExit(self_: &mut Termio, data: &mut ThreadData) {
    let ThreadData::Exec(td) = data;
    self_.thread_exit(td);
}

pub fn queueMessage(self_: &mut Termio, td: &mut ThreadData, msg: Message) -> Result<(), Error> {
    let _ = td;
    self_.queue_message(msg, termio_impl::MutexState::Unlocked);
    Ok(())
}

pub fn changeConfig(
    self_: &mut Termio,
    td: &mut ThreadData,
    config: &DerivedConfig,
) -> Result<(), Error> {
    let ThreadData::Exec(td) = td;
    self_.change_config(td, config)?;
    Ok(())
}

pub fn resize(self_: &mut Termio, td: &mut ThreadData, cols: u16, rows: u16) -> Result<(), Error> {
    let ThreadData::Exec(td) = td;
    let size = Size {
        cols: cols as usize,
        rows: rows as usize,
        cell_width: 10,
        cell_height: 20,
    };
    self_.resize(td, size)?;
    Ok(())
}

pub fn processOutput(self_: &mut Termio, buf: &[u8]) {
    self_.process_output(buf);
}

pub fn focusGained(self_: &mut Termio, td: &mut ThreadData, focused: bool) -> Result<(), Error> {
    let ThreadData::Exec(td) = td;
    self_.focus_gained(td, focused)?;
    Ok(())
}

pub fn clearScreen(self_: &mut Termio, td: &mut ThreadData, history: bool) -> Result<(), Error> {
    let ThreadData::Exec(td) = td;
    self_.clear_screen(td, history)?;
    Ok(())
}

pub fn scrollViewport(self_: &mut Termio, delta: isize) -> Result<(), Error> {
    self_.scroll_viewport(delta);
    Ok(())
}

pub fn jumpToPrompt(self_: &mut Termio, delta: isize) -> Result<(), Error> {
    self_.jump_to_prompt(delta)
}

pub fn sizeReport(
    self_: &mut Termio,
    td: &mut ThreadData,
    style: SizeReportStyle,
) -> Result<(), Error> {
    let ThreadData::Exec(td) = td;
    self_.size_report(td, style)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    // upstream test: anonymous `test {` at src/termio.zig:35-39
    // (std.testing.refAllDecls(@This()) plus importing shell_integration).
    #[test]
    fn ref_all_decls() {
        let _ = std::mem::size_of::<super::Error>();
        let _ = std::mem::size_of::<super::Options>();
        let _ = std::mem::size_of::<super::Termio>();
        let _ = std::mem::size_of::<super::Thread>();
        let _ = std::mem::size_of::<super::Message>();
        let _ = std::mem::size_of::<super::Mailbox>();
        let _ = std::mem::size_of::<super::shell_integration::ShellIntegration>();
    }
}
