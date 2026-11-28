// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
//! T-0120 seam: `Surface`/`App` talk to IO through this trait so `phantom-core`
//! never depends on `phantom-termio` (which already depends on core for
//! `Config`). The real `Termio`/`Thread`/`Exec`/`Mailbox` assembly lives in the
//! new `phantom-app` crate. Names and variant order mirror
//! `upstream/src/termio/message.zig`; `termio::Message` itself is unchanged.

use crate::config::Config;

/// Mirror of upstream `Termio.MutexState` (`Termio.zig:29`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MutexState {
    Locked,
    Unlocked,
}

/// The subset of `termio::Message` that `Surface` emits. The final mapping to
/// `phantom_termio::Message` happens in `phantom-app`, never in this crate.
#[derive(Debug, Clone)]
pub enum IoMessage {
    ColorSchemeReport { force: bool },
    VisibilityReport { visible: bool, force: bool },
    Crash,
    ChangeConfig { config_id: usize },
    Inspector(bool),
    Resize { width: usize, height: usize },
    SizeReport(phantom_vt::SizeReportStyle),
    ClearScreen { history: bool },
    ScrollViewport { delta: isize },
    SelectionScroll(bool),
    JumpToPrompt(isize),
    StartSynchronizedOutput,
    LinefeedMode(bool),
    Focused(bool),
    KittyClipboardGrantRead { pw: String },
    KittyClipboardGrantWrite { pw: String },
    WriteSmall([u8; 38], u8),
    WriteStable(Vec<u8>),
    WriteAlloc(Vec<u8>),
}

impl IoMessage {
    /// Mirror of `termio::Message::write_req` (`message.zig:110-116`).
    pub fn write_req(data: &[u8]) -> Self {
        const MAX_SMALL: usize = 38;
        if data.len() <= MAX_SMALL {
            let mut buf = [0u8; MAX_SMALL];
            buf[..data.len()].copy_from_slice(data);
            return IoMessage::WriteSmall(buf, data.len() as u8);
        }
        IoMessage::WriteAlloc(data.to_vec())
    }

    /// True for the three write variants filtered by `Surface.queue_io`.
    pub fn is_write(&self) -> bool {
        matches!(self, IoMessage::WriteSmall(..) | IoMessage::WriteStable(_) | IoMessage::WriteAlloc(_))
    }
}

/// Errors surfaced by the injected IO adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoError {
    OutOfMemory,
    Io,
    InvalidConfig,
}

/// App/surface to IO seam. `Surface` owns a `Box<dyn IoSeam>`; `App` passes a
/// factory through `create`/`init` so each surface gets its own Termio, exactly
/// as upstream `Surface.zig:134-135,608-721` owns one per surface.
pub trait IoSeam {
    /// Upstream `termio.Thread.init` + `Exec.init`/`Mailbox`/`Termio.init`
    /// (Surface.zig:608,661-721).
    fn init(&mut self, config: &Config, size: phantom_render::Size) -> Result<(), IoError>;

    /// Upstream thread spawn (Surface.zig:754-767), called right after `init`.
    fn spawn_threads(&mut self) -> Result<(), IoError>;

    /// Upstream `self.io.queueMessage(msg, mutex)` (Surface.zig:895-920).
    fn queue(&mut self, msg: IoMessage, mutex: MutexState);

    /// Upstream `Surface.updateConfig`: derive `Termio.DerivedConfig` and push
    /// `.change_config` (Surface.zig:1872-1887).
    fn change_config(&mut self, config: &Config) -> Result<(), IoError>;

    /// Stop the IO thread before deinit (Surface.zig:723-725).
    fn wake(&mut self);

    /// Release Termio, thread and mailbox state.
    fn deinit(&mut self);
}

/// Factory injected through `App::create`/`App::init` and called by
/// `App::addSurface` (upstream `App.zig:199-218` hands each surface its IO).
pub type IoSeamFactory = Box<dyn Fn() -> Box<dyn IoSeam>>;
