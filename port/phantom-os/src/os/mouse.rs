// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/mouse.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! System-configured double-click interval (macOS-only upstream).

/// The system-configured double-click interval, if available. On Linux there
/// is no portable API for this, so upstream returns null.
pub fn click_interval() -> Option<u32> {
    None
}

/// Seam helper retained from T-0006: GTK's default double-click interval.
pub fn click_interval_duration() -> std::time::Duration {
    std::time::Duration::from_millis(click_interval().unwrap_or(400) as u64)
}
