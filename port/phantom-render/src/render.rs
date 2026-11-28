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
//! `src/renderer.zig` façade (A10). glow 0.18.0 / glutin 0.32.3 are added by W1.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaddingBalance {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy)]
pub struct CellSize {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct ScreenSize {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct GridSize {
    pub cols: u16,
    pub rows: u16,
}

pub type GridUnit = u16;

#[derive(Debug, Clone, Copy)]
pub struct Padding {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Size {
    pub screen: ScreenSize,
    pub cell: CellSize,
    pub grid: GridSize,
    pub padding: Padding,
}

impl Size {
    pub fn grid(&self) -> GridSize {
        todo!()
    }
    pub fn terminal(&self) -> ScreenSize {
        todo!()
    }
    pub fn balancePadding(&mut self, balance: PaddingBalance) {
        todo!()
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Coordinate {
    Surface { x: f64, y: f64 },
    Terminal { x: f64, y: f64 },
    Grid { x: GridUnit, y: GridUnit },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub enum Health {
    Healthy,
    Degraded,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorStyle {
    Block,
    BlinkBlock,
    Underline,
    BlinkUnderline,
    Bar,
    BlinkBar,
}

pub enum Backend {
    OpenGL,
    Metal,
}

pub struct Device {
    pub backend: Backend,
}

pub struct Options {
    pub device: *mut Device,
    pub config: RendererDerivedConfig,
    pub font_grid: *mut phantom_font::SharedGrid,
    pub size: Size,
}

pub struct RendererDerivedConfig {
    pub antialiasing: bool,
}

pub struct Renderer<G> {
    pub options: Options,
    pub graphics: std::marker::PhantomData<G>,
}

pub type GenericRenderer<G> = Renderer<G>;

pub struct State {
    pub terminal: *mut phantom_vt::Terminal,
    pub inspector: Option<*mut std::ffi::c_void>,
    pub demand: std::sync::atomic::AtomicU32,
    pub handoff_gen: std::sync::atomic::AtomicU32,
}

impl State {
    pub fn lockDemand(&mut self) {
        todo!()
    }
    pub fn unlockDemand(&mut self) {
        todo!()
    }
    pub fn yieldToDemand(&mut self) {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Crash,
    Focus(bool),
    Resize(Size),
    Health(Health),
    /// Upstream payload is `*const config::Config`; re-pointed via an
    /// orchestrator card to avoid a phantom-core <-> phantom-render cycle.
    ChangeConfig,
    SearchMatches(Vec<String>),
    FontGrid,
}

pub struct Thread {
    pub mailbox: Vec<Message>,
}

pub struct Overlay {
    pub visible: bool,
}

pub mod shadertoy {
    pub fn compile(source: &str) -> Result<(), Error> {
        todo!()
    }

    #[derive(Debug)]
    pub enum Error {
        Compile,
    }
}

pub mod cursor {
    pub use super::CursorStyle as Style;
    pub const style: Style = Style::Block;
}

pub mod OpenGL {
    pub struct Pipeline;
    pub struct Frame;
}

/// Metal backend deferred on Linux (PLAN.md section 2).
pub mod Metal {
    pub struct Device;
}
