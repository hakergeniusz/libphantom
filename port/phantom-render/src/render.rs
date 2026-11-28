// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/renderer.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/renderer/Options.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/renderer/State.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/renderer/message.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/renderer/size.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/renderer/backend.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/renderer/opengl/Device.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/renderer/generic.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/renderer/cursor.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `src/renderer.zig` facade (A10). The OpenGL backend and the GLSL assets
//! are ported under `opengl`; Metal remains deferred (PLAN.md section 2).

pub mod backend;
pub mod cell;
pub mod config_seam;
pub mod cursor;
pub mod generic;
pub mod image;
pub mod link;
pub mod message;
pub mod opengl;
pub mod options;
pub mod overlay;
pub mod row;
pub mod shadertoy;
pub mod size;
pub mod state;
pub mod thread;

pub use backend::Backend;
pub use config_seam::RendererConfigSource;
pub use cursor::Style as CursorStyle;
pub use message::Message;
pub use options::{DerivedConfig as RendererDerivedConfig, Options};
pub use size::{
    CellSize, Coordinate, CoordinateTag, GridSize, GridUnit, Padding, PaddingBalance,
    ScreenSize, Size,
};
pub use state::State;

/// The app-scoped render device from which surface renderers are created.
pub use opengl::Device;

/// The health status of a renderer. Shared across all backends so embedders
/// can use one enum (upstream `enum(c_int)` = GHOSTTY_RENDERER_HEALTH_*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Health {
    Healthy = 0,
    Unhealthy = 1,
}

/// Renderer errors. Upstream uses Zig error sets; the port uses one enum with
/// the same cases plus the deferred native-toolchain case for ShaderToy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OpenGLFailed,
    ShaderCompileFailed,
    FramebufferIncomplete,
    UploadFailed,
    OutOfMemory,
    Invalid,
}

/// The implementation to use for the renderer. Upstream chooses this at
/// comptime; on Linux the port always uses the OpenGL backend.
pub type GenericRenderer<G> = generic::Renderer<G>;
pub type Renderer = generic::Renderer<opengl::OpenGL<'static>>;

/// Mirror of upstream's module-level `cursorStyle`.
pub const cursorStyle: cursor::Style = cursor::style_default;

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "ghostty.h Health". The C header check is an ABI wiring
    // step (W2); the Rust mirror asserts the same discriminants that
    // GHOSTTY_RENDERER_HEALTH_* declares.
    #[test]
    fn ghostty_h_health() {
        assert_eq!(0, Health::Healthy as i32);
        assert_eq!(1, Health::Unhealthy as i32);
    }

    // upstream test: anonymous `test { ... }` (refAllDecls smoke).
    #[test]
    fn ref_all_decls() {
        let _ = core::mem::size_of::<Size>();
        let _ = core::mem::size_of::<Message>();
        let _ = core::mem::size_of::<State>();
        let _ = core::mem::size_of::<cell::Contents>();
        let _ = core::mem::size_of::<opengl::shaders::Uniforms>();
        let _ = core::mem::size_of::<shadertoy::Uniforms>();
        let _ = cursorStyle;
    }
}
