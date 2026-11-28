// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: include/ghostty.h @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! General published API plus the two "get rid of eventually" entries
//! (ghostty.h:1165-1169, 1304-1307).

use super::types::{AppHandlePtr, BuildMode, Info, StringS};
use std::ffi::{c_char, c_int, c_void, CString};

/// `ghostty_init` (ghostty.h:1165). Rust needs no global allocator bootstrap.
#[no_mangle]
pub extern "C" fn ghostty_init(_argc: usize, _argv: *mut *mut c_char) -> c_int {
    crate::result::SUCCESS
}

/// `ghostty_cli_try_action` (ghostty.h:1166). CLI action dispatch lives in the
/// app runtime; nothing to try in the library-only build.
#[no_mangle]
pub extern "C" fn ghostty_cli_try_action() {}

/// `ghostty_info` (ghostty.h:1167). Mirrors upstream build info; the version
/// comes from the pinned upstream baseline (1.4.1-dev).
#[no_mangle]
pub extern "C" fn ghostty_info() -> Info {
    let version: &[u8] = c"1.4.1-dev".to_bytes();
    Info {
        build_mode: if cfg!(debug_assertions) { BuildMode::Debug } else { BuildMode::ReleaseSafe } as i32,
        version: version.as_ptr() as *const c_char,
        version_len: version.len(),
    }
}

/// `ghostty_translate` (ghostty.h:1168). No localization catalog is linked;
/// pass through the original string as upstream does for the default locale.
#[no_mangle]
pub extern "C" fn ghostty_translate(text: *const c_char) -> *const c_char {
    text
}

/// `ghostty_string_free` (ghostty.h:1169). Reverses `StringS::from_str`.
#[no_mangle]
pub extern "C" fn ghostty_string_free(string: StringS) {
    if string.sentinel && !string.ptr.is_null() {
        unsafe { drop(CString::from_raw(string.ptr as *mut c_char)); }
    }
}

/// `ghostty_set_window_background_blur` (ghostty.h:1304). Upstream is a no-op
/// on non-macOS; the Linux build keeps the same behavior.
#[no_mangle]
pub extern "C" fn ghostty_set_window_background_blur(_app: AppHandlePtr, _window: *mut c_void) {}

/// `ghostty_benchmark_cli` (ghostty.h:1307). Benchmarks are not compiled into
/// the library build; upstream returns false when unavailable.
#[no_mangle]
pub extern "C" fn ghostty_benchmark_cli(_bench: *const c_char, _allocator: *const c_char) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_reports_pinned_version() {
        let info = ghostty_info();
        assert_eq!(info.version_len, 9);
        assert_eq!(unsafe { std::ffi::CStr::from_ptr(info.version) }, c"1.4.1-dev");
    }

    #[test]
    fn string_free_roundtrip() {
        let s = StringS::from_str("hello");
        assert_eq!(s.len, 5);
        assert!(s.sentinel);
        ghostty_string_free(s);
    }
}
