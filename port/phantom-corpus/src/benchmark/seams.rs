// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/benchmark/ApcParser.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/CodepointWidth.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/GraphemeBreak.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/HyperlinkMap.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/IsSymbol.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/OscParser.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/ScrollbackCompression.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/ScrollbackSearch.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/ShaperRows.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/TerminalFormatter.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/TerminalParser.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/TerminalResize.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/TerminalSnapshot.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/TerminalStream.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
#![allow(unused_imports)]
//! Benchmark case structures and 1:1 test blocks whose timed region belongs to
//! another W1 area. Options, modes and test cases are ported verbatim; the
//! backend calls remain `todo!()` and the tests are `#[ignore]` until the
//! owning area card fills the corresponding phantom-vt / phantom-font bodies.

use super::harness::{Benchmark, BenchmarkFailed, RunMode, VTable};

fn read_data(path: Option<&str>) -> Option<Vec<u8>> {
    let path = path?;
    if path == "-" {
        use std::io::Read;
        let mut data = Vec::new();
        let _ = std::io::stdin().read_to_end(&mut data);
        Some(data)
    } else {
        std::fs::read(path).ok()
    }
}

// ---- src/benchmark/ApcParser.zig ----

pub mod apc_parser {
    use super::*;

    #[derive(Debug, Clone, Default)]
    pub struct Options {
        pub data: Option<String>,
    }

    #[derive(Debug)]
    pub struct ApcParser {
        pub opts: Options,
        data_f: Option<Vec<u8>>,
    }

    impl ApcParser {
        pub fn create(opts: Options) -> Result<ApcParser, BenchmarkFailed> {
            Ok(ApcParser { opts, data_f: None })
        }
        pub fn destroy(self) {}
        pub fn benchmark(&mut self) -> Benchmark<'_, ApcParser> {
            Benchmark::init(
                self,
                VTable {
                    step_fn: step,
                    setup_fn: Some(setup),
                    teardown_fn: Some(teardown),
                },
            )
        }
    }

    fn setup(ptr: &mut ApcParser) -> Result<(), BenchmarkFailed> {
        assert!(ptr.data_f.is_none());
        // The APC stream handler is owned by T-0118; no data is supplied in
        // the upstream unit test, so the step is a no-op there.
        ptr.data_f = read_data(ptr.opts.data.as_deref());
        Ok(())
    }
    fn teardown(ptr: &mut ApcParser) {
        ptr.data_f = None;
    }
    fn step(ptr: &mut ApcParser) -> Result<(), BenchmarkFailed> {
        if ptr.data_f.is_none() {
            return Ok(());
        }
        todo!("T-0118: APC handler and terminal stream bodies")
    }

    // Upstream bare-identifier test: ApcParser.
    #[test]
    #[ignore = "APC handler/terminal-stream bodies are todo!() until T-0118 lands"]
    fn apc_parser() {
        let mut impl_ = ApcParser::create(Options::default()).unwrap();
        {
            let mut bench = impl_.benchmark();
            let _ = bench.run(RunMode::Once).unwrap();
        }
        impl_.destroy();
    }
}

// ---- src/benchmark/CodepointWidth.zig ----

pub mod codepoint_width {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Mode {
        Noop,
        Wcwidth,
        Simd,
        Table,
    }

    #[derive(Debug, Clone)]
    pub struct Options {
        pub mode: Mode,
        pub data: Option<String>,
    }

    impl Default for Options {
        fn default() -> Self {
            Options { mode: Mode::Noop, data: None }
        }
    }

    #[derive(Debug)]
    pub struct CodepointWidth {
        pub opts: Options,
        data_f: Option<Vec<u8>>,
    }

