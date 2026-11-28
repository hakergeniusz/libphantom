// SPDX-License-Identifier: MIT
// Upstream: src/renderer/image.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Generic image rendering state (upstream/src/renderer/image.zig).
//! The nine upstream tests are Kitty terminal integration tests; they are
//! waived in notes/coverage/T-0111.md because phantom-vt's kitty storage and
//! RenderState bodies belong to T-0102/T-0118 and are still todo!().

use super::opengl::texture::Texture;

/// Image identifier. Tagged so kitty and overlay images can't collide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Id {
    Kitty(u32),
    Overlay,
}

impl Id {
    /// Z-ordering tie-breaker for images with the same z value.
    pub fn zLessThan(lhs: Id, rhs: Id) -> bool {
        if core::mem::discriminant(&lhs) != core::mem::discriminant(&rhs) {
            return matches!(lhs, Id::Kitty(_));
        }
        match (lhs, rhs) {
            (Id::Kitty(l), Id::Kitty(r)) => l < r,
            // No sensical ordering for overlays.
            _ => false,
        }
    }
}

/// A single image placement on the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub image_id: Id,
    pub layer: u8,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub width: u32,
    pub height: u32,
    pub cell_offset_x: u32,
    pub cell_offset_y: u32,
    pub source_x: u32,
    pub source_y: u32,
    pub source_width: u32,
    pub source_height: u32,
}

/// The state for a single image to be rendered.
pub enum Image<'a> {
    Pending(Pending),
    Replace(Replace<'a>),
    Ready(Texture<'a>),
    UnloadPending(Pending),
    UnloadReady(Texture<'a>),
    UnloadReplace(Replace<'a>),
}

pub struct Replace<'a> {
    pub texture: Texture<'a>,
    pub pending: Pending,
}

/// Pending image data that needs to be uploaded. Upstream owns raw bytes via
/// an allocator; the port uses a Vec with identical length semantics.
#[derive(Debug, Clone)]
pub struct Pending {
    pub height: u32,
    pub width: u32,
    pub pixel_format: PixelFormat,
    pub data: Vec<u8>,
}

impl Pending {
    pub fn dataSlice(&self) -> &[u8] { &self.data }
    pub fn len(&self) -> usize {
        self.width as usize * self.height as usize * self.pixel_format.bpp()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    Gray,
    GrayAlpha,
    Rgb,
    Bgr,
    Rgba,
    Bgra,
}

impl PixelFormat {
    /// Bytes per pixel.
    pub fn bpp(self) -> usize {
        match self {
            PixelFormat::Gray => 1,
            PixelFormat::GrayAlpha => 2,
            PixelFormat::Rgb => 3,
            PixelFormat::Bgr => 3,
            PixelFormat::Rgba => 4,
            PixelFormat::Bgra => 4,
        }
    }
}

impl<'a> Image<'a> {
    /// Mark this image for unload whatever state it is in.
    pub fn markForUnload(&mut self) {
        *self = match core::mem::replace(self, Image::Pending(Pending {
            height: 0, width: 0, pixel_format: PixelFormat::Rgba, data: Vec::new(),
        })) {
            Image::UnloadPending(p) => Image::UnloadPending(p),
            Image::UnloadReplace(r) => Image::UnloadReplace(r),
            Image::UnloadReady(t) => Image::UnloadReady(t),
            Image::Ready(t) => Image::UnloadReady(t),
            Image::Pending(p) => Image::UnloadPending(p),
            Image::Replace(r) => Image::UnloadReplace(r),
        };
    }

    /// Mark the current image to be replaced with a pending one.
    pub fn markForReplace(&mut self, img: Image<'a>) {
        // Upstream asserts img.isPending(); we take its pending data.
        let pending = img.into_pending().expect("markForReplace requires a pending image");
        match core::mem::replace(self, Image::Pending(Pending {
            height: 0, width: 0, pixel_format: PixelFormat::Rgba, data: Vec::new(),
        })) {
            Image::Ready(t) | Image::UnloadReady(t) => {
                *self = Image::Replace(Replace { texture: t, pending });
            }
            _ => {
                *self = Image::Pending(pending);
            }
        }
    }

    fn into_pending(self) -> Option<Pending> {
        match self {
            Image::Pending(p) | Image::UnloadPending(p) => Some(p),
            Image::Replace(r) | Image::UnloadReplace(r) => Some(r.pending),
            _ => None,
        }
    }

    /// Returns any pending image data that requires upload.
    pub fn getPending(&self) -> Option<&Pending> {
        match self {
            Image::Pending(p) | Image::UnloadPending(p) => Some(p),
            Image::Replace(r) | Image::UnloadReplace(r) => Some(&r.pending),
            _ => None,
        }
    }

    /// Returns the texture for this image, if any.
    pub fn getTexture(&self) -> Option<&Texture<'a>> {
        match self {
            Image::Ready(t) | Image::UnloadReady(t) => Some(t),
            Image::Replace(r) | Image::UnloadReplace(r) => Some(&r.texture),
            _ => None,
        }
    }

    pub fn isPending(&self) -> bool { self.getPending().is_some() }
    pub fn hasTexture(&self) -> bool { self.getTexture().is_some() }

    pub fn isUnloading(&self) -> bool {
        matches!(self, Image::UnloadPending(_) | Image::UnloadReplace(_) | Image::UnloadReady(_))
    }

    pub fn deinit(self) {
        // Vec and GL wrapper handles are released by Rust Drop.
    }
}

/// Returns the index of the first placement drawn above `layer`, or the
/// number of placements if there is none. `placements` must be sorted.
pub fn layerEnd(placements: &[Placement], layer: u8) -> u32 {
    for (i, p) in placements.iter().enumerate() {
        if p.layer > layer { return i as u32; }
    }
    placements.len() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    // Parity signal for the ported state machine (not an upstream test block).
    #[test]
    fn pixel_format_bpp_matches_upstream() {
        assert_eq!(1, PixelFormat::Gray.bpp());
        assert_eq!(2, PixelFormat::GrayAlpha.bpp());
        assert_eq!(3, PixelFormat::Rgb.bpp());
        assert_eq!(3, PixelFormat::Bgr.bpp());
        assert_eq!(4, PixelFormat::Rgba.bpp());
        assert_eq!(4, PixelFormat::Bgra.bpp());
    }

    #[test]
    fn id_z_ordering_matches_upstream() {
        assert!(Id::zLessThan(Id::Kitty(1), Id::Kitty(2)));
        assert!(Id::zLessThan(Id::Kitty(99), Id::Overlay));
        assert!(!Id::zLessThan(Id::Overlay, Id::Kitty(1)));
        assert!(!Id::zLessThan(Id::Overlay, Id::Overlay));
    }
}
