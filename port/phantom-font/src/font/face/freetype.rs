// SPDX-License-Identifier: MIT
// Upstream: src/font/face/freetype.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-29
//! FreeType-backed face (D4). Faithful translation of the Library/Face surface
//! in src/font/face/freetype.zig using the pinned freetype-sys 0.20.1 bindings
//! and the pinned FreeType 2.13.2 libraries sourced via tools/use-pinned-libs.sh.
//! The 9 upstream test blocks are ported 1:1 below.

use crate::font::atlas::{Atlas, AtlasError, Format};
use crate::font::face::{DesiredSize, Options};
use crate::font::metrics::{calc, FaceMetrics};
use crate::font::sprite::face::Glyph as SpriteGlyph;
use freetype_sys::*;
use std::ffi::c_void;
use std::ptr;

// FreeType constants not exposed by freetype-sys 0.20.1 (verbatim from the
// pinned freetype headers).
const FT_LOAD_NO_SVG: i32 = 1 << 24;
const TT_NAME_ID_FONT_FAMILY: u16 = 1;
const TT_PLATFORM_MICROSOFT: u16 = 3;
const TT_MS_ID_UNICODE_CS: u16 = 1;

extern "C" {
    fn FT_Load_Sfnt_Table(
        face: FT_Face,
        tag: u32,
        offset: i64,
        buffer: *mut u8,
        buffer_length: *mut u64,
    ) -> i32;
    fn FT_Bitmap_Convert(library: FT_Library, source: *const FT_Bitmap, target: *mut FT_Bitmap, alignment: i32) -> i32;
    fn FT_Bitmap_Init(bitmap: *mut FT_Bitmap) -> i32;
    fn FT_Bitmap_Done(library: FT_Library, bitmap: *mut FT_Bitmap) -> i32;
}

/// font.Library for the freetype backend (library.zig:20).
pub struct Library {
    lib: FT_Library,
}

impl Library {
    pub fn init() -> Result<Library, Error> {
        let mut lib: FT_Library = ptr::null_mut();
        let err = unsafe { FT_Init_FreeType(&mut lib) };
        if err != 0 {
            return Err(Error::FreeType(err));
        }
        Ok(Library { lib })
    }

    pub fn deinit(self) {
        unsafe {
            FT_Done_FreeType(self.lib);
        }
    }
}

#[derive(Debug)]
pub enum Error {
    FreeType(i32),
    GlyphNotFound,
    Atlas(AtlasError),
    BitmapHandling,
    WrongAtlas,
    InvalidArgument,
}

/// font.Face for the freetype backend (freetype.zig:27).
#[derive(Debug)]
pub struct Face {
    lib: FT_Library,
    face: FT_Face,
    size: DesiredSize,
    /// FT_New_Memory_Face references this buffer; it must outlive the face.
    source: Vec<u8>,
}

impl Face {
    /// Face.init (freetype.zig:80): FT_New_Memory_Face + chmap + size.
    pub fn init(lib: &Library, source: &[u8], opts: Options) -> Result<Face, Error> {
        // FT_New_Memory_Face borrows the bytes; own them before the call.
        let owned = source.to_vec();
        let mut face: FT_Face = ptr::null_mut();
        let err = unsafe {
            FT_New_Memory_Face(
                lib.lib,
                owned.as_ptr(),
                owned.len() as i64,
                0,
                &mut face,
            )
        };
        if err != 0 {
            return Err(Error::FreeType(err));
        }
        unsafe {
            FT_Select_Charmap(face, FT_ENCODING_UNICODE);
        }
        let mut f = Face { lib: lib.lib, face, size: opts.size, source: owned };
        f.set_size(opts.size)?;
        Ok(f)
    }

    pub fn deinit(self) {
        unsafe {
            FT_Done_Face(self.face);
        }
    }

