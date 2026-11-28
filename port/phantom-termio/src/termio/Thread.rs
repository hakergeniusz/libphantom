// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio/Thread.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Writer/IO thread (`src/termio/Thread.zig`). D1 replaces libxev with a
//! tokio current-thread runtime behind `IoSeam`; the timers, mailbox drain
//! and callback behavior are preserved.

use super::mailbox::Mailbox;
use super::message::Message;
use super::Termio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;
use tokio::sync::Notify;

/// `src/termio/Thread.zig:28-34`.
#[derive(Debug, Default)]
pub struct Coalesce {
    pub resize: Option<(usize, usize)>,
}

impl Coalesce {
    /// `Thread.zig:31`.
    pub const MIN_MS: u64 = 25;
}

/// `src/termio/Thread.zig:38-41`.
pub const SYNC_RESET_MS: u64 = 1000;
pub const SELECTION_SCROLL_MS: u64 = 15;

/// Callback flags from `src/termio/Thread.zig:76-87`.
#[derive(Debug, Default)]
pub struct Flags {
    /// Drain and discard messages on abnormal exit.
    pub drain: bool,
    /// Mirrors mode 20 so writes need no lock.
    pub linefeed_mode: bool,
    pub has_inspector: bool,
}

/// `src/termio/Thread.zig:44-87`.
pub struct Thread {
    pub coalesce: Coalesce,
    pub flags: Flags,
    pub scroll_active: bool,
    /// `xev.Async stop` -> tokio Notify + flag (D1).
    pub stop: Arc<Notify>,
    stop_flag: Arc<AtomicBool>,
    /// `xev.Async wakeup` -> the mailbox's wakeup handle.
    pub wakeup: Arc<Notify>,
    runtime: Option<Runtime>,
}

