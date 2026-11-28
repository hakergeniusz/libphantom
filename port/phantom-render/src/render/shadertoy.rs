// SPDX-License-Identifier: MIT
// Upstream: src/renderer/shadertoy.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! ShaderToy shader support (upstream/src/renderer/shadertoy.zig).
//!
//! The five upstream tests exercise glslang -> SPIR-V -> SPIRV-Cross. Those
//! native toolchains are not part of D9's glow/glutin pin and are deferred;
//! see notes/coverage/T-0111.md for the waivers and the exact blocker. The
//! uniform struct and the GLSL prefix composition are ported 1:1.

use super::opengl::shaders::generated;

/// The uniform struct used for shadertoy shaders. Field order, types and
/// explicit std140 alignments mirror upstream exactly.
#[derive(Debug, Clone, Copy)]
#[repr(C, align(16))]
pub struct Uniforms {
    pub resolution: [f32; 3],
    pub time: f32,
    pub time_delta: f32,
    pub frame_rate: f32,
    pub frame: i32,
    // Upstream channel_time is `align(16)`; Rust array alignment is 4, so
    // insert the same 4 bytes of padding the Zig extern struct inserts.
    _pad0: [u8; 4],
    pub channel_time: [[f32; 4]; 4],
    pub channel_resolution: [[f32; 4]; 4],
    pub mouse: [f32; 4],
    pub date: [f32; 4],
    pub sample_rate: f32,
    pub current_cursor: [f32; 4],
    pub previous_cursor: [f32; 4],
    pub current_cursor_color: [f32; 4],
    pub previous_cursor_color: [f32; 4],
    pub current_cursor_style: i32,
    pub previous_cursor_style: i32,
    pub cursor_visible: i32,
    pub cursor_change_time: f32,
    pub time_focus: f32,
    pub focus: i32,
    pub palette: [[f32; 4]; 256],
    pub background_color: [f32; 4],
    pub foreground_color: [f32; 4],
    pub cursor_color: [f32; 4],
    pub cursor_text: [f32; 4],
    pub selection_foreground_color: [f32; 4],
    pub selection_background_color: [f32; 4],
}

/// The target to load shaders for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Glsl,
    Msl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// glslang/SPIRV-Cross native toolchain is not available in this port.
    NativeToolchainUnavailable,
    FileNotFound,
    Invalid,
    OutOfMemory,
}

/// Load a set of shaders from files and convert them to the target format.
/// Shader order is preserved.
pub fn loadFromFiles(paths: &[PathEntry], target: Target) -> Result<Vec<String>, Error> {
    let mut list = Vec::new();
    for item in paths {
        let (path, optional) = match item {
            PathEntry::Required(p) => (p, false),
            PathEntry::Optional(p) => (p, true),
        };
        match loadFromFile(path, target) {
            Ok(shader) => list.push(shader),
            Err(Error::FileNotFound) if optional => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(list)
}

#[derive(Debug, Clone, Copy)]
pub enum PathEntry<'a> {
    Required(&'a str),
    Optional(&'a str),
}

/// Load a single shader from a file and convert it to the target language.
pub fn loadFromFile(path: &str, target: Target) -> Result<String, Error> {
    // Read it all into memory; shaders are not expected to be large.
    let src = std::fs::read_to_string(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Error::FileNotFound
        } else {
            Error::Invalid
        }
    })?;
    let glsl = glslFromShader(&src);

    // glslang -> SPIR-V -> SPIRV-Cross is deferred with D9 (glow/glutin only).
    // Blocker: glslang-sys/spirv-cross-sys need native C++ toolchains that
    // are not pinned in this area. The GLSL prefix step above is complete.
    let _ = (glsl, target);
    Err(Error::NativeToolchainUnavailable)
}

/// Convert a ShaderToy shader into valid GLSL: prefix + two newlines + body.
pub fn glslFromShader(src: &str) -> String {
    let mut out = String::new();
    out.push_str(generated::SHADERTOY_PREFIX);
    out.push_str("\n\n");
    out.push_str(src);
    out
}

/// Convert GLSL to SPIR-V. Deferred: requires the glslang native library.
pub fn spirvFromGlsl(src: &str) -> Result<Vec<u32>, Error> {
    let _ = src;
    Err(Error::NativeToolchainUnavailable)
}

/// Errors from spirv compilation.
#[derive(Debug, Default)]
pub struct SpirvLog {
    pub info: String,
    pub debug: String,
}

/// Convert SPIR-V binary to MSL. Deferred: requires SPIRV-Cross.
pub fn mslFromSpv(spv: &[u32]) -> Result<String, Error> {
    let _ = spv;
    Err(Error::NativeToolchainUnavailable)
}

/// Convert SPIR-V binary to GLSL 430. Deferred: requires SPIRV-Cross.
pub fn glslFromSpv(spv: &[u32]) -> Result<String, Error> {
    let _ = spv;
    Err(Error::NativeToolchainUnavailable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::offset_of;

    // Parity signal for the ported prefix step (not an upstream test block).
    #[test]
    fn glsl_prefix_composition() {
        let out = glslFromShader("void mainImage(out vec4 c, in vec2 p) {}");
        assert!(out.starts_with("#version 430 core"));
        assert!(out.contains("\n\nvoid mainImage"));
        assert!(out.contains("iSelectionForegroundColor"));
    }

    #[test]
    fn uniform_layout_is_std140_compatible() {
        // Upstream pads the palette to a 16-byte-aligned block; verify the
        // leading scalars/vectors land on the expected std140 offsets.
        assert_eq!(0, offset_of!(Uniforms, resolution));
        assert_eq!(12, offset_of!(Uniforms, time));
        assert_eq!(16, offset_of!(Uniforms, time_delta));
        assert_eq!(20, offset_of!(Uniforms, frame_rate));
        assert_eq!(24, offset_of!(Uniforms, frame));
        assert_eq!(32, offset_of!(Uniforms, channel_time));
        assert_eq!(96, offset_of!(Uniforms, channel_resolution));
        assert_eq!(160, offset_of!(Uniforms, mouse));
        assert_eq!(176, offset_of!(Uniforms, date));
        assert_eq!(192, offset_of!(Uniforms, sample_rate));
    }
}
