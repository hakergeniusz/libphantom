// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/Surface.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/surface_mouse.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Surface object model (A8).

pub const min_window_width_cells: u32 = 10;
pub const min_window_height_cells: u32 = 4;

#[derive(Debug, Clone)]
pub enum Message {
    Draw,
    Resize { cols: u16, rows: u16 },
    Focus(bool),
    Key(crate::input::KeyEvent),
    Text(String),
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEffect {
    None,
    Bell,
    Title,
    Clipboard,
}

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
    InvalidConfig,
    Render,
}

#[derive(Debug, Clone)]
pub struct DerivedConfig {
    pub font_size: f32,
    pub padding: phantom_render::Padding,
}

impl DerivedConfig {
    pub fn init(alloc: phantom_util::Allocator, config: &crate::config::Config) -> Result<DerivedConfig, Error> {
        todo!()
    }
    pub fn deinit(self) {
        todo!()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TextViewport {
    pub x: u16,
    pub y: u16,
    pub cols: u16,
    pub rows: u16,
}

pub struct Text {
    pub viewport: TextViewport,
    pub buffer: String,
}

pub struct Surface {
    pub terminal: phantom_vt::Terminal,
    pub config: crate::config::Config,
    pub mailbox: Vec<Message>,
}

impl Surface {
    pub fn init(
        &mut self,
        alloc: phantom_util::Allocator,
        config: &crate::config::Config,
        app: &mut crate::app::App,
    ) -> Result<(), Error> {
        todo!()
    }
    pub fn deinit(&mut self) {
        todo!()
    }
    pub fn close(&mut self) {
        todo!()
    }
    pub fn draw(&mut self) -> Result<(), Error> {
        todo!()
    }
    pub fn handleMessage(&mut self, msg: Message) -> Result<(), Error> {
        todo!()
    }
    pub fn updateConfig(&mut self, config: &crate::config::Config) -> Result<(), Error> {
        todo!()
    }
    pub fn dumpText(&mut self, alloc: phantom_util::Allocator) -> Result<Text, Error> {
        todo!()
    }
    pub fn hasSelection(&self) -> bool {
        todo!()
    }
    pub fn selectionString(&mut self, alloc: phantom_util::Allocator) -> Result<Option<String>, Error> {
        todo!()
    }
    pub fn setFontSize(&mut self, size: f32) -> Result<(), Error> {
        todo!()
    }
    pub fn keyCallback(&mut self, event: &crate::input::KeyEvent) -> Result<InputEffect, Error> {
        todo!()
    }
    pub fn textCallback(&mut self, text: &str) -> Result<(), Error> {
        todo!()
    }
    pub fn focusCallback(&mut self, focused: bool) -> Result<(), Error> {
        todo!()
    }
    pub fn mouseReportingActive(&self) -> bool {
        todo!()
    }
}

pub fn keyToMouseShape(event: &crate::input::KeyEvent) -> Option<phantom_vt::MouseShape> {
    todo!()
}
pub fn isRectangleSelectState(mods: crate::input::Mods) -> bool {
    todo!()
}
