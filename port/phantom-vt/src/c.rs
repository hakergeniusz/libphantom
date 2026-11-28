// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/c/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/types.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/key_encode.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/osc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/render.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/result.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/unicode.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/io.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/sys.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/size_report.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/modes.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/color_scheme.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/color.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/focus.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/build_info.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/grid_ref.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! vt C ABI seam. W2 owns the real ABI; W0 freezes the signatures. The small
//! self-contained encoders below are ported 1:1 with their upstream tests.
//! `#[repr(C)]` is required where a type crosses the C ABI (D11 section 1).

use std::ffi::{c_char, c_int, c_void};

#[repr(C)]
pub struct GhosttyTerminal {
    _opaque: [u8; 0],
    _marker: std::marker::PhantomData<(*mut u8, std::marker::PhantomPinned)>,
}

#[repr(C)]
pub struct GhosttyKeyEvent {
    _opaque: [u8; 0],
    _marker: std::marker::PhantomData<(*mut u8, std::marker::PhantomPinned)>,
}

#[repr(C)]
pub struct GhosttyOsc {
    _opaque: [u8; 0],
    _marker: std::marker::PhantomData<(*mut u8, std::marker::PhantomPinned)>,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GhosttyAction {
    Press,
    Release,
    Repeat,
}

pub const GHOSTTY_SUCCESS: c_int = 0;
pub const GHOSTTY_INVALID_VALUE: c_int = 1;
pub const GHOSTTY_OUT_OF_MEMORY: c_int = 2;

/// `ghostty_terminal_new` / `ghostty_terminal_free` etc.
pub unsafe extern "C" fn terminal_new(cols: u16, rows: u16) -> *mut GhosttyTerminal {
    todo!()
}
pub unsafe extern "C" fn terminal_free(terminal: *mut GhosttyTerminal) {
    todo!()
}
pub unsafe extern "C" fn terminal_reset(terminal: *mut GhosttyTerminal) {
    todo!()
}
pub unsafe extern "C" fn terminal_resize(
    terminal: *mut GhosttyTerminal,
    cols: u16,
    rows: u16,
) -> c_int {
    todo!()
}
pub unsafe extern "C" fn terminal_vt_write(
    terminal: *mut GhosttyTerminal,
    data: *const u8,
    len: usize,
) -> usize {
    todo!()
}

pub unsafe extern "C" fn key_event_new() -> *mut GhosttyKeyEvent {
    todo!()
}
pub unsafe extern "C" fn key_event_free(event: *mut GhosttyKeyEvent) {
    todo!()
}
pub unsafe extern "C" fn key_event_set_action(event: *mut GhosttyKeyEvent, action: GhosttyAction) {
    todo!()
}
pub unsafe extern "C" fn key_event_get_action(event: *const GhosttyKeyEvent) -> GhosttyAction {
    todo!()
}

pub unsafe extern "C" fn osc_new() -> *mut GhosttyOsc {
    todo!()
}
pub unsafe extern "C" fn osc_free(osc: *mut GhosttyOsc) {
    todo!()
}
pub unsafe extern "C" fn osc_next(osc: *mut GhosttyOsc) -> c_int {
    todo!()
}
pub unsafe extern "C" fn osc_command_data(
    osc: *const GhosttyOsc,
    out: *mut *const c_char,
    len: *mut usize,
) {
    todo!()
}

pub unsafe extern "C" fn unicode_codepoint_width(cp: u32) -> u8 {
    todo!()
}
pub unsafe extern "C" fn unicode_grapheme_width(data: *const u32, len: usize) -> u8 {
    todo!()
}
pub unsafe extern "C" fn version(out: *mut [c_char; 64]) -> c_int {
    todo!()
}
pub unsafe extern "C" fn sized_init(size: usize) -> *mut c_void {
    todo!()
}

// ---------------------------------------------------------------------------
// result.zig
// ---------------------------------------------------------------------------

/// `GhosttyResult`: variant names and integer values mirror upstream exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Result {
    success = 0,
    out_of_memory = -1,
    invalid_value = -2,
    out_of_space = -3,
    no_value = -4,
    io_error = -5,
    limit_exceeded = -6,
    rejected = -7,
    unsupported = -8,
}

