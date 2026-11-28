// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/graphics.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/graphics_command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/graphics_animation.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/graphics_image.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/graphics_storage.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/clipboard.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/color.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/dnd.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/dnd_command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/dnd_response.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/key.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty protocol seam (T-0118).

/// Mirrors upstream `src/terminal/kitty/color.zig`.
pub mod color {
    #[derive(Debug, Clone)]
    pub struct Osc {
        pub kind: u16,
        pub data: Vec<u8>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Special {
        Foreground,
        Background,
        SelectionForeground,
        SelectionBackground,
        Cursor,
        CursorText,
        VisualBell,
        SecondTransparentBackground,
    }

    impl Special {
        fn name(self) -> &'static str {
            match self {
                Special::Foreground => "foreground",
                Special::Background => "background",
                Special::SelectionForeground => "selection_foreground",
                Special::SelectionBackground => "selection_background",
                Special::Cursor => "cursor",
                Special::CursorText => "cursor_text",
                Special::VisualBell => "visual_bell",
                Special::SecondTransparentBackground => "second_transparent_background",
            }
        }

        fn from_str(key: &str) -> Option<Special> {
            Some(match key {
                "foreground" => Special::Foreground,
                "background" => Special::Background,
                "selection_foreground" => Special::SelectionForeground,
                "selection_background" => Special::SelectionBackground,
                "cursor" => Special::Cursor,
                "cursor_text" => Special::CursorText,
                "visual_bell" => Special::VisualBell,
                "second_transparent_background" => Special::SecondTransparentBackground,
                _ => return None,
            })
        }
    }

