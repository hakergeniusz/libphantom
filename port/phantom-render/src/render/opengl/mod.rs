// SPDX-License-Identifier: MIT
// Upstream: src/renderer/OpenGL.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Graphics API wrapper for OpenGL (upstream/src/renderer/OpenGL.zig).
use glow::HasContext;

pub mod buffer;
pub mod device;
pub mod frame;
pub mod pipeline;
pub mod renderpass;
pub mod sampler;
pub mod shaders;
pub mod target;
pub mod texture;

pub use buffer::{Buffer, Options as BufferOptions};
pub use device::Device;
pub use frame::Frame;
pub use pipeline::Pipeline;
pub use renderpass::RenderPass;
pub use sampler::Sampler;
pub use shaders::Shaders;
pub use target::Target;
pub use texture::Texture;

use crate::render::shadertoy::Target as ShadertoyTarget;

/// We require at least OpenGL 4.3 (upstream MIN_VERSION_*).
pub const MIN_VERSION_MAJOR: u32 = 4;
pub const MIN_VERSION_MINOR: u32 = 3;
/// Triple-buffering gives the GPU room to pipeline renders.
pub const swap_chain_count: usize = 3;
pub const custom_shader_target: ShadertoyTarget = ShadertoyTarget::Glsl;
/// The fragCoord for OpenGL shaders is +Y = up.
pub const custom_shader_y_is_down: bool = false;

/// Alpha blending mode (upstream configpkg.Config.AlphaBlending).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaBlending {
    Disabled,
    Automatic,
    Always,
}

/// The OpenGL API object. The GL context is created on the render thread and
/// passed in explicitly (glow has no thread-local global like upstream glad).
pub struct OpenGL<'a> {
    pub gl: &'a glow::Context,
    pub blending: AlphaBlending,
    pub device: &'a Device,
}

impl<'a> OpenGL<'a> {
    pub fn init(gl: &'a glow::Context, device: &'a Device, blending: AlphaBlending) -> Self {
        Self { gl, blending, device }
    }

    pub fn deinit(self) {}

    pub fn surfaceSize(&self) -> Result<(u32, u32), crate::render::Error> {
        let mut viewport = [0i32; 4];
        unsafe { self.gl.get_parameter_i32_slice(glow::VIEWPORT, &mut viewport) };
        Ok((viewport[2] as u32, viewport[3] as u32))
    }

    pub fn setViewport(&self, width: u32, height: u32) {
        unsafe { self.gl.viewport(0, 0, width as i32, height as i32) };
    }

    pub fn drawFrameStart(&self) {}
    pub fn drawFrameEnd(&self) {}

    pub fn initShaders(&self, custom_shaders: &[&'static str]) -> Result<Shaders<'a>, crate::render::Error> {
        Shaders::init(self.gl, custom_shaders)
    }

    pub fn initTarget(&self, width: usize, height: usize) -> Result<Target<'a>, crate::render::Error> {
        Target::init(self.gl, target::Options { width, height })
    }

    /// Export a rendered target: dmabuf is deferred to W3 presentation, so
    /// the CPU readback path is used here (upstream's fallback).
    pub fn present(&self, target: &Target<'_>) -> Result<ExportedFrame, crate::render::Error> {
        target.blit_to_export();
        Ok(ExportedFrame::Memory {
            width: target.width as u32,
            height: target.height as u32,
            pixels: target.read_pixels_alloc()?,
        })
    }

    pub fn bufferOptions(&self) -> BufferOptions { BufferOptions::default() }
    pub fn instanceBufferOptions() -> BufferOptions { BufferOptions::default() }
    pub fn uniformBufferOptions() -> BufferOptions { BufferOptions::default() }
    pub fn fgBufferOptions() -> BufferOptions { BufferOptions::default() }
    pub fn bgBufferOptions() -> BufferOptions { BufferOptions::default() }
    pub fn imageBufferOptions() -> BufferOptions { BufferOptions::default() }
    pub fn bgImageBufferOptions() -> BufferOptions { BufferOptions::default() }

    pub fn textureOptions(&self) -> texture::Options {
        texture::Options {
            format: glow::RGBA,
            internal_format: glow::SRGB8_ALPHA8,
            target: glow::TEXTURE_2D,
            min_filter: glow::LINEAR,
            mag_filter: glow::LINEAR,
            wrap_s: glow::CLAMP_TO_EDGE,
            wrap_t: glow::CLAMP_TO_EDGE,
        }
    }

    pub fn samplerOptions(&self) -> sampler::Options {
        sampler::Options {
            min_filter: glow::LINEAR,
            mag_filter: glow::LINEAR,
            wrap_s: glow::CLAMP_TO_EDGE,
            wrap_t: glow::CLAMP_TO_EDGE,
        }
    }

    pub fn imageTextureOptions(&self, format: ImageTextureFormat, srgb: bool) -> texture::Options {
        texture::Options {
            format: match format {
                ImageTextureFormat::Gray => glow::RED,
                ImageTextureFormat::Rgba => glow::RGBA,
                ImageTextureFormat::Bgra => glow::BGRA,
            },
            internal_format: if srgb { glow::SRGB8_ALPHA8 } else { glow::RGBA8 },
            target: glow::TEXTURE_2D,
            min_filter: glow::LINEAR,
            mag_filter: glow::LINEAR,
            wrap_s: glow::CLAMP_TO_EDGE,
            wrap_t: glow::CLAMP_TO_EDGE,
        }
    }

    pub fn beginFrame(&self, health: &'a mut crate::render::Health, target: &'a Target<'a>) -> Frame<'a> {
        Frame::begin(frame::Options {}, health, target)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageTextureFormat {
    Gray,
    Rgba,
    Bgra,
}

/// A finished frame exported for presentation by the apprt.
pub enum ExportedFrame {
    Memory {
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    },
    /// dmabuf export is deferred (W3, requires EGLImage/dma-buf plumbing).
    Dmabuf,
}

impl ExportedFrame {
    pub fn deinit(self) {
        // Vec drops automatically; dmabuf has no resources in this port.
    }
}
