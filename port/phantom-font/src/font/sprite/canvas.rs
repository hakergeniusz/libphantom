// SPDX-License-Identifier: MIT
// Upstream: src/font/sprite/canvas.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-29
//! 2D alpha8 canvas for sprite glyphs. Faithful translation of the
//! rectangular-drawing subset of src/font/sprite/canvas.zig: pixel/rect,
//! trim and writeAtlas. z2d's surface is represented by a tightly packed
//! alpha8 Vec; the only draw primitives needed by portable sprite tests are
//! axis-aligned rectangles.

use super::super::atlas::{Atlas, AtlasError, Region};

pub const COLOR_ON: u8 = 255;
pub const COLOR_OFF: u8 = 0;

/// Canvas (sprite/canvas.zig:75).
pub struct Canvas {
    pub buf: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub padding_x: u32,
    pub padding_y: u32,
    pub clip_top: u32,
    pub clip_left: u32,
    pub clip_right: u32,
    pub clip_bottom: u32,
}

impl Canvas {
    /// Canvas.init (sprite/canvas.zig:85): surface is width+2*padding_x by
    /// height+2*padding_y, zero-filled.
    pub fn init(width: u32, height: u32, padding_x: u32, padding_y: u32) -> Canvas {
        let w = width.saturating_add(2 * padding_x);
        let h = height.saturating_add(2 * padding_y);
        Canvas {
            buf: vec![0; (w as usize) * (h as usize)],
            width: w,
            height: h,
            padding_x,
            padding_y,
            clip_top: 0,
            clip_left: 0,
            clip_right: 0,
            clip_bottom: 0,
        }
    }

    /// Canvas.pixel (sprite/canvas.zig:270): coordinates are cell-relative;
    /// padding shifts them into surface space. z2d clips out-of-bounds writes.
    pub fn pixel(&mut self, x: i32, y: i32, color: u8) {
        let sx = x + self.padding_x as i32;
        let sy = y + self.padding_y as i32;
        if sx < 0 || sy < 0 || sx >= self.width as i32 || sy >= self.height as i32 {
            return;
        }
        self.buf[(sy as usize) * (self.width as usize) + (sx as usize)] = color;
    }

    /// Canvas.rect (sprite/canvas.zig:277).
    pub fn rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: u8) {
        for yy in y..y.saturating_add(height) {
            for xx in x..x.saturating_add(width) {
                self.pixel(xx, yy, color);
            }
        }
    }

    /// Canvas.trim (sprite/canvas.zig:159): remove fully transparent edges.
    fn trim(&mut self) {
        let width = self.width;
        let height = self.height;
        while self.clip_top < height - self.clip_bottom {
            let y = self.clip_top;
            let mut found = false;
            for x in self.clip_left..(width - self.clip_right) {
                if self.buf[(y as usize) * width as usize + x as usize] != 0 {
                    found = true;
                    break;
                }
            }
            if found {
                break;
            }
            self.clip_top += 1;
        }
        while self.clip_bottom < height - self.clip_top {
            let y = height - self.clip_bottom - 1;
            let mut found = false;
            for x in self.clip_left..(width - self.clip_right) {
                if self.buf[(y as usize) * width as usize + x as usize] != 0 {
                    found = true;
                    break;
                }
            }
            if found {
                break;
            }
            self.clip_bottom += 1;
        }
        while self.clip_left < width - self.clip_right {
            let x = self.clip_left;
            let mut found = false;
            for y in self.clip_top..(height - self.clip_bottom) {
                if self.buf[(y as usize) * width as usize + x as usize] != 0 {
                    found = true;
                    break;
                }
            }
            if found {
                break;
            }
            self.clip_left += 1;
        }
        while self.clip_right < width - self.clip_left {
            let x = width - self.clip_right - 1;
            let mut found = false;
            for y in self.clip_top..(height - self.clip_bottom) {
                if self.buf[(y as usize) * width as usize + x as usize] != 0 {
                    found = true;
                    break;
                }
            }
            if found {
                break;
            }
            self.clip_right += 1;
        }
    }

    /// Canvas.writeAtlas (sprite/canvas.zig:105).
    pub fn write_atlas(&mut self, atlas: &mut Atlas) -> Result<Region, AtlasError> {
        self.trim();
        let region_width = self
            .width
            .saturating_sub(self.clip_left)
            .saturating_sub(self.clip_right);
        let region_height = self
            .height
            .saturating_sub(self.clip_top)
            .saturating_sub(self.clip_bottom);
        let region = atlas.reserve(region_width, region_height)?;
        if region.width > 0 && region.height > 0 {
            atlas.setFromLarger(
                region,
                &self.buf,
                self.width,
                self.clip_left,
                self.clip_top,
            );
        }
        Ok(region)
    }
}
