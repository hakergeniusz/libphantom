// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
//! Placeholder: W1 A10 expands upstream GLSL `#include` directives here
//! (D9), copies the shaders verbatim and keeps their upstream headers.

fn main() {
    println!("cargo:rerun-if-changed=shaders/glsl");
}
