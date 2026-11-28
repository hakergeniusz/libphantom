// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio/Options.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Options struct (`src/termio/Options.zig`).

use super::mailbox::Mailbox;
use super::{Backend, DerivedConfig};

/// Mirrors the upstream options struct (`Options.zig:9-41`). The renderer and
/// surface mailbox types are reduced to the handles this crate owns; wiring
/// them to `phantom_render` / `phantom_core` is T-0120.
pub struct Options {
    /// All size metrics for the terminal.
    pub size: super::Size,
    /// Full app configuration; only valid during initialization upstream.
    pub full_config: *const phantom_core::config::Config,
    /// Derived configuration for this termio implementation.
    pub config: DerivedConfig,
    /// Backend that implements where reads/writes are sourced.
    pub backend: Backend,
    /// Mailbox used to deliver messages.
    pub mailbox: Mailbox,
    /// Shared render state (opaque across the T-0120 seam).
    pub renderer_state: *mut phantom_render::State,
    /// Surface messages queued by the IO thread.
    pub surface_mailbox: Vec<phantom_core::surface::Message>,
}
