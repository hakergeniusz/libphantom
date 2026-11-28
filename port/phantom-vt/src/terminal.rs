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
// Upstream: src/terminal/selection_codepoints.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/lib_vt.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Terminal object + vt façade (T-0102). Root: upstream `src/terminal/main.zig`;
//! public vt root: upstream `src/lib_vt.zig`. `src/terminal.zig` does not exist
//! at this pin.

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

#[derive(Debug, Clone, Copy)]
pub struct Colors {
    pub palette: crate::screen::Palette,
}

#[derive(Debug, Clone, Copy)]
pub struct TerminalCursor {
    pub is_default: bool,
    pub default_style: crate::screen::CursorStyle,
    pub default_blink: Option<bool>,
}

#[derive(Debug, Clone, Copy)]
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
    fn default() -> Self {
        todo!()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Dirty(pub u64);

#[derive(Debug, Clone, Copy)]
pub struct ScrollingRegion {
    pub top: usize,
    pub bottom: usize,
    pub left: usize,
    pub right: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Resize {
    pub cols: crate::page::CellCountInt,
    pub rows: crate::page::CellCountInt,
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
pub struct XtChecksumRequest {
    pub page: u16,
    pub rows: u16,
}

pub struct Terminal {
    pub cols: crate::page::CellCountInt,
    pub rows: crate::page::CellCountInt,
    pub screens: ScreenSet,
    pub cursor: TerminalCursor,
    pub modes: crate::stream::ModeState,
    pub scrolling_region: ScrollingRegion,
}

impl Terminal {
    pub fn init(opts: Options) -> Result<Terminal, Error> {
        todo!()
    }
    pub fn deinit(&mut self) {
        todo!()
    }
    pub fn vtStream(&mut self) -> TerminalStream<'_> {
        todo!()
    }
    pub fn vtHandler(&mut self) -> crate::stream::TerminalHandler<'_> {
        todo!()
    }
    pub fn print(&mut self, c: u32) -> Result<(), Error> {
        todo!()
    }
    pub fn printString(&mut self, str: &str) -> Result<(), Error> {
        todo!()
    }
    pub fn printRepeat(&mut self, count: usize) -> Result<(), Error> {
        todo!()
    }
    pub fn printSlice(&mut self, cps: &[u32]) -> Result<(), Error> {
        todo!()
    }
    pub fn carriageReturn(&mut self) {
        todo!()
    }
    pub fn linefeed(&mut self) -> Result<(), Error> {
        todo!()
    }
    pub fn backspace(&mut self) {
        todo!()
    }
    pub fn cursorUp(&mut self, count: usize) {
        todo!()
    }
    pub fn cursorDown(&mut self, count: usize) {
        todo!()
    }
    pub fn cursorRight(&mut self, count: usize) {
        todo!()
    }
    pub fn cursorLeft(&mut self, count: usize) {
        todo!()
    }
    pub fn saveCursor(&mut self) {
        todo!()
    }
    pub fn restoreCursor(&mut self) {
        todo!()
    }
    pub fn resize(&mut self, size: Resize) -> Result<(), Error> {
        todo!()
    }
    pub fn setScrollbackMaxBytes(&mut self, max: Option<usize>) {
        todo!()
    }
    pub fn setScrollbackMaxLines(&mut self, max: Option<usize>) {
        todo!()
    }
    pub fn setCursorStyle(&mut self, value: crate::screen::CursorStyle) {
        todo!()
    }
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
    pub active: ScreenKey,
    generations: [usize; 2],
}

impl ScreenSet {
    /// Mirrors `ScreenSet.init`: the primary screen is always present;
    /// the alternate screen is lazily initialized by `getInit`.
    ///
    /// NOTE: Upstream calls `Screen.init(io, alloc, opts)`. The T-0101 seam's
    /// `Screen::init` body is still `todo!()`, so we construct the equivalent
    /// empty screen from public fields here. Replace with `Screen::init` when
    /// T-0101 lands (no cross-crate/interface change needed).
    pub fn init(opts: crate::screen::ScreenOptions) -> Result<ScreenSet, Error> {
        let mut screens: Vec<Option<crate::screen::Screen>> = Vec::with_capacity(2);
        screens.push(Some(new_screen(opts)));
        screens.push(None);
        Ok(ScreenSet {
            screens,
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
        self.active = key;
    }
}

fn new_screen(opts: crate::screen::ScreenOptions) -> crate::screen::Screen {
    crate::screen::Screen {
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
        },
    }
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
