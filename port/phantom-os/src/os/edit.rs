// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/edit.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Build the configured editor command for editing the config file.

use super::shell::ShellEscapeWriter;
use super::EnvMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefaultEditor {
    /// Return an error if neither $EDITOR nor $VISUAL is defined.
    Failure,
    /// Default to "vi" if neither is defined.
    Vi,
    /// Default to "nano" if neither is defined.
    Nano,
}

#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub default_editor: DefaultEditor,
}

impl Options {
    pub const DEFAULT: Options = Options { default_editor: DefaultEditor::Vi };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    NoEditorConfigured,
}

/// VISUAL vs EDITOR: https://unix.stackexchange.com/questions/4859
pub fn get_config_edit_command(path: &str, options: &Options, environ_map: &EnvMap) -> Result<String, Error> {
    let editor = environ_map
        .get("VISUAL")
        .filter(|v| !v.is_empty())
        .or_else(|| environ_map.get("EDITOR").filter(|v| !v.is_empty()))
        .cloned()
        .unwrap_or_else(|| match options.default_editor {
            DefaultEditor::Failure => String::new(),
            DefaultEditor::Vi => "vi".to_string(),
            DefaultEditor::Nano => "nano".to_string(),
        });

    if editor.is_empty() && options.default_editor == DefaultEditor::Failure {
        return Err(Error::NoEditorConfigured);
    }

    let mut buffer = editor;
    buffer.push(' ');
    let mut sh = ShellEscapeWriter::init();
    sh.write(path);
    buffer.push_str(sh.written());
    Ok(buffer)
}

/// Seam helper retained from T-0006.
pub fn config_path() -> String {
    let map = super::environ_map();
    get_config_edit_command("$HOME/.config/ghostty/config", &Options::DEFAULT, &map)
        .unwrap_or_default()
}
