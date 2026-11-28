// SPDX-License-Identifier: MIT
// Upstream: src/renderer/opengl/Target.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Render target: an sRGB texture-backed framebuffer plus a plain RGBA8
//! export texture for dma-buf presentation (upstream/opengl/Target.zig).
use glow::HasContext;

use crate::render::Error;

#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub width: usize,
    pub height: usize,
}

pub struct Target<'a> {
    pub gl: &'a glow::Context,
    pub framebuffer: glow::Framebuffer,
    pub texture: glow::Texture,
    pub export_texture: glow::Texture,
    pub export_framebuffer: glow::Framebuffer,
    pub width: usize,
    pub height: usize,
}

impl<'a> Target<'a> {
    pub fn init(gl: &'a glow::Context, opts: Options) -> Result<Self, Error> {
        unsafe {
            let texture = create_color_texture(
                gl,
                glow::SRGB8_ALPHA8,
                glow::RGBA,
                opts.width,
                opts.height,
            )?;
            let fbo = create_framebuffer(gl, texture)?;
            let export_texture = create_color_texture(
                gl,
                glow::RGBA8,
                glow::RGBA,
                opts.width,
                opts.height,
            )?;
            let export_fbo = match create_framebuffer(gl, export_texture) {
                Ok(f) => f,
                Err(e) => {
                    gl.delete_framebuffer(fbo);
                    gl.delete_texture(texture);
                    gl.delete_texture(export_texture);
                    return Err(e);
                }
            };
            Ok(Self {
                gl,
                framebuffer: fbo,
                texture,
                export_texture,
                export_framebuffer: export_fbo,
                width: opts.width,
                height: opts.height,
            })
        }
    }

    pub fn deinit(self) {
        unsafe {
            self.gl.delete_framebuffer(self.framebuffer);
            self.gl.delete_texture(self.texture);
            self.gl.delete_framebuffer(self.export_framebuffer);
            self.gl.delete_texture(self.export_texture);
        }
    }

    /// Read the current framebuffer into tightly-packed RGBA8 CPU memory.
    pub fn read_pixels_alloc(&self) -> Result<Vec<u8>, Error> {
        unsafe {
            self.gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(self.framebuffer));
            let mut pixels = vec![0u8; self.width * self.height * 4];
            self.gl.read_pixels(
                0,
                0,
                self.width as i32,
                self.height as i32,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut pixels)),
            );
            self.gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
            Ok(pixels)
        }
    }

    /// Export the rendered sRGB texture into the RGBA8 texture via a blit.
    /// The EGLImage/dma-buf export itself is deferred to W3 presentation.
    pub fn blit_to_export(&self) {
        unsafe {
            self.gl.disable(glow::FRAMEBUFFER_SRGB);
            self.gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(self.framebuffer));
            self.gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(self.export_framebuffer));
            self.gl.blit_framebuffer(
                0,
                0,
                self.width as i32,
                self.height as i32,
                0,
                0,
                self.width as i32,
                self.height as i32,
                glow::COLOR_BUFFER_BIT,
                glow::NEAREST,
            );
            self.gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
            self.gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);
            self.gl.enable(glow::FRAMEBUFFER_SRGB);
        }
    }
}

unsafe fn create_color_texture(
    gl: &glow::Context,
    internal_format: u32,
    format: u32,
    width: usize,
    height: usize,
) -> Result<glow::Texture, Error> {
    let texture = gl.create_texture().map_err(|_| Error::OpenGLFailed)?;
    gl.bind_texture(glow::TEXTURE_2D, Some(texture));
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::NEAREST as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        internal_format as i32,
        width as i32,
        height as i32,
        0,
        format,
        glow::UNSIGNED_BYTE,
        glow::PixelUnpackData::Slice(None),
    );
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_BASE_LEVEL, 0);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, 0);
    gl.bind_texture(glow::TEXTURE_2D, None);
    Ok(texture)
}

unsafe fn create_framebuffer(gl: &glow::Context, texture: glow::Texture) -> Result<glow::Framebuffer, Error> {
    let fbo = gl.create_framebuffer().map_err(|_| Error::OpenGLFailed)?;
    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
    gl.framebuffer_texture_2d(
        glow::FRAMEBUFFER,
        glow::COLOR_ATTACHMENT0,
        glow::TEXTURE_2D,
        Some(texture),
        0,
    );
    let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
    gl.bind_framebuffer(glow::FRAMEBUFFER, None);
    if status != glow::FRAMEBUFFER_COMPLETE {
        return Err(Error::FramebufferIncomplete);
    }
    Ok(fbo)
}