/// Mirror of upstream's `std.Io.Writer.fixed` + discarding-writer fallback:
/// the required length is always reported, even when the buffer is too small
/// or absent.
fn write_fixed(bytes: &[u8], out: Option<&mut [u8]>, written: &mut usize) -> Result {
    *written = bytes.len();
    match out {
        Some(buf) if buf.len() >= bytes.len() => {
            buf[..bytes.len()].copy_from_slice(bytes);
            Result::success
        }
        _ => Result::out_of_space,
    }
}

// ---------------------------------------------------------------------------
// io.zig
// ---------------------------------------------------------------------------

/// Mirrors upstream `src/terminal/c/io.zig`.
pub mod io;
/// Mirrors upstream `src/terminal/c/sys.zig`.
pub mod sys;
/// Mirrors upstream `src/terminal/c/color.zig` (colour C encoder seam).
pub mod color;
/// Mirrors upstream `src/terminal/c/terminal.zig` (NULL-check prefix).
pub mod terminal;
/// Mirrors upstream `src/terminal/c/grid_ref.zig` (NULL-check prefix).
pub mod grid_ref;

// ---------------------------------------------------------------------------
// unicode.zig
// ---------------------------------------------------------------------------

pub mod unicode {
    //! Mirrors upstream `src/terminal/c/unicode.zig`.
    use super::Result;

    pub fn codepoint_width(cp: u32) -> u8 {
        if cp > 0x10FFFF {
            return 1;
        }
        crate::unicode::codepointWidth(cp)
    }

    pub fn grapheme_width(cps: Option<&[u32]>, len: usize, width: Option<&mut u8>) -> usize {
        if len == 0 {
            if let Some(out) = width {
                *out = 0;
            }
            return 0;
        }
        let ptr = match cps {
            Some(ptr) => ptr,
            None => {
                if let Some(out) = width {
                    *out = 0;
                }
                return 0;
            }
        };
        let result = crate::unicode::graphemeWidth(&ptr[..len.min(ptr.len())]);
        if let Some(out) = width {
            *out = result.width;
        }
        result.len
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        // upstream test: "codepoint_width narrow"
        #[test]
        fn codepoint_width_narrow() {
            assert_eq!(1, codepoint_width('a' as u32));
        }
        // upstream test: "codepoint_width wide"
        #[test]
        fn codepoint_width_wide() {
            assert_eq!(2, codepoint_width(0x4E00));
        }
        // upstream test: "codepoint_width zero"
        #[test]
        fn codepoint_width_zero() {
            assert_eq!(0, codepoint_width(0x0301));
        }
        // upstream test: "codepoint_width out of range"
        #[test]
        fn codepoint_width_out_of_range() {
            assert_eq!(1, codepoint_width(0x110000));
            assert_eq!(1, codepoint_width(u32::MAX));
        }
        // upstream test: "grapheme_width empty"
        #[test]
        fn grapheme_width_empty() {
            let mut width: u8 = 42;
            assert_eq!(0, grapheme_width(None, 0, Some(&mut width)));
            assert_eq!(0, width);
        }
        // upstream test: "grapheme_width null width"
        #[test]
        fn grapheme_width_null_width() {
            let cps = [0x2764, 0xFE0F];
            assert_eq!(2, grapheme_width(Some(&cps), cps.len(), None));
        }
        // upstream test: "grapheme_width out of range"
        #[test]
        fn grapheme_width_out_of_range() {
            let mut width: u8 = 0;
            let invalid_first = [0x110000, 0x0301];
            assert_eq!(
                1,
                grapheme_width(Some(&invalid_first), invalid_first.len(), Some(&mut width))
            );
            assert_eq!(1, width);
            let invalid_second = ['a' as u32, 0x110000];
            assert_eq!(
                1,
                grapheme_width(
                    Some(&invalid_second),
                    invalid_second.len(),
                    Some(&mut width)
                )
            );
            assert_eq!(1, width);
        }
        // upstream test: "grapheme_width emoji sequence"
        #[test]
        fn grapheme_width_emoji_sequence() {
            let mut width: u8 = 0;
            let cps = [0x1F468, 0x200D, 0x1F469, 0x200D, 0x1F467];
            assert_eq!(
                cps.len(),
                grapheme_width(Some(&cps), cps.len(), Some(&mut width))
            );
            assert_eq!(2, width);
        }
    }
}

// ---------------------------------------------------------------------------
// size_report.zig (C wrapper)
// ---------------------------------------------------------------------------

