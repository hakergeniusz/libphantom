// SPDX-License-Identifier: MIT
// Upstream: src/renderer/opengl/Device.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! The OpenGL/EGL device context (upstream/src/renderer/opengl/Device.zig).
//! D9 maps upstream raw EGL handles to glutin 0.32.3 headless EGL.

use glutin::config::{Config, ConfigTemplateBuilder};
use glutin::display::{Display, DisplayApiPreference, GlDisplay};
use raw_window_handle::{RawDisplayHandle, XlibDisplayHandle};

use crate::render::Error;

#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// Caller-provided EGL display; null selects the system default display.
    pub display: Option<*mut core::ffi::c_void>,
}

impl Default for Options {
    fn default() -> Self {
        Self { display: None }
    }
}

/// The EGL display and config shared by all surface contexts.
pub struct Device {
    pub display: Display,
    pub config: Config,
}

impl Device {
    /// Mirror of upstream Device.init: load EGL, open a display, choose an
    /// RGBA8 OpenGL-renderable config. No GL context is made current here.
    pub fn init(opts: Options) -> Result<Self, Error> {
        let native = opts.display.unwrap_or(core::ptr::null_mut());
        let raw = RawDisplayHandle::Xlib(XlibDisplayHandle::new(
            std::ptr::NonNull::new(native),
            0,
        ));
        // SAFETY: the caller owns the native display for the Device lifetime.
        let display = unsafe {
            Display::new(raw, DisplayApiPreference::Egl).map_err(|_| Error::OpenGLFailed)?
        };
        let template = ConfigTemplateBuilder::new().with_alpha_size(8).build();
        // SAFETY: no RawWindowHandle was supplied to the template.
        let config = unsafe { display.find_configs(template) }
            .map_err(|_| Error::OpenGLFailed)?
            .next()
            .ok_or(Error::OpenGLFailed)?;
        Ok(Self { display, config })
    }

    /// Do not destroy the EGL display: it is externally managed upstream too.
    pub fn deinit(self) {}
}
