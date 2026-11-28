// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/global.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! **APP-ONLY GLOBAL STATE. DO NOT USE FROM phantom-vt.**
//!
//! Upstream guard (`upstream/src/global.zig:22-23`):
//! ```zig
//! // This file is not allowed to be included in libghostty-vt
//! .lib => @compileError("global state cannot be used in libghostty-vt"),
//! ```
//! Any vt-facing port must not take a dependency on this module.

pub struct GlobalState {
    pub logging: Logging,
}

#[derive(Debug, Clone, Copy)]
pub struct Logging {
    pub level: u8,
}

#[derive(Debug)]
pub enum Error {
    AlreadyInitialized,
    NotInitialized,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitOpts {
    Ghostty,
    Lib,
}

pub fn init(opts: InitOpts) -> Result<(), Error> {
    todo!()
}
pub fn deinit() {
    todo!()
}
pub trait Allocator {
    fn allocate(&mut self, size: usize) -> *mut u8;
}

pub fn alloc() -> &'static mut dyn Allocator {
    todo!()
}
pub fn environ() -> Vec<(String, String)> {
    todo!()
}
pub fn args() -> Vec<String> {
    todo!()
}
pub fn tmpDirPath() -> String {
    todo!()
}
pub fn logging() -> Logging {
    todo!()
}
pub fn action() -> Option<String> {
    todo!()
}
pub fn rlimits() -> ResourceLimits {
    todo!()
}

#[derive(Debug, Clone, Copy)]
pub struct ResourceLimits {
    pub max_files: u64,
}

impl ResourceLimits {
    pub fn init() -> ResourceLimits {
        todo!()
    }
    pub fn restore(&self) {
        todo!()
    }
}