pub mod size_report {
    //! Mirrors upstream `src/terminal/c/size_report.zig`.
    use super::{write_fixed, Result};
    use crate::terminal::build_options;
    use crate::terminal::lib_::{self, CEnum};
    use crate::terminal::size_report::{Size, Style};

    impl CEnum for Style {
        const VALUES: &'static [i64] = &[0, 1, 2, 3, 4];
        fn from_int(value: i64) -> Option<Self> {
            match value {
                0 => Some(Style::Mode2048),
                1 => Some(Style::Csi14T),
                2 => Some(Style::Csi16T),
                3 => Some(Style::Csi18T),
                4 => Some(Style::Csi19T),
                _ => None,
            }
        }
        fn to_int(self) -> i64 {
            match self {
                Style::Mode2048 => 0,
                Style::Csi14T => 1,
                Style::Csi16T => 2,
                Style::Csi18T => 3,
                Style::Csi19T => 4,
            }
        }
    }

    pub fn encode(
        style_: i64,
        size_: Option<&Size>,
        out_: Option<&mut [u8]>,
        out_written_: Option<&mut usize>,
    ) -> Result {
        let out_written = match out_written_ {
            Some(v) => v,
            None => return Result::invalid_value,
        };
        let style = match lib_::enum_from_c::<Style>(style_) {
            Some(v) => v,
            None => return Result::invalid_value,
        };
        let size = match size_ {
            Some(v) => *v,
            None => return Result::invalid_value,
        };
        let bytes = crate::terminal::size_report::encode(style, size);
        write_fixed(bytes.as_bytes(), out_, out_written)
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
            let mut buf = [0u8; 64];
            let mut written = 0;
            let result = encode(0, Some(&test_size()), Some(&mut buf), Some(&mut written));
            assert_eq!(Result::success, result);
            assert_eq!(
                "\x1B[48;24;80;432;720t",
                std::str::from_utf8(&buf[..written]).unwrap()
            );
        }
        #[test]
        fn encode_csi_14_t() {
            let mut buf = [0u8; 64];
            let mut written = 0;
            let result = encode(1, Some(&test_size()), Some(&mut buf), Some(&mut written));
            assert_eq!(Result::success, result);
            assert_eq!(
                "\x1b[4;432;720t",
                std::str::from_utf8(&buf[..written]).unwrap()
            );
        }
        #[test]
        fn encode_with_insufficient_buffer() {
            let mut buf = [0u8; 1];
            let mut written = 0;
            let result = encode(3, Some(&test_size()), Some(&mut buf), Some(&mut written));
            assert_eq!(Result::out_of_space, result);
            assert!(written > 1);
        }
        #[test]
        fn encode_with_null_buffer() {
            let mut written = 0;
            let result = encode(3, Some(&test_size()), None, Some(&mut written));
            assert_eq!(Result::out_of_space, result);
            assert!(written > 0);
        }
        #[test]
        fn encode_rejects_a_null_size() {
            let mut buf = [0u8; 64];
            let mut written = 0;
            assert_eq!(
                Result::invalid_value,
                encode(3, None, Some(&mut buf), Some(&mut written))
            );
        }
    }
}

// ---------------------------------------------------------------------------
// modes.zig (C wrapper for DECRPM reports)
// ---------------------------------------------------------------------------

pub mod modes {
    //! Mirrors upstream `src/terminal/c/modes.zig` and the `Report::encode`
    //! body from `src/terminal/modes.zig`.
    use super::{write_fixed, Result};

    /// `GhosttyModeReportState`: C int; legal values are 0..=4.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(i32)]
    pub enum ReportState {
        NotRecognized = 0,
        Set = 1,
        Reset = 2,
        PermanentlySet = 3,
        PermanentlyReset = 4,
    }

    /// Upstream `ModeTag` packs a u15 value plus an ANSI flag into a u16.
    fn tag_parts(tag: u16) -> (u16, bool) {
        (tag & 0x7FFF, tag & 0x8000 != 0)
    }

    pub const MAX_REPORT_SIZE: usize = "\"?65535;4$y".len();

