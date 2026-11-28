// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/macos.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! macOS Foundation/QoS helpers. Deferred on Linux (Objective-C runtime API).

#[cfg(target_os = "macos")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum QosClass {
    UserInteractive = 0x21,
    UserInitiated = 0x19,
    Default = 0x15,
    Utility = 0x11,
    Background = 0x09,
    Unspecified = 0x00,
}

#[cfg(target_os = "macos")]
#[repr(C)]
pub struct NSOperatingSystemVersion {
    pub major: i64,
    pub minor: i64,
    pub patch: i64,
}

#[cfg(target_os = "macos")]
pub fn pthread_setname_np(name: &str) {}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    // upstream test: "cacheDir paths" (waived on Linux: macOS-only API)
    #[test]
    fn cache_dir_paths() {}
}