    impl CodepointWidth {
        pub fn create(opts: Options) -> Result<CodepointWidth, BenchmarkFailed> {
            Ok(CodepointWidth { opts, data_f: None })
        }
        pub fn destroy(self) {}
        pub fn benchmark(&mut self) -> Benchmark<'_, CodepointWidth> {
            let step_fn: fn(&mut CodepointWidth) -> Result<(), BenchmarkFailed> = match self.opts.mode {
                Mode::Noop => step_noop,
                Mode::Wcwidth => step_wcwidth,
                Mode::Simd => step_simd,
                Mode::Table => step_table,
            };
            Benchmark::init(
                self,
                VTable {
                    step_fn,
                    setup_fn: Some(setup),
                    teardown_fn: Some(teardown),
                },
            )
        }
    }

    fn setup(ptr: &mut CodepointWidth) -> Result<(), BenchmarkFailed> {
        assert!(ptr.data_f.is_none());
        ptr.data_f = read_data(ptr.opts.data.as_deref());
        Ok(())
    }
    fn teardown(ptr: &mut CodepointWidth) {
        ptr.data_f = None;
    }
    fn step_noop(_: &mut CodepointWidth) -> Result<(), BenchmarkFailed> {
        Ok(())
    }
    fn step_wcwidth(_: &mut CodepointWidth) -> Result<(), BenchmarkFailed> {
        todo!("T-0104: unicode width table / libc wcwidth")
    }
    fn step_table(_: &mut CodepointWidth) -> Result<(), BenchmarkFailed> {
        todo!("T-0104: unicode width table")
    }
    fn step_simd(_: &mut CodepointWidth) -> Result<(), BenchmarkFailed> {
        todo!("T-0103: simd.codepointWidth")
    }

    // Upstream bare-identifier test: CodepointWidth (default mode = noop).
    #[test]
    fn codepoint_width() {
        let mut impl_ = CodepointWidth::create(Options::default()).unwrap();
        let result = impl_.benchmark().run(RunMode::Once).unwrap();
        assert_eq!(1, result.iterations);
        impl_.destroy();
    }
}

// ---- src/benchmark/GraphemeBreak.zig ----

pub mod grapheme_break {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Mode {
        Noop,
        Table,
    }
    #[derive(Debug, Clone)]
    pub struct Options {
        pub mode: Mode,
        pub data: Option<String>,
    }
    impl Default for Options {
        fn default() -> Self {
            Options { mode: Mode::Table, data: None }
        }
    }

    // Upstream bare-identifier test: GraphemeBreak.
    #[test]
    #[ignore = "unicode grapheme-break table body is todo!() until T-0104 lands"]
    fn grapheme_break() {
        let opts = Options::default();
        let _ = opts.mode;
        let _ = opts.data;
        todo!("T-0104: unicode.table / uucode grapheme BreakState")
    }
}

// ---- src/benchmark/HyperlinkMap.zig ----

pub mod hyperlink_map {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Mode {
        Lookup,
        Churn,
    }
    #[derive(Debug, Clone)]
    pub struct Options {
        pub entries: u16,
        pub load_percent: u8,
        pub loops: u16,
        pub mode: Mode,
    }
    impl Default for Options {
        fn default() -> Self {
            Options { entries: 4096, load_percent: 100, loops: 1, mode: Mode::Churn }
        }
    }

    // Upstream bare-identifier test: HyperlinkMap (both modes, 64 entries).
    #[test]
    #[ignore = "phantom-vt Page::init / hyperlink_set bodies are todo!() until A1 lands"]
    fn hyperlink_map() {
        for mode in [Mode::Lookup, Mode::Churn] {
            let opts = Options { entries: 64, mode, ..Options::default() };
            let _ = opts;
            todo!("T-0101: terminal.Page hyperlink map")
        }
    }
}

// ---- src/benchmark/IsSymbol.zig ----

pub mod is_symbol {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Mode {
        Uucode,
        Table,
    }
    #[derive(Debug, Clone)]
    pub struct Options {
        pub mode: Mode,
        pub data: Option<String>,
    }
    impl Default for Options {
        fn default() -> Self {
            Options { mode: Mode::Uucode, data: None }
        }
    }

    // Upstream bare-identifier test: IsSymbol.
    #[test]
    #[ignore = "unicode symbol table body is todo!() until T-0104 lands"]
    fn is_symbol() {
        let opts = Options::default();
        let _ = opts.mode;
        let _ = opts.data;
        todo!("T-0104: uucode.get(.is_symbol) / symbols_table")
    }
}