    pub fn report_encode(
        tag: u16,
        state: i32,
        out_: Option<&mut [u8]>,
        out_written_: Option<&mut usize>,
    ) -> Result {
        let out_written = match out_written_ {
            Some(v) => v,
            None => return Result::invalid_value,
        };
        let state = match state {
            0 => ReportState::NotRecognized,
            1 => ReportState::Set,
            2 => ReportState::Reset,
            3 => ReportState::PermanentlySet,
            4 => ReportState::PermanentlyReset,
            _ => return Result::invalid_value,
        };
        let (value, ansi) = tag_parts(tag);
        let bytes = format!(
            "\x1B[{}{};{}$y",
            if ansi { "" } else { "?" },
            value,
            state as i32
        );
        write_fixed(bytes.as_bytes(), out_, out_written)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn encode_dec_mode_set() {
            let mut buf = [0u8; MAX_REPORT_SIZE];
            let mut written = 0;
            assert_eq!(
                Result::success,
                report_encode(1, 1, Some(&mut buf), Some(&mut written))
            );
            assert_eq!("\x1B[?1;1$y", std::str::from_utf8(&buf[..written]).unwrap());
        }
        #[test]
        fn encode_dec_mode_reset() {
            let mut buf = [0u8; MAX_REPORT_SIZE];
            let mut written = 0;
            assert_eq!(
                Result::success,
                report_encode(1, 2, Some(&mut buf), Some(&mut written))
            );
            assert_eq!("\x1B[?1;2$y", std::str::from_utf8(&buf[..written]).unwrap());
        }
        #[test]
        fn encode_ansi_mode() {
            let mut buf = [0u8; MAX_REPORT_SIZE];
            let mut written = 0;
            assert_eq!(
                Result::success,
                report_encode(4 | 0x8000, 1, Some(&mut buf), Some(&mut written))
            );
            assert_eq!("\x1B[4;1$y", std::str::from_utf8(&buf[..written]).unwrap());
        }
        #[test]
        fn encode_not_recognized() {
            let mut buf = [0u8; MAX_REPORT_SIZE];
            let mut written = 0;
            assert_eq!(
                Result::success,
                report_encode(9999, 0, Some(&mut buf), Some(&mut written))
            );
            assert_eq!(
                "\x1B[?9999;0$y",
                std::str::from_utf8(&buf[..written]).unwrap()
            );
        }
        #[test]
        fn encode_with_insufficient_buffer() {
            let mut buf = [0u8; 1];
            let mut written = 0;
            assert_eq!(
                Result::out_of_space,
                report_encode(1, 1, Some(&mut buf), Some(&mut written))
            );
            assert!(written > 1);
        }
        #[test]
        fn encode_with_invalid_state() {
            let mut buf = [0u8; MAX_REPORT_SIZE];
            let mut written = 0;
            assert_eq!(
                Result::invalid_value,
                report_encode(1, 99, Some(&mut buf), Some(&mut written))
            );
        }
        #[test]
        fn encode_with_null_buffer() {
            let mut written = 0;
            assert_eq!(
                Result::out_of_space,
                report_encode(1, 1, None, Some(&mut written))
            );
            assert!(written > 0);
        }
    }
}

// ---------------------------------------------------------------------------
// color_scheme.zig (C wrapper)
// ---------------------------------------------------------------------------

pub mod color_scheme {
    //! Mirrors upstream `src/terminal/c/color_scheme.zig`.
    use super::{write_fixed, Result};
    use crate::terminal::lib_::{self, CEnum};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ColorScheme {
        Dark,
        Light,
    }

    impl CEnum for ColorScheme {
        const VALUES: &'static [i64] = &[1, 2];
        fn from_int(value: i64) -> Option<Self> {
            match value {
                1 => Some(ColorScheme::Dark),
                2 => Some(ColorScheme::Light),
                _ => None,
            }
        }
        fn to_int(self) -> i64 {
            match self {
                ColorScheme::Dark => 1,
                ColorScheme::Light => 2,
            }
        }
    }

    pub const MAX_COLOR_SCHEME_REPORT_ENCODE_SIZE: usize = "\x1B[?997;1n".len();

