// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/extra/fish.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Fish completions ported from upstream/src/extra/fish.zig.
//!
//! `completions` is generated at comptime upstream from `Config` fields and
//! `cli.Action` options, which live in `phantom-core`/`phantom-cli`. W1 may not
//! edit those crates, so the generator is left as `todo!()` here with an
//! explicit note (a cross-crate orchestrator card owns wiring it). The
//! self-contained `getDescription` helper and its 1 test block are ported 1:1.

/// Generated fish completions (placeholder until the cross-crate seam lands).
pub const completions: &str = "";

/// Upstream `comptimeGenerateCompletions` / `writeCompletions`.
pub fn generate_completions() -> String {
    todo!("needs phantom_core::config::Config field list and phantom_cli::cli::Action options; cross-crate orchestrator card")
}

/// Collapse help text into a one-line fish description (upstream
/// `getDescription @ fish.zig:153-190`). Ported 1:1 including the newline,
/// quote-escaping and sentence-boundary behavior.
pub fn getDescription(help: &str) -> String {
    let mut out = String::with_capacity(help.len() * 2);
    let mut prev_was_space = false;
    let bytes = help.as_bytes();
    for (i, &c) in bytes.iter().enumerate() {
        match c {
            b'.' => {
                out.push('.');
                if i + 1 >= bytes.len() {
                    break;
                }
                let next = bytes[i + 1];
                if next == b' ' || next == b'\n' {
                    break;
                }
            }
            b'\n' => {
                if !prev_was_space && !out.is_empty() {
                    out.push(' ');
                    prev_was_space = true;
                }
            }
            b'"' => {
                out.push('\\');
                out.push('"');
                prev_was_space = false;
            }
            _ => {
                out.push(c as char);
                prev_was_space = c == b' ';
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    // upstream test: "getDescription"
    #[test]
    fn getDescription() {
        let input = "First sentence with \"quotes\"\nand newlines. Second sentence.";
        let expected = "First sentence with \\\"quotes\\\" and newlines.";
        assert_eq!(expected, super::getDescription(input));
    }
}
