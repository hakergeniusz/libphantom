// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/locale.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
// Upstream C shim: src/os/locale.c (`#include <locale.h>`), LC_ALL from libc.
//! Locale setup through libc `setlocale` (Linux arms).

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};

const LC_ALL: c_int = 6; // glibc <locale.h>

extern "C" {
    fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char;
    fn setenv(name: *const c_char, value: *const c_char, overwrite: c_int) -> c_int;
    fn unsetenv(name: *const c_char) -> c_int;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// setlocale failed (diagnostic only; upstream ignores the error).
    SetLocaleFailed,
}

fn locale_result(ptr: *mut c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    Some(unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned())
}

/// Ensure that the locale is set. On macOS LANG would be pre-populated from
/// system preferences first; that arm is deferred on Linux.
pub fn ensure_locale() -> Result<(), Error> {
    // Set the locale to whatever is set in env vars.
    let empty = CString::new("").unwrap();
    if let Some(v) = locale_result(unsafe { setlocale(LC_ALL, empty.as_ptr()) }) {
        let _ = v;
        return Ok(());
    }

    // setlocale failed. Try again without LANG so the system default is used.
    if let Ok(lang) = std::env::var("LANG") {
        if !lang.is_empty() {
            let name = CString::new("LANG").unwrap();
            let empty = CString::new("").unwrap();
            unsafe {
                setenv(name.as_ptr(), empty.as_ptr(), 1);
                unsetenv(name.as_ptr());
            }
            if let Some(v) = locale_result(unsafe { setlocale(LC_ALL, empty.as_ptr()) }) {
                if v != "C" {
                    return Ok(());
                }
            }
        }
    }

    // Failure again: fall back to en_US.UTF-8.
    let fallback = CString::new("en_US.UTF-8").unwrap();
    if locale_result(unsafe { setlocale(LC_ALL, fallback.as_ptr()) }).is_some() {
        let name = CString::new("LANG").unwrap();
        unsafe { setenv(name.as_ptr(), fallback.as_ptr(), 1) };
        return Ok(());
    }
    Err(Error::SetLocaleFailed)
}