    pub fn report_encode(
        scheme_: i64,
        out_: Option<&mut [u8]>,
        out_written_: Option<&mut usize>,
    ) -> Result {
        let out_written = match out_written_ {
            Some(v) => v,
            None => return Result::invalid_value,
        };
        let scheme = match lib_::enum_from_c::<ColorScheme>(scheme_) {
            Some(v) => v,
            None => return Result::invalid_value,
        };
        let bytes = match scheme {
            ColorScheme::Dark => "\x1B[?997;1n",
            ColorScheme::Light => "\x1B[?997;2n",
        };
        write_fixed(bytes.as_bytes(), out_, out_written)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn encode_color_scheme_report_dark() {
            let mut buf = [0u8; MAX_COLOR_SCHEME_REPORT_ENCODE_SIZE];
            let mut written = 0;
            assert_eq!(
                Result::success,
                report_encode(1, Some(&mut buf), Some(&mut written))
            );
            assert_eq!(
                "\x1B[?997;1n",
                std::str::from_utf8(&buf[..written]).unwrap()
            );
        }
        #[test]
        fn encode_color_scheme_report_light() {
            let mut buf = [0u8; MAX_COLOR_SCHEME_REPORT_ENCODE_SIZE];
            let mut written = 0;
            assert_eq!(
                Result::success,
                report_encode(2, Some(&mut buf), Some(&mut written))
            );
            assert_eq!(
                "\x1B[?997;2n",
                std::str::from_utf8(&buf[..written]).unwrap()
            );
        }
        #[test]
        fn encode_color_scheme_report_with_null_buffer() {
            let mut written = 0;
            assert_eq!(
                Result::out_of_space,
                report_encode(1, None, Some(&mut written))
            );
            assert_eq!(9, written);
        }
        #[test]
        fn encode_color_scheme_report_with_insufficient_buffer() {
            let mut buf = [0u8; 3];
            let mut written = 0;
            assert_eq!(
                Result::out_of_space,
                report_encode(2, Some(&mut buf), Some(&mut written))
            );
            assert_eq!(9, written);
        }
        #[test]
        fn encode_color_scheme_report_with_exact_buffer() {
            let mut buf = [0u8; 9];
            let mut written = 0;
            assert_eq!(
                Result::success,
                report_encode(1, Some(&mut buf), Some(&mut written))
            );
            assert_eq!(9, written);
        }
    }
}

// ---------------------------------------------------------------------------
// focus.zig (C wrapper)
// ---------------------------------------------------------------------------

pub mod focus {
    //! Mirrors upstream `src/terminal/c/focus.zig`.
    use super::{write_fixed, Result};
    use crate::terminal::lib_::{self, CEnum};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Event {
        Gained,
        Lost,
    }

    impl CEnum for Event {
        const VALUES: &'static [i64] = &[0, 1];
        fn from_int(value: i64) -> Option<Self> {
            match value {
                0 => Some(Event::Gained),
                1 => Some(Event::Lost),
                _ => None,
            }
        }
        fn to_int(self) -> i64 {
            match self {
                Event::Gained => 0,
                Event::Lost => 1,
            }
        }
    }

    pub const MAX_ENCODE_SIZE: usize = 3;

    pub fn encode(
        event_: i64,
        out_: Option<&mut [u8]>,
        out_written_: Option<&mut usize>,
    ) -> Result {
        // Upstream: if (comptime !lib.feature(.input_encode)) return .unsupported;
        if !crate::terminal::build_options::Options::default()
            .features
            .input_encode
        {
            return Result::unsupported;
        }
        let out_written = match out_written_ {
            Some(v) => v,
            None => return Result::invalid_value,
        };
        let event = match lib_::enum_from_c::<Event>(event_) {
            Some(v) => v,
            None => return Result::invalid_value,
        };
        let bytes = match event {
            Event::Gained => "\x1B[I",
            Event::Lost => "\x1B[O",
        };
        write_fixed(bytes.as_bytes(), out_, out_written)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn encode_focus_gained() {
            let mut buf = [0u8; MAX_ENCODE_SIZE];
            let mut written = 0;
            assert_eq!(
                Result::success,
                encode(0, Some(&mut buf), Some(&mut written))
            );
            assert_eq!("\x1B[I", std::str::from_utf8(&buf[..written]).unwrap());
        }
        #[test]
        fn encode_focus_lost() {
            let mut buf = [0u8; MAX_ENCODE_SIZE];
            let mut written = 0;
            assert_eq!(
                Result::success,
                encode(1, Some(&mut buf), Some(&mut written))
            );
            assert_eq!("\x1B[O", std::str::from_utf8(&buf[..written]).unwrap());
        }
        #[test]
        fn encode_with_insufficient_buffer() {
            let mut buf = [0u8; 1];
            let mut written = 0;
            assert_eq!(
                Result::out_of_space,
                encode(0, Some(&mut buf), Some(&mut written))
            );
            assert_eq!(MAX_ENCODE_SIZE, written);
        }
        #[test]
        fn encode_with_null_buffer() {
            let mut written = 0;
            assert_eq!(Result::out_of_space, encode(0, None, Some(&mut written)));
            assert_eq!(MAX_ENCODE_SIZE, written);
        }
    }
}

