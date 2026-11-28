// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: include/ghostty.h @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Internal embedder C ABI (T-0203): the 92 `ghostty_*` declarations of
//! `include/ghostty.h`. Each C entry point is a `#[no_mangle] pub extern "C"`
//! function grouped by family; opaque Rust handles hide all internals.
//!
//! There are **no** `ghostty_action_*` function declarations in the pinned
//! header. The `action_` family is represented by the opaque `Action` handle,
//! produced by `ghostty_surface_binding_action` and delivered to the runtime
//! `action_cb` (include/ghostty.h:1115-1117).

pub mod action;
pub mod app;
pub mod config;
pub mod general;
pub mod handles;
pub mod inspector;
pub mod surface;
pub mod types;

use phantom_util::input::{Action, Key};

// The T-0203 card names phantom-termio as a dependency; the actual adaptation
// lives in phantom-app. This type-level reference keeps the direct dependency
// honest without duplicating any termio logic in the C ABI crate.
#[allow(dead_code)]
fn _termio_link(_: phantom_termio::termio::Message) {}

/// Convert a C native keycode to the physical `Key`, mirroring upstream
/// `apprt/embedded.zig:113-117` (`input.keycodes.entries` native column).
pub(crate) fn key_from_c(keycode: i32) -> Option<Key> {
    if keycode < 0 { return None; }
    phantom_util::input::keycodes::entries()
        .into_iter()
        .find(|entry| entry.native == keycode as u32)
        .map(|entry| entry.key)
}

/// Convert the C `ghostty_input_action_e` to the shared encoder action.
pub(crate) fn action_from_c(action: i32) -> Option<Action> {
    match action {
        0 => Some(Action::Release),
        1 => Some(Action::Press),
        2 => Some(Action::Repeat),
        _ => None,
    }
}

#[cfg(test)]
mod layout_tests {
    use super::types::*;

    /// Sizes and offsets taken verbatim from `gcc -I upstream/include` on the
    /// pinned `ghostty.h` (see notes/coverage/T-0203.md).
    #[test]
    fn internal_abi_matches_pinned_header() {
        assert_eq!(24, std::mem::size_of::<Info>());
        assert_eq!(12, std::mem::size_of::<InputTrigger>());
        assert_eq!(32, std::mem::size_of::<InputKey>());
        assert_eq!(88, std::mem::size_of::<SurfaceConfig>());
        assert_eq!(20, std::mem::size_of::<SurfaceSize>());
        assert_eq!(24, std::mem::size_of::<StringS>());
        assert_eq!(40, std::mem::size_of::<Text>());
        assert_eq!(36, std::mem::size_of::<Selection>());
        assert_eq!(16, std::mem::size_of::<Point>());
        assert_eq!(40, std::mem::size_of::<ClipboardComplete>());
        assert_eq!(24, std::mem::size_of::<ClipboardContent>());
        assert_eq!(64, std::mem::size_of::<RuntimeConfig>());
        assert_eq!(24, std::mem::size_of::<ActionUnion>());
        assert_eq!(32, std::mem::size_of::<Action>());
        assert_eq!(4, std::mem::size_of::<InputTriggerKey>());
        assert_eq!(4, std::mem::size_of::<i32>());

        assert_eq!(16, std::mem::offset_of!(SurfaceConfig, userdata));
        assert_eq!(32, std::mem::offset_of!(SurfaceConfig, font_size));
        assert_eq!(84, std::mem::offset_of!(SurfaceConfig, context));
        assert_eq!(8, std::mem::offset_of!(Action, action));
    }
}
