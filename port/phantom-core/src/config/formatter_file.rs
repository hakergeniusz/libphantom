// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/formatter_file.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! File-like formatter (mirrors `src/config/formatter_file.zig`).
//!
//! Upstream iterates `Config` in declaration order and formats every field
//! via `formatter.formatEntry`. This module keeps the same order and change
//! filtering for every field represented by the Rust `Config` seam.

use super::formatter::{format_entry, FormatEntry};
use super::{repeatable_command, values, Config, Key};

/// Fields in upstream `Config.zig` declaration order. Fields that the Rust
/// seam does not own (GTK-only, macOS-only, renderer-only keys) have no entry.
const FIELDS: [(&str, Key); 50] = [
    ("font-family", Key::FontFamily),
    ("font-family-bold", Key::FontFamilyBold),
    ("font-family-italic", Key::FontFamilyItalic),
    ("font-family-bold-italic", Key::FontFamilyBoldItalic),
    ("font-style", Key::FontStyle),
    ("font-size", Key::FontSize),
    ("font-variation", Key::FontVariation),
    ("font-codepoint-map", Key::FontCodepointMap),
    ("clipboard-codepoint-map", Key::ClipboardCodepointMap),
    ("font-thicken", Key::FontThicken),
    ("theme", Key::Theme),
    ("background", Key::Background),
    ("foreground", Key::Foreground),
    ("selection-foreground", Key::SelectionForeground),
    ("selection-background", Key::SelectionBackground),
    ("selection-word-chars", Key::SelectionWordChars),
    ("palette", Key::Palette),
    ("cursor-color", Key::CursorColor),
    ("cursor-style", Key::CursorStyle),
    ("cursor-text", Key::CursorText),
    ("mouse-scroll-multiplier", Key::MouseScrollMultiplier),
    ("background-opacity", Key::BackgroundOpacity),
    ("background-blur", Key::BackgroundBlur),
    ("unfocused-split-fill", Key::UnfocusedSplitFill),
    ("split-preserve-zoom", Key::SplitPreserveZoom),
    ("command", Key::Command),
    ("initial-command", Key::InitialCommand),
    ("io", Key::Io),
    ("abnormal-command-exit-runtime", Key::AbnormalCommandExitRuntime),
    ("scrollback-limit-bytes", Key::ScrollbackLimitBytes),
    ("scrollback-limit-lines", Key::ScrollbackLimitLines),
    ("maximize", Key::Maximize),
    ("title", Key::Title),
    ("working-directory", Key::WorkingDirectory),
    ("window-padding", Key::WindowPadding),
    ("window-decoration", Key::WindowDecoration),
    ("window-theme", Key::WindowTheme),
    ("clipboard-write-limit-bytes", Key::ClipboardWriteLimitBytes),
    ("copy-on-select", Key::CopyOnSelect),
    ("click-repeat-interval", Key::ClickRepeatInterval),
    ("config-file", Key::ConfigFile),
    ("env", Key::Env),
    ("duration", Key::Duration),
    ("quick-terminal-position", Key::QuickTerminalPosition),
    ("quick-terminal-size", Key::QuickTerminalSize),
    ("command-palette-entry", Key::CommandPaletteEntry),
    ("macos-dock-drop-behavior", Key::MacOSDockDropBehavior),
    ("gtk-single-instance", Key::GtkSingleInstance),
    ("bold-color", Key::BoldColor),
    ("auto-update-channel", Key::AutoUpdateChannel),
];

/// Format the config in a file-like format with generous whitespace.
/// `docs` includes comments for each key; `changed` only includes values
/// that differ from the defaults (upstream `FileFormatter.changed`).
pub fn format_config(config: &Config, docs: bool, changed: bool) -> String {
    let default = if changed { Some(Config::new()) } else { None };
    let mut out = String::new();
    for (name, key) in FIELDS {
        if let Some(default) = &default {
            if !config.changed(default, key) {
                continue;
            }
        }
        if docs {
            for line in config_help(name).lines() {
                out.push_str("# ");
                out.push_str(line);
                out.push('\n');
            }
        }
        out.push_str(&render_field(config, name));
        if docs {
            out.push('\n');
        }
    }
    out
}

/// Render one field exactly as upstream `formatter.formatEntry` does for its
/// type. Types with a `FormatEntry` implementation delegate to it.
fn fmt<T: FormatEntry>(name: &str, value: &T) -> String {
    let mut out = String::new();
    format_entry(name, value, &mut out);
    out
}

/// Enum fallback: upstream `{t}` renders the tag name, which is lowercase for
/// every config enum (`none`, `false`, `inherit`, ...).
fn lower(name: &str, value: impl std::fmt::Debug) -> String {
    format!("{} = {}\n", name, format!("{:?}", value).to_lowercase())
}

