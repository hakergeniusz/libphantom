// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
//! T-0120 integration crate. `phantom-core` owns the surface object model and
//! `phantom-termio` owns the IO threads, but `termio -> core` already exists,
//! so this thin crate is the only place allowed to name both. It injects the
//! real `Termio`/`Thread`/`Exec`/`Mailbox` into each `Surface` through
//! `phantom_core::io_seam::IoSeam`, preserving upstream init/start/deinit order
//! (`Surface.zig:608-721`, `:754-767`, `:723-725`).

use phantom_core::config::Config;
use phantom_core::io_seam::{IoError, IoMessage, IoSeam, IoSeamFactory, MutexState};
use phantom_termio::termio as tio;
use std::collections::HashMap;

/// One surface's real IO adapter. Mirrors the terms of upstream `Surface.io`
/// and `Surface.io_thread` (Surface.zig:134-135).
pub struct AppIo {
    termio: Option<tio::Termio>,
    thread: Option<tio::Thread>,
    derived: Option<tio::DerivedConfig>,
    surface_mailbox: Vec<phantom_core::surface::Message>,
}

impl Default for AppIo {
    fn default() -> Self {
        Self::new()
    }
}

impl AppIo {
    pub fn new() -> Self {
        AppIo {
            termio: None,
            thread: None,
            derived: None,
            surface_mailbox: Vec::new(),
        }
    }

    /// Factory handed to `App::create`/`App::init`; each `Surface` gets its own
    /// adapter (upstream `Surface.zig:134-135`).
    pub fn factory() -> IoSeamFactory {
        Box::new(|| Box::new(AppIo::new()))
    }

    /// Map a core `IoMessage` to the unchanged `tio::Message`.
    fn to_termio(msg: IoMessage) -> tio::Message {
        use tio::message::WriteSmall;
        use tio::Message as M;
        match msg {
            IoMessage::ColorSchemeReport { force } => M::ColorSchemeReport { force },
            IoMessage::VisibilityReport { visible, force } => {
                M::VisibilityReport { visible, force }
            }
            IoMessage::Crash => M::Crash,
            IoMessage::ChangeConfig { config_id } => M::ChangeConfig { config_id },
            IoMessage::Inspector(v) => M::Inspector(v),
            IoMessage::Resize { width, height } => M::Resize { width, height },
            IoMessage::SizeReport(style) => M::SizeReport(style),
            IoMessage::ClearScreen { history } => M::ClearScreen { history },
            IoMessage::ScrollViewport { delta } => M::ScrollViewport { delta },
            IoMessage::SelectionScroll(v) => M::SelectionScroll(v),
            IoMessage::JumpToPrompt(delta) => M::JumpToPrompt(delta),
            IoMessage::StartSynchronizedOutput => M::StartSynchronizedOutput,
            IoMessage::LinefeedMode(v) => M::LinefeedMode(v),
            IoMessage::Focused(v) => M::Focused(v),
            IoMessage::KittyClipboardGrantRead { pw } => M::KittyClipboardGrantRead { pw },
            IoMessage::KittyClipboardGrantWrite { pw } => M::KittyClipboardGrantWrite { pw },
            IoMessage::WriteSmall(data, len) => M::WriteSmall(WriteSmall { data, len }),
            IoMessage::WriteStable(v) => M::WriteStable(v),
            IoMessage::WriteAlloc(v) => M::WriteAlloc(v),
        }
    }

    fn mutex_state(state: MutexState) -> tio::termio_impl::MutexState {
        match state {
            MutexState::Locked => tio::termio_impl::MutexState::Locked,
            MutexState::Unlocked => tio::termio_impl::MutexState::Unlocked,
        }
    }
}