    /// Upstream `Kind = union(enum) { palette: u8, special: Special }`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Kind {
        Palette(u8),
        Special(Special),
    }

    impl Kind {
        pub const MAX: usize = u8::MAX as usize + 8;

        pub fn parse(key: &str) -> Option<Kind> {
            if let Some(s) = Special::from_str(key) {
                return Some(Kind::Special(s));
            }
            // Rust's `u8::from_str` rejects digit separators just like
            // upstream's `lib.parseInt(u8, key, 10)`.
            key.parse::<u8>().ok().map(Kind::Palette)
        }

        /// True when the terminal has built-in state for this key.
        pub fn hasTerminalQueryColor(self) -> bool {
            match self {
                Kind::Palette(_) => true,
                Kind::Special(s) => matches!(
                    s,
                    Special::Foreground | Special::Background | Special::Cursor
                ),
            }
        }

        /// Upstream `Kind.format`: decimal for palette, tag name for special.
        pub fn format(self) -> String {
            match self {
                Kind::Palette(p) => p.to_string(),
                Kind::Special(s) => s.name().to_string(),
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        // upstream test: "OSC: kitty color indexes reject digit separators" (@ pinned sha)
        #[test]
        fn osc_kitty_color_indexes_reject_digit_separators() {
            assert_eq!(None, Kind::parse("1_0"));
            assert_eq!(Some(Kind::Palette(10)), Kind::parse("10"));
            assert_eq!(
                Some(Kind::Special(Special::SelectionForeground)),
                Kind::parse("selection_foreground")
            );
        }

        // upstream test: "OSC: kitty color protocol kind string" (@ pinned sha)
        #[test]
        fn osc_kitty_color_protocol_kind_string() {
            assert_eq!("foreground", Kind::Special(Special::Foreground).format());
            assert_eq!("42", Kind::Palette(42).format());
            assert!(Kind::Palette(42).hasTerminalQueryColor());
            assert!(Kind::Special(Special::Foreground).hasTerminalQueryColor());
            assert!(!Kind::Special(Special::SelectionBackground).hasTerminalQueryColor());
        }
    }
}

pub mod clipboard {
    #[derive(Debug, Clone)]
    pub struct Command {
        pub action: String,
        pub data: String,
    }
}

pub mod dnd {
    #[derive(Debug, Clone)]
    pub struct State {
        pub active: bool,
    }
}

/// Mirrors upstream `src/terminal/kitty/graphics_command.zig`.
pub mod graphics_command;
/// Mirrors upstream `src/terminal/kitty/graphics_animation.zig`.
pub mod graphics_animation;
/// Mirrors upstream `src/terminal/kitty/graphics_image.zig` (pure helpers).
pub mod graphics_image;
/// Mirrors upstream `src/terminal/kitty/graphics_storage.zig` (pure helpers).
pub mod graphics_storage;
/// Mirrors upstream `src/terminal/kitty/graphics_exec.zig` (pure helpers).
pub mod graphics_exec;
/// Mirrors upstream `src/terminal/kitty/dnd_command.zig`.
pub mod dnd_command;
/// Mirrors upstream `src/terminal/kitty/dnd_response.zig`.
pub mod dnd_response;

pub mod graphics {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Action {
        Transmit,
        TransmitDisplay,
        Display,
        Hide,
        Query,
        Animate,
        Delete,
    }

    #[derive(Debug, Clone)]
    pub struct Command {
        pub action: Action,
        pub image_id: u32,
    }

    #[derive(Debug, Clone)]
    pub struct Image {
        pub id: u32,
        pub width: u32,
        pub height: u32,
        pub data: Vec<u8>,
    }

    pub struct Storage {
        pub images: Vec<Image>,
        pub limit_bytes: usize,
    }

    impl Storage {
        /// Mirrors the empty-storage default of upstream `ImageStorage` with an
        /// explicit byte limit (upstream stores the same value in `total_limit`).
        pub fn init(limit_bytes: usize) -> Storage {
            Storage {
                images: Vec::new(),
                limit_bytes,
            }
        }

        /// Upstream `ImageStorage.deinit` releases every placement pin and image.
        /// This seam has no placements, and the owned `Vec<Image>` releases its
        /// pixel buffers when `self` is consumed here.
        pub fn deinit(self) {
            drop(self.images);
        }
    }

    #[derive(Debug, Clone, Copy)]
    pub struct LoadingImageLimits {
        pub direct: bool,
        pub file: bool,
    }

    #[cfg(test)]
    mod storage_tests {
        use super::*;

        // Extra parity check for the filled T-0006 seam bodies (no upstream
        // test block: upstream ImageStorage has no init(limit_bytes) method).
        #[test]
        fn storage_init_starts_empty_with_limit() {
            let s = Storage::init(320 * 1000 * 1000);
            assert!(s.images.is_empty());
            assert_eq!(320 * 1000 * 1000, s.limit_bytes);
            let s = Storage::init(0);
            assert!(s.images.is_empty());
            assert_eq!(0, s.limit_bytes);
        }

        // Extra parity check: consuming deinit drops all owned image data.
        #[test]
        fn storage_deinit_releases_images() {
            let mut s = Storage::init(16);
            s.images.push(Image {
                id: 1,
                width: 1,
                height: 1,
                data: vec![0xff; 4],
            });
            assert_eq!(1, s.images.len());
            s.deinit();
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KeyFlags(pub u16);

pub struct KeyFlagStack {
    pub flags: Vec<KeyFlags>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySetMode {
    Set,
    Unset,
    Push,
    Pop,
}

#[cfg(test)]
mod root_tests {
    // upstream anonymous test in src/terminal/kitty.zig (@ pinned sha)
    #[test]
    fn kitty_ref_all_decls() {
        let _ = super::KeyFlags(0);
        let _ = super::KeySetMode::Set;
        let _ = super::color::Kind::MAX;
        let _ = super::graphics::Action::Transmit;
    }
}

/// Mirrors upstream `src/terminal/kitty/graphics_pixel.zig`.
pub mod graphics_pixel {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Format {
        Rgba,
        Rgb,
        Gray,
        GrayAlpha,
        Png,
    }

    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    pub struct Background {
        pub r: u8,
        pub g: u8,
        pub b: u8,
        pub a: u8,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CompositionMode {
        Overwrite,
        AlphaBlend,
    }

    /// upstream `rgbaFromFormat`: RGB/GRAY/GA swizzles are fixed; PNG is
    /// decoded to RGBA during image loading (handled by sys.decode_png).
    pub fn rgbaFromFormat(format: Format, data: &[u8]) -> Vec<u8> {
        match format {
            Format::Rgba => data.to_vec(),
            Format::Rgb => {
                let mut out = Vec::with_capacity(data.len() / 3 * 4);
                for px in data.chunks_exact(3) {
                    out.extend_from_slice(&[px[0], px[1], px[2], 255]);
                }
                out
            }
            Format::Gray => {
                let mut out = Vec::with_capacity(data.len() * 4);
                for &g in data {
                    out.extend_from_slice(&[g, g, g, 255]);
                }
                out
            }
            Format::GrayAlpha => {
                let mut out = Vec::with_capacity(data.len() / 2 * 4);
                for px in data.chunks_exact(2) {
                    out.extend_from_slice(&[px[0], px[0], px[0], px[1]]);
                }
                out
            }
            Format::Png => unreachable!("PNG decoded during image loading"),
        }
    }

    /// upstream `fillBackground`: an all-zero background clears the buffer.
    pub fn fillBackground(data: &mut [u8], bg: Background) {
        if bg == Background::default() {
            data.fill(0);
            return;
        }
        for px in data.chunks_exact_mut(4) {
            px.copy_from_slice(&[bg.r, bg.g, bg.b, bg.a]);
        }
    }

    fn composeRow(dst: &mut [u8], src: &[u8], mode: CompositionMode) {
        match mode {
            CompositionMode::Overwrite => dst.copy_from_slice(src),
            CompositionMode::AlphaBlend => {
                let sa = src[3] as u32;
                let da = dst[3] as u32;
                let out_a = sa + (255 - sa) * da / 255;
                for c in 0..3 {
                    let num = src[c] as u32 * sa + dst[c] as u32 * da * (255 - sa) / 255;
                    dst[c] = if out_a == 0 { 0 } else { (num / out_a) as u8 };
                }
                dst[3] = out_a as u8;
            }
        }
    }

    /// upstream `composeRect`: out-of-canvas pieces are silently clipped.
    pub fn composeRect(
        dst: &mut [u8],
        dst_width: u32,
        dst_height: u32,
        src: &[u8],
        src_width: u32,
        src_height: u32,
        x: u32,
        y: u32,
        mode: CompositionMode,
    ) {
        if x >= dst_width || y >= dst_height {
            return;
        }
        let width = src_width.min(dst_width - x) as usize;
        let height = src_height.min(dst_height - y) as usize;
        for row in 0..height {
            let dst_off = ((y as usize + row) * dst_width as usize + x as usize) * 4;
            let src_off = row * src_width as usize * 4;
            composeRow(
                &mut dst[dst_off..][..width * 4],
                &src[src_off..][..width * 4],
                mode,
            );
        }
    }

    /// upstream `composeCanvasRect`: two full-size canvases, no clipping.
    pub fn composeCanvasRect(
        dst: &mut [u8],
        src: &[u8],
        canvas_width: u32,
        width: u32,
        height: u32,
        src_x: u32,
        src_y: u32,
        dst_x: u32,
        dst_y: u32,
        mode: CompositionMode,
    ) {
        for row in 0..height as usize {
            let dst_off = ((dst_y as usize + row) * canvas_width as usize + dst_x as usize) * 4;
            let src_off = ((src_y as usize + row) * canvas_width as usize + src_x as usize) * 4;
            composeRow(
                &mut dst[dst_off..][..width as usize * 4],
                &src[src_off..][..width as usize * 4],
                mode,
            );
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        // upstream test: "rgba conversion" (@ pinned sha)
        #[test]
        fn rgba_conversion() {
            assert_eq!(
                vec![1, 2, 3, 255, 4, 5, 6, 255],
                rgbaFromFormat(Format::Rgb, &[1, 2, 3, 4, 5, 6])
            );
            assert_eq!(
                vec![7, 7, 7, 255, 8, 8, 8, 255],
                rgbaFromFormat(Format::Gray, &[7, 8])
            );
            assert_eq!(
                vec![7, 7, 7, 100, 8, 8, 8, 200],
                rgbaFromFormat(Format::GrayAlpha, &[7, 100, 8, 200])
            );
            assert_eq!(
                vec![1, 2, 3, 4],
                rgbaFromFormat(Format::Rgba, &[1, 2, 3, 4])
            );
        }

        // upstream test: "fill background" (@ pinned sha)
        #[test]
        fn fill_background() {
            let mut buf = [0u8; 8];
            fillBackground(
                &mut buf,
                Background {
                    r: 1,
                    g: 2,
                    b: 3,
                    a: 4,
                },
            );
            assert_eq!([1, 2, 3, 4, 1, 2, 3, 4], buf);
            fillBackground(&mut buf, Background::default());
            assert_eq!([0u8; 8], buf);
        }

        // upstream test: "compose rect overwrite with clipping" (@ pinned sha)
        #[test]
        fn compose_rect_overwrite_with_clipping() {
            let mut dst = [0u8; 16];
            let src = [1, 2, 3, 4, 5, 6, 7, 8];
            composeRect(&mut dst, 2, 2, &src, 2, 1, 1, 1, CompositionMode::Overwrite);
            let mut expect = [0u8; 16];
            expect[12..].copy_from_slice(&[1, 2, 3, 4]);
            assert_eq!(expect, dst);
        }

        // upstream test: "compose rect entirely out of bounds" (@ pinned sha)
        #[test]
        fn compose_rect_entirely_out_of_bounds() {
            let mut dst = [9u8; 16];
            let src = [1u8; 4];
            composeRect(&mut dst, 2, 2, &src, 1, 1, 2, 0, CompositionMode::Overwrite);
            composeRect(&mut dst, 2, 2, &src, 1, 1, 0, 2, CompositionMode::Overwrite);
            assert_eq!([9u8; 16], dst);
        }

        // upstream test: "alpha blend source-over semantics" (@ pinned sha)
        #[test]
        fn alpha_blend_source_over_semantics() {
            let mut dst = [10, 20, 30, 40];
            composeRect(
                &mut dst,
                1,
                1,
                &[100, 110, 120, 255],
                1,
                1,
                0,
                0,
                CompositionMode::AlphaBlend,
            );
            assert_eq!([100, 110, 120, 255], dst);

            let mut dst = [10, 20, 30, 40];
            composeRect(
                &mut dst,
                1,
                1,
                &[100, 110, 120, 0],
                1,
                1,
                0,
                0,
                CompositionMode::AlphaBlend,
            );
            assert_eq!([10, 20, 30, 40], dst);

            let mut dst = [0, 0, 0, 255];
            composeRect(
                &mut dst,
                1,
                1,
                &[255, 255, 255, 128],
                1,
                1,
                0,
                0,
                CompositionMode::AlphaBlend,
            );
            assert_eq!(255, dst[3]);
            assert_eq!(128, dst[0]);

            let mut dst = [0, 0, 0, 0];
            composeRect(
                &mut dst,
                1,
                1,
                &[200, 100, 50, 128],
                1,
                1,
                0,
                0,
                CompositionMode::AlphaBlend,
            );
            assert_eq!([200, 100, 50, 128], dst);
        }

        // upstream test: "compose canvas rect" (@ pinned sha)
        #[test]
        fn compose_canvas_rect() {
            let mut canvas = [1, 2, 3, 4, 0, 0, 0, 0, 9, 9, 9, 9];
            let src = canvas;
            composeCanvasRect(
                &mut canvas,
                &src,
                3,
                1,
                1,
                0,
                0,
                2,
                0,
                CompositionMode::Overwrite,
            );
            assert_eq!([1, 2, 3, 4, 0, 0, 0, 0, 1, 2, 3, 4], canvas);
        }
    }
}
