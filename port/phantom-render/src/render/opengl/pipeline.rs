// SPDX-License-Identifier: MIT
// Upstream: src/renderer/opengl/Pipeline.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Wrapper for handling render pipelines (upstream/src/renderer/opengl/Pipeline.zig).
use glow::HasContext;

use super::shaders::{AttrKind, VertexAttributes};
use crate::render::Error;

/// Options for initializing a render pipeline.
#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub vertex_fn: &'static str,
    pub fragment_fn: &'static str,
    pub step_fn: StepFunction,
    pub blending_enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepFunction {
    Constant,
    PerVertex,
    PerInstance,
}

/// Owns the GL objects created for a pipeline. Upstream stores bare GL IDs
/// (glad is a thread-local global); glow needs an explicit context handle, so
/// the port carries `&glow::Context` alongside each wrapper.
pub struct Pipeline<'a> {
    pub gl: &'a glow::Context,
    pub program: glow::Program,
    pub fbo: glow::Framebuffer,
    pub vao: glow::VertexArray,
    pub stride: usize,
    pub blending_enabled: bool,
}

impl<'a> Pipeline<'a> {
    /// Mirrors upstream Pipeline.init: compile shaders, create FBO/VAO,
    /// configure typed vertex attributes, with errdefer-equivalent cleanups.
    pub fn init(
        gl: &'a glow::Context,
        vertex_attributes: Option<VertexAttributes>,
        opts: Options,
    ) -> Result<Self, Error> {
        unsafe {
            let vs = compile_shader(gl, glow::VERTEX_SHADER, opts.vertex_fn)?;
            let fs = match compile_shader(gl, glow::FRAGMENT_SHADER, opts.fragment_fn) {
                Ok(s) => s,
                Err(e) => {
                    gl.delete_shader(vs);
                    return Err(e);
                }
            };
            let program = match gl.create_program() {
                Ok(p) => p,
                Err(_) => {
                    gl.delete_shader(vs);
                    gl.delete_shader(fs);
                    return Err(Error::OpenGLFailed);
                }
            };
            gl.attach_shader(program, vs);
            gl.attach_shader(program, fs);
            gl.link_program(program);
            let linked = gl.get_program_link_status(program);
            gl.delete_shader(vs);
            gl.delete_shader(fs);
            if !linked {
                gl.delete_program(program);
                return Err(Error::ShaderCompileFailed);
            }

            gl.use_program(Some(program));

            // errdefer program.destroy() after each subsequent creation.
            let fbo = match gl.create_framebuffer() {
                Ok(f) => f,
                Err(_) => {
                    gl.use_program(None);
                    gl.delete_program(program);
                    return Err(Error::OpenGLFailed);
                }
            };
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));

            let vao = match gl.create_vertex_array() {
                Ok(v) => v,
                Err(_) => {
                    gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                    gl.delete_framebuffer(fbo);
                    gl.use_program(None);
                    gl.delete_program(program);
                    return Err(Error::OpenGLFailed);
                }
            };
            gl.bind_vertex_array(Some(vao));

            let divisor: u32 = match opts.step_fn {
                StepFunction::PerVertex => 0,
                StepFunction::PerInstance => 1,
                StepFunction::Constant => u32::MAX,
            };

            if let Some(va) = vertex_attributes {
                for attr in va.format() {
                    gl.enable_vertex_attrib_array(attr.index);
                    gl.vertex_attrib_binding(attr.index, 0);
                    gl.vertex_binding_divisor(0, divisor);
                    match attr.kind {
                        AttrKind::UByte | AttrKind::UShort | AttrKind::UInt
                        | AttrKind::Byte | AttrKind::Short | AttrKind::Int => {
                            gl.vertex_attrib_format_i32(
                                attr.index,
                                attr.size,
                                gl_type(attr.kind),
                                attr.offset,
                            );
                        }
                        AttrKind::HalfFloat | AttrKind::Float => {
                            gl.vertex_attrib_format_f32(
                                attr.index,
                                attr.size,
                                gl_type(attr.kind),
                                false,
                                attr.offset,
                            );
                        }
                        AttrKind::Double => {
                            gl.vertex_attrib_format_f64(
                                attr.index,
                                attr.size,
                                gl_type(attr.kind),
                                attr.offset,
                            );
                        }
                    }
                }
            }

            // Upstream's defers always unbind after initialization.
            gl.bind_vertex_array(None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.use_program(None);

            Ok(Pipeline {
                gl,
                program,
                fbo,
                vao,
                stride: vertex_attributes.map(|v| v.stride()).unwrap_or(0),
                blending_enabled: opts.blending_enabled,
            })
        }
    }

    /// Release GL objects. Upstream only destroys the program; the port also
    /// releases the FBO and VAO owned by this wrapper.
    pub fn deinit(self, gl: &glow::Context) {
        unsafe {
            gl.delete_program(self.program);
            gl.delete_framebuffer(self.fbo);
            gl.delete_vertex_array(self.vao);
        }
    }
}

fn compile_shader(gl: &glow::Context, kind: u32, source: &str) -> Result<glow::Shader, Error> {
    unsafe {
        let shader = gl.create_shader(kind).map_err(|_| Error::OpenGLFailed)?;
        gl.shader_source(shader, source);
        gl.compile_shader(shader);
        if gl.get_shader_compile_status(shader) {
            Ok(shader)
        } else {
            let info = gl.get_shader_info_log(shader);
            gl.delete_shader(shader);
            eprintln!("warning: shader compile failed: {info}");
            Err(Error::ShaderCompileFailed)
        }
    }
}

fn gl_type(kind: AttrKind) -> u32 {
    match kind {
        AttrKind::UByte => glow::UNSIGNED_BYTE,
        AttrKind::UShort => glow::UNSIGNED_SHORT,
        AttrKind::UInt => glow::UNSIGNED_INT,
        AttrKind::Byte => glow::BYTE,
        AttrKind::Short => glow::SHORT,
        AttrKind::Int => glow::INT,
        AttrKind::HalfFloat => glow::HALF_FLOAT,
        AttrKind::Float => glow::FLOAT,
        AttrKind::Double => glow::DOUBLE,
    }
}