// ---- src/benchmark/OscParser.zig ----

pub mod osc_parser {
    use super::*;

    #[derive(Debug, Clone)]
    pub struct Options {
        pub data: Option<String>,
        pub unknown_max_bytes: usize,
    }
    impl Default for Options {
        fn default() -> Self {
            Options { data: None, unknown_max_bytes: 0 }
        }
    }

    // Upstream bare-identifier test: OscParser.
    #[test]
    #[ignore = "phantom-vt::osc::Parser body is todo!() until T-0118 lands"]
    fn osc_parser() {
        let opts = Options::default();
        let _ = opts.unknown_max_bytes;
        todo!("T-0118: osc.Parser::init/reset/next/end")
    }
}

// ---- src/benchmark/ScrollbackCompression.zig ----

pub mod scrollback_compression {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Mode {
        Noop,
        Compress,
        Incremental,
        Restore,
        Report,
    }
    #[derive(Debug, Clone)]
    pub struct Options {
        pub mode: Mode,
        pub terminal_rows: u16,
        pub terminal_cols: u16,
        pub max_scrollback: usize,
        pub data: Option<String>,
    }
    impl Default for Options {
        fn default() -> Self {
            Options {
                mode: Mode::Compress,
                terminal_rows: 80,
                terminal_cols: 120,
                max_scrollback: 10_000_000,
                data: None,
            }
        }
    }

    // Upstream bare-identifier test: ScrollbackCompression.
    #[test]
    #[ignore = "Terminal/PageList bodies are todo!() until A1 lands"]
    fn scrollback_compression() {
        let opts = Options::default();
        let _ = opts;
        todo!("T-0102: Terminal::init / PageList::compress")
    }

    // Upstream test: "ScrollbackCompression restores cold terminal pages".
    #[test]
    #[ignore = "Terminal/PageList bodies are todo!() until A1 lands"]
    fn scrollback_compression_restores_cold_terminal_pages() {
        let opts = Options {
            mode: Mode::Restore,
            terminal_rows: 4,
            terminal_cols: 215,
            max_scrollback: 1_000_000,
            data: None,
        };
        let _ = opts;
        // Upstream feeds 256 x "aaaa\r\n" through the VT stream, compresses
        // cold history, visits every node through `Node.page`, then verifies
        // the same compressed-page count on a second explicit pass.
        todo!("T-0102: Terminal::vtStream / PageList::compress / Node::page")
    }

    // Upstream test: "ScrollbackCompression drains incremental compression steps".
    #[test]
    #[ignore = "Terminal/PageList bodies are todo!() until A1 lands"]
    fn scrollback_compression_drains_incremental_compression_steps() {
        let opts = Options {
            mode: Mode::Incremental,
            terminal_rows: 4,
            terminal_cols: 215,
            max_scrollback: 1_000_000,
            data: None,
        };
        let _ = opts;
        // 256 x "aaaa\r\n"; compress(.drain) then restore and compress(.full)
        // and expect identical memoryStats().
        todo!("T-0102: PageList::compress(.drain) and memoryStats()")
    }
}

// ---- src/benchmark/ScrollbackSearch.zig ----

pub mod scrollback_search {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Mode {
        Noop,
        Typing,
        Report,
    }
    #[derive(Debug, Clone)]
    pub struct Options {
        pub mode: Mode,
        pub needle: String,
        pub compress: bool,
        pub terminal_rows: u16,
        pub terminal_cols: u16,
        pub max_scrollback: usize,
        pub data: Option<String>,
    }
    impl Default for Options {
        fn default() -> Self {
            Options {
                mode: Mode::Typing,
                needle: "error".to_string(),
                compress: false,
                terminal_rows: 80,
                terminal_cols: 120,
                max_scrollback: 50_000_000,
                data: None,
            }
        }
    }

    // Upstream bare-identifier test: ScrollbackSearch.
    #[test]
    #[ignore = "Terminal/ScreenSearch bodies are todo!() until A1 lands"]
    fn scrollback_search() {
        let opts = Options::default();
        let _ = opts;
        todo!("T-0102: Terminal / ScreenSearch")
    }