// ---------------------------------------------------------------------------
// build_info.zig
// ---------------------------------------------------------------------------

pub mod build_info {
    //! Mirrors upstream `src/terminal/c/build_info.zig`. Output values come
    //! from the pinned Zig build options (`build.zig:16` -> 1.0.3-dev).
    use super::Result;
    use crate::terminal::build_options::{Features, Options};
    use std::any::Any;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(i32)]
    pub enum OptimizeMode {
        Debug = 0,
        ReleaseSafe = 1,
        ReleaseSmall = 2,
        ReleaseFast = 3,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(i32)]
    pub enum BuildInfo {
        Invalid = 0,
        Simd = 1,
        KittyGraphics = 2,
        TmuxControlMode = 3,
        Optimize = 4,
        VersionString = 5,
        VersionMajor = 6,
        VersionMinor = 7,
        VersionPatch = 8,
        VersionPre = 9,
        VersionBuild = 10,
        FeatureSnapshot = 11,
        FeatureFormatter = 12,
        FeatureSelection = 13,
        FeatureSearch = 14,
        FeatureRenderState = 15,
        FeatureInputEncode = 16,
        FeatureColor = 17,
        FeatureGridIntrospection = 18,
        FeatureGlyphProtocol = 19,
    }

    /// `lib.String`: C view of a byte slice (pointer + length).
    #[derive(Debug, Clone, Copy)]
    #[repr(C)]
    pub struct String {
        pub ptr: *const u8,
        pub len: usize,
    }

    impl String {
        pub fn from(s: &str) -> String {
            String {
                ptr: s.as_ptr(),
                len: s.len(),
            }
        }
        pub fn as_str(&self) -> &str {
            unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(self.ptr, self.len)) }
        }
    }

    pub const VERSION_STRING: &str = "1.0.3-dev";
    /// Upstream `builtin.mode` is `.debug` when running `zig build test`, so
    /// the build-info test expects the debug optimize mode.
    pub const OPTIMIZE: OptimizeMode = OptimizeMode::Debug;

    pub fn version() -> &'static str {
        VERSION_STRING
    }

    fn opts() -> Options {
        Options::default()
    }

    fn feature(f: fn(&Features) -> bool) -> bool {
        f(&opts().features)
    }

    /// `get` writes the typed output through the provided pointer. Rust's
    /// `Any` stands in for `@ptrCast(@alignCast(out))` while keeping the call
    /// shape used by the upstream tests.
    pub fn get(data: BuildInfo, out: &mut dyn Any) -> Result {
        match data {
            BuildInfo::Invalid => Result::invalid_value,
            BuildInfo::Simd => write(out, opts().simd),
            BuildInfo::KittyGraphics => write(
                out,
                crate::terminal::build_options::kitty_graphics(opts(), false),
            ),
            BuildInfo::TmuxControlMode => write(out, opts().oniguruma),
            BuildInfo::Optimize => write(out, OPTIMIZE),
            BuildInfo::VersionString => write_string(out, VERSION_STRING),
            BuildInfo::VersionMajor => write(out, opts().version.major),
            BuildInfo::VersionMinor => write(out, opts().version.minor),
            BuildInfo::VersionPatch => write(out, opts().version.patch),
            BuildInfo::VersionPre => write_string(out, opts().version.pre.unwrap_or("")),
            BuildInfo::VersionBuild => write_string(out, opts().version.build.unwrap_or("")),
            BuildInfo::FeatureSnapshot => write(out, feature(|f| f.snapshot)),
            BuildInfo::FeatureFormatter => write(out, feature(|f| f.formatter)),
            BuildInfo::FeatureSelection => write(out, feature(|f| f.selection)),
            BuildInfo::FeatureSearch => write(out, feature(|f| f.search)),
            BuildInfo::FeatureRenderState => write(out, feature(|f| f.render_state)),
            BuildInfo::FeatureInputEncode => write(out, feature(|f| f.input_encode)),
            BuildInfo::FeatureColor => write(out, feature(|f| f.color)),
            BuildInfo::FeatureGridIntrospection => write(out, feature(|f| f.grid_introspection)),
            BuildInfo::FeatureGlyphProtocol => write(out, feature(|f| f.glyph_protocol)),
            _ => Result::unsupported,
        }
    }

    fn write<T: Clone + 'static>(out: &mut dyn Any, value: T) -> Result {
        match out.downcast_mut::<T>() {
            Some(slot) => {
                *slot = value;
                Result::success
            }
            None => Result::invalid_value,
        }
    }

    fn write_string(out: &mut dyn Any, value: &str) -> Result {
        match out.downcast_mut::<String>() {
            Some(slot) => {
                *slot = String::from(value);
                Result::success
            }
            None => Result::invalid_value,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn get_simd() {
            let mut value = false;
            assert_eq!(Result::success, get(BuildInfo::Simd, &mut value));
            assert_eq!(opts().simd, value);
        }
        #[test]
        fn get_kitty_graphics() {
            let mut value = false;
            assert_eq!(Result::success, get(BuildInfo::KittyGraphics, &mut value));
            assert_eq!(
                crate::terminal::build_options::kitty_graphics(opts(), false),
                value
            );
        }
        #[test]
        fn get_feature_keys() {
            let cases: [(BuildInfo, bool); 10] = [
                (BuildInfo::FeatureSnapshot, opts().features.snapshot),
                (BuildInfo::FeatureFormatter, opts().features.formatter),
                (BuildInfo::FeatureSelection, opts().features.selection),
                (BuildInfo::FeatureSearch, opts().features.search),
                (BuildInfo::FeatureRenderState, opts().features.render_state),
                (BuildInfo::FeatureInputEncode, opts().features.input_encode),
                (BuildInfo::FeatureColor, opts().features.color),
                (
                    BuildInfo::FeatureGridIntrospection,
                    opts().features.grid_introspection,
                ),
                (
                    BuildInfo::FeatureGlyphProtocol,
                    opts().features.glyph_protocol,
                ),
                (
                    BuildInfo::KittyGraphics,
                    crate::terminal::build_options::kitty_graphics(opts(), false),
                ),
            ];
            for (key, expected) in cases {
                let mut value = !expected;
                assert_eq!(Result::success, get(key, &mut value));
                assert_eq!(expected, value);
            }
        }
        #[test]
        fn get_tmux_control_mode() {
            let mut value = false;
            assert_eq!(Result::success, get(BuildInfo::TmuxControlMode, &mut value));
            assert_eq!(opts().oniguruma, value);
        }
        #[test]
        fn get_optimize() {
            let mut value = OptimizeMode::ReleaseFast;
            assert_eq!(Result::success, get(BuildInfo::Optimize, &mut value));
            assert_eq!(OPTIMIZE, value);
        }
        #[test]
        fn get_version_string() {
            let mut value = String::from("");
            assert_eq!(Result::success, get(BuildInfo::VersionString, &mut value));
            assert!(!value.as_str().is_empty());
        }
        #[test]
        fn get_version_major() {
            let mut value = 0usize;
            assert_eq!(Result::success, get(BuildInfo::VersionMajor, &mut value));
            assert_eq!(opts().version.major, value);
        }
        #[test]
        fn get_version_minor() {
            let mut value = 0usize;
            assert_eq!(Result::success, get(BuildInfo::VersionMinor, &mut value));
            assert_eq!(opts().version.minor, value);
        }
        #[test]
        fn get_version_patch() {
            let mut value = 0usize;
            assert_eq!(Result::success, get(BuildInfo::VersionPatch, &mut value));
            assert_eq!(opts().version.patch, value);
        }
        #[test]
        fn get_version_pre() {
            let mut value = String::from("");
            assert_eq!(Result::success, get(BuildInfo::VersionPre, &mut value));
        }
        #[test]
        fn get_version_build() {
            let mut value = String::from("");
            assert_eq!(Result::success, get(BuildInfo::VersionBuild, &mut value));
        }
        #[test]
        fn version() {
            let value = super::version();
            assert_eq!(VERSION_STRING, value);
            let mut string = String::from("");
            assert_eq!(Result::success, get(BuildInfo::VersionString, &mut string));
            assert_eq!(string.as_str(), value);
        }
        #[test]
        fn get_invalid() {
            assert_eq!(Result::invalid_value, get(BuildInfo::Invalid, &mut 0usize));
        }
    }
}
