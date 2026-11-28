// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/ghostty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! Special commands invoked with `+<action>` and their dispatch. Ported 1:1
//! from upstream `src/cli/ghostty.zig`.

use super::action::{DetectableAction, SpecialCase};

/// Special commands that can be invoked via CLI flags. Mirrors upstream's
/// `Action` enum, including variant order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Output the version and exit.
    Version,
    /// Output help information for the CLI or configuration.
    Help,
    /// List available fonts.
    ListFonts,
    /// List available keybinds.
    ListKeybinds,
    /// List available themes.
    ListThemes,
    /// List named RGB colors.
    ListColors,
    /// List keybind actions.
    ListActions,
    /// Wrap `ssh` to configure Ghostty terminal integration on remote hosts.
    Ssh,
    /// Manage SSH terminfo cache for automatic remote host setup.
    SshCache,
    /// Edit the config file in the configured terminal editor.
    EditConfig,
    /// Dump the config to stdout.
    ShowConfig,
    /// Explain a single config option.
    ExplainConfig,
    /// Validate a passed config file.
    ValidateConfig,
    /// Show which font face Ghostty loads a codepoint from.
    ShowFace,
    /// List, (eventually) view, and (eventually) send crash reports.
    CrashReport,
    /// Boo!
    Boo,
    /// Use IPC to tell the running Ghostty to open a new window.
    NewWindow,
    /// Use IPC to tell the running Ghostty to open a new tab.
    NewTab,
    /// Use IPC to tell the running Ghostty to toggle the quick terminal.
    ToggleQuickTerminal,
}

impl DetectableAction for Action {
    fn from_action_name(name: &str) -> Option<Self> {
        Some(match name {
            "version" => Action::Version,
            "help" => Action::Help,
            "list-fonts" => Action::ListFonts,
            "list-keybinds" => Action::ListKeybinds,
            "list-themes" => Action::ListThemes,
            "list-colors" => Action::ListColors,
            "list-actions" => Action::ListActions,
            "ssh" => Action::Ssh,
            "ssh-cache" => Action::SshCache,
            "edit-config" => Action::EditConfig,
            "show-config" => Action::ShowConfig,
            "explain-config" => Action::ExplainConfig,
            "validate-config" => Action::ValidateConfig,
            "show-face" => Action::ShowFace,
            "crash-report" => Action::CrashReport,
            "boo" => Action::Boo,
            "new-window" => Action::NewWindow,
            "new-tab" => Action::NewTab,
            "toggle-quick-terminal" => Action::ToggleQuickTerminal,
            _ => return None,
        })
    }

    fn detect_special_case(arg: &str) -> Option<SpecialCase<Self>> {
        // If we see a "-e" and we haven't seen a command yet, then we are
        // done looking for commands. This enables `ghostty -e ghostty +command`.
        if arg == "-e" {
            return Some(SpecialCase::AbortIfNoAction);
        }

        // --version always outputs the version no matter what.
        if arg == "--version" {
            return Some(SpecialCase::Action(Action::Version));
        }

        // --help matches "help" but if a subcommand is specified then we
        // match the subcommand.
        if arg == "--help" || arg == "-h" {
            return Some(SpecialCase::Fallback(Action::Help));
        }

        None
    }
}

/// This should be returned by actions that want to print the help text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunError {
    ActionHelpRequested,
    Io,
    Other,
}

