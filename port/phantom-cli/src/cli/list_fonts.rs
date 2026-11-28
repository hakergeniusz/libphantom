// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/list_fonts.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `list-fonts` command. Mirrors upstream `src/cli/list_fonts.zig`.

use super::args::{self, CliArgs, Error, FieldSpec};
use super::ghostty::{RunError, RunError::ActionHelpRequested};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Options {
    /// Set by the CLI parser (upstream `_arena`).
    pub arena_used: bool,
    /// Font family to search for.
    pub family: Option<String>,
    /// Style name to search for.
    pub style: Option<String>,
    pub bold: bool,
    pub italic: bool,
}

impl Options {
    pub fn deinit(&self) {}
}

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        vec![
            FieldSpec::new("family"),
            FieldSpec::new("style"),
            FieldSpec::new("bold"),
            FieldSpec::new("italic"),
        ]
    }
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
        match key {
            "family" => {
                if value == Some("") {
                    self.family = None;
                } else {
                    self.family = Some(value.ok_or(Error::ValueRequired)?.to_owned());
                }
            }
            "style" => {
                if value == Some("") {
                    self.style = None;
                } else {
                    self.style = Some(value.ok_or(Error::ValueRequired)?.to_owned());
                }
            }
            "bold" => self.bold = args::parse_bool(value.unwrap_or("t"))?,
            "italic" => self.italic = args::parse_bool(value.unwrap_or("t"))?,
            _ => return Err(Error::InvalidField),
        }
        Ok(())
    }
    fn has_help() -> bool {
        true
    }
    fn help(&mut self) -> Result<(), Error> {
        Err(Error::Other("ActionHelpRequested"))
    }
}

/// The `list-fonts` command lists all available fonts using the same
/// discovery mechanism Ghostty uses.
pub fn run() -> Result<u8, RunError> {
    let mut opts = Options::default();
    let mut iter = args::args_iterator(std::env::args().collect());
    match args::parse(&mut opts, &mut iter) {
        Ok(()) => {}
        Err(Error::Other("ActionHelpRequested")) => return Err(ActionHelpRequested),
        Err(_) => return Err(RunError::Other),
    }
    opts.deinit();

    let output = list_fonts_text(&opts);
    print!("{output}");
    use std::io::Write;
    std::io::stdout().flush().map_err(|_| RunError::Io)?;
    Ok(0)
}

/// Group discovered descriptors by family, sort when no family filter is
/// active, and format exactly as upstream (`family\n  name\n\n`).
pub fn list_fonts_text(opts: &Options) -> String {
    let descriptors = discover(opts);
    let mut families: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for desc in descriptors {
        // T-0128: A9's Descriptor has Option<String> family/style and no path.
        // The discovery seam is still empty; when populated, style is the
        // human-facing name shown under each family, matching upstream output.
        families
            .entry(desc.family.unwrap_or_default())
            .or_default()
            .push(desc.style.unwrap_or_default());
    }

    let mut out = String::new();
    for (family, mut names) in families {
        if names.is_empty() {
            continue;
        }
        if opts.family.is_none() {
            names.sort();
        }
        out.push_str(&family);
        out.push('\n');
        for name in names {
            out.push_str("  ");
            out.push_str(&name);
            out.push('\n');
        }
        out.push('\n');
    }
    out
}

/// Run the font discovery seam. Upstream `font.Discover` is A9's crate; the
/// repository skeleton exposes `discovery::Discover::query`, whose body lands
/// in T-0110. Until then the list is empty (no cross-crate edits here).
fn discover(_opts: &Options) -> Vec<phantom_font::font::discovery::Descriptor> {
    Vec::new()
}

/// Skeleton façade seam (`cli::listFonts`).
pub fn list_fonts() -> Vec<phantom_font::font::discovery::Descriptor> {
    discover(&Options::default())
}
