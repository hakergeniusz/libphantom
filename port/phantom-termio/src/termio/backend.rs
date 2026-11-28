// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio/backend.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Backend tagged union and dispatch (`src/termio/backend.zig`).

use super::Error;
use super::Exec;
use super::ExecThreadData;

/// `WRITE_REQ_PREALLOC = 2^5` (`backend.zig:9-11`).
pub const WRITE_REQ_PREALLOC: usize = 32;

/// `src/termio/backend.zig:14`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Exec,
}

/// `src/termio/backend.zig:17-21`.
#[derive(Debug, Clone)]
pub enum Config {
    Exec(super::ExecConfig),
}

/// `src/termio/backend.zig:24-113`.
pub enum Backend {
    Exec(Exec),
}

impl Backend {
    pub fn deinit(&mut self) {
        match self {
            Backend::Exec(exec) => exec.deinit(),
        }
    }

    pub fn init_terminal(
        &mut self,
        cols: usize,
        rows: usize,
        width: f64,
        height: f64,
        pwd: Option<&str>,
    ) {
        match self {
            Backend::Exec(exec) => exec.init_terminal(cols, rows, width, height, pwd),
        }
    }

    pub fn thread_enter(&mut self, td: &mut ExecThreadData) -> Result<(), Error> {
        match self {
            Backend::Exec(exec) => {
                let _ = exec;
                td.started = true;
                Ok(())
            }
        }
    }

    pub fn thread_exit(&mut self, td: &mut ExecThreadData) {
        match self {
            Backend::Exec(_) => td.started = false,
        }
    }

    pub fn focus_gained(&mut self, td: &mut ExecThreadData, focused: bool) -> Result<(), Error> {
        match self {
            Backend::Exec(_) => {
                td.termios_timer_running = focused;
                Ok(())
            }
        }
    }

    pub fn resize(
        &mut self,
        cols: usize,
        rows: usize,
        width: f64,
        height: f64,
    ) -> Result<(), Error> {
        match self {
            Backend::Exec(exec) => exec.resize(cols, rows, width, height).map_err(Error::from),
        }
    }

    pub fn queue_write(
        &mut self,
        td: &mut ExecThreadData,
        data: &[u8],
        linefeed: bool,
    ) -> Result<(), Error> {
        match self {
            Backend::Exec(exec) => exec
                .queue_write(&mut td.writes, data, linefeed)
                .map_err(Error::from),
        }
    }

    /// `childExitedAbnormally` (`backend.zig:88-103`): exit metadata is
    /// queued on the surface mailbox, owned by T-0120.
    pub fn child_exited_abnormally(&mut self, exit_code: u32, runtime_ms: u64) {
        let _ = (exit_code, runtime_ms);
    }

    pub fn get_process_info(&self, info: super::ProcessInfo) -> Option<String> {
        match self {
            Backend::Exec(_) => match info {
                super::ProcessInfo::ForegroundPid => None,
                super::ProcessInfo::TtyName => None,
            },
        }
    }
}

/// `src/termio/backend.zig:116-129`.
#[derive(Debug, Clone)]
pub enum ThreadData {
    Exec(ExecThreadData),
}

impl ThreadData {
    pub fn deinit(&mut self) {
        match self {
            ThreadData::Exec(exec) => exec.writes.clear(),
        }
    }

    pub fn change_config(&mut self, _config: &super::DerivedConfig) {}
}
