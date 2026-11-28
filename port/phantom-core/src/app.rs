// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/App.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/Command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! App object model (A8). `termio` wiring is deferred to an orchestrator card.

#[derive(Debug)]
pub enum CreateError {
    OutOfMemory,
    FontInit,
}

#[derive(Debug, Clone)]
pub enum Message {
    NewWindow(NewWindow),
    OpenConfig(OpenConfig),
    Quit,
}

#[derive(Debug, Clone)]
pub struct NewWindow {
    pub command: Option<String>,
    pub working_directory: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenConfig {
    Default,
    User,
}

pub struct Mailbox {
    pub queue: Vec<Message>,
}

impl Mailbox {
    pub fn push(&mut self, msg: Message) -> usize {
        todo!()
    }
}

pub struct App<'a> {
    pub surfaces: Vec<&'a mut crate::surface::Surface>,
    pub mailbox: Mailbox,
    pub first: bool,
}

impl<'a> App<'a> {
    pub fn create(alloc: phantom_util::Allocator) -> Result<&'static mut App<'static>, CreateError> {
        todo!()
    }
    pub fn init(&mut self, alloc: phantom_util::Allocator) -> Result<(), CreateError> {
        todo!()
    }
    pub fn deinit(&mut self) {
        todo!()
    }
    pub fn destroy(&mut self) {
        todo!()
    }
    pub fn tick(&mut self) -> Result<(), crate::surface::Error> {
        todo!()
    }
    pub fn updateConfig(&mut self, config: &crate::config::Config) -> Result<(), crate::surface::Error> {
        todo!()
    }
    pub fn addSurface(&mut self, surface: &mut crate::surface::Surface) -> Result<(), CreateError> {
        todo!()
    }
    pub fn deleteSurface(&mut self, id: u64) {
        todo!()
    }
    pub fn focusedSurface(&self) -> Option<&crate::surface::Surface> {
        todo!()
    }
    pub fn needsConfirmQuit(&self) -> bool {
        todo!()
    }
    pub fn closeSurface(&mut self, surface: &mut crate::surface::Surface) {
        todo!()
    }
    pub fn focusSurface(&mut self, surface: &mut crate::surface::Surface) {
        todo!()
    }
    pub fn focusEvent(&mut self, focused: bool) {
        todo!()
    }
    pub fn keyEvent(&mut self, event: &crate::input::KeyEvent) -> Result<(), crate::surface::Error> {
        todo!()
    }
    pub fn performAction(&mut self, action: &crate::input::Command) -> Result<(), crate::surface::Error> {
        todo!()
    }
    pub fn findSurfaceByID(&self, id: u64) -> Option<&crate::surface::Surface> {
        todo!()
    }
}

pub struct Command {
    pub exit: Option<Exit>,
}

#[derive(Debug, Clone, Copy)]
pub enum Exit {
    Success,
    Failure(u32),
}

impl Exit {
    pub fn init(status: u32) -> Exit {
        todo!()
    }
}
