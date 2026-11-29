// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/ScreenSet.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/mouse.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/size_report.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/dnd.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/sys.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/build_options.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/lib.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/compress.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/tmux.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/search.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/cursor.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/xt_checksum.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/color.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/selection_codepoints.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/lib_vt.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Terminal object + vt façade (T-0102). Root: upstream `src/terminal/main.zig`;
//! public vt root: upstream `src/lib_vt.zig`. `src/terminal.zig` does not exist
//! at this pin.

// T-0163e: self-contained Terminal state-machine bodies for the upstream
// 14000-15999 test region (declaration seams stay untouched).
pub mod region_body;

// T-0173: print/plainString + scroll/resize/reflow + erase/insert/delete bodies.
pub mod function_cluster;

// T-0184: DECRQSS response payload; the returned slice borrows only the buffer.
pub mod decrqss;

// T-0180: upstream Terminal.zig charset/saved-cursor blocks unlocked by the
// terminal-owned charset state.
#[cfg(test)]
mod charset_state_tests;

// W6 wave-2: 1:1 IL/DL and modal-screen blocks (Terminal.zig).
#[cfg(test)]
mod cursor_grid_tests;

/// Upstream `Terminal.zig:46` tabstop interval.
const TABSTOP_INTERVAL: usize = 8;

// ---------------------------------------------------------------------------
// build_options.zig
// ---------------------------------------------------------------------------

pub mod build_options {
    //! Mirrors upstream `src/terminal/build_options.zig`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Artifact {
        Ghostty,
        Lib,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Options {
        pub artifact: Artifact,
        pub oniguruma: bool,
        pub simd: bool,
        pub slow_runtime_safety: bool,
        pub c_abi: bool,
        pub features: Features,
        pub version: Version,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Version {
        pub major: usize,
        pub minor: usize,
        pub patch: usize,
        pub pre: Option<&'static str>,
        pub build: Option<&'static str>,
    }

    /// Whether the Kitty graphics feature is effectively enabled: upstream
    /// force-disables it on freestanding targets (no timestamps available).
    pub fn kitty_graphics(opts: Options, freestanding: bool) -> bool {
        if freestanding {
            return false;
        }
        opts.features.kitty_graphics
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct UnknownFeature;

    /// Optional features for lib artifacts. Field order mirrors the upstream
    /// packed struct declaration order.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Features {
        pub snapshot: bool,
        pub formatter: bool,
        pub selection: bool,
        pub search: bool,
        pub render_state: bool,
        pub input_encode: bool,
        pub color: bool,
        pub grid_introspection: bool,
        pub glyph_protocol: bool,
        pub kitty_graphics: bool,
    }

    impl Default for Features {
        fn default() -> Self {
            Self {
                snapshot: true,
                formatter: true,
                selection: true,
                search: true,
                render_state: true,
                input_encode: true,
                color: true,
                grid_introspection: true,
                glyph_protocol: true,
                kitty_graphics: true,
            }
        }
    }

    impl Features {
        /// Field names in declaration order, mirroring the upstream
        /// `inline for (@typeInfo(Features).@"struct".field_names)` loops.
        pub const NAMES: [&'static str; 10] = [
            "snapshot",
            "formatter",
            "selection",
            "search",
            "render_state",
            "input_encode",
            "color",
            "grid_introspection",
            "glyph_protocol",
            "kitty_graphics",
        ];

        pub fn get(&self, name: &str) -> bool {
            match name {
                "snapshot" => self.snapshot,
                "formatter" => self.formatter,
                "selection" => self.selection,
                "search" => self.search,
                "render_state" => self.render_state,
                "input_encode" => self.input_encode,
                "color" => self.color,
                "grid_introspection" => self.grid_introspection,
                "glyph_protocol" => self.glyph_protocol,
                "kitty_graphics" => self.kitty_graphics,
                _ => unreachable!("unknown feature field"),
            }
        }

        pub fn set(&mut self, name: &str, value: bool) {
            match name {
                "snapshot" => self.snapshot = value,
                "formatter" => self.formatter = value,
                "selection" => self.selection = value,
                "search" => self.search = value,
                "render_state" => self.render_state = value,
                "input_encode" => self.input_encode = value,
                "color" => self.color = value,
                "grid_introspection" => self.grid_introspection = value,
                "glyph_protocol" => self.glyph_protocol = value,
                "kitty_graphics" => self.kitty_graphics = value,
                _ => unreachable!("unknown feature field"),
            }
        }

        /// `Features.parse`: comma/space separated `+feature`/`-feature`
        /// modifications applied on top of the default (all enabled) set.
        pub fn parse(list: &str) -> Result<Features, UnknownFeature> {
            let mut result = Features::default();
            for raw in list.split(|c| c == ',' || c == ' ') {
                if raw.is_empty() {
                    continue;
                }
                let (name, enable) = match raw.as_bytes()[0] {
                    b'+' => (&raw[1..], true),
                    b'-' => (&raw[1..], false),
                    _ => (raw, true),
                };
                if name.is_empty() {
                    return Err(UnknownFeature);
                }
                if name == "all" {
                    for field in Self::NAMES {
                        result.set(field, enable);
                    }
                    continue;
                }
                let mut found = false;
                for field in Self::NAMES {
                    if eql_name(name, field) {
                        result.set(field, enable);
                        found = true;
                    }
                }
                if !found {
                    return Err(UnknownFeature);
                }
            }
            Ok(result)
        }
    }

    /// Feature name equality where '-' in the input matches '_' in the field.
    fn eql_name(input: &str, name: &str) -> bool {
        if input.len() != name.len() {
            return false;
        }
        input
            .bytes()
            .zip(name.bytes())
            .all(|(a, b)| (if a == b'-' { b'_' } else { a }) == b)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        // upstream test: "parse" (@ pinned sha)
        #[test]
        fn parse() {
            let none = Features {
                snapshot: false,
                formatter: false,
                selection: false,
                search: false,
                render_state: false,
                input_encode: false,
                color: false,
                grid_introspection: false,
                glyph_protocol: false,
                kitty_graphics: false,
            };

            assert_eq!(Features::default(), Features::parse("").unwrap());
            assert_eq!(
                Features {
                    snapshot: false,
                    ..Features::default()
                },
                Features::parse("-snapshot").unwrap()
            );
            assert_eq!(
                Features {
                    snapshot: false,
                    formatter: false,
                    ..Features::default()
                },
                Features::parse("-snapshot,+render_state,-formatter,color").unwrap()
            );

            assert_eq!(none, Features::parse("-all").unwrap());
            assert_eq!(Features::default(), Features::parse("-all,+all").unwrap());
            let mut render_only = none;
            render_only.render_state = true;
            assert_eq!(render_only, Features::parse("-all,+render-state").unwrap());

            assert_eq!(
                Features {
                    input_encode: false,
                    grid_introspection: false,
                    ..Features::default()
                },
                Features::parse("-input-encode,-grid_introspection").unwrap()
            );
            assert_eq!(
                Features::default(),
                Features::parse("-snapshot,+snapshot").unwrap()
            );

            assert!(Features::parse("bogus").is_err());
            assert!(Features::parse("-snapshot,-").is_err());
        }

        // upstream anonymous test `{ _ = Options.Features; }` (@ pinned sha)
        #[test]
        fn build_options_ref_all_decls() {
            let _ = Options::default;
            let _ = Features::NAMES;
        }
    }

    impl Default for Options {
        fn default() -> Self {
            Self {
                artifact: Artifact::Lib,
                oniguruma: false,
                simd: true,
                slow_runtime_safety: false,
                c_abi: false,
                features: Features::default(),
                version: Version {
                    major: 1,
                    minor: 0,
                    patch: 3,
                    pre: Some("dev"),
                    build: None,
                },
            }
        }
    }
}

// ---------------------------------------------------------------------------
// lib.zig (C-enum conversion helpers)
// ---------------------------------------------------------------------------

pub mod lib_ {
    //! Mirrors upstream `src/terminal/lib.zig`. Rust has no `@typeInfo` on a
    //! generic parameter, so the set of legal discriminants is supplied by the
    //! `CEnum` trait; the conversion algorithm itself is 1:1 with upstream.
    pub trait CEnum: Copy + Eq {
        const VALUES: &'static [i64];
        fn from_int(value: i64) -> Option<Self>;
        fn to_int(self) -> i64;
    }

    /// `lib.enumFromC`: convert a value that came from C, rejecting values
    /// outside the exhaustive enum's legal set.
    pub fn enum_from_c<E: CEnum>(value: i64) -> Option<E> {
        let values = E::VALUES;
        if values.is_empty() {
            return None;
        }
        let min = *values.iter().min().unwrap();
        let max = *values.iter().max().unwrap();
        if value < min || value > max {
            return None;
        }
        let span = max - min + 1;
        if span == values.len() as i64 {
            return E::from_int(value);
        }
        if span > 1024 {
            return E::from_int(value);
        }
        if !values.iter().any(|&v| v == value) {
            return None;
        }
        E::from_int(value)
    }

    /// `lib.enumFromPtr`: read through a typed pointer without interpreting an
    /// out-of-range integer as the exhaustive enum first.
    pub fn enum_from_ptr<E: CEnum>(ptr: &E) -> Option<E> {
        enum_from_c(ptr.to_int())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn check<E: CEnum + std::fmt::Debug>(reference: fn(i64) -> Option<E>) {
            let values = E::VALUES;
            let min = *values.iter().min().unwrap();
            let max = *values.iter().max().unwrap();
            let mut i = min - 2;
            while i <= max + 2 {
                assert_eq!(reference(i), enum_from_c::<E>(i), "value {i}");
                i += 1;
            }
            for int in [i64::MIN, i64::MAX] {
                assert_eq!(reference(int), enum_from_c::<E>(int));
            }
        }

        macro_rules! test_enum {
            ($modname:ident, $name:ident, $($variant:ident = $v:literal),+ $(,)?) => {
                mod $modname {
                    use super::*;
                    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
                    enum $name { $($variant = $v),+ }
                    impl CEnum for $name {
                        const VALUES: &'static [i64] = &[$($v as i64),+];
                        fn from_int(value: i64) -> Option<Self> {
                            match value { $($v => Some(Self::$variant)),+, _ => None }
                        }
                        fn to_int(self) -> i64 { self as i64 }
                    }
                    fn reference(value: i64) -> Option<$name> {
                        match value { $($v => Some($name::$variant)),+, _ => None }
                    }
                    pub fn run() { super::check::<$name>(reference); }
                }
            };
        }

        test_enum!(contiguous, Contiguous, a = 0, b = 1, c = 2, d = 3);
        test_enum!(negative, Negative, a = -2, b = -1, c = 0, d = 1);
        test_enum!(sparse, Sparse, a = 1, b = 3, c = 4, d = 10);
        test_enum!(wide, Wide, a = -3, b = 5000);
        test_enum!(single, Single, a = 7);
        test_enum!(byte, Byte, a = 0, b = 254, c = 255);

        // upstream test: "enumFromC matches std.enums.fromInt" (@ pinned sha)
        #[test]
        fn enum_from_c_matches_reference() {
            contiguous::run();
            negative::run();
            sparse::run();
            wide::run();
            single::run();
            byte::run();
        }
    }
}

// ---------------------------------------------------------------------------
// mouse.zig
// ---------------------------------------------------------------------------

pub mod mouse {
    //! Mirrors upstream `src/terminal/mouse.zig`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Event {
        None,
        X10,
        Normal,
        Button,
        Any,
    }