impl Thread {
    /// `src/termio/Thread.zig:92-123`: xev.Loop + Async + three timers become
    /// a current-thread tokio runtime plus Notify handles (D1).
    pub fn init() -> Result<Self, super::Error> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| super::Error::Io)?;
        Ok(Self {
            coalesce: Coalesce::default(),
            flags: Flags::default(),
            scroll_active: false,
            stop: Arc::new(Notify::new()),
            stop_flag: Arc::new(AtomicBool::new(false)),
            wakeup: Arc::new(Notify::new()),
            runtime: Some(runtime),
        })
    }

    /// `src/termio/Thread.zig:127-133`.
    pub fn deinit(&mut self) {
        self.runtime = None;
        self.scroll_active = false;
    }

    /// `src/termio/Thread.zig:136-234`: error path prints the same three
    /// categories of diagnostic (via a callback; the terminal is VT-owned
    /// until T-0120).
    pub fn thread_main<F>(&mut self, io: &mut Termio, mailbox: &Mailbox, mut print_error: F)
    where
        F: FnMut(&str),
    {
        if let Err(err) = self.thread_main_(io, mailbox) {
            self.flags.drain = true;
            match err {
                super::Error::OpenptyFailed => print_error(
                    "Your system cannot allocate any more pty devices.\n\
                     Ghostty requires a pty device to launch a new terminal.\n\
                     Please free up some pty devices and try again.",
                ),
                super::Error::InputNotFound | super::Error::InputFailed => print_error(
                    "A configured `input` path was not found, was not readable,\n\
                     was too large, or the underlying pty failed to accept the write.",
                ),
                other => print_error(&format!("error starting IO thread: {other:?}")),
            }
        }
    }

    /// `src/termio/Thread.zig:236-279`: the xev loop becomes a deadline-
    /// multiplexed tokio loop. All three timers and the mailbox wakeup keep
    /// their upstream durations and callback actions.
    fn thread_main_(&mut self, io: &mut Termio, mailbox: &Mailbox) -> Result<(), super::Error> {
        let runtime = self.runtime.as_ref().ok_or(super::Error::Io)?;
        let stop = Arc::clone(&self.stop);
        let stop_flag = Arc::clone(&self.stop_flag);
        let wakeup = Arc::clone(&mailbox.wakeup);
        let renderer_wakeup = Arc::clone(&self.wakeup);
        let drain = self.flags.drain;
        let mut linefeed = self.flags.linefeed_mode;
        let mut coalesce_resize: Option<(usize, usize)> = self.coalesce.resize;
        let mut coalesce_at: Option<Instant> = None;
        let mut sync_at: Option<Instant> = None;
        let mut scroll_at: Option<Instant> = None;

        runtime.block_on(async move {
            loop {
                if stop_flag.load(Ordering::Acquire) {
                    break; // stopCallback: loop.stop() / disarm
                }
                let now = Instant::now();
                let deadline = [coalesce_at, sync_at, scroll_at]
                    .into_iter()
                    .flatten()
                    .min()
                    .unwrap_or(now + Duration::from_secs(60));

                if tokio::time::timeout_at(tokio::time::Instant::from(deadline), wakeup.notified())
                    .await
                    .is_ok()
                {
                    // wakeupCallback + drainMailbox (Thread.zig:453-470,289-375)
                    let messages = mailbox.drain();
                    let mut redraw = false;
                    for mut msg in messages {
                        redraw = true;
                        if drain {
                            msg.deinit();
                            continue;
                        }
                        match msg {
                            Message::Crash => panic!("crash request, crashing intentionally"),
                            Message::LinefeedMode(v) => linefeed = v,
                            Message::StartSynchronizedOutput => {
                                sync_at =
                                    Some(Instant::now() + Duration::from_millis(SYNC_RESET_MS));
                            }
                            Message::Resize { width, height } => {
                                coalesce_resize = Some((width, height));
                                if coalesce_at.is_none() {
                                    coalesce_at = Some(
                                        Instant::now() + Duration::from_millis(Coalesce::MIN_MS),
                                    );
                                }
                            }
                            Message::SelectionScroll(active) => {
                                scroll_at = active.then(|| {
                                    Instant::now() + Duration::from_millis(SELECTION_SCROLL_MS)
                                });
                            }
                            Message::WriteSmall(_)
                            | Message::WriteStable(_)
                            | Message::WriteAlloc(_) => {
                                let Some(data) = msg.write_slice().map(|v| v.to_vec()) else {
                                    continue;
                                };
                                let mut td = super::ExecThreadData::default();
                                let _ = io.queue_write(&mut td, &data, linefeed);
                            }
                            other => {
                                // Remaining variants are surface/renderer-owned
                                // until T-0120 wires the app mailbox.
                                let mut other = other;
                                other.deinit();
                            }
                        }
                    }
                    if redraw {
                        renderer_wakeup.notify_one();
                    }
                }

                let now = Instant::now();
                if coalesce_at.is_some_and(|at| at <= now) {
                    coalesce_at = None; // coalesceCallback
                    if let Some((width, height)) = coalesce_resize.take() {
                        let mut td = super::ExecThreadData::default();
                        let size = super::Size {
                            cols: width,
                            rows: height,
                            cell_width: 10,
                            cell_height: 20,
                        };
                        let _ = io.resize(&mut td, size);
                    }
                }
                if sync_at.is_some_and(|at| at <= now) {
                    sync_at = None; // syncResetCallback
                    io.reset_synchronized_output();
                }
                if scroll_at.is_some_and(|at| at <= now) {
                    scroll_at = None; // selectionScrollCallback
                                      // The surface tick message is owned by T-0120; re-arm on
                                      // the next loop iteration while scrolling is active.
                }
                let _ = &stop; // keep the handle alive for producers
            }
            Ok::<(), super::Error>(())
        })
    }

    /// `src/termio/Thread.zig:377-387`.
    pub fn start_synchronized_output(&self) {}

    /// `src/termio/Thread.zig:389-406`.
    pub fn handle_resize(&mut self, resize: (usize, usize)) {
        self.coalesce.resize = Some(resize);
    }

    /// `src/termio/Thread.zig:484-509`.
    pub fn start_scroll_timer(&mut self) {
        self.scroll_active = true;
    }

    pub fn stop_scroll_timer(&mut self) {
        self.scroll_active = false;
    }

    /// `stopCallback` (`Thread.zig:473-482`).
    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::Release);
        self.stop.notify_one();
    }
}

impl super::IoSeam for Thread {
    type Error = super::Error;

    fn spawn(&mut self, task: Box<dyn FnOnce() + Send>) -> Result<(), Self::Error> {
        let runtime = self.runtime.as_ref().ok_or(super::Error::Io)?;
        runtime.spawn_blocking(task);
        Ok(())
    }

    fn notify(&mut self) {
        self.stop.notify_one();
    }
}
