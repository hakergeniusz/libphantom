// SPDX-License-Identifier: MIT
// Upstream: src/renderer/opengl/Frame.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Wrapper for handling frames (upstream/src/renderer/opengl/Frame.zig).
use glow::HasContext;

use super::renderpass::{Options as PassOptions, RenderPass};
use super::target::Target;
use crate::render::Health;

pub struct Options {}

pub struct Frame<'a> {
    pub health_out: &'a mut Health,
    pub target: &'a Target<'a>,
}

impl<'a> Frame<'a> {
    pub fn begin(_opts: Options, health_out: &'a mut Health, target: &'a Target<'a>) -> Self {
        Self { health_out, target }
    }

    /// Add a render pass to this frame.
    pub fn renderPass(&self, attachments: &'a [super::renderpass::Attachment<'a>]) -> RenderPass<'a> {
        RenderPass::begin(self.target.gl, PassOptions { attachments })
    }

    /// Complete this frame and report health. Upstream presents the target
    /// before reporting; presentation is wired in OpenGL::present and called
    /// by the generic renderer.
    pub fn complete(self, sync: bool) {
        let _ = sync;
        unsafe {
            if self.target.gl.get_error() == glow::NO_ERROR {
                *self.health_out = Health::Healthy;
            } else {
                *self.health_out = Health::Unhealthy;
            }
            self.target.gl.finish();
        }
    }
}
