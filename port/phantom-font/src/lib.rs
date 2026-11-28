// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/font/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
#![allow(dead_code, unused_variables, non_snake_case)]
//! Font discovery/faces/shaping/sprites (A9). harfbuzz-sys 0.8.0 etc. are
//! added by the W1 card in this crate's Cargo.toml (D3/D4).

pub mod font;

pub use font::{discovery, face, Atlas, Glyph, SharedGrid, SharedGridSet, Sprite};
