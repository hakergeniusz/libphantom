// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/lib/TinyIo.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Tiny blocking IO facade re-exported by `lib_vt.zig`.

pub const supported: bool = cfg!(target_os = "linux") || cfg!(target_os = "macos");

#[derive(Debug, Clone, Copy)]
pub struct TinyIo;

impl TinyIo {
    pub const init: TinyIo = TinyIo;
    pub fn io(self) -> Io {
        todo!()
    }
}

pub struct Io {
    pub fd: i32,
}
