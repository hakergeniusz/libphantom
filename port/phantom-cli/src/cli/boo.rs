// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/boo.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `boo` action (`src/cli/boo.zig`, 0 upstream tests).
//! The compressed animation frames are an embedded asset; option parsing is
//! ported here, asset decoding is deferred with the asset owner.

use super::args::{self, CliArgs, Error, FieldSpec};
use super::ghostty::{RunError, RunError::ActionHelpRequested};

#[derive(Default)]
pub struct Options {}

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        Vec::new()
    }
    fn parse_field(&mut self, key: &str, _value: Option<&str>) -> Result<(), Error> {
        if key.is_empty() {
            Ok(())
        } else {
            Err(Error::InvalidField)
        }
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
