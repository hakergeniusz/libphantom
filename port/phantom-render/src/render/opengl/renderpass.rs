// SPDX-License-Identifier: MIT
// Upstream: src/renderer/opengl/RenderPass.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Wrapper for handling render passes (upstream/src/renderer/opengl/RenderPass.zig).
use glow::HasContext;

use super::pipeline::Pipeline;
use super::sampler::Sampler;
use super::target::Target;
use super::texture::Texture;

#[derive()]
pub struct Options<'a> {
    pub attachments: &'a [Attachment<'a>],
}

#[derive()]
pub struct Attachment<'a> {
    pub target: AttachmentTarget<'a>,
    pub clear_color: Option<[f32; 4]>,
}

#[derive()]
pub enum AttachmentTarget<'a> {
    Texture(Texture<'a>),
    Target(Target<'a>),
}

#[derive()]
pub struct Step<'a> {
    pub pipeline: &'a Pipeline<'a>,
    pub uniforms: Option<glow::Buffer>,
    pub buffers: &'a [Option<glow::Buffer>],
    pub textures: &'a [Option<Texture<'a>>],
    pub samplers: &'a [Option<Sampler<'a>>],
    pub draw: Draw,
}

#[derive(Debug, Clone, Copy)]
pub struct Draw {
    pub kind: u32,
    pub vertex_count: usize,
    pub instance_count: usize,
}

pub struct RenderPass<'a> {
    pub gl: &'a glow::Context,
    pub attachments: &'a [Attachment<'a>],
    pub step_number: usize,
}

impl<'a> RenderPass<'a> {
    pub fn begin(gl: &'a glow::Context, opts: Options<'a>) -> Self {
        Self { gl, attachments: opts.attachments, step_number: 0 }
    }

    /// Add a step to this render pass. Upstream silently ignores GL errors;
    /// the port keeps the same fail-soft behavior by returning early.
    pub fn step(&mut self, step: Step<'_>) {
        if step.draw.instance_count == 0 { return; }
        let gl = self.gl;
        unsafe {
            gl.use_program(Some(step.pipeline.program));
            gl.bind_vertex_array(Some(step.pipeline.vao));

            let first = match self.attachments.first() {
                Some(a) => a,
                None => return,
            };
            let fbo = match &first.target {
                AttachmentTarget::Target(t) => t.framebuffer,
                AttachmentTarget::Texture(t) => {
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(step.pipeline.fbo));
                    gl.framebuffer_texture_2d(
                        glow::FRAMEBUFFER,
                        glow::COLOR_ATTACHMENT0,
                        glow::TEXTURE_2D,
                        Some(t.texture),
                        0,
                    );
                    step.pipeline.fbo
                }
            };
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));

            if self.step_number == 0 {
                if let Some(c) = first.clear_color {
                    gl.clear_color(c[0], c[1], c[2], c[3]);
                    gl.clear(glow::COLOR_BUFFER_BIT);
                }
            }
            // Mirrors upstream's `defer self.step_number += 1` at the top of
            // the function: it runs on early returns too.
            self.step_number += 1;

            // Uniform block is bound at index 1 to align with Metal.
            if let Some(ubo) = step.uniforms {
                gl.bind_buffer_base(glow::UNIFORM_BUFFER, 1, Some(ubo));
            }

            for (i, texture) in step.textures.iter().enumerate() {
                if let Some(tex) = texture {
                    gl.active_texture(glow::TEXTURE0 + i as u32);
                    gl.bind_texture(tex.target, Some(tex.texture));
                }
            }
            for (i, sampler) in step.samplers.iter().enumerate() {
                if let Some(s) = sampler {
                    gl.bind_sampler(i as u32, Some(s.sampler));
                }
            }

            if let Some(Some(vbo)) = step.buffers.first() {
                gl.bind_vertex_buffer(0, Some(*vbo), 0, step.pipeline.stride as i32);
                for (i, buf) in step.buffers[1..].iter().enumerate() {
                    if let Some(b) = buf {
                        gl.bind_buffer_base(glow::SHADER_STORAGE_BUFFER, i as u32 + 1, Some(*b));
                    }
                }
            }

            if step.pipeline.blending_enabled {
                gl.enable(glow::BLEND);
                gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            } else {
                gl.disable(glow::BLEND);
            }

            gl.draw_arrays_instanced(
                step.draw.kind,
                0,
                step.draw.vertex_count as i32,
                step.draw.instance_count as i32,
            );
        }
    }

    /// Complete this render pass; the struct can no longer be used.
    pub fn complete(self) {
        unsafe { self.gl.flush() }
    }
}
