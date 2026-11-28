// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/stderr.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Raw, best-effort stderr writing that bypasses buffered IO entirely.

use std::os::raw::{c_int, c_void};

const STDERR_FILENO: c_int = 2;
const EINTR: c_int = 4;

extern "C" {
    fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
}

/// Write bytes to stderr using the most primitive mechanism available.
/// Errors are ignored since this is only used for diagnostics.
pub fn write_stderr(bytes: &[u8]) {
    let mut i = 0;
    while i < bytes.len() {
        let rc = unsafe { write(STDERR_FILENO, bytes[i..].as_ptr() as *const c_void, bytes.len() - i) };
        if rc < 0 {
            // Check errno for EINTR; retry, otherwise give up.
            let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
            if errno == EINTR {
                continue;
            }
            return;
        }
        if rc == 0 {
            return;
        }
        i += rc as usize;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: write
    #[test]
    fn write_test() {
        // Smoke test: must not crash. We can't assert on the output without
        // capturing stderr, which isn't worth the complexity here.
        write_stderr(b"");
    }
}
