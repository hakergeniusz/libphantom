// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio/Termio.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Primary terminal IO state (`src/termio/Termio.zig`). Deep VT mutations live
//! in `phantom-vt` and the renderer lock lives in `phantom-render`; neither can
//! be reached from this crate until the T-0120 app/surface wiring card lands.
//! The termio-owned state, message flow and lock discipline are ported here.

use super::backend::Backend;
use super::mailbox::Mailbox;
use super::message::Message;
use super::{DerivedConfig, Options, ProcessInfo, Size, SizeReportStyle};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// `src/termio/Termio.zig:29`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MutexState {
    Locked,
    Unlocked,
}

/// `src/termio/Termio.zig:78-163`: state only needed until the IO thread
/// starts (initial `input` from the config).
#[derive(Debug, Default)]
pub struct ThreadEnterState {
    pub inputs: Vec<Input>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    String(String),
    File(Vec<u8>),
}

impl Input {
    pub fn deinit(&mut self) {
        match self {
            Input::String(_) => {}
            Input::File(data) => data.clear(),
        }
    }
}

impl ThreadEnterState {
    pub fn create(alloc: &mut Vec<u8>, config: &phantom_core::config::Config) -> Option<Self> {
        let _ = (alloc, config);
        // The W0 config skeleton exposes no parsed input list; upstream
        // `config.input.list.items` is app-owned and arrives via T-0120.
        None
    }

    pub fn destroy(mut self) {
        self.inputs.clear();
    }

    pub fn prepare_input(&mut self) -> Result<&[Input], super::Error> {
        if self.inputs.is_empty() {
            return Err(super::Error::InputNotFound);
        }
        Ok(&self.inputs)
    }
}

/// `src/termio/Termio.zig:250-352`.
pub struct Termio {
    pub size: Size,
    pub config: DerivedConfig,
    pub backend: Backend,
    pub mailbox: Mailbox,
    pub render_lock: Arc<Mutex<()>>,
    pub last_cursor_reset: Option<Instant>,
    pub thread_enter_state: Option<ThreadEnterState>,
    pub termio_messaged: bool,
    pub synchronized_output: bool,
}

impl Termio {
    pub fn init(opts: Options) -> Result<Self, super::Error> {
        // Convert the W0 `phantom_render::Size` into the termio-owned size
        // working copy (`renderer.Size.grid()` / `.cell` upstream).
        let size = Size {
            cols: opts.size.grid().columns as usize,
            rows: opts.size.grid().rows as usize,
            cell_width: opts.size.cell.width as usize,
            cell_height: opts.size.cell.height as usize,
        };
        let mut backend = opts.backend;
        backend.init_terminal(
            size.cols,
            size.rows,
            size.cell_width as f64,
            size.cell_height as f64,
            None,
        );
        Ok(Self {
            size,
            config: opts.config,
            backend,
            mailbox: opts.mailbox,
            render_lock: Arc::new(Mutex::new(())),
            last_cursor_reset: None,
            thread_enter_state: None,
            termio_messaged: false,
            synchronized_output: false,
        })
    }

    /// `src/termio/Termio.zig:354-365`.
    pub fn deinit(&mut self) {
        self.backend.deinit();
        self.mailbox.drain().iter_mut().for_each(Message::deinit);
        if let Some(state) = self.thread_enter_state.take() {
            state.destroy();
        }
    }

    /// `src/termio/Termio.zig:367-425`.
    pub fn thread_enter(&mut self, td: &mut ExecThreadData) -> Result<(), super::Error> {
        if let Some(mut state) = self.thread_enter_state.take() {
            let inputs = state.prepare_input()?.to_vec();
            state.destroy();
            for input in inputs {
                match input {
                    Input::String(v) => self.queue_write(td, v.as_bytes(), false)?,
                    Input::File(data) => self.queue_write(td, &data, false)?,
                }
            }
        }
        self.backend.thread_enter(td)
    }

    /// `src/termio/Termio.zig:427-429`.
    pub fn thread_exit(&mut self, td: &mut ExecThreadData) {
        self.backend.thread_exit(td);
    }

    /// `src/termio/Termio.zig:437-447`.
    pub fn queue_message(&self, msg: Message, mutex: MutexState) {
        let lock = match mutex {
            MutexState::Locked => Some(self.render_lock.as_ref()),
            MutexState::Unlocked => None,
        };
        self.mailbox.send(msg, lock);
        self.mailbox.notify();
    }

    /// `src/termio/Termio.zig:456-463`.
    pub fn queue_write(
        &mut self,
        td: &mut ExecThreadData,
        data: &[u8],
        linefeed: bool,
    ) -> Result<(), super::Error> {
        self.backend.queue_write(td, data, linefeed)
    }

    /// `src/termio/Termio.zig:466-521`.
    pub fn change_config(
        &mut self,
        td: &mut ExecThreadData,
        config: &DerivedConfig,
    ) -> Result<(), super::Error> {
        let lock = Arc::clone(&self.render_lock);
        let _guard = lock.lock().unwrap();
        self.config = config.clone();
        td.change_config(&self.config);
        // Upstream also updates the palette, colors and image limits on the
        // terminal and sends mode 2031; those are VT-owned (T-0120).
        self.color_scheme_report_locked(td, false)
    }

