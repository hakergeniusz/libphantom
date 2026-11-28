// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/renderer.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
#![allow(dead_code, unused_variables, non_snake_case)]
//! GL renderer seam (A10). Metal is deferred; GLSL files are copied verbatim
//! by W1 A10 into `shaders/glsl/` (see build.rs).

pub mod render;

pub use render::{CellSize, Coordinate, GridSize, Health, Message, Padding, ScreenSize, Size, State};
