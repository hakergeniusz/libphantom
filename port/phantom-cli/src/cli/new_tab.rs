// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/new_tab.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `new-tab` command (`src/cli/new_tab.zig`, 0 upstream tests).

use super::args::{self, CliArgs, Error, FieldSpec};
use super::ghostty::RunError;

#[derive(Default)]
pub struct Options {
    pub class: Option<String>,
    pub surface_id: Option<String>,
}

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        vec![FieldSpec::new("class"), FieldSpec::new("surface-id")]
    }
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
        match key {
            "class" => self.class = Some(value.ok_or(Error::ValueRequired)?.to_owned()),
            "surface-id" => {
                self.surface_id = Some(value.ok_or(Error::ValueRequired)?.to_owned())
            }
            _ => return Err(Error::InvalidField),
        }
        Ok(())
    }
}

pub fn run() -> Result<u8, RunError> {
    let mut opts = Options::default();
    let mut iter = args::args_iterator(std::env::args().collect());
    args::parse(&mut opts, &mut iter).map_err(|_| RunError::Other)?;
    Ok(0)
}
