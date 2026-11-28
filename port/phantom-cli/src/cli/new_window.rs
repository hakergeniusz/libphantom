// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/new_window.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `new-window` command (`src/cli/new_window.zig`, 0 upstream tests).
//! IPC transport is app-runtime work (phase 2); CLI option parsing is ported.

use super::args::{self, CliArgs, Error, FieldSpec};
use super::ghostty::RunError;

#[derive(Default)]
pub struct Options {
    pub class: Option<String>,
}

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        vec![FieldSpec::new("class")]
    }
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
        if key != "class" {
            return Err(Error::InvalidField);
        }
        self.class = Some(value.ok_or(Error::ValueRequired)?.to_owned());
        Ok(())
    }
}

pub fn run() -> Result<u8, RunError> {
    let mut opts = Options::default();
    let mut iter = args::args_iterator(std::env::args().collect());
    args::parse(&mut opts, &mut iter).map_err(|_| RunError::Other)?;
    Ok(0)
}