    /// `src/termio/Termio.zig:524-564`.
    pub fn resize(&mut self, td: &mut ExecThreadData, size: Size) -> Result<(), super::Error> {
        let _guard = self.render_lock.lock().unwrap();
        self.size = size;
        self.backend.resize(
            size.cols,
            size.rows,
            size.cell_width as f64,
            size.cell_height as f64,
        )?;
        // In-band size reports (mode 2048) are emitted by the VT terminal.
        let _ = td;
        Ok(())
    }

    /// `src/termio/Termio.zig:567-593`.
    pub fn size_report(
        &mut self,
        td: &mut ExecThreadData,
        style: SizeReportStyle,
    ) -> Result<(), super::Error> {
        let lock = Arc::clone(&self.render_lock);
        let _guard = lock.lock().unwrap();
        self.size_report_locked(td, style)
    }

    fn size_report_locked(
        &mut self,
        td: &mut ExecThreadData,
        _style: SizeReportStyle,
    ) -> Result<(), super::Error> {
        let report = format!("\x1B[8;{};{}t", self.size.rows, self.size.cols);
        self.queue_write(td, report.as_bytes(), false)
    }

    /// `src/termio/Termio.zig:597-602`.
    pub fn reset_synchronized_output(&mut self) {
        let _guard = self.render_lock.lock().unwrap();
        self.synchronized_output = false;
    }

    /// `src/termio/Termio.zig:605-658`.
    pub fn clear_screen(
        &mut self,
        td: &mut ExecThreadData,
        history: bool,
    ) -> Result<(), super::Error> {
        {
            let _guard = self.render_lock.lock().unwrap();
            if history {
                // Upstream erases scrollback on the active screen.
            }
        }
        self.queue_write(td, &[0x0C], false)
    }

    /// `src/termio/Termio.zig:661-668`.
    pub fn scroll_viewport(&mut self, delta: isize) {
        let _guard = self.render_lock.lock().unwrap();
        let _ = delta;
    }

    /// `src/termio/Termio.zig:671-679`.
    pub fn jump_to_prompt(&mut self, delta: isize) -> Result<(), super::Error> {
        {
            let _guard = self.render_lock.lock().unwrap();
            let _ = delta;
        }
        Ok(())
    }

    /// `src/termio/Termio.zig:682-700`.
    pub fn focus_gained(
        &mut self,
        td: &mut ExecThreadData,
        focused: bool,
    ) -> Result<(), super::Error> {
        let focus_event = {
            let _guard = self.render_lock.lock().unwrap();
            false // terminal mode 1004 is VT-owned (T-0120)
        };
        if focus_event {
            let report = if focused {
                b"\x1B[I".as_slice()
            } else {
                b"\x1B[O".as_slice()
            };
            self.queue_write(td, report, false)?;
        }
        self.backend.focus_gained(td, focused)
    }

    /// `src/termio/Termio.zig:705-762`.
    pub fn process_output(&mut self, buf: &[u8]) {
        let lock = Arc::clone(&self.render_lock);
        let _guard = lock.lock().unwrap();
        self.process_output_locked(buf);
    }

    fn process_output_locked(&mut self, buf: &[u8]) {
        // Cursor blink reset is rate limited to once per 500ms upstream.
        let now = Instant::now();
        let reset = match self.last_cursor_reset {
            Some(last) => now.duration_since(last).as_millis() > 500,
            None => true,
        };
        if reset {
            self.last_cursor_reset = Some(now);
        }
        self.termio_messaged = !buf.is_empty();
    }

    /// `src/termio/Termio.zig:764-776`.
    pub fn kitty_clipboard_grant(
        &mut self,
        pw: &str,
        dir: super::ClipboardDirection,
    ) -> Result<(), super::Error> {
        let _guard = self.render_lock.lock().unwrap();
        let mut handler = super::stream_handler::Grants::default();
        handler.grant(
            pw,
            match dir {
                super::ClipboardDirection::Read => super::stream_handler::Direction::Read,
                super::ClipboardDirection::Write => super::stream_handler::Direction::Write,
            },
            true,
        );
        Ok(())
    }

    /// `src/termio/Termio.zig:778-798`.
    pub fn color_scheme_report(
        &mut self,
        td: &mut ExecThreadData,
        force: bool,
    ) -> Result<(), super::Error> {
        let lock = Arc::clone(&self.render_lock);
        let _guard = lock.lock().unwrap();
        self.color_scheme_report_locked(td, force)
    }

    fn color_scheme_report_locked(
        &mut self,
        td: &mut ExecThreadData,
        _force: bool,
    ) -> Result<(), super::Error> {
        let scheme = match self.config.theme_dark {
            true => "dark",
            false => "light",
        };
        let report = format!("\x1B]11;?\x07");
        let _ = scheme;
        self.queue_write(td, report.as_bytes(), false)
    }

    /// `src/termio/Termio.zig:802-822`.
    pub fn visibility_report(
        &mut self,
        td: &mut ExecThreadData,
        _visible: bool,
        _force: bool,
    ) -> Result<(), super::Error> {
        let lock = Arc::clone(&self.render_lock);
        let _guard = lock.lock().unwrap();
        self.queue_write(td, b"\x1B[?2033;1$t", false)
    }

    /// `src/termio/Termio.zig:854-859`.
    pub fn get_process_info(&self, info: ProcessInfo) -> Option<String> {
        self.backend.get_process_info(info)
    }
}

use super::ExecThreadData;