fn render_field(config: &Config, name: &str) -> String {
    match name {
        "font-family" => fmt(name, &config.font_family),
        "font-family-bold" => fmt(name, &config.font_family_bold),
        "font-family-italic" => fmt(name, &config.font_family_italic),
        "font-family-bold-italic" => fmt(name, &config.font_family_bold_italic),
        "font-style" => fmt(name, &config.font_style),
        "font-size" => fmt(name, &config.font_size),
        "font-variation" => fmt(name, &config.font_variation),
        "font-codepoint-map" => fmt(name, &config.codepoint_map),
        "clipboard-codepoint-map" => fmt(name, &config.clipboard_codepoint_map),
        "font-thicken" => fmt(name, &config.font_thicken),
        "theme" => match &config.theme {
            Some(theme) => format!("{} = {}:{}\n", name, theme.light, theme.dark),
            None => format!("{} = \n", name),
        },
        "background" => fmt(name, &config.background),
        "foreground" => fmt(name, &config.foreground),
        "selection-foreground" => fmt(name, &config.selection_foreground),
        "selection-background" => fmt(name, &config.selection_background),
        "selection-word-chars" => fmt(name, &config.selection_word_chars),
        "palette" => fmt(name, &config.palette),
        "cursor-color" => fmt(name, &config.cursor_color),
        "cursor-style" => lower(name, config.cursor_style),
        "cursor-text" => fmt(name, &config.cursor_text),
        "mouse-scroll-multiplier" => fmt(name, &config.mouse_scroll_multiplier),
        "background-opacity" => fmt(name, &config.background_opacity),
        "background-blur" => fmt(name, &config.background_blur),
        "unfocused-split-fill" => fmt(name, &config.unfocused_split_fill),
        "split-preserve-zoom" => fmt(name, &config.split_preserve_zoom_navigation),
        "command" => fmt(name, &config.command),
        "initial-command" => fmt(name, &config.initial_command),
        "io" => fmt(name, &config.io),
        "abnormal-command-exit-runtime" => fmt(name, &config.abnormal_command_exit_runtime),
        "scrollback-limit-bytes" => fmt(name, &config.scrollback_limit_bytes),
        "scrollback-limit-lines" => fmt(name, &config.scrollback_limit_lines),
        "maximize" => fmt(name, &config.maximize),
        "title" => fmt(name, &config.title),
        "working-directory" => fmt(name, &config.working_directory),
        "window-padding" => fmt(name, &config.window_padding),
        "window-decoration" => lower(name, config.window_decoration),
        "window-theme" => lower(name, config.window_theme),
        "clipboard-write-limit-bytes" => fmt(name, &config.clipboard_write_limit_bytes),
        "copy-on-select" => lower(name, config.copy_on_select),
        "click-repeat-interval" => fmt(name, &config.click_repeat_interval),
        "config-file" => fmt(name, &config.config_file),
        "env" => fmt(name, &config.repeatable_string),
        "duration" => fmt(name, &config.duration),
        "quick-terminal-position" => lower(name, config.quick_terminal_position),
        "quick-terminal-size" => fmt(name, &config.quick_terminal_size),
        "command-palette-entry" => {
            let entries = repeatable_command::RepeatableCommand {
                value: config.command_palette_entry.clone(),
                value_c: Vec::new(),
            };
            fmt(name, &entries)
        }
        "macos-dock-drop-behavior" => {
            use super::values_more::MacOSDockDropBehavior;
            let value = match config.macos_dock_drop_behavior {
                MacOSDockDropBehavior::NewTab => "new-tab",
                MacOSDockDropBehavior::NewWindow => "new-window",
            };
            format!("{} = {}\n", name, value)
        }
        "gtk-single-instance" => lower(name, config.gtk_single_instance),
        "bold-color" => match config.bold_color {
            values::BoldColor::Bright => format!("{} = bright\n", name),
            values::BoldColor::Color(color) => format!("{} = {}\n", name, color.format_buf()),
        },
        "auto-update-channel" => fmt(name, &config.auto_update_channel),
        _ => format!("{} = \n", name),
    }
}

/// Upstream `help_strings.Config` entries for the fields this formatter
/// renders, translated from the pinned doc comments. Used only in `--docs`
/// mode; the byte-diff cases do not use it.
fn config_help(name: &str) -> &'static str {
    match name {
        "font-family" => "The font family to use. This can be a comma-separated list of families.",
        "font-family-bold" => "The font family to use for bold text.",
        "font-family-italic" => "The font family to use for italic text.",
        "font-family-bold-italic" => "The font family to use for bold italic text.",
        "font-size" => "The font size in points. The default is 12.",
        "background" => "The default background color.",
        "foreground" => "The default foreground color.",
        "cursor-style" => "The cursor style: block, beam, or underline.",
        "copy-on-select" => "Whether to copy selected text to the clipboard.",
        "click-repeat-interval" => "The maximum time between clicks to count as a multi-click.",
        "window-decoration" => "The window decoration mode: auto, client, server, or none.",
        "window-theme" => "The theme of the window titlebar and decorations.",
        "working-directory" => "The working directory to use for new windows.",
        "command" => "The command to run when a new window is opened.",
        "gtk-single-instance" => "Whether to use a single instance of Ghostty on Linux.",
        "auto-update-channel" => "The auto-update channel to use.",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "format default config"
    #[test]
    fn format_default_config() {
        let cfg = Config::new();
        let out = format_config(&cfg, false, false);
        assert!(!out.is_empty());
        assert!(out.contains("font-size = 12\n"), "unexpected output: {out}");
    }

    // upstream test: "format default config changed"
    #[test]
    fn format_default_config_changed() {
        let mut cfg = Config::new();
        cfg.font_size = 42.0;
        let out = format_config(&cfg, false, true);
        assert!(out.contains("font-size = 42\n"), "unexpected output: {out}");
    }

    // Local parity check: derived font-family fields are included once set.
    #[test]
    fn format_font_family_aliases_changed() {
        let mut cfg = Config::new();
        cfg.font_family.parse_cli(Some("JetBrains Mono")).unwrap();
        cfg.font_family_bold = cfg.font_family.clone();
        cfg.font_family_italic = cfg.font_family.clone();
        cfg.font_family_bold_italic = cfg.font_family.clone();
        let out = format_config(&cfg, false, true);
        assert!(out.starts_with(
            "font-family = JetBrains Mono\n\
             font-family-bold = JetBrains Mono\n\
             font-family-italic = JetBrains Mono\n\
             font-family-bold-italic = JetBrains Mono\n"
        ), "unexpected output: {out}");
    }
}
