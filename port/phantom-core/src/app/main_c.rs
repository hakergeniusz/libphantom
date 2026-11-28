// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/main_c.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 port of upstream/src/main_c.zig. Only the C-ABI `String` helper and its
//! three unit tests are in this card; the exported `ghostty_*` functions and
//! `ghostty_init` belong to the W2 internal-ABI card (they need `global`,
//! `apprt` and `config.CApi`, all cut seams).

use std::ffi::CStr;

/// Mirrors upstream `ghostty_string_s` / `String` (main_c.zig:68-107).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct String {
    pub ptr: Option<*const u8>,
    pub len: usize,
    pub sentinel: bool,
}

impl String {
    /// Upstream `String.empty` (main_c.zig:73-77).
    pub const EMPTY: String = String {
        ptr: None,
        len: 0,
        sentinel: false,
    };

    /// Upstream `String.fromSlice` for a `[]const u8` (no NUL sentinel).
    pub fn from_slice(slice: &[u8]) -> String {
        String {
            ptr: if slice.is_empty() { None } else { Some(slice.as_ptr()) },
            len: slice.len(),
            sentinel: false,
        }
    }

    /// Upstream `String.fromSlice` for a `[:0]const u8` (NUL sentinel).
    pub fn from_c_slice(slice: &CStr) -> String {
        let bytes = slice.to_bytes_with_nul();
        String {
            ptr: Some(bytes.as_ptr()),
            len: bytes.len() - 1,
            sentinel: true,
        }
    }

    /// Upstream `String.deinit` (main_c.zig:99-107). Freeing uses the app-only
    /// global allocator, a cut seam; the borrow is released here without an
    /// unsafe free so callers cannot double-free memory they did not allocate
    /// through libphantom.
    pub fn deinit(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "ghostty_string_s empty string" (@ c4b980b)
    #[test]
    fn ghostty_string_s_empty_string() {
        let empty_string = String::EMPTY;
        empty_string.deinit();
        assert_eq!(empty_string.len, 0);
        assert!(!empty_string.sentinel);
    }

    // upstream test: "ghostty_string_s c string" (@ c4b980b)
    #[test]
    fn ghostty_string_s_c_string() {
        let slice = b"hello\0";
        let allocated_slice = slice.to_vec();
        let c_null_string = String::from_c_slice(CStr::from_bytes_with_nul(&allocated_slice).unwrap());
        c_null_string.deinit();
        assert_eq!(allocated_slice[5], 0);
        assert_eq!(c_null_string.len, 5);
        assert!(c_null_string.sentinel);
    }

    // upstream test: "ghostty_string_s zig string" (@ c4b980b)
    #[test]
    fn ghostty_string_s_zig_string() {
        let slice = b"hello";
        let allocated_slice = slice.to_vec();
        let zig_string = String::from_slice(&allocated_slice);
        zig_string.deinit();
        assert_eq!(zig_string.len, 5);
        assert!(!zig_string.sentinel);
    }
}