    // Upstream test: "ScrollbackSearch finds matches in scrollback".
    #[test]
    #[ignore = "Terminal/ScreenSearch bodies are todo!() until A1 lands"]
    fn scrollback_search_finds_matches_in_scrollback() {
        let opts = Options {
            terminal_rows: 4,
            terminal_cols: 40,
            max_scrollback: 1_000_000,
            ..Options::default()
        };
        let _ = opts;
        // 1000 x "an error here\r\n"; search("error") -> 1000 matches, feeds > 0.
        todo!("T-0102: ScreenSearch::init/tick/feed/matchesLen")
    }
}

// ---- src/benchmark/ShaperRows.zig ----

pub mod shaper_rows {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Mode {
        Runs,
        Shape,
    }
    #[derive(Debug, Clone)]
    pub struct Options {
        pub mode: Mode,
        pub terminal_rows: u16,
        pub terminal_cols: u16,
        pub iterations: u32,
        pub data: Option<String>,
    }
    impl Default for Options {
        fn default() -> Self {
            Options {
                mode: Mode::Shape,
                terminal_rows: 80,
                terminal_cols: 120,
                iterations: 200,
                data: None,
            }
        }
    }

    // Upstream bare-identifier test: ShaperRows.
    #[test]
    #[ignore = "font Library/Shaper and Terminal bodies are todo!() until A9/A1 land"]
    fn shaper_rows() {
        let opts = Options::default();
        let _ = opts;
        todo!("T-0110: font.Library/Collection/Shaper + T-0102: Terminal")
    }
}

// ---- src/benchmark/TerminalFormatter.zig ----

pub mod terminal_formatter {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Formatter {
        Screen,
        Terminal,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Emit {
        Plain,
        Vt,
        Html,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Region {
        Screen,
        Active,
        History,
    }
    #[derive(Debug, Clone)]
    pub struct Options {
        pub formatter: Formatter,
        pub emit: Emit,
        pub region: Region,
        pub loops: u32,
        pub pin_map: bool,
        pub terminal_rows: u16,
        pub terminal_cols: u16,
    }
    impl Default for Options {
        fn default() -> Self {
            Options {
                formatter: Formatter::Screen,
                emit: Emit::Plain,
                region: Region::Screen,
                loops: 1,
                pin_map: false,
                terminal_rows: 80,
                terminal_cols: 120,
            }
        }
    }

    // Upstream bare-identifier test: TerminalFormatter.
    #[test]
    #[ignore = "Terminal/formatter bodies are todo!() until A1 lands"]
    fn terminal_formatter() {
        let opts = Options::default();
        let _ = opts;
        todo!("T-0102: Terminal + formatter")
    }

    // Upstream test: "TerminalFormatter roundtrip".
    #[test]
    #[ignore = "Terminal/formatter bodies are todo!() until A1 lands"]
    fn terminal_formatter_roundtrip() {
        let opts = Options { terminal_rows: 4, terminal_cols: 8, ..Options::default() };
        let _ = opts;
        todo!("T-0102: formatter roundtrip mode")
    }

    // Upstream test: "TerminalFormatter terminal roundtrip".
    #[test]
    #[ignore = "Terminal/formatter bodies are todo!() until A1 lands"]
    fn terminal_formatter_terminal_roundtrip() {
        let opts = Options {
            formatter: Formatter::Terminal,
            terminal_rows: 4,
            terminal_cols: 8,
            ..Options::default()
        };
        let _ = opts;
        todo!("T-0102: terminal formatter roundtrip mode")
    }

    // Upstream test: "TerminalFormatter formats all emit formats and regions".
    #[test]
    #[ignore = "Terminal/formatter bodies are todo!() until A1 lands"]
    fn terminal_formatter_formats_all_emit_formats_and_regions() {
        for formatter in [Formatter::Screen, Formatter::Terminal] {
            for emit in [Emit::Plain, Emit::Vt, Emit::Html] {
                for region in [Region::Screen, Region::Active, Region::History] {
                    let opts = Options {
                        formatter,
                        emit,
                        region,
                        loops: 1,
                        pin_map: false,
                        terminal_rows: 4,
                        terminal_cols: 8,
                    };
                    let _ = opts;
                }
            }
        }
        todo!("T-0102: all formatter emit formats and regions")
    }

    // Upstream test: "TerminalFormatter pin map".
    #[test]
    #[ignore = "Terminal/formatter bodies are todo!() until A1 lands"]
    fn terminal_formatter_pin_map() {
        for formatter in [Formatter::Screen, Formatter::Terminal] {
            let opts = Options {
                formatter,
                pin_map: true,
                loops: 1,
                terminal_rows: 4,
                terminal_cols: 8,
                ..Options::default()
            };
            let _ = opts;
        }
        todo!("T-0102: formatter pin map")
    }
}

// ---- src/benchmark/TerminalParser.zig ----

pub mod terminal_parser {
    use super::*;