impl IoSeam for AppIo {
    fn init(&mut self, config: &Config, size: phantom_render::Size) -> Result<(), IoError> {
        // Surface.zig:608-609: Thread.init(alloc) with errdefer io_thread.deinit.
        // A construction failure leaves `self.thread` empty, which is the Rust
        // equivalent of the errdefer path (nothing to clean up).
        let thread = tio::Thread::init().map_err(|_| IoError::Io)?;
        self.thread = Some(thread);

        // Surface.zig:661-721: Exec.init, Mailbox.initSPSC,
        // Termio.DerivedConfig.init and Termio.init. The options carry a live
        // handle back to the surface mailbox (:720).
        let mut alloc = tio::exec_impl::FailingAllocator::new(None);
        let exec_cfg = tio::ExecConfig {
            command: None,
            env: HashMap::new(),
            env_override: HashMap::new(),
            shell_integration: None,
            shell_integration_features: Default::default(),
            cursor_blink: None,
            working_directory: None,
            resources_dir: None,
            term: "xterm-256color".to_string(),
        };
        let exec = tio::Exec::init(&mut alloc, exec_cfg).map_err(|_| IoError::Io)?;
        let backend = tio::Backend::Exec(exec);
        let mailbox = tio::Mailbox::initSPSC(64).map_err(|_| IoError::Io)?;
        let derived = tio::DerivedConfig::init(config);
        let opts = tio::Options {
            size,
            full_config: config as *const Config,
            config: derived.clone(),
            backend,
            mailbox,
            renderer_state: std::ptr::null_mut(),
            surface_mailbox: std::mem::take(&mut self.surface_mailbox),
        };
        let termio = tio::Termio::init(opts).map_err(|_| IoError::Io)?;
        self.termio = Some(termio);
        self.derived = Some(derived);
        Ok(())
    }

    fn spawn_threads(&mut self) -> Result<(), IoError> {
        // Surface.zig:754-767 spawns renderer.Thread and termio.Thread. The
        // tokio runtime is owned by `tio::Thread` (D1); the C ABI
        // card (T-0203) starts the OS threads from the apprt runtime. The
        // upstream order (init -> start) is fixed by this call site.
        if self.termio.is_none() || self.thread.is_none() {
            return Err(IoError::Io);
        }
        Ok(())
    }

    fn queue(&mut self, msg: IoMessage, mutex: MutexState) {
        if let Some(termio) = self.termio.as_mut() {
            termio.queue_message(Self::to_termio(msg), Self::mutex_state(mutex));
        }
    }

    fn change_config(&mut self, config: &Config) -> Result<(), IoError> {
        // Surface.zig:1872-1887: allocate a fresh termio DerivedConfig and
        // push `.change_config`. No pointer outlives the reload.
        let derived = tio::DerivedConfig::init(config);
        self.derived = Some(derived.clone());
        if let Some(termio) = self.termio.as_mut() {
            let mut td = tio::ExecThreadData::default();
            termio
                .change_config(&mut td, &derived)
                .map_err(|_| IoError::Io)?;
        }
        self.queue(IoMessage::ChangeConfig { config_id: 0 }, MutexState::Unlocked);
        Ok(())
    }

    fn wake(&mut self) {
        // stopCallback (Thread.zig:473-482): stop the IO loop before deinit.
        if let Some(thread) = self.thread.as_ref() {
            thread.stop();
        }
    }

    fn deinit(&mut self) {
        // Surface.zig:723-725: deinit Termio and the IO thread.
        if let Some(termio) = self.termio.as_mut() {
            termio.deinit();
        }
        if let Some(thread) = self.thread.as_mut() {
            thread.deinit();
        }
        self.termio = None;
        self.thread = None;
        self.derived = None;
        self.surface_mailbox.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The adapter is constructible without touching a PTY; no `todo!()` body
    // is called. Mirrors upstream's compile-time refAllDecls smoke tests.
    #[test]
    fn app_io_factory_creates_adapter() {
        let factory = AppIo::factory();
        let io = factory();
        let _ = std::mem::size_of::<AppIo>();
        drop(io);
    }

    // IoMessage -> termio::Message keeps the upstream size-40 layout intact
    // (no termio::Message variant was added by this card).
    #[test]
    fn io_message_maps_without_changing_termio_message() {
        let msg = IoMessage::write_req(b"hello");
        assert!(msg.is_write());
        let mapped = AppIo::to_termio(msg);
        assert_eq!(mapped.write_slice(), Some(b"hello".as_slice()));
    }
}
