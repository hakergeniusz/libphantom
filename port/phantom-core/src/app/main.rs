// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 port of upstream/src/main.zig's app entrypoint seam. The exe-entrypoint
//! switch is a build-seam: Rust binaries use their own `fn main`, so this module
//! keeps the re-export shape and the compile-smoke test only.

/// Mirrors upstream `main.zig:16` (`pub const main = entrypoint.main`).
/// The concrete entrypoint lives in `main_ghostty` in the upstream build.
pub use super::main_ghostty::main;

#[cfg(test)]
mod tests {
    // upstream test { (@ c4b980b): the anonymous block sets the testing log
    // level and force-references the entrypoint + memset override. Rust has no
    // equivalent of `std.testing.log_level` manipulation or `@import` ref-decls,
    // so the block is preserved as a compile-smoke test that names the API.
    #[test]
    fn main_entrypoint_ref_decls() {
        let _ = super::main as fn();
        let _ = std::mem::size_of::<crate::app::Message>();
        let _ = std::mem::size_of::<crate::surface::Message>();
    }
}
