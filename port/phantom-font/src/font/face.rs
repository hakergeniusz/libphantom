// SPDX-License-Identifier: MIT
// Upstream: src/font/face.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Face API: desired sizes, variation IDs and the compile-time face switch.

pub mod freetype;
pub mod coretext;
pub mod web_canvas;

use crate::font::discovery::Descriptor;
use crate::font::Error;

/// If a DPI can't be calculated, this DPI is used.
pub const default_dpi: u16 = 96;

/// Options for initializing a font face.
#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub size: DesiredSize,
    pub freetype_load_flags: FreetypeLoadFlags,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct FreetypeLoadFlags {}

pub const freetype_load_flags_default: FreetypeLoadFlags = FreetypeLoadFlags {};

/// The desired size for loading a font.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DesiredSize {
    /// Desired size in points
    pub points: f32,
    /// The DPI of the screen so we can convert points to pixels.
    pub xdpi: u16,
    pub ydpi: u16,
}

impl DesiredSize {
    /// Converts points to pixels (1 point = 1/72 inch).
    pub fn pixels(self) -> f32 {
        (self.points * self.ydpi as f32) / 72.0
    }
}

/// A font variation setting, mirroring the CSS font-variation-settings
/// property.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Variation {
    pub id: Id,
    pub value: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Id {
    pub d: u8,
    pub c: u8,
    pub b: u8,
    pub a: u8,
}

impl Id {
    pub fn init(v: &[u8; 4]) -> Id {
        Id {
            a: v[0],
            b: v[1],
            c: v[2],
            d: v[3],
        }
    }

    /// Converts the ID to a four-byte tag.
    pub fn str(self) -> [u8; 4] {
        [self.a, self.b, self.c, self.d]
    }

    pub fn as_u32(self) -> u32 {
        u32::from_be_bytes(self.str())
    }
}

/// Face implementation for the compile options (`.fontconfig_freetype` on
/// Linux). CoreText and web-canvas faces are deferred platform paths.
#[derive(Debug)]
pub struct Face {
    pub descriptor: Descriptor,
    pub size: DesiredSize,
}

impl Face {
    pub fn init(desc: Descriptor, size: DesiredSize) -> Result<Face, Error> {
        Ok(Face {
            descriptor: desc,
            size,
        })
    }

    pub fn deinit(self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test { refAllDecls(@This()) }
    #[test]
    fn ref_all_decls() {
        let _ = std::mem::size_of::<DesiredSize>();
        let _ = std::mem::size_of::<Variation>();
        let _ = std::mem::size_of::<Id>();
        let _ = std::mem::size_of::<Options>();
        let _ = std::mem::size_of::<Face>();
    }

    // upstream: test "Variation.Id: wght should be 2003265652"
    #[test]
    fn Variation_Id_wght_should_be_2003265652() {
        let id = Id::init(b"wght");
        assert_eq!(2003265652, id.as_u32());
        assert_eq!(*b"wght", id.str());
    }

    // upstream: test "Variation.Id: slnt should be 1936486004"
    #[test]
    fn Variation_Id_slnt_should_be_1936486004() {
        let id = Id {
            a: b's',
            b: b'l',
            c: b'n',
            d: b't',
        };
        assert_eq!(1936486004, id.as_u32());
        assert_eq!(*b"slnt", id.str());
    }
}
