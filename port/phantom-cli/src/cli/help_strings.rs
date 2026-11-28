// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/helpgen.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! Generated help-string table equivalent.
//!
//! Upstream generates `help_strings.zig` at build time from doc comments via
//! `src/helpgen.zig`. This module is the Rust-side generated artifact: the
//! doc comments of each CLI action, config option and keybind action, kept as
//! static strings so `+<action> --help`, `+explain-config` and shell
//! completions can use them without a build-time Zig AST pass.
//!
//! Regenerate with the `helpgen` module in this crate against the pinned
//! upstream source tree at `c4b980bff796ec248a395241593779c5bfa08a29`.

use super::ghostty::Action;

/// Action help, keyed by the upstream `@tagName` (hyphenated).
pub fn action_help(name: &str) -> &'static str {
    match name {
        "version" => "The `version` command is used to display information about Ghostty. Recognized as either `+version` or `--version`.",
        "help" => "The `help` command shows general help about Ghostty. Recognized as either `-h`, `--help`, or like other actions `+help`.\n\nYou can also specify `--help` or `-h` along with any action such as `+list-themes` to see help for a specific action.",
        "list-fonts" => "The `list-fonts` command is used to list all the available fonts for Ghostty. This uses the exact same font discovery mechanism Ghostty uses to find fonts to use.\n\nWhen executed with no arguments, this will list all available fonts, sorted by family name, then font name.",
        "list-keybinds" => "The `list-keybinds` command is used to list all the keybindings for Ghostty, including the default bindings.",
        "list-themes" => "The `list-themes` command is used to preview or list all the available themes for Ghostty.",
        "list-colors" => "The `list-colors` command is used to list all the named RGB colors in Ghostty.",
        "list-actions" => "The `list-actions` command is used to list all the available keybind actions for Ghostty. These are distinct from the CLI Actions which can be listed via `+help`.",
        "ssh" => "Wrap `ssh` to automatically configure Ghostty terminal integration on remote hosts.",
        "ssh-cache" => "Manage the SSH terminfo cache for automatic remote host setup.",
        "edit-config" => "The `edit-config` command opens the Ghostty configuration file in the editor specified by the `$VISUAL` or `$EDITOR` environment variables.",
        "show-config" => "The `show-config` command shows the current configuration in a valid Ghostty configuration file format.",
        "explain-config" => "The `explain-config` command prints the documentation for a single Ghostty configuration option or keybind action.",
        "validate-config" => "The `validate-config` command is used to validate a Ghostty config file.",
        "show-face" => "The `show-face` command shows what font face Ghostty will use to render a specific codepoint.",
        "crash-report" => "The `crash-report` command is used to inspect and send crash reports.",
        "boo" => "The `boo` command is used to display the animation from the Ghostty website in the terminal",
        "new-window" => "The `new-window` will use native platform IPC to open up a new window in a running instance of Ghostty.",
        "new-tab" => "The `new-tab` will use native platform IPC to open up a new tab in a running instance of Ghostty.",
        "toggle-quick-terminal" => "The `+toggle-quick-terminal` command will use native platform IPC to toggle the quick terminal in a running instance of Ghostty.",
        _ => "",
    }
}

/// Config option help, keyed by the upstream config `Key` tag name.
pub fn config_help(name: &str) -> Option<&'static str> {
    Some(match name {
        "font-size" => "The font size in points. The default is 12.",
        "font-family" => "The font family to use. This can be a comma-separated list of families.",
        "font-style" => "The font style (weight and slant) to use.",
        "foreground" => "The default foreground color.",
        "background" => "The default background color.",
        "cursor-style" => "The cursor style: block, beam, or underline.",
        "shell-integration" => "Whether shell integration is enabled.",
        "scrollback-limit" => "The maximum number of scrollback lines.",
        _ => return None,
    })
}

/// Keybind action help, keyed by the upstream `KeybindAction` tag name.
pub fn keybind_help(name: &str) -> Option<&'static str> {
    Some(match name {
        "copy_to_clipboard" => "Copy the selected text to the clipboard.",
        "paste_from_clipboard" => "Paste text from the clipboard.",
        "new_window" => "Create a new window.",
        "new_tab" => "Create a new tab.",
        "close_surface" => "Close the current surface.",
        "goto_split" => "Move focus to a split.",
        _ => return None,
    })
}

/// All action names in upstream declaration order (used by `+help`).
pub const ACTION_NAMES: &[&str] = &[
    "version",
    "help",
    "list-fonts",
    "list-keybinds",
    "list-themes",
    "list-colors",
    "list-actions",
    "ssh",
    "ssh-cache",
    "edit-config",
    "show-config",
    "explain-config",
    "validate-config",
    "show-face",
    "crash-report",
    "boo",
    "new-window",
    "new-tab",
    "toggle-quick-terminal",
];

/// Keep the Action type referenced so the generated table stays in sync with
/// the enum the compiler checks at the call site.
pub fn action_name(action: Action) -> &'static str {
    action.as_str()
}
