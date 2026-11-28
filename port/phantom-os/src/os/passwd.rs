// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/passwd.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Passwd database lookup for the default shell and home directory (Linux).

use std::ffi::CStr;
use std::os::raw::{c_char, c_int};

/// Entry retrieved from the passwd API. Only the fields we care about.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entry {
    pub shell: Option<String>,
    pub home: Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The passwd lookup failed or no entry was found.
    LookupFailed,
}

/// glibc/Linux `struct passwd` (x86_64 layout).
#[repr(C)]
struct Passwd {
    pw_name: *mut c_char,
    pw_passwd: *mut c_char,
    pw_uid: u32,
    pw_gid: u32,
    pw_gecos: *mut c_char,
    pw_dir: *mut c_char,
    pw_shell: *mut c_char,
}

extern "C" {
    fn getuid() -> u32;
    fn getpwuid_r(
        uid: u32,
        pwd: *mut Passwd,
        buf: *mut c_char,
        buflen: usize,
        result: *mut *mut Passwd,
    ) -> c_int;
}

unsafe fn c_string(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    CStr::from_ptr(ptr).to_str().ok().map(str::to_string)
}

/// Get the passwd entry for the currently executing user.
pub fn get(buf: &mut [u8]) -> Result<Entry, Error> {
    let mut pw: Passwd = unsafe { std::mem::zeroed() };
    let mut pw_ptr: *mut Passwd = std::ptr::null_mut();
    let res = unsafe {
        getpwuid_r(
            getuid(),
            &mut pw,
            buf.as_mut_ptr() as *mut c_char,
            buf.len(),
            &mut pw_ptr,
        )
    };
    if res != 0 || pw_ptr.is_null() {
        return Ok(Entry::default());
    }

    let mut result = Entry::default();

    // In flatpak the sandbox entry is mostly empty, so ask the host instead.
    if super::flatpak::is_flatpak() {
        let name = unsafe { c_string(pw.pw_name) }.unwrap_or_default();
        if let Some(entry) = super::flatpak::getent_passwd(&name, buf) {
            return Ok(entry);
        }
    }

    result.shell = unsafe { c_string(pw.pw_shell) };
    result.home = unsafe { c_string(pw.pw_dir) };
    result.name = unsafe { c_string(pw.pw_name) };
    Ok(result)
}

/// Seam helper retained from T-0006: default shell of the current user.
pub fn shell() -> Option<String> {
    let mut buf = [0u8; 1024];
    get(&mut buf).ok().and_then(|entry| entry.shell)
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: anonymous test in passwd.zig:142
    #[test]
    fn passwd_get_entry() {
        let mut arena = [0u8; 4096];
        let entry = get(&mut arena).unwrap();
        assert!(entry.shell.is_some());
        assert!(entry.home.is_some());
    }
}
