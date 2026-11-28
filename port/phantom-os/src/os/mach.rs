// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/mach.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! macOS Mach virtual-memory tags. Deferred on Linux (platform-specific API).

#[cfg(target_os = "macos")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum VMTag {
    ApplicationSpecific1 = 240,
    ApplicationSpecific2 = 241,
    ApplicationSpecific3 = 242,
    ApplicationSpecific4 = 243,
    ApplicationSpecific5 = 244,
    ApplicationSpecific6 = 245,
    ApplicationSpecific7 = 246,
    ApplicationSpecific8 = 247,
    ApplicationSpecific9 = 248,
    ApplicationSpecific10 = 249,
    ApplicationSpecific11 = 250,
    ApplicationSpecific12 = 251,
    ApplicationSpecific13 = 252,
    ApplicationSpecific14 = 253,
    ApplicationSpecific15 = 254,
    ApplicationSpecific16 = 255,
}

#[cfg(target_os = "macos")]
impl VMTag {
    /// Equivalent to the C macro VM_MAKE_TAG(tag).
    pub fn make(self) -> i32 {
        ((self as u32) << 24) as i32
    }
}

/// Seam helper retained from T-0006: only meaningful on macOS.
#[cfg(target_os = "macos")]
pub fn task_self() -> u32 {
    0
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    // upstream test: "VMTag.make" (waived on Linux: macOS-only API)
    #[test]
    fn vmtag_make() {
        assert_eq!(VMTag::ApplicationSpecific1.make(), (240u32 << 24) as i32);
    }
}