impl Action {
    /// Upstream `Action.file`: relative path from the root src/ directory.
    pub fn file(self) -> &'static str {
        match self {
            Action::Version => "cli/version.zig",
            Action::Help => "cli/help.zig",
            Action::ListFonts => "cli/list_fonts.zig",
            Action::ListKeybinds => "cli/list_keybinds.zig",
            Action::ListThemes => "cli/list_themes.zig",
            Action::ListColors => "cli/list_colors.zig",
            Action::ListActions => "cli/list_actions.zig",
            Action::Ssh => "cli/ssh.zig",
            Action::SshCache => "cli/ssh_cache.zig",
            Action::EditConfig => "cli/edit_config.zig",
            Action::ShowConfig => "cli/show_config.zig",
            Action::ExplainConfig => "cli/explain_config.zig",
            Action::ValidateConfig => "cli/validate_config.zig",
            Action::ShowFace => "cli/show_face.zig",
            Action::CrashReport => "cli/crash_report.zig",
            Action::Boo => "cli/boo.zig",
            Action::NewWindow => "cli/new_window.zig",
            Action::NewTab => "cli/new_tab.zig",
            Action::ToggleQuickTerminal => "cli/toggle_quick_terminal.zig",
        }
    }

    /// Run the action. Returns the exit code. Mirrors `Action.run`.
    pub fn run(self) -> Result<u8, RunError> {
        match self.run_main() {
            Ok(code) => Ok(code),
            Err(RunError::ActionHelpRequested) => {
                // Upstream finds the action in the generated help strings and
                // writes it to stdout. `help_strings` is generated by
                // helpgen; we use the generated static table instead.
                let text = super::help_strings::action_help(self.as_str());
                print!("{text}\n");
                use std::io::Write;
                match std::io::stdout().flush() {
                    Ok(()) => Ok(0),
                    Err(_) => {
                        eprintln!("failed to flush help text");
                        Ok(1)
                    }
                }
            }
            Err(err) => Err(err),
        }
    }

    fn run_main(self) -> Result<u8, RunError> {
        match self {
            Action::Version => super::version::run(),
            Action::Help => super::help::run(),
            Action::ListFonts => super::list_fonts::run(),
            Action::ListKeybinds => super::list_keybinds::run(),
            Action::ListThemes => super::list_themes::run(),
            Action::ListColors => super::list_colors::run(),
            Action::ListActions => super::list_actions::run(),
            Action::SshCache => super::ssh_cache::run(),
            Action::Ssh => super::ssh::run(),
            Action::EditConfig => super::edit_config::run(),
            Action::ShowConfig => super::show_config::run(),
            Action::ExplainConfig => super::explain_config::run(),
            Action::ValidateConfig => super::validate_config::run(),
            Action::CrashReport => super::crash_report::run(),
            Action::ShowFace => super::show_face::run(),
            Action::Boo => super::boo::run(),
            Action::NewWindow => super::new_window::run(),
            Action::NewTab => super::new_tab::run(),
            Action::ToggleQuickTerminal => super::toggle_quick_terminal::run(),
        }
    }

    /// The upstream `@tagName(self)` string (hyphenated action name).
    pub fn as_str(self) -> &'static str {
        match self {
            Action::Version => "version",
            Action::Help => "help",
            Action::ListFonts => "list-fonts",
            Action::ListKeybinds => "list-keybinds",
            Action::ListThemes => "list-themes",
            Action::ListColors => "list-colors",
            Action::ListActions => "list-actions",
            Action::Ssh => "ssh",
            Action::SshCache => "ssh-cache",
            Action::EditConfig => "edit-config",
            Action::ShowConfig => "show-config",
            Action::ExplainConfig => "explain-config",
            Action::ValidateConfig => "validate-config",
            Action::ShowFace => "show-face",
            Action::CrashReport => "crash-report",
            Action::Boo => "boo",
            Action::NewWindow => "new-window",
            Action::NewTab => "new-tab",
            Action::ToggleQuickTerminal => "toggle-quick-terminal",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::action::{detect_iter, DetectError};

    fn words(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_owned).collect()
    }

    // upstream test: "parse action none"
    #[test]
    fn parse_action_none() {
        let action = detect_iter::<Action, _>(words("--a=42 --b --b-f=false")).unwrap();
        assert_eq!(action, None);
    }

    // upstream test: "parse action version"
    #[test]
    fn parse_action_version() {
        assert_eq!(
            detect_iter::<Action, _>(words("--a=42 --b --b-f=false --version")).unwrap(),
            Some(Action::Version)
        );
        assert_eq!(
            detect_iter::<Action, _>(words("--version --a=42 --b --b-f=false")).unwrap(),
            Some(Action::Version)
        );
        assert_eq!(
            detect_iter::<Action, _>(words("--c=84 --d --version --a=42 --b --b-f=false")).unwrap(),
            Some(Action::Version)
        );
    }

    // upstream test: "parse action plus"
    #[test]
    fn parse_action_plus() {
        assert_eq!(
            detect_iter::<Action, _>(words("--a=42 --b --b-f=false +version")).unwrap(),
            Some(Action::Version)
        );
        assert_eq!(
            detect_iter::<Action, _>(words("+version --a=42 --b --b-f=false")).unwrap(),
            Some(Action::Version)
        );
        assert_eq!(
            detect_iter::<Action, _>(words("--c=84 --d +version --a=42 --b --b-f=false")).unwrap(),
            Some(Action::Version)
        );
    }

    // upstream test: "parse action plus ignores -e"
    #[test]
    fn parse_action_plus_ignores_e() {
        assert_eq!(
            detect_iter::<Action, _>(words("--a=42 -e +version")).unwrap(),
            None
        );
        assert_eq!(
            detect_iter::<Action, _>(words("+list-fonts --a=42 -e +version")),
            Err(DetectError::MultipleActions)
        );
    }
}
