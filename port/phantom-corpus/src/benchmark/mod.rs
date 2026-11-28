// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/benchmark/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! A16 benchmark scaffolding (upstream `src/benchmark`).

pub mod harness;
pub mod lz4;
pub mod page_compression;
pub mod seams;

// Flat re-exports mirroring `src/benchmark/main.zig:1-17`.
pub use harness::Benchmark;
pub use page_compression::PageCompression;
pub use seams::apc_parser::ApcParser;
pub use seams::codepoint_width::CodepointWidth;
pub use seams::grapheme_break::Options as GraphemeBreakOptions;
pub use seams::hyperlink_map::Options as HyperlinkMapOptions;
pub use seams::is_symbol::Options as IsSymbolOptions;
pub use seams::osc_parser::Options as OscParserOptions;
pub use seams::scrollback_compression::Options as ScrollbackCompressionOptions;
pub use seams::scrollback_search::Options as ScrollbackSearchOptions;
pub use seams::shaper_rows::Options as ShaperRowsOptions;
pub use seams::terminal_formatter::Options as TerminalFormatterOptions;
pub use seams::terminal_parser::TerminalParser;
pub use seams::terminal_resize::Options as TerminalResizeOptions;
pub use seams::terminal_snapshot::Options as TerminalSnapshotOptions;
pub use seams::terminal_stream::Options as TerminalStreamOptions;

#[cfg(test)]
mod tests {
    // Upstream anonymous test: `test { refAllDecls(@This()) }` in main.zig.
    #[test]
    fn benchmark_ref_all_decls() {
        let _ = std::any::type_name::<super::Benchmark<'_, super::page_compression::PageCompression>>();
        let _ = std::any::type_name::<super::harness::RunMode>();
        let _ = std::any::type_name::<super::harness::RunResult>();
        let _ = std::any::type_name::<super::lz4::HashTable>();
        let _ = std::any::type_name::<super::ApcParser>();
        let _ = std::any::type_name::<super::CodepointWidth>();
        let _ = std::any::type_name::<super::TerminalParser>();
        let _ = std::any::type_name::<super::PageCompression>();
    }
}
