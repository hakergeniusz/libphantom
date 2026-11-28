// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/help.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `help` command. Mirrors upstream `src/cli/help.zig`.

use super::args::{self, CliArgs, Error, FieldSpec};
use super::ghostty::RunError;

/// Upstream `Options`. Note that this options struct doesn't implement the
/// `help` decl like other actions: the help command handles its own logic.
#[derive(Default)]
pub struct Options {
    /// Registered so `--help` isn't an error.
    pub help: bool,
}

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        vec![FieldSpec::new("help")]
    }
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
        if key != "help" {
            return Err(Error::InvalidField);
        }
        self.help = args::parse_bool(value.unwrap_or("t"))?;
        Ok(())
    }
}

/// The `help` command shows general help about Ghostty.
pub fn run() -> Result<u8, RunError> {
    let mut opts = Options::default();
    let mut iter = args::args_iterator(std::env::args().collect());
    args::parse(&mut opts, &mut iter).map_err(|_| RunError::Other)?;

    let mut text = String::from(
        "Usage: ghostty [+action] [options]\n\
         \n\
         Run the Ghostty terminal emulator or a specific helper action.\n\
         \n\
         If no `+action` is specified, run the Ghostty terminal emulator.\n\
         All configuration keys are available as command line options.\n\
         To specify a configuration key, use the `--<key>=<value>` syntax\n\
         where key and value are the same format you'd put into a configuration\n\
         file. For example, `--font-size=12` or `--font-family=\"Fira Code\"`.\n\
         \n\
         To see a list of all available configuration options, please see\n\
         the `src/config/Config.zig` file. A future update will allow seeing\n\
         the list of configuration options from the command line.\n\
         \n\
         A special command line argument `-e <command>` can be used to run\n\
         the specific command inside the terminal emulator. For example,\n\
         `ghostty -e top` will run the `top` command inside the terminal.\n\
         \n\
         On macOS, launching the terminal emulator from the CLI is not\n\
         supported and only actions are supported. Use `open -na Ghostty.app`\n\
         instead, or `open -na ghostty.app --args --foo=bar --baz=quz` to pass\n\
         arguments.\n\
         \n\
         Available actions:\n\
         \n\
         ",
    );
    for name in super::help_strings::ACTION_NAMES {
        text.push_str(&format!("  +{name}\n"));
    }
    text.push_str(
        "\nSpecify `+<action> --help` to see the help for a specific action,\n\
         where `<action>` is one of actions listed above.\n",
    );
    print!("{text}");
    use std::io::Write;
    std::io::stdout().flush().map_err(|_| RunError::Io)?;
    Ok(0)
}
