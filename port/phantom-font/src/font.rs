// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/font/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/font/Atlas.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/font/discovery.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/font/face.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/font/Collection.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/font/Metrics.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/font/Glyph.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/font/shape.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/font/SharedGrid.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/font/SharedGridSet.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/font/sprite.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/font/library.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `src/font/` façade (A9). Font binaries/licenses ship verbatim in W1.

pub mod be;
pub mod embedded;
pub mod opentype;
pub mod atlas;
pub mod metrics;
pub mod discovery;
pub mod face;
pub mod shaper;
pub mod shape;
pub mod sprite;
pub mod codepoint_map;
pub mod codepoint_resolver;
pub mod glyph;
pub mod glyf_rasterize;
pub mod collection;
pub mod shared_grid;
pub mod shared_grid_set;
pub mod nerd_font_attributes;
pub mod nerd_font_tables;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Style {
    Regular = 0,
    Bold = 1,
    Italic = 2,
    BoldItalic = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presentation {
    Text,
    Emoji,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Format {
    Bgra = 0,
    Rgba = 1,
    R8 = 2,
}

impl Format {
    pub fn depth(self) -> u8 {
        todo!()
    }
}

pub struct Region {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
    InvalidFace,
    GlyphNotFound,
}

pub struct Atlas {
    pub size: u32,
    pub format: Format,
}

impl Atlas {
    pub fn init(alloc: phantom_util::Allocator, size: u32, format: Format) -> Result<Atlas, Error> {
        todo!()
    }
    pub fn deinit(&mut self, alloc: phantom_util::Allocator) {
        todo!()
    }
    pub fn reserve(&mut self, width: u32, height: u32) -> Result<Region, Error> {
        todo!()
    }
    pub fn set(&mut self, reg: Region, data: &[u8]) {
        todo!()
    }
    pub fn grow(&mut self, alloc: phantom_util::Allocator, size_new: u32) -> Result<(), Error> {
        todo!()
    }
    pub fn clear(&mut self) {
        todo!()
    }
}

pub struct Collection {
    pub faces: Vec<face::Face>,
}

pub struct Glyph {
    pub index: u32,
    pub width: f32,
    pub height: f32,
}

pub struct Metrics {
    pub advance: f32,
    pub ascent: f32,
    pub descent: f32,
}

pub struct SharedGrid {
    pub atlas: Atlas,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SharedGridSetKey {
    pub id: u64,
}

pub struct SharedGridSet {
    pub grids: Vec<SharedGrid>,
}

impl SharedGridSet {
    pub fn init(alloc: phantom_util::Allocator) -> Result<SharedGridSet, Error> {
        todo!()
    }
    pub fn deinit(self) {
        todo!()
    }
}

pub struct Sprite {
    pub region: Region,
}

pub struct SpriteFace {
    pub sprites: Vec<Sprite>,
}

pub struct Library {
    pub descriptors: Vec<discovery::Descriptor>,
}

// upstream test { refAllDecls(@This()) } (src/font/main.zig:75)
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ref_all_decls() {
        let _ = std::mem::size_of::<Atlas>();
        let _ = std::mem::size_of::<Collection>();
        let _ = std::mem::size_of::<Glyph>();
        let _ = std::mem::size_of::<Metrics>();
        let _ = std::mem::size_of::<SharedGrid>();
        let _ = std::mem::size_of::<SharedGridSet>();
        let _ = std::mem::size_of::<Sprite>();
        let _ = std::mem::size_of::<opentype::SVG>();
        let _ = std::mem::size_of::<opentype::OS2>();
        let _ = std::mem::size_of::<opentype::Post>();
        let _ = std::mem::size_of::<opentype::Hhea>();
        let _ = std::mem::size_of::<opentype::Head>();
        let _ = std::mem::size_of::<opentype::Glyf>();
    }
}
