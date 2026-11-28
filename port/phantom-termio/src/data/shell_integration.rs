// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio/shell_integration.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/shell-integration/README.md @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Upstream `Shell`, `ShellIntegration`, `setup`, `setupFeatures`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    Bash,
    Elvish,
    Fish,
    Nushell,
    Zsh,
}

#[derive(Debug, Clone, Copy)]
pub struct ShellIntegration {
    pub shell: Shell,
    pub features: u32,
}

pub fn setup(shell: Shell) -> ShellIntegration {
    todo!()
}

pub fn setupFeatures(shell: Shell, features: u32) -> ShellIntegration {
    todo!()
}

pub const SCRIPT_PATHS: [&str; 6] = [
    "src/shell-integration/bash/bash-preexec.sh",
    "src/shell-integration/bash/ghostty.bash",
    "src/shell-integration/elvish/lib/ghostty-integration.elv",
    "src/shell-integration/fish/vendor_conf.d/ghostty-shell-integration.fish",
    "src/shell-integration/nushell/vendor/autoload/ghostty.nu",
    "src/shell-integration/zsh/ghostty-integration",
];
