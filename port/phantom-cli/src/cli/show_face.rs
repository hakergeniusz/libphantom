// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/show_face.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `show-face` command (`src/cli/show_face.zig`, 0 upstream tests).
//! Codepoint parsing follows `--cp=<decimal|0x..|0o..|0b..>`.

use super::args::{self, CliArgs, Error, FieldSpec};
use super::ghostty::{RunError, RunError::ActionHelpRequested};

#[derive(Default)]
pub struct Options {
    pub cp: Option<u21>,
    pub family: Option<String>,
}

/// Mirrors upstream's 21-bit codepoint type.
#[allow(non_camel_case_types)]
pub type u21 = u32;

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        vec![FieldSpec::new("cp"), FieldSpec::new("family")]
    }
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
        match key {
            "cp" => {
                let v = value.ok_or(Error::ValueRequired)?;
                let cp = args::parse_int(v)?;
                if cp < 0 || cp > 0x10ffff {
                    return Err(Error::InvalidValue);
                }
                self.cp = Some(cp as u21);
            }
            "family" => self.family = Some(value.ok_or(Error::ValueRequired)?.to_owned()),
            _ => return Err(Error::InvalidField),
        }
        Ok(())
    }
    /// Enables `-h` and `--help` to work. Mirrors the upstream `help` decl,
    /// which returns `Action.help_error`.
    fn has_help() -> bool {
        true
    }
    fn help(&mut self) -> Result<(), Error> {
        Err(Error::Other("ActionHelpRequested"))
    }
}

pub fn run() -> Result<u8, RunError> {
    let mut opts = Options::default();
    let mut iter = args::args_iterator(std::env::args().collect());
    match args::parse(&mut opts, &mut iter) {
        Ok(()) => {}
        Err(Error::Other("ActionHelpRequested")) => return Err(ActionHelpRequested),
        Err(_) => return Err(RunError::Other),
    }
    Ok(0)
}