    /// True if this event sends motion events (1002 / 1003).
    pub fn event_sends_motion(event: Event) -> bool {
        event == Event::Button || event == Event::Any
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Format {
        X10,
        Utf8,
        Sgr,
        Urxvt,
        SgrPixels,
    }

    /// Kept in sync with `ghostty_cursor_shape_e` (upstream comment).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(i32)]
    pub enum Shape {
        Default = 0,
        ContextMenu = 1,
        Help = 2,
        Pointer = 3,
        Progress = 4,
        Wait = 5,
        Cell = 6,
        Crosshair = 7,
        Text = 8,
        VerticalText = 9,
        Alias = 10,
        Copy = 11,
        Move = 12,
        NoDrop = 13,
        NotAllowed = 14,
        Grab = 15,
        Grabbing = 16,
        AllScroll = 17,
        ColResize = 18,
        RowResize = 19,
        NResize = 20,
        EResize = 21,
        SResize = 22,
        WResize = 23,
        NeResize = 24,
        NwResize = 25,
        SeResize = 26,
        SwResize = 27,
        EwResize = 28,
        NsResize = 29,
        NeswResize = 30,
        NwseResize = 31,
        ZoomIn = 32,
        ZoomOut = 33,
    }

    impl Shape {
        pub fn from_string(v: &str) -> Option<Shape> {
            STRING_MAP
                .iter()
                .find(|(key, _)| *key == v)
                .map(|(_, shape)| *shape)
        }
    }

    /// Upstream `std.StaticStringMap(Shape).initComptime`: W3C names first,
    /// then xterm/foot aliases.
    static STRING_MAP: &[(&str, Shape)] = &[
        ("default", Shape::Default),
        ("context-menu", Shape::ContextMenu),
        ("help", Shape::Help),
        ("pointer", Shape::Pointer),
        ("progress", Shape::Progress),
        ("wait", Shape::Wait),
        ("cell", Shape::Cell),
        ("crosshair", Shape::Crosshair),
        ("text", Shape::Text),
        ("vertical-text", Shape::VerticalText),
        ("alias", Shape::Alias),
        ("copy", Shape::Copy),
        ("move", Shape::Move),
        ("no-drop", Shape::NoDrop),
        ("not-allowed", Shape::NotAllowed),
        ("grab", Shape::Grab),
        ("grabbing", Shape::Grabbing),
        ("all-scroll", Shape::AllScroll),
        ("col-resize", Shape::ColResize),
        ("row-resize", Shape::RowResize),
        ("n-resize", Shape::NResize),
        ("e-resize", Shape::EResize),
        ("s-resize", Shape::SResize),
        ("w-resize", Shape::WResize),
        ("ne-resize", Shape::NeResize),
        ("nw-resize", Shape::NwResize),
        ("se-resize", Shape::SeResize),
        ("sw-resize", Shape::SwResize),
        ("ew-resize", Shape::EwResize),
        ("ns-resize", Shape::NsResize),
        ("nesw-resize", Shape::NeswResize),
        ("nwse-resize", Shape::NwseResize),
        ("zoom-in", Shape::ZoomIn),
        ("zoom-out", Shape::ZoomOut),
        ("left_ptr", Shape::Default),
        ("question_arrow", Shape::Help),
        ("hand", Shape::Pointer),
        ("left_ptr_watch", Shape::Progress),
        ("watch", Shape::Wait),
        ("cross", Shape::Crosshair),
        ("xterm", Shape::Text),
        ("dnd-link", Shape::Alias),
        ("dnd-copy", Shape::Copy),
        ("dnd-move", Shape::Move),
        ("dnd-no-drop", Shape::NoDrop),
        ("crossed_circle", Shape::NotAllowed),
        ("hand1", Shape::Grab),
        ("right_side", Shape::EResize),
        ("top_side", Shape::NResize),
        ("top_right_corner", Shape::NeResize),
        ("top_left_corner", Shape::NwResize),
        ("bottom_side", Shape::SResize),
        ("bottom_right_corner", Shape::SeResize),
        ("bottom_left_corner", Shape::SwResize),
        ("left_side", Shape::WResize),
        ("fleur", Shape::AllScroll),
    ];

    #[cfg(test)]
    mod tests {
        use super::*;

        // upstream test: "ghostty.h MouseShape" (@ pinned sha). Upstream skips
        // this test when artifact == .lib; the vt crate is the .lib artifact.
        #[test]
        #[ignore = "upstream: SkipZigTest when build_options.artifact == .lib (app-only header parity)"]
        fn ghostty_h_mouse_shape() {
            for (i, _) in STRING_MAP.iter().enumerate().take(0) {
                let _ = i;
            }
            assert_eq!(Shape::from_string("default"), Some(Shape::Default));
        }

        // upstream test: "cursor shape from string" (@ pinned sha)
        #[test]
        fn cursor_shape_from_string() {
            assert_eq!(Shape::Default, Shape::from_string("default").unwrap());
        }

        // upstream anonymous test `{ compat_testing.refAllDeclsRecursive(@This()); }` (@ pinned sha)
        #[test]
        fn mouse_ref_all_decls() {
            let _ = Event::None;
            let _ = Format::X10;
            let _ = Shape::ZoomOut;
            assert!(event_sends_motion(Event::Button));
            assert!(!event_sends_motion(Event::Normal));
        }
    }
}

// ---------------------------------------------------------------------------
// dnd.zig
// ---------------------------------------------------------------------------

pub mod dnd {
    //! Mirrors upstream `src/terminal/dnd.zig` (native drag and drop).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(i32)]
    pub enum Operation {
        None = 0,
        Copy = 1,
        Move = 2,
    }

    /// `packed struct(u32) { copy: bool, move: bool, _padding: u30 }`.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    #[repr(transparent)]
    pub struct Operations(u32);

    impl Operations {
        pub const COPY: u32 = 1 << 0;
        pub const MOVE: u32 = 1 << 1;
        pub fn copy(self) -> bool {
            self.0 & Self::COPY != 0
        }
        pub fn move_(self) -> bool {
            self.0 & Self::MOVE != 0
        }
        pub fn from_bits(bits: u32) -> Operations {
            Operations(bits)
        }
        pub fn bits(self) -> u32 {
            self.0
        }
    }

    /// A list of MIME types, borrowed from the terminal.
    #[derive(Debug, Clone, Copy)]
    pub struct MimeList<'a> {
        pub bytes: &'a [u8],
        pub separator: u8,
    }

    impl<'a> Default for MimeList<'a> {
        fn default() -> Self {
            Self {
                bytes: b"",
                separator: b' ',
            }
        }
    }

    impl<'a> MimeList<'a> {
        pub fn iterator(self) -> impl Iterator<Item = &'a [u8]> + 'a {
            self.bytes
                .split(move |&b| b == self.separator)
                .filter(|s| !s.is_empty())
        }

        pub fn count(self) -> usize {
            self.iterator().count()
        }
    }

    #[derive(Debug, Clone)]
    pub enum DropEvent {
        Registration {
            accepting: bool,
            mimes: MimeList<'static>,
        },
        Acceptance {
            operation: Operation,
            mimes: MimeList<'static>,
        },
        DataRequest {
            id: u32,
            mime_index: u32,
            mime: String,
        },
        Concluded(Operation),
    }

    #[derive(Debug, Clone, Copy)]
    pub struct Position {
        pub cell_x: u32,
        pub cell_y: u32,
        pub pixel_x: i32,
        pub pixel_y: i32,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(i32)]
    pub enum DropError {
        Io = 0,
        NotFound = 1,
        Denied = 2,
        TooLarge = 3,
        OutOfMemory = 4,
    }

    #[derive(Debug, Clone)]
    pub enum DropInput<'a> {
        Move(Motion<'a>),
        Leave,
        Drop(Motion<'a>),
        Data { id: u32, bytes: &'a [u8] },
        End(u32),
        Fail { id: u32, reason: DropError },
    }

    #[derive(Debug, Clone)]
    pub struct Motion<'a> {
        pub position: Position,
        pub operations: Operations,
        pub mimes: Vec<&'a [u8]>,
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        // upstream test: "MimeList iterates either separator" (@ pinned sha)
        #[test]
        fn mime_list_iterates_either_separator() {
            let spaced = MimeList {
                bytes: b"text/plain image/png ",
                separator: b' ',
            };
            assert_eq!(2, spaced.count());
            let nul = MimeList {
                bytes: b"text/plain\0",
                separator: 0,
            };
            let mut it = nul.iterator();
            assert_eq!(b"text/plain", it.next().unwrap());
            assert!(it.next().is_none());
            assert_eq!(0, MimeList::default().count());
        }
    }
}

// ---------------------------------------------------------------------------
// size_report.zig
// ---------------------------------------------------------------------------

pub mod size_report {
    //! Mirrors upstream `src/terminal/size_report.zig`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Style {
        Mode2048,
        Csi14T,
        Csi16T,
        Csi18T,
        Csi19T,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Size {
        pub rows: crate::page::CellCountInt,
        pub columns: crate::page::CellCountInt,
        pub cell_width: u32,
        pub cell_height: u32,
    }

    fn width_pixels(s: Size) -> u64 {
        s.columns as u64 * s.cell_width as u64
    }

    fn height_pixels(s: Size) -> u64 {
        s.rows as u64 * s.cell_height as u64
    }

    /// Encode a terminal size report sequence. Mirrors the upstream
    /// `writer.print` calls exactly (including the uppercase ESC in 48;...t).
    pub fn encode(style: Style, size: Size) -> String {
        match style {
            Style::Mode2048 => format!(
                "\x1B[48;{};{};{};{}t",
                size.rows,
                size.columns,
                height_pixels(size),
                width_pixels(size)
            ),
            Style::Csi14T => format!("\x1b[4;{};{}t", height_pixels(size), width_pixels(size)),
            Style::Csi16T => format!("\x1b[6;{};{}t", size.cell_height, size.cell_width),
            Style::Csi18T => format!("\x1b[8;{};{}t", size.rows, size.columns),
            Style::Csi19T => format!("\x1b[9;{};{}t", size.rows, size.columns),
        }
    }

