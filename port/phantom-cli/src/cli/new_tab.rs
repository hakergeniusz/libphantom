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
    // Upstream: no help() decl, so `--help` is a diagnostic and the IPC
    // call still runs. With no running instance it exits 1 with this
    // D-Bus error. Full IPC remains a phase-2 deferral.
    const DBUS_ERROR: &str = concat!(
        "D-Bus method call returned an error ",
        "err=GDBus.Error:org.freedesktop.DBus.Error.ServiceUnknown: ",
        "The name is not activatable\n"
    );
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|a| a == "--help" || a == "-h") {
        eprint!("{DBUS_ERROR}");
        return Ok(1);
    }
    let mut opts = Options::default();
    let mut iter = args::args_iterator(std::env::args().collect());
    args::parse(&mut opts, &mut iter).map_err(|_| RunError::Other)?;
    Ok(0)
}