    #[derive(Debug, Clone, Default)]
    pub struct Options {
        pub data: Option<String>,
    }

    #[derive(Debug)]
    pub struct TerminalParser {
        pub opts: Options,
        data_f: Option<Vec<u8>>,
    }

    impl TerminalParser {
        pub fn create(opts: Options) -> Result<TerminalParser, BenchmarkFailed> {
            Ok(TerminalParser { opts, data_f: None })
        }
        pub fn destroy(self) {}
        pub fn benchmark(&mut self) -> Benchmark<'_, TerminalParser> {
            Benchmark::init(
                self,
                VTable {
                    step_fn: step,
                    setup_fn: Some(setup),
                    teardown_fn: Some(teardown),
                },
            )
        }
    }

    fn setup(ptr: &mut TerminalParser) -> Result<(), BenchmarkFailed> {
        assert!(ptr.data_f.is_none());
        ptr.data_f = read_data(ptr.opts.data.as_deref());
        Ok(())
    }
    fn teardown(ptr: &mut TerminalParser) {
        ptr.data_f = None;
    }
    #[inline(never)]
    fn parse_all(p: &mut phantom_vt::Parser, data: &[u8]) {
        for c in data {
            let _ = p.next(*c);
        }
    }
    fn step(ptr: &mut TerminalParser) -> Result<(), BenchmarkFailed> {
        let data = match ptr.data_f.take() {
            Some(data) => data,
            None => return Ok(()),
        };
        let mut p = phantom_vt::Parser::init();
        parse_all(&mut p, &data);
        ptr.data_f = Some(data);
        Ok(())
    }

    // Upstream bare-identifier test: TerminalParser (no data -> noop step).
    #[test]
    fn terminal_parser() {
        let mut impl_ = TerminalParser::create(Options::default()).unwrap();
        let result = impl_.benchmark().run(RunMode::Once).unwrap();
        assert_eq!(1, result.iterations);
        impl_.destroy();
    }
}

// ---- src/benchmark/TerminalResize.zig ----

pub mod terminal_resize {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Mode {
        Noop,
        Cols,
        ColsNoReflow,
        Rows,
        Both,
    }
    #[derive(Debug, Clone)]
    pub struct Options {
        pub mode: Mode,
        pub loops: u32,
        pub terminal_rows: u16,
        pub terminal_cols: u16,
        pub fill_lines: u32,
        pub scrollback_bytes: usize,
        pub data: Option<String>,
    }

    // Upstream bare-identifier test: TerminalResize (rows=10, cols=20,
    // fill-lines=50); ping-pongs between sizes through Terminal::resize.
    #[test]
    #[ignore = "Terminal::init/resize/vtStream bodies are todo!() until A1 lands"]
    fn terminal_resize() {
        let opts = Options {
            mode: Mode::Cols,
            loops: 1,
            terminal_rows: 10,
            terminal_cols: 20,
            fill_lines: 50,
            scrollback_bytes: 50_000_000,
            data: None,
        };
        let _ = opts;
        todo!("T-0102: Terminal::resize reflow")
    }
}

// ---- src/benchmark/TerminalSnapshot.zig ----

pub mod terminal_snapshot {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Mode {
        Decode,
        DecodeReady,
        Report,
    }
    #[derive(Debug, Clone)]
    pub struct Options {
        pub mode: Mode,
        pub terminal_rows: u16,
        pub terminal_cols: u16,
        pub kitty_images: usize,
        pub kitty_width: u16,
        pub kitty_height: u16,
    }

