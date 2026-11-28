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

pub mod discovery {
    use super::*;

    #[derive(Debug, Clone)]
    pub struct Descriptor {
        pub path: String,
        pub family: String,
        pub style: Style,
        pub index: u32,
    }

    pub struct Discover {
        pub descriptors: Vec<Descriptor>,
    }

    impl Discover {
        pub fn init(alloc: phantom_util::Allocator) -> Result<Discover, Error> {
            todo!()
        }
        pub fn deinit(self) {
            todo!()
        }
        pub fn query(&mut self, family: &str) -> Vec<Descriptor> {
            todo!()
        }
    }
}

pub mod face {
    use super::*;

    #[derive(Debug, Clone, Copy)]
    pub struct DesiredSize {
        pub points: f32,
        pub dpi: u32,
    }

    pub struct Face {
        pub descriptor: discovery::Descriptor,
        pub size: DesiredSize,
    }

    impl Face {
        pub fn init(desc: discovery::Descriptor, size: DesiredSize) -> Result<Face, Error> {
            todo!()
        }
        pub fn deinit(self) {
            todo!()
        }
    }
}

pub mod shaper {
    use super::*;

    #[derive(Debug, Clone)]
    pub struct Run {
        pub glyphs: Vec<u32>,
        pub advances: Vec<f32>,
    }

    pub struct Shaper {
        pub face: face::Face,
    }

    impl Shaper {
        pub fn init(face: face::Face) -> Result<Shaper, Error> {
            todo!()
        }
        pub fn shape(&mut self, text: &str) -> Result<Run, Error> {
            todo!()
        }
    }

    pub type ShaperCache = Vec<Run>;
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

pub mod opentype {
    use super::*;

    pub fn parse(data: &[u8]) -> Result<(), Error> {
        todo!()
    }
}

pub mod sprite {
    use super::*;

    pub fn draw(data: &mut [u8]) -> Result<(), Error> {
        todo!()
    }
}
