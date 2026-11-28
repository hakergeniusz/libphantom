// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/global.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! **APP-ONLY GLOBAL STATE. DO NOT USE FROM phantom-vt.**
//!
//! Upstream guard (`upstream/src/global.zig:19-25`):
//! ```zig
//! switch (@import("terminal_options").artifact) {
//!     .ghostty => {},
//!     .lib => @compileError("global state cannot be used in libghostty-vt"),
//! }
//! ```
//! The W0 seam kept this module in `phantom_util::util::global` for the app
//! side only; `phantom-vt` must never import it. This file has 0 upstream test
//! blocks.
//!
//! Type shapes below mirror the pinned source. Function bodies remain
//! `todo!()` where they need cross-crate seams owned by other W1 cards
//! (`cli`, `os`, `font`, `renderer`, `apprt`, `crash`, xev/glslang/oniguruma
//! init). Those are deliberately not wired here: editing other crates is out
//! of scope for T-0114 (SEAM-FIRST).

/// Global process state (upstream `GlobalState`). Initialized in `main` for
/// exe artifacts and by `ghostty_init` for lib artifacts.
pub struct GlobalState {
    pub logging: Logging,
    pub action: Option<String>,
    pub tmp_dir_path: Option<String>,
    pub rlimits: ResourceLimits,
}

/// Upstream `GlobalState.Logging` is a packed struct parsed from GHOSTTY_LOG.
#[derive(Debug, Clone, Copy)]
pub struct Logging {
    pub level: u8,
    pub stderr: bool,
}

#[derive(Debug)]
pub enum Error {
    AlreadyInitialized,
    NotInitialized,
    UnsupportedOsForCApi,
}

/// Upstream `InitOpts` tagged union: `main`, `tool`, and the C ABI `c` arm.
/// The concrete `std.process.Init.Minimal` / `std.process.Environ` payloads
/// are represented as owned Rust values at the app seam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InitOpts {
    Ghostty {
        args: Vec<String>,
        environ: Vec<(String, String)>,
    },
    Tool {
        args: Vec<String>,
        environ: Vec<(String, String)>,
    },
    C {
        argc: usize,
        // Upstream is `[*][*:0]u8`; kept opaque here because the C ABI is W2 work.
        argv: Vec<String>,
        environ: Vec<(String, String)>,
    },
}

/// Initialize the global state (upstream `global.zig:55-226`).
/// `todo!()`: needs the app-side CLI/OS/font/renderer initialization chain.
pub fn init(opts: InitOpts) -> Result<(), Error> {
    let _ = opts;
    todo!("app-only: requires cli.action.detectArgs, os.ensureLocale, glslang/oniguruma init and apprt resourcesDir from other W1 areas")
}

/// Clean up the global state (upstream `global.zig:232+`).
/// `todo!()`: needs crash deinit and the app-side allocator.
pub fn deinit() {
    todo!("app-only: requires crash.deinit and resource cleanup")
}

/// Stand-in for the process-wide allocator seam (upstream `global.alloc()`).
pub trait Allocator {
    fn allocate(&mut self, size: usize) -> *mut u8;
}

/// Upstream returns `*Allocator` backed by GPA or libc depending on mode.
pub fn alloc() -> &'static mut dyn Allocator {
    todo!("app-only: choose GPA (debug) or libc allocator (release)")
}

/// Snapshot of the process environment (upstream `global.environ()`).
pub fn environ() -> Vec<(String, String)> {
    todo!("app-only: std.process environment snapshot")
}

/// Process arguments (upstream `global.args()`).
pub fn args() -> Vec<String> {
    todo!("app-only: std.process args snapshot")
}

/// Temporary directory path (upstream `global.tmpDirPath()`).
pub fn tmpDirPath() -> String {
    todo!("app-only: os.file.allocTmpDir")
}

/// Logging configuration (upstream `global.logging()`).
pub fn logging() -> Logging {
    todo!("app-only: global state must be initialized")
}

/// The detected CLI action (upstream `global.action()`).
pub fn action() -> Option<String> {
    todo!("app-only: cli.action.detectArgs result")
}

/// Resource limits (upstream `global.rlimits()`).
pub fn rlimits() -> ResourceLimits {
    todo!("app-only: global state must be initialized")
}

/// Process resource limits captured at init (upstream `GlobalState.ResourceLimits`).
#[derive(Debug, Clone, Copy)]
pub struct ResourceLimits {
    pub max_files: u64,
}

impl ResourceLimits {
    /// Capture current limits (upstream `ResourceLimits.init`).
    pub fn init() -> ResourceLimits {
        todo!("app-only: query rlimit via phantom-os")
    }

    /// Restore limits captured at init (upstream `ResourceLimits.restore`).
    pub fn restore(&self) {
        todo!("app-only: set rlimit via phantom-os")
    }
}
