// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config/Config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config/ErrorList.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config/CApi.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config/conditional.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config/path.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Config format parsing and diagnostics (A6).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionalState {
    None,
    Darwin,
    Linux,
    Flatpak,
}

#[derive(Debug, Clone, Copy)]
pub struct Location {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub message: String,
    pub location: Option<Location>,
}

#[derive(Debug, Clone)]
pub struct ErrorList {
    pub errors: Vec<Diagnostic>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionalFileAction {
    Loaded,
    NotFound,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    FontFamily,
    FontSize,
    FontStyle,
    Foreground,
    Background,
    CursorStyle,
    ScrollbackLimit,
    ShellIntegration,
    MouseHideWhenTyping,
    WindowPadding,
    Unknown(u16),
}

#[derive(Debug, Clone)]
pub struct Command {
    pub argv: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Path {
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct RepeatableString {
    pub values: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoldColor {
    Auto,
    True,
    False,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardAccess {
    All,
    WriteOnly,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfirmCloseSurface {
    Never,
    WhenUnclean,
    Always,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyOnSelect {
    Never,
    Always,
    WithoutSelection,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RightClickAction {
    Paste,
    Menu,
    CopyOrPaste,
    Ignore,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MiddleClickAction {
    Paste,
    None,
    CopyOrPaste,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fullscreen {
    None,
    Borderless,
    Native,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowDecoration {
    Default,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkPreviews {
    None,
    All,
    Images,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub font_family: RepeatableString,
    pub font_size: f32,
    pub foreground: phantom_vt::screen::Rgb,
    pub background: phantom_vt::screen::Rgb,
    pub cursor_style: phantom_vt::screen::CursorStyle,
    pub shell: String,
    pub working_directory: Option<String>,
    pub keybinds: Vec<crate::input::Binding>,
    pub errors: ErrorList,
}

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
    Parse,
    Io,
    InvalidValue,
}

pub fn load(alloc: phantom_util::Allocator) -> Result<Config, Error> {
    todo!()
}
pub fn default(alloc: phantom_util::Allocator) -> Result<Config, Error> {
    todo!()
}
pub fn loadFile(self_: &mut Config, alloc: phantom_util::Allocator, path: &str) -> Result<(), Error> {
    todo!()
}
pub fn loadOptionalFile(self_: &mut Config, alloc: phantom_util::Allocator, path: &str) -> Result<OptionalFileAction, Error> {
    todo!()
}
pub fn loadDefaultFiles(self_: &mut Config, alloc: phantom_util::Allocator) -> Result<(), Error> {
    todo!()
}
pub fn loadCliArgs(self_: &mut Config, alloc: phantom_util::Allocator) -> Result<(), Error> {
    todo!()
}
pub fn finalize(self_: &mut Config) -> Result<(), Error> {
    todo!()
}
pub fn deinit(self_: &mut Config) {
    todo!()
}
pub fn shallowClone(self_: &Config, alloc: phantom_util::Allocator) -> Config {
    todo!()
}
pub fn changed(old: &Config, new: &Config, key: Key) -> bool {
    todo!()
}
pub fn preferredDefaultFilePath() -> String {
    todo!()
}

pub struct ChangeIterator {
    pub index: usize,
}

impl ChangeIterator {
    pub fn next(&mut self) -> Option<Key> {
        todo!()
    }
}
