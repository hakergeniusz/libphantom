// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/inspector/Inspector.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/inspector/widgets.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/inspector/widgets/terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/inspector/widgets/screen.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/inspector/widgets/page.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/inspector/widgets/renderer.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/inspector/widgets/surface.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/inspector/widgets/termio.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Stub API; imgui-rs is added under the `inspector` feature by W1 A14.

#[derive(Debug, Clone)]
pub struct KeyEvent {
    pub code: u32,
}

pub struct Inspector {
    pub renderer_info: widgets::renderer::Info,
}

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
    GuiUnavailable,
}

pub fn setup() {
    todo!()
}
pub fn init(alloc: phantom_util::Allocator) -> Result<Inspector, Error> {
    todo!()
}
pub fn deinit(self_: &mut Inspector, alloc: phantom_util::Allocator) {
    todo!()
}

impl Inspector {
    pub fn rendererInfo(&mut self) -> &mut widgets::renderer::Info {
        todo!()
    }
    pub fn recordKeyEvent(&mut self, event: &KeyEvent) {
        todo!()
    }
    pub fn recordPtyRead(&mut self, bytes: &[u8]) {
        todo!()
    }
    pub fn render(&mut self) {
        todo!()
    }
}

pub mod widgets {
    pub mod renderer {
        pub struct Info {
            pub fps: f64,
        }
    }
    pub mod terminal {
        pub struct Widget;
    }
    pub mod screen {
        pub struct Widget;
    }
    pub mod page {
        pub struct Widget;
    }
    pub mod surface {
        pub struct Widget;
    }
    pub mod termio {
        pub struct Widget;
    }
    pub mod key {
        pub struct Widget;
    }
    pub mod style {
        pub struct Widget;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upstream test block: `refAllDecls` compile-smoke (`inspector/main.zig`).
    #[test]
    fn inspector_api_surface_exists() {
        let _ = std::mem::size_of::<Inspector>();
        let _ = std::mem::size_of::<KeyEvent>();
        let _ = std::mem::size_of::<widgets::renderer::Info>();
    }
}
