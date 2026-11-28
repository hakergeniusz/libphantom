// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/App.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/Surface.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
#![allow(dead_code, unused_variables, non_snake_case)]
//! Embedder object model (A6/A7/A8). `src/lib/` seams live in phantom-util,
//! never here as duplicates. `global.zig` is app-only (upstream/src/global.zig:22-23).

pub mod app;
pub mod config;
pub mod input;
pub mod io_seam;
pub mod surface;

pub use io_seam::{IoError, IoMessage, IoSeam, IoSeamFactory, MutexState};
