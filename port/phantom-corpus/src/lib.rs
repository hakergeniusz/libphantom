// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! A16 misc: synthetic corpus generators and benchmark scaffolding.
//! Mirrors `upstream/src/synthetic` and `upstream/src/benchmark` at the pinned sha.

pub mod benchmark;
pub mod bytes;
pub mod cli;
pub mod generator;
pub mod kitty;
pub mod osc;
pub mod prng;
pub mod url_encoding;
pub mod utf8;
pub mod writer;

// Flat re-exports mirroring `src/synthetic/main.zig:16-22`.
pub use bytes::Bytes;
pub use generator::Generator;
pub use kitty::Kitty;
pub use osc::Osc;
pub use utf8::Utf8;

/// Upstream test: anonymous `test { refAllDecls(@This()) }` in
/// `src/synthetic/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29`.
#[cfg(test)]
mod synthetic_api_tests {
    use super::*;

    #[test]
    fn synthetic_ref_all_decls() {
        let _ = std::any::type_name::<Generator<'_>>();
        let _ = std::any::type_name::<Bytes>();
        let _ = std::any::type_name::<Utf8>();
        let _ = std::any::type_name::<Kitty>();
        let _ = std::any::type_name::<Osc>();
        let _ = std::any::type_name::<cli::ascii::Ascii>();
        let _ = std::any::type_name::<cli::erase::Erase>();
        let _ = std::any::type_name::<cli::hyperlink::Hyperlink>();
        let _ = std::any::type_name::<cli::kitty::KittyCli>();
        let _ = std::any::type_name::<cli::osc::OscCli>();
        let _ = std::any::type_name::<cli::styled::Styled>();
        let _ = std::any::type_name::<cli::utf8::Utf8Cli>();
    }
}
