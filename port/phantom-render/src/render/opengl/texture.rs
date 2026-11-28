// SPDX-License-Identifier: MIT
// Upstream: src/renderer/opengl/Texture.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Wrapper for handling textures (upstream/src/renderer/opengl/Texture.zig).
use glow::HasContext;

use crate::render::Error;

#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub format: u32,
    pub internal_format: u32,
    pub target: u32,
    pub min_filter: u32,
    pub mag_filter: u32,
    pub wrap_s: u32,
    pub wrap_t: u32,
}

pub struct Texture<'a> {
    pub gl: &'a glow::Context,
    pub texture: glow::Texture,
    pub width: usize,
    pub height: usize,
    pub format: u32,
    pub target: u32,
}

impl<'a> Texture<'a> {
    pub fn init(
        gl: &'a glow::Context,
        opts: Options,
        width: usize,
        height: usize,
        data: Option<&[u8]>,
    ) -> Result<Self, Error> {
        unsafe {
            let texture = gl.create_texture().map_err(|_| Error::OpenGLFailed)?;
            gl.bind_texture(opts.target, Some(texture));
            gl.tex_parameter_i32(opts.target, glow::TEXTURE_WRAP_S, opts.wrap_s as i32);
            gl.tex_parameter_i32(opts.target, glow::TEXTURE_WRAP_T, opts.wrap_t as i32);
            gl.tex_parameter_i32(opts.target, glow::TEXTURE_MIN_FILTER, opts.min_filter as i32);
            gl.tex_parameter_i32(opts.target, glow::TEXTURE_MAG_FILTER, opts.mag_filter as i32);
            let pixels = glow::PixelUnpackData::Slice(data);
            gl.tex_image_2d(
                opts.target,
                0,
                opts.internal_format as i32,
                width as i32,
                height as i32,
                0,
                opts.format,
                glow::UNSIGNED_BYTE,
                pixels,
            );
            gl.bind_texture(opts.target, None);
            Ok(Self {
                gl,
                texture,
                width,
                height,
                format: opts.format,
                target: opts.target,
            })
        }
    }

    pub fn deinit(self) {
        unsafe { self.gl.delete_texture(self.texture) }
    }

    /// Replace a region of the texture; the caller must supply matching data.
    pub fn replace_region(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        data: &[u8],
    ) -> Result<(), Error> {
        unsafe {
            self.gl.bind_texture(self.target, Some(self.texture));
            self.gl.tex_sub_image_2d(
                self.target,
                0,
                x as i32,
                y as i32,
                width as i32,
                height as i32,
                self.format,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(data)),
            );
            self.gl.bind_texture(self.target, None);
            Ok(())
        }
    }
}
