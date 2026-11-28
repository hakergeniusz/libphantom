// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
//! T-0122 seam: the renderer derives its two configuration snapshots from an
//! abstract source. `phantom-render` never names `phantom_core::config::Config`
//! (that would close the `core -> render -> core` cycle). The concrete impl
//! lives in `phantom-core`, which already depends on this crate.

use super::thread;
use super::options;
use super::Error;

/// Source of the renderer's derived configs (upstream `renderer.Message.initChangeConfig`
/// reading `*const config.Config`). Implemented by `phantom_core::config::Config`.
pub trait RendererConfigSource {
    /// Thread-side derived config: upstream `Thread.DerivedConfig.init(config)`.
    fn thread_derived(&self) -> thread::DerivedConfig;

    /// Renderer-side derived config: upstream `Renderer.DerivedConfig.init(alloc, config)`.
    fn impl_derived(&self) -> Result<options::DerivedConfig, Error>;
}
