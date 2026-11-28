// SPDX-License-Identifier: MIT
// Upstream: src/renderer/opengl/Sampler.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Wrapper for handling samplers (upstream/src/renderer/opengl/Sampler.zig).
use glow::HasContext;

use crate::render::Error;

#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub min_filter: u32,
    pub mag_filter: u32,
    pub wrap_s: u32,
    pub wrap_t: u32,
}

/// Owns a GL sampler object.
pub struct Sampler<'a> {
    pub gl: &'a glow::Context,
    pub sampler: glow::Sampler,
}

impl<'a> Sampler<'a> {
    pub fn init(gl: &'a glow::Context, opts: Options) -> Result<Self, Error> {
        unsafe {
            let sampler = gl.create_sampler().map_err(|_| Error::OpenGLFailed)?;
            gl.sampler_parameter_i32(sampler, glow::TEXTURE_WRAP_S, opts.wrap_s as i32);
            gl.sampler_parameter_i32(sampler, glow::TEXTURE_WRAP_T, opts.wrap_t as i32);
            gl.sampler_parameter_i32(sampler, glow::TEXTURE_MIN_FILTER, opts.min_filter as i32);
            gl.sampler_parameter_i32(sampler, glow::TEXTURE_MAG_FILTER, opts.mag_filter as i32);
            Ok(Self { gl, sampler })
        }
    }

    pub fn deinit(self) {
        unsafe { self.gl.delete_sampler(self.sampler) }
    }
}