    // Upstream bare-identifier test: TerminalSnapshot.
    #[test]
    #[ignore = "Terminal/snapshot bodies are todo!() until A1 lands"]
    fn terminal_snapshot() {
        todo!("T-0102: Terminal + snapshot encode/decode")
    }

    // Upstream test: "TerminalSnapshot decode round trip".
    #[test]
    #[ignore = "Terminal/snapshot bodies are todo!() until A1 lands"]
    fn terminal_snapshot_decode_round_trip() {
        let opts = Options {
            mode: Mode::Decode,
            terminal_rows: 4,
            terminal_cols: 8,
            kitty_images: 0,
            kitty_width: 0,
            kitty_height: 0,
        };
        let _ = opts;
        todo!("T-0102: snapshot decode round trip")
    }

    // Upstream test: "TerminalSnapshot report".
    #[test]
    #[ignore = "Terminal/snapshot bodies are todo!() until A1 lands"]
    fn terminal_snapshot_report() {
        let opts = Options {
            mode: Mode::Report,
            terminal_rows: 4,
            terminal_cols: 8,
            kitty_images: 0,
            kitty_width: 0,
            kitty_height: 0,
        };
        let _ = opts;
        todo!("T-0102: snapshot report")
    }

    // Upstream test: "TerminalSnapshot kitty images round trip".
    #[test]
    #[ignore = "Terminal/snapshot/kitty bodies are todo!() until A1/T-0118 land"]
    fn terminal_snapshot_kitty_images_round_trip() {
        let opts = Options {
            mode: Mode::Decode,
            terminal_rows: 4,
            terminal_cols: 8,
            kitty_images: 3,
            kitty_width: 4,
            kitty_height: 4,
        };
        let _ = opts;
        todo!("T-0102: snapshot kitty image round trip")
    }

    // Upstream test: "TerminalSnapshot decode READY prefix".
    #[test]
    #[ignore = "Terminal/snapshot bodies are todo!() until A1 lands"]
    fn terminal_snapshot_decode_ready_prefix() {
        let opts = Options {
            mode: Mode::DecodeReady,
            terminal_rows: 4,
            terminal_cols: 8,
            kitty_images: 0,
            kitty_width: 0,
            kitty_height: 0,
        };
        let _ = opts;
        todo!("T-0102: snapshot decode READY prefix")
    }
}

// ---- src/benchmark/TerminalStream.zig ----

pub mod terminal_stream {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum GraphemeWidth {
        Legacy,
        Unicode,
    }
    #[derive(Debug, Clone)]
    pub struct Options {
        pub terminal_rows: u16,
        pub terminal_cols: u16,
        pub grapheme_width: GraphemeWidth,
        pub scrollback_max_bytes: usize,
        pub continuation_enabled: bool,
        pub continuation_max_bytes: usize,
        pub osc_unknown_max_bytes: usize,
        pub data: Option<String>,
    }
    impl Default for Options {
        fn default() -> Self {
            Options {
                terminal_rows: 80,
                terminal_cols: 120,
                grapheme_width: GraphemeWidth::Legacy,
                scrollback_max_bytes: 10_000,
                continuation_enabled: false,
                continuation_max_bytes: 1024 * 1024,
                osc_unknown_max_bytes: 0,
                data: None,
            }
        }
    }

    // Upstream bare-identifier test: TerminalStream (3 instances: default,
    // continuation-enabled, unicode grapheme width; asserts the unicode mode).
    #[test]
    #[ignore = "Terminal/TerminalStream bodies are todo!() until A1 lands"]
    fn terminal_stream() {
        let default_opts = Options::default();
        let tracked_opts = Options { continuation_enabled: true, ..Options::default() };
        let unicode_opts = Options { grapheme_width: GraphemeWidth::Unicode, ..Options::default() };
        let _ = (default_opts, tracked_opts, unicode_opts);
        todo!("T-0102: Terminal::init / TerminalStream + mode 2027")
    }
}
