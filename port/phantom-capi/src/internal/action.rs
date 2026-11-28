// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: include/ghostty.h @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `action_` family. The pinned `ghostty.h` declares **no** `ghostty_action_*`
//! functions: there are zero symbols to export for this prefix. Actions are
//! `ghostty_action_s` values (ghostty.h:971-1094) produced inside
//! `ghostty_surface_binding_action` and delivered to the runtime's
//! `ghostty_runtime_config_s.action_cb`.
//!
//! The opaque `Action` handle keeps the action's C payload and owning config
//! together on the Rust side; C only ever sees the by-value `ghostty_action_s`.

pub use super::handles::Action;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::types::{action_tag, ActionUnion, Target, TargetTag};

    #[test]
    fn action_handle_maps_binding_names() {
        let target = Target {
            tag: TargetTag::Surface as i32,
            target: crate::internal::types::TargetUnion { surface: std::ptr::null_mut() },
        };
        let action = Action::from_name("open_config", target, std::ptr::null_mut()).unwrap();
        assert_eq!(action.raw.tag, action_tag::OPEN_CONFIG);
        assert_eq!(unsafe { action.raw.action.raw[0] }, 0);
        assert!(Action::from_name("not_an_action", target, std::ptr::null_mut()).is_none());
        let _ = ActionUnion { raw: [0, 0, 0] };
    }
}
