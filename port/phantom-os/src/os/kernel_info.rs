// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/kernel_info.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Read the running kernel version from /proc on Linux.

const PATH: &str = "/proc/sys/kernel/osrelease";

pub fn get_kernel_info() -> Option<String> {
    if cfg!(not(target_os = "linux")) {
        return None;
    }
    let mut buf = [0u8; 128]; // enough to hold the kernel information
    let bytes = std::fs::read(PATH).ok()?;
    let len = bytes.len().min(buf.len());
    buf[..len].copy_from_slice(&bytes[..len]);
    let trimmed = trim_ascii_whitespace(&buf[..len]);
    Some(String::from_utf8_lossy(trimmed).into_owned())
}

fn trim_ascii_whitespace(mut input: &[u8]) -> &[u8] {
    while let Some((&first, rest)) = input.split_first() {
        if first.is_ascii_whitespace() {
            input = rest;
        } else {
            break;
        }
    }
    while let Some((&last, rest)) = input.split_last() {
        if last.is_ascii_whitespace() {
            input = rest;
        } else {
            break;
        }
    }
    input
}

/// Seam helper retained from T-0006.
pub fn get_kernel_info_string() -> String {
    get_kernel_info().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "read /proc/sys/kernel/osrelease"
    #[test]
    fn read_proc_sys_kernel_osrelease() {
        if cfg!(not(target_os = "linux")) {
            return;
        }
        let kernel_info = get_kernel_info().unwrap();
        assert!(!kernel_info.is_empty());
        assert_ne!(kernel_info, "");
    }
}
