// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
#![allow(dead_code, unused_variables, non_snake_case)]
//! `src/termio.zig` + `src/termio/` (A5) and shell-integration data (A15).
//! tokio 1.54.1 is added by the W1 card in this crate's Cargo.toml (D1).

pub mod data;
pub mod termio;
