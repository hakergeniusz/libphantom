// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/lib/compat/README.md @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Non-Linux compatibility shims, declared for parity and deferred on Linux.

pub mod fd;
pub mod file;
pub mod reader;
pub mod testing;
pub mod thread;
