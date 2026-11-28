// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminfo/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Package terminfo provides functionality related to terminfo/termcap files.
//!
//! At the time of writing this comment, the focus is on generating terminfo
//! files so that we can maintain our terminfo in Zig instead of hand-writing
//! the archaic (imo) terminfo format by hand. But eventually we may want to
//! extract this into a more full-featured library on its own.

pub mod ghostty;
pub mod source;

pub use ghostty::{ghostty, version};
pub use source::{Capability, Source, StaticStringMap, Value};

#[cfg(test)]
mod tests {
    // upstream test (bare block): `@import("std").testing.refAllDecls(@This())`
    // (@ c4b980bff796ec248a395241593779c5bfa08a29). Rust has no refAllDecls;
    // naming every public item gives the same compile-time coverage (D11 s8).
    #[test]
    fn ref_all_decls() {
        let _ = super::ghostty.names;
        let _ = super::version;
        let _: fn(&super::Source, &mut dyn std::io::Write) -> std::io::Result<()> = super::Source::encode;
        let _: fn(&super::Source) -> super::StaticStringMap = super::Source::xtgettcapMap;
        let _ = std::mem::size_of::<super::Capability>();
        let _ = std::mem::size_of::<super::Value>();
        let _ = std::mem::size_of::<super::StaticStringMap>();
    }
}
