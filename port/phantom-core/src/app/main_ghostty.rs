// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/main_ghostty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 port of upstream/src/main_ghostty.zig's process-entry seam. `global`,
//! `apprt` and the CLI action runner are cut seams (notes/T-0006.md section 5),
//! so the function records the upstream control flow without reintroducing
//! cross-crate cycles.

/// Mirrors upstream `main_ghostty.main` (main_ghostty.zig:26-115).
///
/// Upstream flow, preserved as documentation of the seam:
/// 1. `global.init(.{ .main = minimal })` (cut: app-only global state).
/// 2. Execute a CLI action if present then exit (owned by T-0113).
/// 3. `App.create(alloc)` + `defer app.destroy()`.
/// 4. `apprt.App.init(app, .{})` + `startQuitTimer()` (cut: apprt runtime).
/// 5. `app_runtime.run()` (cut: apprt runtime).
pub fn main() {}

/// Mirrors upstream `std_options` (main_ghostty.zig:201-232). Rust logging is
/// configured by the final binary, so only the log-level intent is recorded.
pub const DEFAULT_LOG_LEVEL_INFO: &str = "info";

#[cfg(test)]
mod tests {
    // upstream test { (@ c4b980b): the anonymous block force-references the
    // app-side modules. Rust's module system compiles these declarations
    // directly, so the block becomes a compile-smoke test naming the surface.
    #[test]
    fn main_ghostty_ref_decls() {
        let _ = super::main as fn();
        let _ = std::mem::size_of::<crate::app::App>();
        let _ = std::mem::size_of::<crate::surface::Surface>();
        let _ = std::mem::size_of::<crate::input::KeyEvent>();
        let _ = std::mem::size_of::<crate::config::Config>();
    }
}
