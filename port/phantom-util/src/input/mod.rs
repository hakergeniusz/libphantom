// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Pure input encoders (T-0121). Moved verbatim from `phantom_core::input` so
//! both `phantom-vt` (public vt C API) and `phantom-core` (app semantics) share
//! one source of truth. App-semantic types stay in `phantom_core::input`.

pub mod config;
pub mod function_keys;
pub mod key;
pub mod key_encode;
pub mod key_mods;
pub mod keycodes;
pub mod kitty;
pub mod mouse;
pub mod mouse_encode;
pub mod paste;

pub use config::OptionAsAlt;
pub use key::{Key, KeyEvent};
pub use key_encode::{Error, Options as KeyEncoderOptions};
pub use key_mods::Mods;
pub use mouse::{Action as MouseAction, Button as MouseButton, ButtonState as MouseButtonState};
pub use mouse::{Momentum as MouseMomentum, PressureStage as MousePressureStage, ScrollMods};

/// Input action (upstream `key.Action`, backed by a C int). This is a pure
/// encoder type; the app-facing wrappers live in `phantom_core::input`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Action {
    Release = 0,
    Press = 1,
    Repeat = 2,
}
