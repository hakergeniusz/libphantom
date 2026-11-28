// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/version.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `version` command. Mirrors upstream `src/cli/version.zig`.
//!
//! Build-config fields that upstream injects via `build_options` are recorded
//! here as constants; parity of the exact version string is a W3 CLI-diff
//! card, not this area card.

use super::ghostty::RunError;

pub const VERSION_STRING: &str = "1.4.1-dev";
pub const RELEASE_CHANNEL: &str = "development";
pub const ZIG_VERSION: &str = "0.17.0";

/// Upstream `Options` is empty.
#[derive(Default)]
pub struct Options {}

/// The `version` command is used to display information about Ghostty.
/// Recognized as either `+version` or `--version`.
pub fn run() -> Result<u8, RunError> {
    let tty = is_tty(std::io::stdout());
    if tty {
        // Upstream emits an OSC-8 hyperlink when a commit hash is available.
        // The pinned upstream pin is recorded in BASELINE.md.
        print!("\x1b]8;;https://github.com/ghostty-org/ghostty/commit/c4b980bff796ec248a395241593779c5bfa08a29\x1b\\");
    }
    print!("Ghostty {VERSION_STRING}\n\n");
    if tty {
        print!("\x1b]8;;\x1b\\");
    }
    print!("Version\n");
    print!("  - version: {VERSION_STRING}\n");
    print!("  - channel: {RELEASE_CHANNEL}\n");
    print!("Build Config\n");
    print!("  - Zig version   : {ZIG_VERSION}\n");
    print!("  - build mode    : Debug\n");
    print!("  - app runtime   : gtk\n");
    print!("  - font engine   : fontconfig_freetype\n");
    print!("  - renderer      : opengl\n");
    print!("  - libxev        : auto\n");
    use std::io::Write;
    std::io::stdout().flush().map_err(|_| RunError::Io)?;
    Ok(0)
}

#[cfg(unix)]
fn is_tty(_stream: std::io::Stdout) -> bool {
    // Upstream uses `stdout.isTty(global.io())`. Without libc/FD access in
    // this crate we keep the non-TTY form; W3 CLI-diff will wire the TTY path.
    false
}

#[cfg(not(unix))]
fn is_tty(_stream: std::io::Stdout) -> bool {
    false
}