    fn test_size() -> Size {
        Size {
            rows: 24,
            columns: 80,
            cell_width: 9,
            cell_height: 18,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn encode_mode_2048() {
            assert_eq!(
                "\x1B[48;24;80;432;720t",
                encode(Style::Mode2048, test_size())
            );
        }
        #[test]
        fn encode_csi_14_t() {
            assert_eq!("\x1b[4;432;720t", encode(Style::Csi14T, test_size()));
        }
        #[test]
        fn encode_csi_16_t() {
            assert_eq!("\x1b[6;18;9t", encode(Style::Csi16T, test_size()));
        }
        #[test]
        fn encode_csi_18_t() {
            assert_eq!("\x1b[8;24;80t", encode(Style::Csi18T, test_size()));
        }
        #[test]
        fn encode_csi_19_t() {
            assert_eq!("\x1b[9;24;80t", encode(Style::Csi19T, test_size()));
        }
        #[test]
        fn encode_max_values_for_all_fields() {
            let max_size = Size {
                rows: u16::MAX,
                columns: u16::MAX,
                cell_width: u32::MAX,
                cell_height: u32::MAX,
            };
            let cases = [
                (
                    Style::Mode2048,
                    "\x1B[48;65535;65535;281470681677825;281470681677825t",
                ),
                (Style::Csi14T, "\x1b[4;281470681677825;281470681677825t"),
                (Style::Csi16T, "\x1b[6;4294967295;4294967295t"),
                (Style::Csi18T, "\x1b[8;65535;65535t"),
                (Style::Csi19T, "\x1b[9;65535;65535t"),
            ];
            for (style, expected) in cases {
                assert_eq!(expected, encode(style, max_size));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// selection_codepoints.zig (data only, no upstream tests)
// ---------------------------------------------------------------------------

pub mod selection_codepoints {
    //! Mirrors upstream `src/terminal/selection_codepoints.zig`.
    pub const DEFAULT_WORD_BOUNDARIES: [u32; 20] = [
        0,
        b' ' as u32,
        b'\t' as u32,
        b'\'' as u32,
        b'"' as u32,
        0x2502,
        b'`' as u32,
        b'|' as u32,
        b':' as u32,
        b';' as u32,
        b',' as u32,
        b'(' as u32,
        b')' as u32,
        b'[' as u32,
        b']' as u32,
        b'{' as u32,
        b'}' as u32,
        b'<' as u32,
        b'>' as u32,
        b'$' as u32,
    ];
    pub const DEFAULT_LINE_WHITESPACE: [u32; 3] = [0, b' ' as u32, b'\t' as u32];
}

// ---------------------------------------------------------------------------
// Terminal object / root aliases (existing public API preserved)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceAttributeReq {
    Primary,
    Secondary,
    Tertiary,
    KittyKeyboard,
    ModeReport,
}

/// Embedder-facing cursor shape (upstream `mouse.Shape` as used by the stream
/// action seam). The full W3C + xterm/foot set is in `mouse::Shape`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MouseShape {
    Default,
    Text,
    Pointer,
    Crosshair,
    NotAllowed,
    Grab,
    Grabbing,
    Wait,
    Progress,
    Help,
    Cell,
    Custom(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeReportStyle {
    Csi,
    Xtwinops,
}

/// Stable-Rust stand-in for upstream `std.mem.Allocator` (`Terminal.gpa`).
/// Rust `Vec` owns its allocations, so this type exists only to keep the
/// upstream seam visible to body cards; OOM fault injection is waived (D11).
#[derive(Debug, Clone, Copy, Default)]
pub struct Allocator;

/// Upstream `xt_checksum.Flags`: `packed struct(u5)`. In safe Rust the five
/// fields stay named and in declaration order; no `#[repr]` is added because
/// the type never crosses the C ABI (D11).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct XtChecksumFlags {
    pub positive: bool,
    pub no_attributes: bool,
    pub no_trim: bool,
    pub undrawn: bool,
    pub full: bool,
}

/// Upstream `color.DynamicRGB` (color.zig:439).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicRGB {
    pub r#override: Option<crate::screen::Rgb>,
    pub default: Option<crate::screen::Rgb>,
}

impl DynamicRGB {
    /// Upstream `DynamicRGB.unset`.
    pub const UNSET: DynamicRGB = DynamicRGB {
        r#override: None,
        default: None,
    };

    pub fn get(self) -> Option<crate::screen::Rgb> {
        self.r#override.or(self.default)
    }

    pub fn set(&mut self, color: crate::screen::Rgb) {
        self.r#override = Some(color);
    }

    pub fn reset(&mut self) {
        self.r#override = None;
    }
}

impl Default for DynamicRGB {
    fn default() -> Self {
        Self::UNSET
    }
}

/// Upstream `glyph.Glossary` (apc/glyph.zig) is already ported under the
/// stream module; expose it under the terminal seam name for body cards.
pub type GlyphGlossary = crate::stream::apc_glyph_glossary::Glossary;

/// Upstream `kitty.dnd.State`, allocated only while a client accepts drops.
/// The protocol payload is in `crate::osc::KittyDndProtocol`; this is the
/// terminal-owned registration state.
#[derive(Debug, Clone, Default)]
pub struct KittyDndState {
    pub accepting: bool,
}

/// Upstream `ansi.semantic_prompt.Redraw` default (`.true`).
pub type ShellRedraw = crate::stream::osc_semantic_prompt::Redraw;

/// Upstream `Terminal.Flags`: `packed struct` kept field-for-field, in order.
/// No `#[repr]` is added: the struct is internal terminal state, not an ABI
/// type, and Rust has no bit-packed named `bool` fields (D11).
#[derive(Debug, Clone, Copy)]
pub struct Flags {
    pub shell_redraws_prompt: ShellRedraw,
    pub modify_other_keys_2: bool,
    pub mouse_event: mouse::Event,
    pub mouse_format: mouse::Format,
    pub mouse_shift_capture: MouseShiftCapture,
    pub xt_checksum: XtChecksumFlags,
    pub focused: bool,
    pub visible: bool,
    pub resize_pull_scrollback: bool,
    pub password_input: bool,
    pub selection_scroll: bool,
    pub search_viewport_dirty: bool,
    pub dirty: Dirty,
}

impl Default for Flags {
    fn default() -> Self {
        Flags {
            shell_redraws_prompt: ShellRedraw::True,
            modify_other_keys_2: false,
            mouse_event: mouse::Event::None,
            mouse_format: mouse::Format::X10,
            mouse_shift_capture: MouseShiftCapture::Null,
            xt_checksum: XtChecksumFlags::default(),
            focused: true,
            visible: true,
            resize_pull_scrollback: true,
            password_input: false,
            selection_scroll: false,
            search_viewport_dirty: false,
            dirty: Dirty::default(),
        }
    }
}

/// Upstream `enum(u2) { null, false, true }` for XTSHIFTESCAPE.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MouseShiftCapture {
    #[default]
    Null,
    False,
    True,
}

#[derive(Debug, Clone)]
pub struct Colors {
    pub background: DynamicRGB,
    pub foreground: DynamicRGB,
    pub cursor: DynamicRGB,
    pub palette: crate::screen::color::DynamicPalette,
}

impl Default for Colors {
    fn default() -> Self {
        Colors {
            background: DynamicRGB::UNSET,
            foreground: DynamicRGB::UNSET,
            cursor: DynamicRGB::UNSET,
            palette: crate::screen::color::DynamicPalette::default(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct TerminalCursor {
    pub is_default: bool,
    pub default_style: crate::screen::CursorStyle,
    pub default_blink: Option<bool>,
}

// ---- T-0180: saved-cursor / charset / text-pen state ----
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream stores these on `Screen`; this seam stores them on `Terminal`
// because screen.rs/page.rs belong to sibling cards. State is one set per
// screen key so the primary/alternate distinction is preserved.

/// Mirrors upstream `Screen.CharsetState` (Screen.zig charset fields).
#[derive(Debug, Clone)]
pub struct CharsetState {
    pub charsets: [crate::stream::Charset; 4],
    pub gl: crate::stream::CharsetSlot,
    pub gr: crate::stream::CharsetSlot,
    pub single_shift: Option<crate::stream::CharsetSlot>,
}

impl Default for CharsetState {
    /// Upstream `Screen.CharsetState` defaults (Screen.zig:221-231): every
    /// slot starts as UTF-8, GL is G0 and GR is G2. T-0187 restores the G2 GR
    /// default so 8-bit codepoints keep using an unmapped table after only
    /// G0/G1 are reconfigured with SCS.
    fn default() -> CharsetState {
        CharsetState {
            charsets: [
                crate::stream::Charset::Utf8,
                crate::stream::Charset::Utf8,
                crate::stream::Charset::Utf8,
                crate::stream::Charset::Utf8,
            ],
            gl: crate::stream::CharsetSlot::G0,
            gr: crate::stream::CharsetSlot::G2,
            single_shift: None,
        }
    }
}

impl CharsetState {
    fn index(slot: crate::stream::CharsetSlot) -> usize {
        match slot {
            crate::stream::CharsetSlot::G0 => 0,
            crate::stream::CharsetSlot::G1 => 1,
            crate::stream::CharsetSlot::G2 => 2,
            crate::stream::CharsetSlot::G3 => 3,
        }
    }
    pub fn set(&mut self, slot: crate::stream::CharsetSlot, set: crate::stream::Charset) {
        self.charsets[Self::index(slot)] = set;
    }
    /// Upstream `printCell` charset selection; single-shift is consumed once.
    pub fn take_for_print(&mut self, c: u32) -> crate::stream::Charset {
        if let Some(slot) = self.single_shift.take() {
            return self.charsets[Self::index(slot)];
        }
        let slot = if c >= 0x80 { self.gr } else { self.gl };
        self.charsets[Self::index(slot)]
    }
}

/// Mirrors upstream `Screen.SavedCursor` on the T-0180 terminal seam.
#[derive(Debug, Clone)]
pub struct SavedCursorState {
    pub x: crate::page::CellCountInt,
    pub y: u32,
    pub style: crate::screen::CursorStyle,
    /// Upstream `Screen.Cursor.style` (text pen) saved by DECSC.
    pub style_id: crate::screen::StyleId,
    pub protected: bool,
    pub pending_wrap: bool,
    pub origin: bool,
    pub charset: CharsetState,
}

impl Default for SavedCursorState {
    fn default() -> SavedCursorState {
        SavedCursorState {
            x: 0,
            y: 0,
            style: crate::screen::CursorStyle::Block,
            style_id: crate::screen::default_id,
            protected: false,
            pending_wrap: false,
            origin: false,
            charset: CharsetState::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Options {
    pub cols: crate::page::CellCountInt,
    pub rows: crate::page::CellCountInt,
    pub max_scrollback_bytes: Option<usize>,
    pub max_scrollback_lines: Option<usize>,
    pub colors: Colors,
    pub default_modes: crate::stream::ModePacked,
    pub default_cursor_style: crate::screen::CursorStyle,
    pub default_cursor_blink: Option<bool>,
    pub kitty_image_storage_limit: usize,
}

impl Default for Options {
    /// Upstream `Terminal.Options` field defaults (Terminal.zig:281-328). The
    /// lib artifact uses the conservative 10 MB Kitty storage limit.
    fn default() -> Self {
        Options {
            cols: 80,
            rows: 24,
            max_scrollback_bytes: Some(10_000),
            max_scrollback_lines: None,
            colors: Colors::default(),
            default_modes: crate::stream::ModePacked::default(),
            default_cursor_style: crate::screen::CursorStyle::Block,
            default_cursor_blink: Some(false),
            kitty_image_storage_limit: 10 * 1000 * 1000,
        }
    }
}

/// Upstream `Terminal.Dirty` (Terminal.zig:233): terminal-level renderer
/// flags, distinct from `crate::screen::Dirty`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dirty {
    pub palette: bool,
    pub reverse_colors: bool,
    pub clear: bool,
    pub preedit: bool,
    pub glyph_glossary: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct ScrollingRegion {
    pub top: usize,
    pub bottom: usize,
    pub left: usize,
    pub right: usize,
}

/// Upstream `Resize` (Terminal.zig:4930). `cell_size_px` is `null` when the
/// caller only changes the cell grid, so pixel geometry is preserved.
#[derive(Debug, Clone, Copy, Default)]
pub struct CellSizePx {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Resize {
    pub cols: crate::page::CellCountInt,
    pub rows: crate::page::CellCountInt,
    pub cell_size_px: Option<CellSizePx>,
}

#[derive(Debug)]
pub enum Error {
    InvalidValue,
    OutOfMemory,
    Io,
}

pub struct PasteRequest {
    pub data: Vec<u8>,
    pub source: PasteSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteSource {
    Clipboard,
    Selection,
}

#[derive(Debug, Clone, Copy)]
pub struct PasteError;

#[derive(Debug, Clone)]
pub enum SemanticPrompt {
    None,
    Prompt(String),
    Suggestion(String),
}

#[derive(Debug, Clone)]
pub struct UnknownSequence {
    pub name: String,
    pub params: Vec<u16>,
}

#[derive(Debug, Clone, Copy)]
/// Upstream `xt_checksum.Request` (xt_checksum.zig:66-73). The page number
/// is ignored by this core, which has a single active page.
pub struct XtChecksumRequest {
    pub id: u16,
    pub top: u16,
    pub left: u16,
    pub bottom: u16,
    pub right: u16,
}

/// Upstream `Terminal` (Terminal.zig:48-165). Fields are kept in upstream
/// declaration order; safe-Rust stand-ins replace Zig pointers/allocators
/// (D2/D11) without changing names or semantics.
pub struct Terminal {
    pub screens: ScreenSet,
    pub status_display: crate::stream::ansi::StatusDisplay,
    pub tabstops: crate::screen::tabstops::Tabstops,
    pub rows: crate::page::CellCountInt,
    pub cols: crate::page::CellCountInt,
    pub width_px: u32,
    pub height_px: u32,
    pub scrolling_region: ScrollingRegion,
    pub pwd: Vec<u8>,
    pub title: Vec<u8>,
    pub colors: Colors,
    pub previous_char: Option<u32>,
    pub modes: crate::stream::ModeState,
    pub cursor: TerminalCursor,
    pub default_xt_checksum: XtChecksumFlags,
    pub mouse_shape: mouse::Shape,
    pub glyph_glossary: GlyphGlossary,
    pub kitty_dnd: Option<KittyDndState>,
    pub flags: Flags,
    /// T-0180: charset invocation state (upstream `Screen.charset`).
    pub charset: CharsetState,
    /// T-0180: one DECSC save slot per screen (upstream `Screen.saved_cursor`).
    pub saved_cursors: [Option<SavedCursorState>; 2],
    /// T-0180: terminal-level stand-in for the active text pen style ID
    /// (upstream `Screen.Cursor.style_id`, owned by a sibling card).
    pub text_pen_style: crate::screen::StyleId,
}

impl Default for Terminal {
    fn default() -> Self {
        Terminal {
            screens: ScreenSet::default(),
            status_display: crate::stream::ansi::StatusDisplay::Main,
            tabstops: crate::screen::tabstops::Tabstops::init(80, 8).unwrap(),
            rows: 24,
            cols: 80,
            width_px: 0,
            height_px: 0,
            scrolling_region: ScrollingRegion {
                top: 0,
                bottom: 23,
                left: 0,
                right: 79,
            },
            pwd: Vec::new(),
            title: Vec::new(),
            colors: Colors::default(),
            previous_char: None,
            modes: crate::stream::ModeState::default(),
            cursor: TerminalCursor {
                is_default: true,
                default_style: crate::screen::CursorStyle::Block,
                default_blink: None,
            },
            default_xt_checksum: XtChecksumFlags::default(),
            mouse_shape: mouse::Shape::Text,
            glyph_glossary: GlyphGlossary::empty(),
            kitty_dnd: None,
            flags: Flags::default(),
            charset: CharsetState::default(),
            saved_cursors: [None, None],
            text_pen_style: crate::screen::default_id,
        }
    }
}

impl Terminal {
    /// Upstream `Terminal.init` (Terminal.zig:344-393). The zero-dimension
    /// check runs before any allocation. Rust `Vec`/`Box` own their memory, so
    /// `Allocator` is only carried forward for callers (D11); fallible setup
    /// maps `AllocError::OutOfMemory` to `Error::OutOfMemory`.
    pub fn init(opts: Options) -> Result<Terminal, Error> {
        let cols = opts.cols;
        let rows = opts.rows;
        if cols == 0 || rows == 0 {
            return Err(Error::InvalidValue);
        }

        let screens = ScreenSet::init(crate::screen::ScreenOptions {
            cols,
            rows,
            max_scrollback_bytes: opts.max_scrollback_bytes,
            max_scrollback_lines: opts.max_scrollback_lines,
            kitty_image_storage_limit: opts.kitty_image_storage_limit,
        })?;
        let tabstops = crate::screen::tabstops::Tabstops::init(cols as usize, TABSTOP_INTERVAL)
            .map_err(|_| Error::OutOfMemory)?;

        let mut result = Terminal {
            cols,
            rows,
            screens,
            tabstops,
            status_display: crate::stream::ansi::StatusDisplay::Main,
            scrolling_region: ScrollingRegion {
                top: 0,
                bottom: rows as usize - 1,
                left: 0,
                right: cols as usize - 1,
            },
            pwd: Vec::new(),
            title: Vec::new(),
            colors: opts.colors,
            modes: crate::stream::ModeState {
                values: opts.default_modes,
                default: opts.default_modes,
                ..Default::default()
            },
            cursor: TerminalCursor {
                is_default: true,
                default_style: opts.default_cursor_style,
                default_blink: opts.default_cursor_blink,
            },
            // Upstream `Options.default_xt_checksum` is absent from the T-0168
            // Rust seam (terminal.rs:1026-1036); the default flags apply (D11).
            ..Default::default()
        };
        result.flags.xt_checksum = result.default_xt_checksum;
        result.apply_default_cursor_style();
        Ok(result)
    }

    /// Upstream `Terminal.deinit` (Terminal.zig:395-404). Rust drops owned
    /// buffers automatically; the explicit clears mirror the upstream release
    /// order. `self.* = undefined` has no safe-Rust equivalent for `&mut self`
    /// (D11), so fields are reset to their empty/default state instead.
    pub fn deinit(&mut self) {
        self.glyph_glossary.clear_and_free();
        self.kitty_dnd = None; // owned registration: drop releases it (D11)
        self.pwd.clear();
        self.title.clear();
        // Rust `Vec`s (screens, pages, tabstops, palette) release on drop;
        // upstream's `self.* = undefined` has no safe borrow analogue (D11).
    }

    /// Upstream `setCursorStyle(.default)` has no direct Rust equivalent:
    /// `screen::CursorStyle` has no `Default` variant (the `ansi::CursorStyle`
    /// seam does). Apply the configured defaults directly instead.
    fn apply_default_cursor_style(&mut self) {
        self.cursor.is_default = true;
        let blink = self.cursor.default_blink.unwrap_or(true);
        self.modes.set(crate::stream::Mode::cursor_blinking, blink);
        if let Some(screen) = self.screens.activeScreenMut() {
            screen.cursor.style = self.cursor.default_style;
        }
    }

    /// Upstream `Terminal.vtStream` (Terminal.zig:420). A fresh stream with
    /// fresh parser state; callers that need state across writes must keep
    /// the returned stream (upstream documents the same).
    pub fn vtStream(&mut self) -> TerminalStream<'_> {
        TerminalStream::init(self.vtHandler())
    }
    /// Upstream `Terminal.vtHandler` (Terminal.zig:428).
    pub fn vtHandler(&mut self) -> crate::stream::TerminalHandler<'_> {
        crate::stream::TerminalHandler::init(self)
    }
    /// Upstream `Terminal.print` (Terminal.zig:1893).
    pub fn print(&mut self, c: u32) -> Result<(), Error> {
        self.fc_print(c)
    }
    /// Upstream `Terminal.printString` (Terminal.zig:553).
    pub fn printString(&mut self, str: &str) -> Result<(), Error> {
        self.fc_print_string(str)
    }
    /// Upstream `Terminal.printRepeat` (Terminal.zig:569).
    pub fn printRepeat(&mut self, count: usize) -> Result<(), Error> {
        self.fc_print_repeat(count)
    }
    /// Upstream `Terminal.printSlice` (Terminal.zig:608). Upstream documents
    /// the batched fast paths as semantically identical to scalar `print`.
    pub fn printSlice(&mut self, cps: &[u32]) -> Result<(), Error> {
        self.fc_print_slice(cps)
    }
    pub fn carriageReturn(&mut self) {
        self.fc_carriage_return()
    }
    pub fn linefeed(&mut self) -> Result<(), Error> {
        self.fc_linefeed()
    }
    pub fn backspace(&mut self) {
        self.fc_backspace()
    }
    pub fn cursorUp(&mut self, count: usize) {
        self.fc_cursor_up(count)
    }
    pub fn cursorDown(&mut self, count: usize) {
        self.fc_cursor_down(count)
    }
    pub fn cursorRight(&mut self, count: usize) {
        self.fc_cursor_right(count)
    }
    pub fn cursorLeft(&mut self, count: usize) {
        self.fc_cursor_left(count)
    }
    /// Upstream `Terminal.saveCursor` (Terminal.zig:2703). T-0180: state is
    /// now owned by the terminal seam, one slot per screen (D11 relocation).
    pub fn saveCursor(&mut self) {
        let idx = self.screens.active_key.index();
        let Some(screen) = self.screens.activeScreen() else { return };
        self.saved_cursors[idx] = Some(SavedCursorState {
            x: screen.cursor.x,
            y: screen.cursor.y,
            style: screen.cursor.style,
            style_id: screen.cursor.style_id,
            protected: screen.cursor.protected,
            pending_wrap: screen.cursor.pending_wrap,
            origin: self.modes.get(crate::stream::Mode::origin),
            charset: self.charset.clone(),
        });
    }
    /// Upstream `Terminal.restoreCursor` (Terminal.zig:2719). With no prior
    /// save, upstream restores the documented initial values.
    pub fn restoreCursor(&mut self) {
        let idx = self.screens.active_key.index();
        let saved = self.saved_cursors[idx].clone().unwrap_or_default();
        if let Some(screen) = self.screens.activeScreenMut() {
            screen.cursor.style = saved.style;
            screen.cursor.style_id = saved.style_id;
            screen.cursor.protected = saved.protected;
            screen.cursor.pending_wrap = saved.pending_wrap;
        }
        self.charset = saved.charset;
        self.modes.set(crate::stream::Mode::origin, saved.origin);
        let cols = self.cols as usize;
        let rows = self.rows as usize;
        let x = (saved.x as usize).min(cols.saturating_sub(1)) as crate::page::CellCountInt;
        let y = (saved.y as usize).min(rows.saturating_sub(1)) as crate::page::CellCountInt;
        // Upstream `Screen.cursorAbsolute` (Screen.zig:913) does not clear the
        // last-column flag. T-0187 removes the earlier unconditional clear so
        // DECRC restores the saved pending-wrap state (Terminal.zig:2745).
        if let Some(screen) = self.screens.activeScreenMut() {
            screen.cursorAbsolute(x, y);
        }
    }
    /// Upstream `Terminal.resize` (Terminal.zig:4972).
    pub fn resize(&mut self, size: Resize) -> Result<(), Error> {
        self.fc_resize(size)
    }
    pub fn setScrollbackMaxBytes(&mut self, max: Option<usize>) {
        self.fc_set_scrollback_max_bytes(max)
    }
    pub fn setScrollbackMaxLines(&mut self, max: Option<usize>) {
        self.fc_set_scrollback_max_lines(max)
    }
    /// Upstream `Terminal.setCursorStyle` (Terminal.zig:459-478) for the six
    /// concrete `screen::CursorStyle` values. The upstream `.default` request
    /// is applied by `apply_default_cursor_style` because the Rust seam's
    /// `screen::CursorStyle` has no `Default` variant.
    pub fn setCursorStyle(&mut self, value: crate::screen::CursorStyle) {
        use crate::screen::CursorStyle as Style;
        let (blink, style) = match value {
            Style::Block => (false, Style::Block),
            Style::BlinkBlock => (true, Style::Block),
            Style::Underline => (false, Style::Underline),
            Style::BlinkUnderline => (true, Style::Underline),
            Style::Bar => (false, Style::Bar),
            Style::BlinkBar => (true, Style::Bar),
        };
        self.cursor.is_default = false;
        self.modes.set(crate::stream::Mode::cursor_blinking, blink);
        if let Some(screen) = self.screens.activeScreenMut() {
            screen.cursor.style = style;
        }
    }

    // ---- T-0168 seam widening: declarations only, bodies belong to region cards ----

    /// Upstream `Terminal.setDefaultXtChecksum` (Terminal.zig:434-438).
    /// Like `ModeState.setDefault`, this updates both the RIS default and the
    /// current checksum variant.
    pub fn setDefaultXtChecksum(&mut self, flags: XtChecksumFlags) {
        self.default_xt_checksum = flags;
        self.flags.xt_checksum = flags;
    }
    /// Upstream `Terminal.rectXtChecksum`.
    pub fn rectXtChecksum(&self, req: XtChecksumRequest) -> u16 {
        todo!()
    }
    /// Upstream `Terminal.setDefaultCursorStyle`.
    pub fn setDefaultCursorStyle(&mut self, configured_style: crate::screen::CursorStyle) {
        self.cursor.default_style = configured_style;
        self.apply_default_cursor_style();
    }
    /// Upstream `Terminal.setDefaultCursorBlink`.
    pub fn setDefaultCursorBlink(&mut self, blink: Option<bool>) {
        self.cursor.default_blink = blink;
        self.apply_default_cursor_style();
    }
    /// Upstream Terminal.kittyGraphics (Terminal.zig:4724). Dispatches the
    /// APC command against the active Screen.kitty_images. The cursor pin is
    /// tracked here because upstream creates it inside display.
    pub fn kittyGraphics(
        &mut self,
        cmd: &crate::kitty::graphics_command::Command,
    ) -> Option<crate::kitty::graphics_command::Response> {
        use crate::kitty::graphics_storage::Geometry;
        let geometry = Geometry {
            cols: self.cols as u32,
            rows: self.rows as u32,
            width_px: self.width_px,
            height_px: self.height_px,
        };
        let Some(screen) = self.screens.activeScreenMut() else {
            return None;
        };
        let pin = screen
            .pages
            .trackPin(crate::page::Coordinate {
                x: screen.cursor.x,
                y: screen.cursor.y as u32,
            })
            .ok();
        let limits = screen.kitty_images.image_limits.clone();
        crate::kitty::graphics_exec::execute_with_pin(
            &mut screen.kitty_images,
            &limits,
            cmd,
            geometry,
            pin,
        )
    }

    /// Upstream `Terminal.gpa`: the terminal's general allocator seam.
    /// Upstream `Terminal.gpa`. Rust owns every buffer, so the allocator is a
    /// zero-sized stand-in (D11); kept so body ports can mirror call sites.
    pub fn gpa(&self) -> Allocator {
        Allocator
    }
    /// Upstream `Terminal.printSliceAscii` (Terminal.zig:617).
    pub fn printSliceAscii(&mut self, bytes: &[u8]) -> Result<(), Error> {
        self.fc_print_slice_ascii(bytes)
    }
    /// Upstream `Terminal.configureCharset`.
    pub fn configureCharset(
        &mut self,
        slot: crate::stream::charsets::CharsetSlot,
        set: crate::stream::charsets::Charset,
    ) {
        self.charset.set(slot, set);
    }
    /// Upstream `Terminal.invokeCharset` (Terminal.zig:2497).
    pub fn invokeCharset(
        &mut self,
        active: crate::stream::charsets::CharsetActiveSlot,
        slot: crate::stream::charsets::CharsetSlot,
        single: bool,
    ) {
        use crate::stream::charsets::CharsetActiveSlot as Slot;
        if single {
            // Upstream asserts active == GL; a GR single shift is ignored.
            if active == Slot::GL { self.charset.single_shift = Some(slot); }
            return;
        }
        match active {
            Slot::GL => self.charset.gl = slot,
            Slot::GR => self.charset.gr = slot,
        }
    }
    /// Upstream `Terminal.setProtectedMode` (Terminal.zig:2757):
    /// `.off` clears the active cursor's protected bit but deliberately
    /// keeps the most recent mode; ISO/DEC set both.
    pub fn setProtectedMode(&mut self, mode: crate::stream::ansi::ProtectedMode) {
        use crate::stream::ansi::ProtectedMode as P;
        if let Some(screen) = self.screens.activeScreenMut() {
            match mode {
                P::Off => screen.cursor.protected = false,
                P::Iso => {
                    screen.cursor.protected = true;
                    screen.protected_mode = P::Iso;
                }
                P::Dec => {
                    screen.cursor.protected = true;
                    screen.protected_mode = P::Dec;
                }
            }
        }
    }
    /// Upstream `Terminal.semanticPrompt` (Terminal.zig:2784). T-0180 takes
    /// the converted effect event; the fresh-line layout rule is applied on
    /// this seam. Prompt/input/output content markers live on `screen::Cursor`
    /// upstream and remain waived while sibling cards own screen.rs.
    pub fn semanticPrompt(&mut self, event: &crate::stream::SemanticPromptEvent) -> Result<(), Error> {
        match event.kind {
            crate::stream::SemanticPromptKind::PromptStart => {
                // OSC 133;A / ;N / ;P: fresh line before the prompt.
                let left = if self
                    .screens
                    .activeScreen()
                    .is_some_and(|s| s.cursor.x as usize >= self.scrolling_region.left)
                {
                    self.scrolling_region.left
                } else {
                    0
                };
                let at_left = self.screens.activeScreen().is_some_and(|s| s.cursor.x as usize == left);
                if !at_left {
                    self.carriageReturn();
                    self.index()?;
                }
                self.set_semantic_content(
                    crate::screen::body::SemanticContent::Prompt,
                    false,
                    Some(crate::stream::osc_semantic_prompt::PromptKind::Initial),
                );
            }
            crate::stream::SemanticPromptKind::InputStart => {
                self.set_semantic_content(crate::screen::body::SemanticContent::Input, false, None);
            }
            crate::stream::SemanticPromptKind::OutputStart
            | crate::stream::SemanticPromptKind::CommandEnd => {
                self.set_semantic_content(crate::screen::body::SemanticContent::Output, false, None);
            }
            crate::stream::SemanticPromptKind::Invalid => {}
        }
        Ok(())
    }
    /// Upstream `Terminal.semanticPromptFreshLine` (Terminal.zig:2905). The
    /// left-margin rule is the same one the effect-event path already used.
    fn semanticPromptFreshLine(&mut self) -> Result<(), Error> {
        let left = if self
            .screens
            .activeScreen()
            .is_some_and(|s| s.cursor.x as usize >= self.scrolling_region.left)
        {
            self.scrolling_region.left
        } else {
            0
        };
        let at_left = self
            .screens
            .activeScreen()
            .is_some_and(|s| s.cursor.x as usize == left);
        if !at_left {
            self.carriageReturn();
            self.index()?;
        }
        Ok(())
    }

    /// Upstream `Screen.cursorSetSemanticContent` (Screen.zig:2920). The
    /// `Screen.semantic_prompt.seen` flag has no Rust owner; the cursor fields
    /// and the page row's semantic-prompt tag are translated 1:1.
    fn set_semantic_content(
        &mut self,
        content: crate::screen::body::SemanticContent,
        clear_eol: bool,
        prompt_kind: Option<crate::stream::osc_semantic_prompt::PromptKind>,
    ) {
        use crate::stream::osc_semantic_prompt::PromptKind;
        let Some(screen) = self.screens.activeScreenMut() else { return };
        screen.cursor.semantic_content = content;
        screen.cursor.semantic_content_clear_eol = clear_eol;
        if let Some(kind) = prompt_kind {
            let y = screen.cursor.y as usize;
            let tag = match kind {
                PromptKind::Initial | PromptKind::Right => 1,
                PromptKind::Continuation | PromptKind::Secondary => 2,
            };
            if let Some(page) = screen.pages.pages.last_mut() {
                let need = page.size.rows as usize * page.size.cols as usize;
                if page.cells.len() < need {
                    page.cells.resize(need, crate::page::Cell(0));
                }
                if page.rows.len() < page.size.rows as usize {
                    page.rows.resize(page.size.rows as usize, crate::page::Row(0));
                }
                if let Some(row) = page.rows.get_mut(y) {
                    row.setSemanticPrompt(tag);
                }
            }
        }
    }

    /// Upstream `Terminal.semanticPrompt` (Terminal.zig:2784) with the typed
    /// command, so OSC 133;A, ;N, ;P, ;B, ;I, ;C and ;D keep their distinct
    /// state effects instead of collapsing into an event kind.
    pub fn semanticPromptCommand(
        &mut self,
        cmd: &crate::stream::osc_semantic_prompt::Command,
    ) -> Result<(), Error> {
        use crate::screen::body::SemanticContent;
        use crate::stream::osc_semantic_prompt::{Action, PromptKind, Redraw};
        match cmd.action {
            Action::FreshLine => self.semanticPromptFreshLine()?,
            Action::FreshLineNewPrompt | Action::NewCommand => {
                self.semanticPromptFreshLine()?;
                let kind = cmd.read_prompt_kind().unwrap_or(PromptKind::Initial);
                self.set_semantic_content(SemanticContent::Prompt, false, Some(kind));
                if let Some(redraw) = cmd.read_redraw() {
                    self.flags.shell_redraws_prompt = match redraw {
                        Redraw::True => Redraw::True,
                        Redraw::False => Redraw::False,
                        Redraw::Last => Redraw::Last,
                    };
                }
                // `Screen.semantic_prompt.click` (upstream Terminal.zig:2815)
                // has no Rust owner; no click behaviour is asserted by these
                // ported blocks.
            }
            Action::PromptStart => {
                let kind = cmd.read_prompt_kind().unwrap_or(PromptKind::Initial);
                self.set_semantic_content(SemanticContent::Prompt, false, Some(kind));
            }
            Action::EndPromptStartInput => {
                self.set_semantic_content(SemanticContent::Input, false, None);
            }
            Action::EndPromptStartInputTerminateEol => {
                self.set_semantic_content(SemanticContent::Input, true, None);
            }
            Action::EndInputStartOutput | Action::EndCommand => {
                self.set_semantic_content(SemanticContent::Output, false, None);
                // Upstream Terminal.zig:2882: un-prompt a row when output
                // starts at column zero.
                let clear_row = self.screens.activeScreen().is_some_and(|s| {
                    s.cursor.x == 0
                        && s.pages
                            .pages
                            .last()
                            .and_then(|p| p.rows.get(s.cursor.y as usize))
                            .is_some_and(|r| r.semanticPrompt() != 0)
                });
                if clear_row {
                    let y = self.cursor_y();
                    if let Some(page) = self
                        .screens
                        .activeScreenMut()
                        .and_then(|s| s.pages.pages.last_mut())
                    {
                        if let Some(row) = page.rows.get_mut(y) {
                            row.setSemanticPrompt(0);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn cursor_y(&self) -> usize {
        self.screens
            .activeScreen()
            .map_or(0, |s| s.cursor.y as usize)
    }

    /// Upstream `Terminal.cursorIsAtPrompt`.
    pub fn cursorIsAtPrompt(&self) -> bool {
        // Upstream Terminal.zig:2941-2954.
        if self.screens.active_key != ScreenKey::Primary { return false; }
        let Some(screen) = self.screens.activeScreen() else { return false; };
        let row_prompt = screen
            .pages
            .pages
            .last()
            .and_then(|p| p.rows.get(screen.cursor.y as usize))
            .is_some_and(|r| r.semanticPrompt() != 0);
        if row_prompt { return true; }
        matches!(screen.cursor.semantic_content,
            crate::screen::body::SemanticContent::Input |
            crate::screen::body::SemanticContent::Prompt)
    }
    /// Upstream `Terminal.horizontalTab` / `horizontalTabBack`.
    pub fn horizontalTab(&mut self) {
        self.fc_horizontal_tab()
    }
    pub fn horizontalTabBack(&mut self) {
        self.fc_horizontal_tab_back()
    }
    /// Upstream `Terminal.tabClear` / `tabSet` / `tabReset`.
    pub fn tabClear(&mut self, cmd: crate::stream::csi::TabClear) {
        self.fc_tab_clear(cmd)
    }
    pub fn tabSet(&mut self) {
        self.fc_tab_set()
    }
    pub fn tabReset(&mut self) {
        self.fc_tab_reset()
    }
    /// Upstream `Terminal.index` / `reverseIndex`.
    pub fn index(&mut self) -> Result<(), Error> {
        self.fc_index()
    }
    pub fn reverseIndex(&mut self) {
        self.fc_reverse_index()
    }
    /// Upstream `Terminal.setCursorPos` and its row/column helpers.
    pub fn setCursorPos(&mut self, row_req: usize, col_req: usize) {
        self.fc_set_cursor_pos(row_req, col_req)
    }
    pub fn setCursorRow(&mut self, row: usize) {
        self.fc_set_cursor_row(row)
    }
    pub fn setCursorCol(&mut self, col: usize) {
        self.fc_set_cursor_col(col)
    }
    pub fn cursorRowRelative(&mut self, count: usize) {
        self.fc_cursor_row_relative(count)
    }
    pub fn cursorColRelative(&mut self, count: usize) {
        self.fc_cursor_col_relative(count)
    }
    /// Upstream `Terminal.setTopAndBottomMargin` / `setLeftAndRightMargin`.
    pub fn setTopAndBottomMargin(&mut self, top_req: usize, bottom_req: usize) {
        self.fc_set_top_and_bottom_margin(top_req, bottom_req)
    }
    pub fn setLeftAndRightMargin(&mut self, left_req: usize, right_req: usize) {
        self.fc_set_left_and_right_margin(left_req, right_req)
    }
    /// Upstream `Terminal.scrollDown` / `scrollUp` / `scrollViewport`.
    pub fn scrollDown(&mut self, count: usize) {
        self.fc_scroll_down(count)
    }
    pub fn scrollUp(&mut self, count: usize) -> Result<(), Error> {
        self.fc_scroll_up(count);
        Ok(())
    }
    pub fn scrollViewport(&mut self, behavior: ScrollViewport) {
        self.fc_scroll_viewport(behavior)
    }
    /// Upstream `Terminal.compressionActivity`: the Rust `PageList` owns
    /// uncompressed `Vec`s, so there is no incremental compression counter.
    pub fn compressionActivity(&self) -> u64 {
        0
    }
    /// Upstream line/column editing methods.
    pub fn insertLines(&mut self, count: usize) {
        self.fc_insert_lines(count)
    }
    pub fn deleteLines(&mut self, count: usize) {
        self.fc_delete_lines(count)
    }
    pub fn insertBlanks(&mut self, count: usize) {
        self.fc_insert_blanks(count)
    }
    pub fn deleteChars(&mut self, count_req: usize) {
        self.fc_delete_chars(count_req)
    }
    pub fn insertColumns(&mut self, count: usize) {
        self.fc_insert_columns(count)
    }
    pub fn deleteColumns(&mut self, count: usize) {
        self.fc_delete_columns(count)
    }
    pub fn backIndex(&mut self) {
        self.fc_back_index()
    }
    pub fn forwardIndex(&mut self) {
        self.fc_forward_index()
    }
    pub fn eraseChars(&mut self, count_req: usize) {
        self.fc_erase_chars(count_req)
    }
    pub fn eraseLine(&mut self, mode: crate::stream::csi::EraseLine, protected_req: bool) {
        self.fc_erase_line(mode, protected_req)
    }
    pub fn eraseDisplay(&mut self, mode: crate::stream::csi::EraseDisplay, protected_req: bool) {
        self.fc_erase_display(mode, protected_req)
    }
    pub fn decaln(&mut self) -> Result<(), Error> {
        self.fc_decaln()
    }
    /// Upstream SGR entry points.
    pub fn setAttribute(&mut self, attr: crate::stream::sgr::Attribute) -> Result<(), Error> {
        self.fc_set_attribute(attr)
    }
    pub fn setAttributes(&mut self, parser: crate::stream::sgr::SgrParser) -> Result<(), Error> {
        self.fc_set_attributes(parser)
    }
    /// DECRQSS response payload (Terminal.zig:4793). T-0184 gives the return
    /// slice the explicit lifetime of `buf`, so the response can outlive the
    /// mutable borrow of `self` and be written straight to the pty sink.
    pub fn printAttributes<'a>(&self, buf: &'a mut [u8]) -> Result<&'a [u8], Error> {
        decrqss::print_attributes(self, buf)
    }
    /// Upstream OSC 7 / OSC 0-2 stored strings (NUL-terminated in Zig; the
    /// Rust seam keeps the raw bytes including the terminator).
    pub fn setPwd(&mut self, pwd: &[u8]) -> Result<(), Error> {
        self.fc_set_pwd(pwd)
    }
    pub fn getPwd(&self) -> Option<&[u8]> {
        self.fc_get_pwd()
    }
    pub fn setTitle(&mut self, title: &[u8]) -> Result<(), Error> {
        self.fc_set_title(title)
    }
    pub fn getTitle(&self) -> Option<&[u8]> {
        self.fc_get_title()
    }
    /// Upstream screen selection and reset paths.
    pub fn switchScreen(
        &mut self,
        key: ScreenKey,
    ) -> Result<Option<&mut crate::screen::Screen>, Error> {
        self.fc_switch_screen(key)
    }
    pub fn switchScreenMode(&mut self, mode: SwitchScreenMode, enabled: bool) -> Result<(), Error> {
        self.fc_switch_screen_mode(mode, enabled)
    }
    pub fn plainString(&self) -> Result<String, Error> {
        self.fc_plain_string()
    }
    pub fn plainStringUnwrapped(&self) -> Result<String, Error> {
        self.fc_plain_string_unwrapped()
    }
    /// Upstream `Terminal.fullReset` (Terminal.zig:5928-5971), RIS.
    /// Waivers: `KittyDndState` has only `accepting`, so the OSC 72 chunking
    /// reset has no Rust field; `screen::Screen` has no `kitty_images` member,
    /// Kitty image storage is owned by the deferred graphics card.
    pub fn fullReset(&mut self) {
        self.screens.switchTo(ScreenKey::Primary);
        self.screens.remove(ScreenKey::Alternate);

        if let Some(screen) = self.screens.activeScreenMut() {
            screen.reset();
        }

        let visible = self.flags.visible;
        let resize_pull_scrollback = self.flags.resize_pull_scrollback;
        self.flags = Flags {
            visible,
            resize_pull_scrollback,
            xt_checksum: self.default_xt_checksum,
            ..Flags::default()
        };
        self.modes.reset();
        self.tabstops.reset(TABSTOP_INTERVAL);
        self.previous_char = None;
        self.pwd.clear();
        self.title.clear();
        self.glyph_glossary.clear_and_free();
        // Upstream clears `kitty_dnd.chunking` here (registration survives);
        // `KittyDndState` in terminal.rs:943 has no `chunking` field (D2).
        self.status_display = crate::stream::ansi::StatusDisplay::Main;
        self.scrolling_region = ScrollingRegion {
            top: 0,
            bottom: self.rows as usize - 1,
            left: 0,
            right: self.cols as usize - 1,
        };
        self.apply_default_cursor_style();
        self.colors.palette.reset_all();
        // T-0180: RIS clears both screens' saved cursor and resets charsets
        // and the text pen (upstream Terminal.zig:6008-6011).
        self.saved_cursors = [None, None];
        self.charset = CharsetState::default();
        self.text_pen_style = crate::screen::default_id;
        self.flags.dirty.clear = true;
    }
    /// Upstream `Terminal.softReset` (DECSTR).
    pub fn softReset(&mut self) {
        self.fc_soft_reset()
    }
    /// Testing-only dirty helpers (upstream `isDirty`/`clearDirty`).
    pub fn isDirty(&self, pt: crate::page::Point) -> bool {
        self.fc_is_dirty(pt)
    }
    pub fn clearDirty(&mut self) {
        self.fc_clear_dirty()
    }
}

/// Upstream `Terminal.ScrollViewport` (Terminal.zig:3479) as a Rust enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollViewport {
    Top,
    Bottom,
    Delta(isize),
    Row(usize),
    DeltaPrompt(isize),
}

/// Upstream `Terminal.SwitchScreenMode` (Terminal.zig:5892).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchScreenMode {
    Mode47,
    Mode1047,
    Mode1049,
}

pub type Paste = PasteRequest;

/// `pub const TerminalStream = stream_terminal.Stream`.
pub type TerminalStream<'a> = crate::stream::Stream<crate::stream::TerminalHandler<'a>>;

// ---- ScreenSet.zig ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenKey {
    Primary,
    Alternate,
}

impl ScreenKey {
    fn index(self) -> usize {
        match self {
            ScreenKey::Primary => 0,
            ScreenKey::Alternate => 1,
        }
    }
}

pub struct ScreenSet {
    pub screens: Vec<Option<crate::screen::Screen>>,
    /// Upstream `ScreenSet.active_key`. The existing `active` field below is
    /// kept as the facade key so callers comparing `set.active` still compile;
    /// both always carry the same value.
    pub active_key: ScreenKey,
    pub active: ScreenKey,
    generations: [usize; 2],
}

/// Upstream `ScreenSet.Key` (`primary` / `alternate`). Rust stable has no
/// inherent associated types, so the alias lives at module level.
pub type ScreenSetKey = ScreenKey;

impl Default for ScreenSet {
    fn default() -> Self {
        ScreenSet::init(crate::screen::ScreenOptions::default).unwrap()
    }
}

impl ScreenSet {
    /// Upstream `ScreenSet.active` was a `*Screen`; the safe-Rust equivalent
    /// is a borrowed reference into `screens`, never a self-referential pointer.
    pub fn activeScreen(&self) -> Option<&crate::screen::Screen> {
        self.get(self.active_key)
    }

    /// Mutable counterpart of `activeScreen` for body cards.
    pub fn activeScreenMut(&mut self) -> Option<&mut crate::screen::Screen> {
        let idx = self.active_key.index();
        self.screens[idx].as_mut()
    }
    /// Mirrors `ScreenSet.init`: the primary screen is always present;
    /// the alternate screen is lazily initialized by `getInit`.
    ///
    /// Upstream `ScreenSet.init` calls `Screen.init(io, alloc, opts)` for the
    /// primary screen; the alternate stays lazy until `getInit`.
    pub fn init(opts: crate::screen::ScreenOptions) -> Result<ScreenSet, Error> {
        let mut screens: Vec<Option<crate::screen::Screen>> = Vec::with_capacity(2);
        screens.push(Some(new_screen(opts)));
        screens.push(None);
        Ok(ScreenSet {
            screens,
            active_key: ScreenKey::Primary,
            active: ScreenKey::Primary,
            generations: [0, 0],
        })
    }

    pub fn get(&self, key: ScreenKey) -> Option<&crate::screen::Screen> {
        self.screens[key.index()].as_ref()
    }

    pub fn generation(&self, key: ScreenKey) -> usize {
        self.generations[key.index()]
    }

    pub fn getInit(
        &mut self,
        opts: crate::screen::ScreenOptions,
        key: ScreenKey,
    ) -> &mut crate::screen::Screen {
        let idx = key.index();
        if self.screens[idx].is_none() {
            self.screens[idx] = Some(new_screen(opts));
        }
        self.screens[idx].as_mut().unwrap()
    }

    /// Remove a key from the set. The primary screen cannot be removed
    /// (upstream `assert(key != .primary)`).
    pub fn remove(&mut self, key: ScreenKey) {
        assert_ne!(key, ScreenKey::Primary);
        let idx = key.index();
        if self.screens[idx].take().is_some() {
            self.generations[idx] = self.generations[idx].wrapping_add(1);
        }
    }

    pub fn switchTo(&mut self, key: ScreenKey) {
        assert!(self.get(key).is_some(), "screen must be initialized");
        self.active_key = key;
        self.active = key;
    }
}

/// Upstream `Screen.init` constructor (Screen.zig:315-359) behind the
/// `ScreenSet` seam. The fallback mirrors the previous seam literal for the
/// allocation-failure path, where upstream would propagate `OutOfMemory`.
fn new_screen(opts: crate::screen::ScreenOptions) -> crate::screen::Screen {
    crate::screen::Screen::init(opts).unwrap_or_else(|_| crate::screen::Screen {
        pages: crate::page::PageList {
            pages: Vec::new(),
            opts: crate::page::PageListOptions {
                cols: opts.cols,
                rows: opts.rows,
                max_size: opts.max_scrollback_bytes,
                max_lines: opts.max_scrollback_lines,
            },
            pins: Vec::new(),
            ..Default::default()
        },
        cursor: crate::screen::Cursor {
            x: 0,
            y: 0,
            style: crate::screen::CursorStyle::Block,
            pending_wrap: false,
            ..Default::default()
        },
        // W8-S2b seam: the fallback now carries the same selection and
        // semantic click fields as Screen::init (terminal.rs full literal).
        selection: None,
        semantic_click: crate::screen::SemanticClick::None,
        protected_mode: crate::stream::ansi::ProtectedMode::Off,
        // T-0191: targeted field addition only; the fallback keeps the
        // upstream default storage (Screen.zig:78, Init at :348).
        kitty_images: crate::kitty::graphics_storage::ImageStorage::default(),
    })
}

// ---- terminal/sys.zig: runtime-swappable embedder hooks ----

pub mod sys {
    //! Mirrors upstream `src/terminal/sys.zig`.
    use std::sync::Mutex;

    #[derive(Debug)]
    pub enum DecodeError {
        Unsupported,
        InvalidData,
    }

    pub type DecodePng = fn(&[u8]) -> Result<Image, DecodeError>;

    pub struct Image {
        pub width: u32,
        pub height: u32,
        pub pixels: Vec<u8>,
    }

    pub struct Sys {
        pub decode_png: Option<DecodePng>,
        pub log_stderr: Option<fn(&str)>,
    }

    /// Re-exported as `ghostty-vt.sys` (`lib_vt.zig:39`).
    pub const instance: Sys = Sys {
        decode_png: None,
        log_stderr: None,
    };

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum RandomSecureError {
        EntropyUnavailable,
    }

    pub type RandomSecureFn = fn(&mut [u8]) -> Result<(), RandomSecureError>;

    /// Runtime override, `null` by default (matches upstream `pub var`).
    static RANDOM_SECURE: Mutex<Option<RandomSecureFn>> = Mutex::new(None);

    pub fn set_random_secure(func: Option<RandomSecureFn>) {
        *RANDOM_SECURE.lock().unwrap() = func;
    }

    /// Minimal `std.Io` seam: only `randomSecure` is needed by this module.
    pub trait Io {
        fn random_secure(&self, buffer: &mut [u8]) -> Result<(), RandomSecureError>;
    }

    /// Upstream `std.Io.failing`: every operation fails.
    pub struct FailingIo;
    impl Io for FailingIo {
        fn random_secure(&self, _buffer: &mut [u8]) -> Result<(), RandomSecureError> {
            Err(RandomSecureError::EntropyUnavailable)
        }
    }

    /// Fill `buffer` from the override if set, otherwise from `io`.
    pub fn randomSecure(io: &dyn Io, buffer: &mut [u8]) -> Result<(), RandomSecureError> {
        let override_fn = *RANDOM_SECURE.lock().unwrap();
        match override_fn {
            Some(func) => func(buffer),
            None => io.random_secure(buffer),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn fill(buffer: &mut [u8]) -> Result<(), RandomSecureError> {
            buffer.fill(0xAB);
            Ok(())
        }
        fn fail(_: &mut [u8]) -> Result<(), RandomSecureError> {
            Err(RandomSecureError::EntropyUnavailable)
        }

        // upstream test: "randomSecure: override is preferred over the Io" (@ pinned sha)
        #[test]
        fn random_secure_override_is_preferred_over_the_io() {
            // Without the override a failing Io fails.
            let mut buf = [0u8; 8];
            assert_eq!(
                randomSecure(&FailingIo, &mut buf),
                Err(RandomSecureError::EntropyUnavailable)
            );

            // With it, the Io is never consulted.
            set_random_secure(Some(fill));
            assert!(randomSecure(&FailingIo, &mut buf).is_ok());
            assert!(buf.iter().all(|&b| b == 0xAB));

            // An override failure surfaces as the Io's error.
            set_random_secure(Some(fail));
            assert_eq!(
                randomSecure(&FailingIo, &mut buf),
                Err(RandomSecureError::EntropyUnavailable)
            );
            set_random_secure(None);
        }
    }
}

// ---------------------------------------------------------------------------
// Compile-smoke tests for the root facade files (upstream `refAllDecls` tests)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod prompt_pins_tests;
#[cfg(test)]
mod cursor_motion_tests;
#[cfg(test)]
mod index_motion_tests;
#[cfg(test)]
mod margin_tests;
#[cfg(test)]
mod cell_ops_tests;
#[cfg(test)]
mod margin_erase_tests;
#[cfg(test)]
mod delete_scroll_tests;
#[cfg(test)]
mod display_state_tests;
#[cfg(test)]
mod cursor_relative_tests;

#[cfg(test)]
mod root_tests {
    use super::*;

    // upstream anonymous test in src/terminal/main.zig (@ pinned sha)
    #[test]
    fn main_ref_all_decls() {
        let _ = DeviceAttributeReq::Primary;
        let _ = TerminalCursor {
            is_default: true,
            default_style: crate::screen::CursorStyle::Block,
            default_blink: None,
        };
        let _ = PasteRequest {
            data: Vec::new(),
            source: PasteSource::Clipboard,
        };
    }

    // upstream anonymous test in src/lib_vt.zig (@ pinned sha)
    #[test]
    fn lib_vt_ref_all_decls() {
        use crate::{input, unicode};
        let _ = sys::instance.decode_png;
        let _ = input::max_focus_encode_size;
        let _ = unicode::codepointWidth('a' as u32);
    }

    // upstream anonymous test in src/terminal/compress.zig (@ pinned sha)
    #[test]
    fn compress_ref_all_decls() {
        // The compress page/codec bodies belong to T-0101's seam; this test
        // mirrors upstream's declaration-only smoke test.
        let _ = build_options::Options::default;
    }

    // upstream anonymous test in src/terminal/search.zig (@ pinned sha)
    #[test]
    fn search_ref_all_decls() {
        let _ = crate::screen::ScreenSearch::init;
    }

    // upstream test ScreenSet (@ pinned sha)
    #[test]
    fn ScreenSet() {
        let opts = crate::screen::ScreenOptions::default;
        let mut set = ScreenSet::init(opts).unwrap();
        assert_eq!(ScreenKey::Primary, set.active);
        assert_eq!(0, set.generation(ScreenKey::Primary));
        assert_eq!(0, set.generation(ScreenKey::Alternate));

        set.getInit(opts, ScreenKey::Alternate);
        assert_eq!(0, set.generation(ScreenKey::Alternate));

        set.switchTo(ScreenKey::Alternate);
        assert_eq!(ScreenKey::Alternate, set.active);
    }

    // upstream test "ScreenSet generations" (@ pinned sha)
    #[test]
    fn ScreenSet_generations() {
        let opts = crate::screen::ScreenOptions::default;
        let mut set = ScreenSet::init(opts).unwrap();

        assert_eq!(0, set.generation(ScreenKey::Primary));
        assert_eq!(0, set.generation(ScreenKey::Alternate));

        // A no-op removal doesn't change the generation.
        set.remove(ScreenKey::Alternate);
        assert_eq!(0, set.generation(ScreenKey::Alternate));

        // Initializing a screen doesn't change the generation.
        set.getInit(opts, ScreenKey::Alternate);
        assert_eq!(0, set.generation(ScreenKey::Alternate));

        let alternate_generation = set.generation(ScreenKey::Alternate);
        set.remove(ScreenKey::Alternate);
        assert_eq!(
            alternate_generation.wrapping_add(1),
            set.generation(ScreenKey::Alternate)
        );

        // Reinitializing keeps the generation from the last removal.
        set.getInit(opts, ScreenKey::Alternate);
        assert_eq!(
            alternate_generation + 1,
            set.generation(ScreenKey::Alternate)
        );
        assert_eq!(0, set.generation(ScreenKey::Primary));
    }
}

// ---------------------------------------------------------------------------
// T-0171 lifecycle blocks (upstream Terminal.zig / Screen.zig / PageList.zig)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod lifecycle_tests {
    use super::*;

    // upstream test: "Terminal: init rejects zero dimensions" (Terminal.zig:5362)
    #[test]
    fn terminal_init_rejects_zero_dimensions() {
        assert!(matches!(
            Terminal::init(Options {
                cols: 0,
                rows: 5,
                ..Options::default()
            }),
            Err(Error::InvalidValue)
        ));
        assert!(matches!(
            Terminal::init(Options {
                cols: 10,
                rows: 0,
                ..Options::default()
            }),
            Err(Error::InvalidValue)
        ));
    }

    // upstream test: "Terminal forwards optional scrollback limits" (Terminal.zig:5136)
    #[test]
    fn terminal_forwards_optional_scrollback_limits() {
        let t = Terminal::init(Options {
            cols: 80,
            rows: 24,
            max_scrollback_bytes: None,
            max_scrollback_lines: Some(123),
            ..Options::default()
        })
        .unwrap();
        let screen = t.screens.activeScreen().unwrap();
        assert_eq!(usize::MAX, screen.pages.limits().bytes.explicit);
        assert_eq!(123, screen.pages.limits().lines.explicit);
    }

    // upstream test: "Terminal: fullReset default modes" (Terminal.zig:18612)
    #[test]
    fn terminal_full_reset_default_modes() {
        let mut configured = crate::stream::ModeState::default();
        configured.setDefault(crate::stream::Mode::grapheme_cluster, true);
        let mut t = Terminal::init(Options {
            cols: 10,
            rows: 10,
            default_modes: configured.default,
            ..Options::default()
        })
        .unwrap();
        assert!(t.modes.get(crate::stream::Mode::grapheme_cluster));
        t.fullReset();
        assert!(t.modes.get(crate::stream::Mode::grapheme_cluster));
    }

    // extra parity check (not an upstream block): RIS preserves pty/view config.
    #[test]
    fn terminal_full_reset_preserves_view_config() {
        let mut t = Terminal::init(Options {
            cols: 10,
            rows: 10,
            ..Options::default()
        })
        .unwrap();
        t.default_xt_checksum = XtChecksumFlags {
            positive: true,
            ..Default::default()
        };
        t.flags.visible = false;
        t.flags.resize_pull_scrollback = false;
        t.flags.xt_checksum = XtChecksumFlags {
            full: true,
            ..Default::default()
        };
        t.pwd.extend_from_slice(b"/tmp\0");
        t.title.extend_from_slice(b"title\0");
        t.fullReset();
        assert!(!t.flags.visible);
        assert!(!t.flags.resize_pull_scrollback);
        assert_eq!(
            XtChecksumFlags {
                positive: true,
                ..Default::default()
            },
            t.flags.xt_checksum
        );
        assert!(t.pwd.is_empty());
        assert!(t.title.is_empty());
        assert!(t.flags.dirty.clear);
        assert_eq!(0, t.scrolling_region.top);
        assert_eq!(9, t.scrolling_region.bottom);
        assert_eq!(0, t.scrolling_region.left);
        assert_eq!(9, t.scrolling_region.right);
        assert_eq!(ScreenKey::Primary, t.screens.active_key);
        assert!(t.screens.get(ScreenKey::Alternate).is_none());
    }

    // upstream test: "Screen forwards optional scrollback limits" (Screen.zig:3947)
    #[test]
    fn screen_forwards_optional_scrollback_limits() {
        let s = crate::screen::Screen::init(crate::screen::ScreenOptions {
            cols: 80,
            rows: 24,
            max_scrollback_bytes: None,
            max_scrollback_lines: Some(123),
            kitty_image_storage_limit: 10_000_000,
        })
        .unwrap();
        assert_eq!(usize::MAX, s.pages.limits().bytes.explicit);
        assert_eq!(123, s.pages.limits().lines.explicit);
        assert!(!s.no_scrollback());
    }

    // upstream test: "PageList reset" (PageList.zig:20478). The Rust seam
    // exposes `viewport_pin`/`total_rows` as fields and has no `getTopLeft`;
    // the same three assertions are made against those fields.
    #[test]
    fn pagelist_reset() {
        let mut s = crate::page::PageList::init(crate::page::PageListOptions {
            cols: 80,
            rows: 24,
            max_size: None,
            max_lines: None,
        })
        .unwrap();
        s.reset();
        assert_eq!(crate::page::Viewport::Active, s.viewport);
        assert!(!s.pages.is_empty());
        assert_eq!(s.opts.rows as usize, s.total_rows);
        assert_eq!(0, s.viewport_pin.node);
        assert_eq!(0, s.viewport_pin.y);
        assert_eq!(0, s.viewport_pin.x);
    }
}

#[cfg(test)]
mod protected_mode_tests {
    use super::*;
    use crate::stream::ansi::ProtectedMode as P;

    fn terminal() -> Terminal {
        Terminal::init(Options {
            cols: 80,
            rows: 24,
            ..Options::default()
        })
        .unwrap()
    }

    // upstream test: "Terminal: setProtectedMode" (Terminal.zig:11320-11340).
    // `.off` clears the cursor bit but never resets the stored mode
    // (Terminal.zig:2757-2762).
    #[test]
    fn set_protected_mode_matches_upstream_sticky_mode() {
        let mut t = terminal();
        assert!(!t.screens.activeScreen().unwrap().cursor.protected);
        assert_eq!(P::Off, t.screens.activeScreen().unwrap().protected_mode);

        t.setProtectedMode(P::Iso);
        let s = t.screens.activeScreen().unwrap();
        assert!(s.cursor.protected);
        assert_eq!(P::Iso, s.protected_mode);

        t.setProtectedMode(P::Dec);
        let s = t.screens.activeScreen().unwrap();
        assert!(s.cursor.protected);
        assert_eq!(P::Dec, s.protected_mode);

        t.setProtectedMode(P::Off);
        let s = t.screens.activeScreen().unwrap();
        assert!(!s.cursor.protected);
        assert_eq!(P::Dec, s.protected_mode);
    }
}

#[cfg(test)]
mod scroll_kitty_dirty_tests {
    use super::*;

    fn terminal() -> Terminal {
        Terminal::init(Options {
            cols: 80,
            rows: 24,
            ..Options::default()
        })
        .unwrap()
    }

    // upstream: Terminal.reverseIndex -> scrollDown -> kitty_images.markDirty
    // (Terminal.zig:3217-3226, 3450-3456). Minimal corpus input `]\x1bM`
    // pins this exact path.
    #[test]
    fn reverse_index_at_top_marks_kitty_dirty() {
        let mut t = terminal();
        t.setCursorPos(1, 2);
        let before = t.screens.activeScreen().unwrap().kitty_images.dirty;
        t.reverseIndex();
        assert_eq!(
            before + 1,
            t.screens.activeScreen().unwrap().kitty_images.dirty
        );
    }
}
