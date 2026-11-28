// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/pipe.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! CLOEXEC pipe wrapper (Linux/POSIX arm).

use std::os::raw::c_int;

const O_CLOEXEC: c_int = 0o2000000;

extern "C" {
    fn pipe2(fds: *mut c_int, flags: c_int) -> c_int;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Io,
}

/// pipe() that sets CLOEXEC on the file descriptors.
pub fn pipe() -> Result<[c_int; 2], Error> {
    let mut fds = [0i32; 2];
    if unsafe { pipe2(fds.as_mut_ptr(), O_CLOEXEC) } != 0 {
        return Err(Error::Io);
    }
    Ok(fds)
}