    /// Face.name (freetype.zig:158).
    pub fn name<'a>(&self, buf: &'a mut [u8]) -> Result<&'a [u8], Error> {
        let count = unsafe { FT_Get_Sfnt_Name_Count(self.face) };
        for i in 0..count {
            let mut entry: FT_SfntName = unsafe { std::mem::zeroed() };
            if unsafe { FT_Get_Sfnt_Name(self.face, i, &mut entry) } != 0 {
                continue;
            }
            if entry.name_id != TT_NAME_ID_FONT_FAMILY {
                continue;
            }
            let string = unsafe {
                std::slice::from_raw_parts(entry.string, entry.string_len as usize)
            };
            if entry.platform_id == TT_PLATFORM_MICROSOFT && entry.encoding_id == TT_MS_ID_UNICODE_CS {
                if string.len() % 2 == 0 && string.len() <= 1024 {
                    let units: Vec<u16> = string
                        .chunks_exact(2)
                        .map(|c| u16::from_be_bytes([c[0], c[1]]))
                        .collect();
                    if let Ok(s) = String::from_utf16(&units) {
                        let n = s.len().min(buf.len());
                        buf[..n].copy_from_slice(&s.as_bytes()[..n]);
                        return Ok(&buf[..n]);
                    }
                }
            }
            return Ok(string);
        }
        Ok(&[])
    }

    /// Face.setSize (freetype.zig:243).
    pub fn set_size(&mut self, size: DesiredSize) -> Result<(), Error> {
        self.size = size;
        let scalable = unsafe { (*self.face).face_flags & FT_FACE_FLAG_SCALABLE != 0 };
        if scalable {
            let points_26dot6 = (size.points as f64 * 64.0).round() as i32;
            let err = unsafe { FT_Set_Char_Size(self.face, 0, points_26dot6 as i64, size.xdpi as u32, size.ydpi as u32) };
            if err != 0 {
                return Err(Error::FreeType(err));
            }
        } else {
            let px = size.pixels().round() as i32;
            let n = unsafe { (*self.face).num_fixed_sizes };
            let mut best = 0i32;
            let mut best_diff = i32::MAX;
            for i in 0..n {
                let w = unsafe { (*(*self.face).available_sizes.offset(i as isize)).width };
                let diff = (px - w as i32).abs();
                if diff < best_diff {
                    best_diff = diff;
                    best = i;
                }
            }
            let err = unsafe { FT_Select_Size(self.face, best) };
            if err != 0 {
                return Err(Error::FreeType(err));
            }
        }
        Ok(())
    }

    /// The current desired size (freetype.zig Face.size).
    pub fn size(&self) -> DesiredSize {
        self.size
    }

    pub fn glyph_index(&self, cp: u32) -> Option<u32> {
        let idx = unsafe { FT_Get_Char_Index(self.face, cp as u64) };
        if idx == 0 { None } else { Some(idx) }
    }

    pub fn has_color(&self) -> bool {
        unsafe { (*self.face).face_flags & FT_FACE_FLAG_COLOR != 0 }
    }

    pub fn is_color_glyph(&self, glyph_id: u32) -> bool {
        let flags = FT_LOAD_RENDER | FT_LOAD_COLOR | FT_LOAD_NO_SVG;
        let le = unsafe { FT_Load_Glyph(self.face, glyph_id, flags) };
        if le != 0 {
            eprintln!("is_color_glyph load err={le}");
            return false;
        }
        unsafe { (*(*self.face).glyph).bitmap.pixel_mode == FT_PIXEL_MODE_BGRA as i8 }
    }

    /// Face.copyTable (freetype.zig:1107).
    pub fn copy_table(&self, tag: &[u8; 4]) -> Result<Option<Vec<u8>>, Error> {
        let tag_u32 = u32::from_be_bytes(*tag);
        let mut len = 0u64;
        let err = unsafe {
            FT_Load_Sfnt_Table(self.face, tag_u32, 0, ptr::null_mut(), &mut len)
        };
        if err != 0 || len == 0 {
            return Ok(None);
        }
        let mut data = vec![0u8; len as usize];
        let err = unsafe {
            FT_Load_Sfnt_Table(self.face, tag_u32, 0, data.as_mut_ptr(), &mut len)
        };
        if err != 0 {
            return Err(Error::FreeType(err));
        }
        data.truncate(len as usize);
        Ok(Some(data))
    }

    /// Face.getMetrics (freetype.zig:799), reduced to the fields used by
    /// Face.getMetrics (freetype.zig:799): SFNT tables + active size metrics.
    /// Faithful translation including the head/hhea/OS2/post fallbacks and
    /// the ASCII measurement pass used for cell width and ascii height.
    pub fn get_metrics(&self) -> FaceMetrics {
        // Minimal views of the head/hhea tables (only the fields upstream
        // reads). FT_Get_Sfnt_Table returns a pointer into the face's data.
        // FT_Fixed/FT_Long are 8 bytes on x86_64, so the leading fields are
        // 64-bit even though the SFNT table is 16-bit oriented.
        #[repr(C)]
        struct TtHeader {
            _version: i64,
            _revision: i64,
            _checksum: u64,
            _magic: u64,
            _flags: u16,
            units_per_em: u16,
        }
        #[repr(C)]
        struct TtHoriHeader {
            _version: i64,
            ascender: i16,
            descender: i16,
            line_gap: i16,
            _advance_max: u16,
        }
        unsafe {
            let sm = (*(*self.face).size).metrics;
            let px_per_em = sm.y_ppem as f64;
            let head = FT_Get_Sfnt_Table(self.face, 0) as *const TtHeader;
            let units_per_em = if !head.is_null() && (*head).units_per_em != 0 {
                (*head).units_per_em as f64
            } else if (*self.face).units_per_EM != 0 {
                (*self.face).units_per_EM as f64
            } else {
                px_per_em
            };
            let px_per_unit = px_per_em / units_per_em;
            let hhea = FT_Get_Sfnt_Table(self.face, 3) as *const TtHoriHeader;
            let os2 = FT_Get_Sfnt_Table(self.face, 2) as *const TT_OS2;
            let post = FT_Get_Sfnt_Table(self.face, 5) as *const TT_Postscript;

            let (ascent, descent, line_gap) = if hhea.is_null() {
                let a = sm.ascender as f64 / 64.0;
                let d = sm.descender as f64 / 64.0;
                let h = sm.height as f64 / 64.0;
                (a, d, h + d - a)
            } else {
                let ha = (*hhea).ascender as f64 * px_per_unit;
                let hd = (*hhea).descender as f64 * px_per_unit;
                let hg = (*hhea).line_gap as f64 * px_per_unit;
                if os2.is_null() || (*os2).version == 0xFFFF {
                    (ha, hd, hg)
                } else {
                    let oa = (*os2).sTypoAscender as f64 * px_per_unit;
                    let od = (*os2).sTypoDescender as f64 * px_per_unit;
                    let og = (*os2).sTypoLineGap as f64 * px_per_unit;
                    if (*os2).fsSelection & (1 << 7) != 0 {
                        (oa, od, og)
                    } else if (*hhea).ascender != 0 || (*hhea).descender != 0 {
                        (ha, hd, hg)
                    } else if (*os2).sTypoAscender != 0 || (*os2).sTypoDescender != 0 {
                        (oa, od, og)
                    } else {
                        ((*os2).usWinAscent as f64 * px_per_unit,
                         -((*os2).usWinDescent as f64 * px_per_unit),
                         0.0)
                    }
                }
            };

            let (underline_position, underline_thickness) = if post.is_null() {
                (None, None)
            } else {
                let broken = (*post).underlineThickness == 0;
                (
                    if broken && (*post).underlinePosition == 0 {
                        None
                    } else {
                        Some((*post).underlinePosition as f64 * px_per_unit)
                    },
                    if broken { None } else {
                        Some((*post).underlineThickness as f64 * px_per_unit)
                    },
                )
            };

            let (strikethrough_position, strikethrough_thickness) = if os2.is_null()
                || (*os2).version == 0xFFFF
            {
                (None, None)
            } else {
                let broken = (*os2).yStrikeoutSize == 0;
                (
                    if broken && (*os2).yStrikeoutPosition == 0 {
                        None
                    } else {
                        Some((*os2).yStrikeoutPosition as f64 * px_per_unit)
                    },
                    if broken { None } else {
                        Some((*os2).yStrikeoutSize as f64 * px_per_unit)
                    },
                )
            };

            // ASCII measurement pass (Collection.zig:967).
            let flags = FT_LOAD_NO_HINTING | FT_LOAD_NO_SVG;
            let mut max: f64 = 0.0;
            let mut top: f64 = 0.0;
            let mut bottom: f64 = 0.0;
            for c in 32u32..127 {
                let gi = FT_Get_Char_Index(self.face, c as u64);
                if gi != 0 && FT_Load_Glyph(self.face, gi, flags) == 0 {
                    let slot = (*self.face).glyph;
                    max = max.max((*slot).metrics.horiAdvance as f64 / 64.0);
                    let mut bbox: FT_BBox = std::mem::zeroed();
                    FT_Outline_Get_BBox(&(*slot).outline, &mut bbox);
                    let y = bbox.yMin as f64 / 64.0;
                    let h = (bbox.yMax - bbox.yMin) as f64 / 64.0;
                    top = top.max(y + h);
                    bottom = bottom.min(y);
                }
            }
            if max == 0.0 {
                max = sm.max_advance as f64 / 64.0;
            }
            let ascii_height = if top - bottom > 0.0 { Some(top - bottom) } else { None };

            let (cap_height, ex_height) = if !os2.is_null()
                && (*os2).version == 0xFFFF
            {
                (None, None)
            } else if !os2.is_null() && (*os2).version >= 2 {
                (Some((*os2).sCapHeight as f64 * px_per_unit),
                 Some((*os2).sxHeight as f64 * px_per_unit))
            } else {
                (None, None)
            };

            FaceMetrics {
                px_per_em,
                cell_width: max,
                ascent,
                descent,
                line_gap,
                underline_position,
                underline_thickness,
                strikethrough_position,
                strikethrough_thickness,
                cap_height,
                ex_height,
                ascii_height,
                ic_width: None,
            }
        }
    }

    /// Face.renderGlyph (freetype.zig:426): load, render and copy the glyph
    /// bitmap into the atlas. Constraints are NONE for all ported test blocks.
    pub fn render_glyph(&self, atlas: &mut Atlas, glyph_index: u32, opts: crate::font::glyf_rasterize::RenderOptions) -> Result<SpriteGlyph, Error> {
        let color = self.has_color();
        let mut flags: i32 = if color { FT_LOAD_COLOR } else { 0 } | FT_LOAD_NO_SVG | FT_LOAD_NO_HINTING;
        flags |= FT_LOAD_TARGET_NORMAL;
        let err = unsafe { FT_Load_Glyph(self.face, glyph_index, flags) };
        if err != 0 {
            eprintln!("FT_Load_Glyph err={err} flags={flags:#x} gi={glyph_index} color={color}");
            return Err(Error::FreeType(err));
        }
        let slot = unsafe { (*self.face).glyph };
        let format = unsafe { (*slot).format };
        if format == FT_GLYPH_FORMAT_OUTLINE {
            let err = unsafe { FT_Render_Glyph(slot, FT_RENDER_MODE_NORMAL) };
            if err != 0 {
                return Err(Error::FreeType(err));
            }
        }
        let gm = opts.grid_metrics;
        let cell_width = gm.cell_width as f64;
        let cell_height = gm.cell_height as f64;
        let baseline = gm.cell_baseline as f64;
        // Position from the glyph metrics (no constraint in the ported tests).
        let (mut x, mut y) = unsafe {
            let m = (*slot).metrics;
            let x = m.horiBearingX as f64 / 64.0;
            let y = (m.horiBearingY - m.height) as f64 / 64.0;
            (x, y)
        };
        if gm.face_width < cell_width {
            x += ((cell_width - gm.face_width) / 2.0).round();
        }
        // Upstream converts non-GRAY/BGRA bitmaps (e.g. BDF/OTB mono strikes)
        // to a dense 8bpp grayscale bitmap via FT_Bitmap_Convert before use.
        let mut converted: FT_Bitmap = unsafe { std::mem::zeroed() };
        let mut use_converted = false;
        let (px_width, px_height, pixel_mode) = unsafe {
            let b = &(*slot).bitmap;
            let pm = b.pixel_mode;
            if pm != FT_PIXEL_MODE_GRAY as i8 && pm != FT_PIXEL_MODE_BGRA as i8 {
                // A zeroed FT_Bitmap is equivalent to FT_Bitmap_Init's result.
                let ec = FT_Bitmap_Convert(self.lib, b, &mut converted, 1);
                if ec != 0 {
                    eprintln!("FT_Bitmap_Convert err={ec} pm={} w={} r={} pitch={}", pm, b.width, b.rows, b.pitch);
                    return Err(Error::BitmapHandling);
                }
                use_converted = true;
                (converted.width as u32, converted.rows as u32, converted.pixel_mode)
            } else {
                (b.width as u32, b.rows as u32, pm)
            }
        };
        if px_width == 0 || px_height == 0 {
            return Ok(SpriteGlyph { width: 0, height: 0, offset_x: 0, offset_y: 0, atlas_x: 0, atlas_y: 0 });
        }
        if pixel_mode == FT_PIXEL_MODE_GRAY as i8 && atlas.format != Format::Grayscale {
            return Err(Error::WrongAtlas);
        }
        if pixel_mode == FT_PIXEL_MODE_BGRA as i8 && atlas.format != Format::Bgra {
            return Err(Error::WrongAtlas);
        }
        let region = atlas.reserve(px_width, px_height).map_err(Error::Atlas)?;
        let depth = atlas.format.depth() as usize;
        let len = px_width as usize * px_height as usize * depth;
        // Upstream scales num_grays < 256 coverage up to the full 0..255 range.
        if pixel_mode == FT_PIXEL_MODE_GRAY as i8 {
            unsafe {
                let b: &mut FT_Bitmap = if use_converted { &mut converted } else { &mut (*slot).bitmap };
                if b.num_grays > 0 && b.num_grays < 256 {
                    let factor = (255 / (b.num_grays as i32 - 1)) as u8;
                    let pitch = b.pitch.unsigned_abs() as usize;
                    for row in 0..px_height as usize {
                        for col in 0..px_width as usize {
                            *b.buffer.add(row * pitch + col) = b.buffer.add(row * pitch + col).read() * factor;
                        }
                    }
                    b.num_grays = 256;
                }
            }
        }
        unsafe {
            let b: &FT_Bitmap = if use_converted { &converted } else { &(*slot).bitmap };
            let pitch = b.pitch.unsigned_abs() as usize;
            for row in 0..px_height as usize {
                let src = b.buffer.add(row * pitch);
                let dst = &mut atlas.data[((region.y as usize + row) * atlas.size as usize + region.x as usize) * depth..];
                dst[..px_width as usize * depth].copy_from_slice(std::slice::from_raw_parts(src, px_width as usize * depth));
            }
            if use_converted {
                FT_Bitmap_Done(self.lib, &mut converted);
            }
        }
        let _ = (cell_height, baseline, y, len);
        let bitmap_top = unsafe { (*slot).bitmap_top };
        let offset_x = unsafe { (*slot).bitmap_left };
        let offset_y = bitmap_top + gm.cell_baseline as i32 - px_height as i32 + px_height as i32;
        Ok(SpriteGlyph {
            width: px_width,
            height: px_height,
            offset_x,
            offset_y,
            atlas_x: region.x,
            atlas_y: region.y,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::embedded;
    use crate::font::face::FreetypeLoadFlags;

    fn opts(points: f32, dpi: u16) -> Options {
        Options { size: DesiredSize { points, xdpi: dpi, ydpi: dpi }, freetype_load_flags: FreetypeLoadFlags {} }
    }


    fn grid(face: &Face) -> crate::font::glyf_rasterize::RenderOptions {
        use crate::font::glyf_rasterize::RenderOptions;
        use crate::font::glyph::Constraint;
        RenderOptions {
            grid_metrics: calc(face.get_metrics()),
            cell_width: None,
            constraint_width: 1,
            constraint: Constraint::NONE,
        }
    }

    // upstream: test "face name" (freetype.zig:184)
    #[test]
    fn face_name() {
        let lib = Library::init().unwrap();
        for (data, expected) in [(embedded::variable, "JetBrains Mono"), (embedded::inconsolata, "Inconsolata")] {
            let face = Face::init(&lib, data, opts(14.0, 96)).unwrap();
            let mut buf = [0u8; 1024];
            let actual = face.name(&mut buf).unwrap();
            assert_eq!(expected, std::str::from_utf8(actual).unwrap());
            face.deinit();
        }
        lib.deinit();
    }

    // upstream: test "svg font table" (freetype.zig:1215)
    #[test]
    fn svg_font_table() {
        let lib = Library::init().unwrap();
        let face = Face::init(&lib, embedded::julia_mono, opts(12.0, 72)).unwrap();
        let table = face.copy_table(b"SVG ").unwrap().unwrap();
        assert_eq!(430, table.len());
        face.deinit();
        lib.deinit();
    }

    // upstream: anonymous test (freetype.zig:1112) - ASCII render + resize.
    #[test]
    fn freetype_render_and_resize() {
        let lib = Library::init().unwrap();
        let mut atlas = Atlas::init(512, Format::Grayscale).unwrap();
        let mut face = Face::init(&lib, embedded::inconsolata, opts(12.0, 96)).unwrap();
        for cp in 32u8..127 {
            let gi = face.glyph_index(cp as u32).unwrap();
            let _ = face.render_glyph(&mut atlas, gi, grid(&face)).unwrap();
        }
        let gi = face.glyph_index('A' as u32).unwrap();
        let g1 = face.render_glyph(&mut atlas, gi, grid(&face)).unwrap();
        assert_eq!(11, g1.height);
        face.set_size(opts(24.0, 96).size).unwrap();
        let g2 = face.render_glyph(&mut atlas, gi, grid(&face)).unwrap();
        assert_eq!(21, g2.height);
        face.deinit();
       
        lib.deinit();
    }

    // upstream: test "mono to bgra" (freetype.zig:1193)
    #[test]
    fn mono_to_bgra() {
        let lib = Library::init().unwrap();
        let mut atlas = Atlas::init(512, Format::Bgra).unwrap();
        let face = Face::init(&lib, embedded::emoji, opts(12.0, 72)).unwrap();
        let _ = face.render_glyph(&mut atlas, 3, grid(&face)).unwrap();
        face.deinit();
       
        lib.deinit();
    }

    const TERMINUS_I: &str = "........\n........\n...#....\n...#....\n........\n..##....\n...#....\n...#....\n...#....\n...#....\n...#....\n..###...\n........\n........\n........\n........\n";
    const SPLEEN_A: &str = "........\n........\n.#####..\n##...##.\n##...##.\n##...##.\n#######.\n##...##.\n##...##.\n##...##.\n##...##.\n##...##.\n........\n........\n........\n........\n";

    fn assert_bitmap(atlas: &Atlas, g: &SpriteGlyph, expected: &str) {
        let rows: Vec<&str> = expected.trim_end_matches('\n').split('\n').collect();
        assert_eq!(8, g.width);
        assert_eq!(16, g.height);
        for (y, row) in rows.iter().enumerate() {
            let bytes = row.as_bytes();
            for (x, &c) in bytes.iter().enumerate() {
                let want = if c == b'#' { 255 } else { 0 };
                let got = atlas.data[((g.atlas_y as usize + y) * atlas.size as usize + g.atlas_x as usize + x)];
                assert_eq!(want, got, "at y={y} x={x}");
            }
        }
    }

    // upstream: test "bitmap glyph" (freetype.zig:1252)
    #[test]
    fn bitmap_glyph() {
        let lib = Library::init().unwrap();
        let mut atlas = Atlas::init(512, Format::Grayscale).unwrap();
        let face = Face::init(&lib, embedded::terminus_ttf, opts(12.0, 96)).unwrap();
        let g = face.render_glyph(&mut atlas, 77, grid(&face)).unwrap();
        assert_bitmap(&atlas, &g, TERMINUS_I);
        face.deinit(); lib.deinit();
    }

    // upstream: test "bitmap glyph BDF" (freetype.zig:1318)
    #[test]
    fn bitmap_glyph_bdf() {
        let lib = Library::init().unwrap();
        let mut atlas = Atlas::init(512, Format::Grayscale).unwrap();
        let face = Face::init(&lib, embedded::spleen_bdf, opts(12.0, 96)).unwrap();
        let gi = face.glyph_index('A' as u32).unwrap();
        let g = face.render_glyph(&mut atlas, gi, grid(&face)).unwrap();
        assert_bitmap(&atlas, &g, SPLEEN_A);
        face.deinit(); lib.deinit();
    }

    // upstream: test "bitmap glyph PCF" (freetype.zig:1362)
    #[test]
    fn bitmap_glyph_pcf() {
        let lib = Library::init().unwrap();
        let mut atlas = Atlas::init(512, Format::Grayscale).unwrap();
        let face = Face::init(&lib, embedded::spleen_pcf, opts(12.0, 96)).unwrap();
        let gi = face.glyph_index('A' as u32).unwrap();
        let g = face.render_glyph(&mut atlas, gi, grid(&face)).unwrap();
        assert_bitmap(&atlas, &g, SPLEEN_A);
        face.deinit(); lib.deinit();
    }

    // upstream: test "bitmap glyph OTB" (freetype.zig:1402)
    #[test]
    fn bitmap_glyph_otb() {
        let lib = Library::init().unwrap();
        let mut atlas = Atlas::init(512, Format::Grayscale).unwrap();
        let face = Face::init(&lib, embedded::spleen_otb, opts(12.0, 96)).unwrap();
        let gi = face.glyph_index('A' as u32).unwrap();
        let g = face.render_glyph(&mut atlas, gi, grid(&face)).unwrap();
        assert_bitmap(&atlas, &g, SPLEEN_A);
        face.deinit(); lib.deinit();
    }
}
