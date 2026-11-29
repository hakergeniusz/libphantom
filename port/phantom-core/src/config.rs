// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config/Config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config/ErrorList.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config/CApi.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config/conditional.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config/path.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Config format parsing and diagnostics (A6).

pub mod args;
pub mod capi;
pub mod c_get;
pub mod command;
pub mod conditional;
pub mod diagnostics;
pub mod formatter;
pub mod formatter_file;
pub mod io;
pub mod key;
pub mod keybinds;
pub mod limit;
pub mod path;
pub mod repeatable_command;
pub mod repeatable_string_map;
pub mod string;
pub mod url;
pub mod values;
pub mod values_more;

pub use command::Command;
pub use diagnostics::{Diagnostic, DiagnosticList, Location};
pub use path::Path;
pub use values::RepeatableString;

use formatter::FormatEntry;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionalState {
    None,
    Darwin,
    Linux,
    Flatpak,
}

#[derive(Debug, Clone, Default)]
pub struct ErrorList {
    pub errors: Vec<Diagnostic>,
}

impl ErrorList {
    pub fn empty(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn add(&mut self, err: Diagnostic) {
        self.errors.push(err);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionalFileAction {
    Loaded,
    NotFound,
    Error,
}

/// Parse error set (mirrors the Zig `error{...}` sets used by config parsing).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    ValueRequired,
    InvalidValue,
    InvalidField,
    InvalidString,
    Overflow,
    MissingUnit,
    TooManyArguments,
    OutOfMemory,
    Io,
}

pub type Result<T> = std::result::Result<T, ParseError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    OutOfMemory,
    Parse,
    Io,
    InvalidValue,
}

impl From<ParseError> for Error {
    fn from(err: ParseError) -> Self {
        match err {
            ParseError::Io => Error::Io,
            ParseError::OutOfMemory => Error::OutOfMemory,
            _ => Error::InvalidValue,
        }
    }
}

/// Keys used for change tracking. Values mirror `src/config/key.zig`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    FontFamily,
    FontFamilyBold,
    FontFamilyItalic,
    FontFamilyBoldItalic,
    FontSize,
    FontStyle,
    FontVariation,
    FontCodepointMap,
    ClipboardCodepointMap,
    Foreground,
    Background,
    CursorStyle,
    ScrollbackLimit,
    ShellIntegration,
    MouseHideWhenTyping,
    WindowPadding,
    FontThicken,
    WindowTheme,
    Theme,
    CopyOnSelect,
    GtkSingleInstance,
    BoldColor,
    ClickRepeatInterval,
    AutoUpdateChannel,
    WindowDecoration,
    SplitPreserveZoom,
    BackgroundBlur,
    MouseScrollMultiplier,
    SelectionWordChars,
    Palette,
    Io,
    AbnormalCommandExitRuntime,
    ConfigFile,
    Env,
    Duration,
    QuickTerminalPosition,
    QuickTerminalSize,
    CommandPaletteEntry,
    CursorColor,
    CursorText,
    SelectionForeground,
    SelectionBackground,
    MacOSDockDropBehavior,
    WorkingDirectory,
    ScrollbackLimitBytes,
    ScrollbackLimitLines,
    ClipboardWriteLimitBytes,
    Maximize,
    BackgroundOpacity,
    InitialCommand,
    Command,
    Title,
    UnfocusedSplitFill,
    Unknown(u16),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepeatableStringValues(pub Vec<String>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoldColor {
    Auto,
    True,
    False,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardAccess {
    All,
    WriteOnly,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmCloseSurface {
    Never,
    WhenUnclean,
    Always,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightClickAction {
    Paste,
    Menu,
    CopyOrPaste,
    Ignore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MiddleClickAction {
    Paste,
    None,
    CopyOrPaste,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fullscreen {
    None,
    Borderless,
    Native,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowDecoration {
    Default,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkPreviews {
    None,
    All,
    Images,
}

use values::{
    BoldColor as ValueBoldColor, Color, Palette, RepeatableFontVariation, SelectionWordChars,
    TerminalColor, WorkingDirectory,
};
use values_more::{
    BackgroundBlur, CopyOnSelect, Duration, FontStyle, GtkSingleInstance, MacOSDockDropBehavior,
    MouseScrollMultiplier, QuickTerminalPosition, QuickTerminalSize,
    RepeatableClipboardCodepointMap, RepeatableCodepointMap, Theme,
    WindowDecoration as ValueWindowDecoration, WindowPadding, WindowTheme,
};
use limit::Limit;

/// Replay step used to rebuild a config when the conditional state changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayStep {
    Arg(String),
    Expand(String),
    Diagnostic(Diagnostic),
    ConditionalArg { conditions: Vec<conditional::Conditional>, arg: String },
    DashE,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub font_family: RepeatableString,
    pub font_family_bold: RepeatableString,
    pub font_family_italic: RepeatableString,
    pub font_family_bold_italic: RepeatableString,
    pub font_size: f32,
    pub foreground: Color,
    pub background: Color,
    pub cursor_style: phantom_vt::screen::CursorStyle,
    pub shell: String,
    pub working_directory: Option<WorkingDirectory>,
    pub keybinds: Vec<crate::input::Binding>,
    pub errors: ErrorList,

    // Additional fields mirrored from `src/config/Config.zig`.
    pub diagnostics: DiagnosticList,
    pub conditional_state: conditional::State,
    pub conditional_set: HashSet<conditional::Key>,
    pub replay_steps: Vec<ReplayStep>,
    pub theme: Option<Theme>,
    pub window_theme: WindowTheme,
    pub font_thicken: bool,
    pub background_opacity: f64,
    pub maximize: bool,
    pub title: Option<String>,
    pub unfocused_split_fill: Option<Color>,
    pub cursor_color: TerminalColor,
    pub cursor_text: TerminalColor,
    pub selection_foreground: TerminalColor,
    pub selection_background: TerminalColor,
    pub bold_color: ValueBoldColor,
    pub copy_on_select: CopyOnSelect,
    pub gtk_single_instance: GtkSingleInstance,
    pub macos_dock_drop_behavior: MacOSDockDropBehavior,
    pub scrollback_limit_bytes: Limit<usize>,
    pub scrollback_limit_lines: Limit<usize>,
    pub clipboard_write_limit_bytes: Limit<usize>,
    pub abnormal_command_exit_runtime: u64,
    pub initial_command: Option<Command>,
    pub command: Option<Command>,
    pub click_repeat_interval: u32,
    pub auto_update_channel: Option<String>,
    pub command_palette_entry: Vec<repeatable_command::CommandEntry>,
    pub config_file: path::RepeatablePath,
    pub font_style: FontStyle,
    pub font_variation: RepeatableFontVariation,
    pub palette: Palette,
    pub color_list: values::ColorList,
    pub selection_word_chars: SelectionWordChars,
    pub repeatable_string: repeatable_string_map::RepeatableStringMap,
    pub codepoint_map: RepeatableCodepointMap,
    pub clipboard_codepoint_map: RepeatableClipboardCodepointMap,
    pub mouse_scroll_multiplier: MouseScrollMultiplier,
    pub window_padding: WindowPadding,
    pub quick_terminal_size: QuickTerminalSize,
    pub quick_terminal_position: QuickTerminalPosition,
    pub background_blur: BackgroundBlur,
    pub split_preserve_zoom_navigation: bool,
    pub window_decoration: ValueWindowDecoration,
    pub duration: Duration,
    pub io: io::RepeatableReadableIO,
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

impl Config {
    /// Build a config with the upstream default values. This is the body of
    /// `Config.default` (the allocator is retained in the public signature).
    pub fn new() -> Self {
        let copy_on_select = if cfg!(any(target_os = "linux", target_os = "macos")) {
            CopyOnSelect::Primary
        } else {
            CopyOnSelect::None
        };
        Self {
            font_family: RepeatableString::default(),
            font_family_bold: RepeatableString::default(),
            font_family_italic: RepeatableString::default(),
            font_family_bold_italic: RepeatableString::default(),
            font_size: 12.0,
            foreground: Color { r: 0xc0, g: 0xc0, b: 0xc0 },
            background: Color { r: 0x1d, g: 0x1f, b: 0x21 },
            cursor_style: phantom_vt::screen::CursorStyle::default(),
            shell: String::new(),
            working_directory: None,
            keybinds: Vec::new(),
            errors: ErrorList::default(),
            diagnostics: DiagnosticList::default(),
            conditional_state: conditional::State::default(),
            conditional_set: HashSet::new(),
            replay_steps: Vec::new(),
            theme: None,
            window_theme: WindowTheme::Auto,
            font_thicken: false,
            background_opacity: 1.0,
            maximize: false,
            title: None,
            unfocused_split_fill: None,
            cursor_color: TerminalColor::CellForeground,
            cursor_text: TerminalColor::CellBackground,
            selection_foreground: TerminalColor::CellForeground,
            selection_background: TerminalColor::CellBackground,
            bold_color: ValueBoldColor::Color(Color { r: 255, g: 255, b: 255 }),
            copy_on_select,
            // Upstream `Config.@"gtk-single-instance" = .default`, and
            // `GtkSingleInstance.default` is an alias for `.detect`.
            gtk_single_instance: GtkSingleInstance::Detect,
            macos_dock_drop_behavior: MacOSDockDropBehavior::NewTab,
            scrollback_limit_bytes: Limit::new(50_000_000),
            scrollback_limit_lines: Limit::new(usize::MAX),
            clipboard_write_limit_bytes: Limit::new(64 * 1024 * 1024),
            abnormal_command_exit_runtime: 5000,
            initial_command: None,
            command: None,
            click_repeat_interval: 0,
            auto_update_channel: None,
            command_palette_entry: Vec::new(),
            config_file: path::RepeatablePath::default(),
            font_style: FontStyle::Default,
            font_variation: RepeatableFontVariation::default(),
            palette: Palette::default(),
            color_list: values::ColorList::default(),
            selection_word_chars: SelectionWordChars::default(),
            repeatable_string: repeatable_string_map::RepeatableStringMap::default(),
            codepoint_map: RepeatableCodepointMap::default(),
            clipboard_codepoint_map: RepeatableClipboardCodepointMap::default(),
            mouse_scroll_multiplier: MouseScrollMultiplier::default(),
            window_padding: WindowPadding { top_left: 0, bottom_right: 0 },
            quick_terminal_size: QuickTerminalSize::default(),
            quick_terminal_position: QuickTerminalPosition::Bottom,
            background_blur: BackgroundBlur::Radius(20),
            split_preserve_zoom_navigation: false,
            window_decoration: ValueWindowDecoration::Auto,
            duration: Duration { duration: 0 },
            io: io::RepeatableReadableIO::default(),
        }
    }

    pub fn add_diagnostic_fmt(&mut self, message: String) {
        self.diagnostics.append(Diagnostic {
            location: Location::None,
            key: String::new(),
            message,
        });
    }

    /// Parse a single `--key=value` entry, mirroring `cli.args.parseIntoField`
    /// plus the `Config.compatibility` handlers.
    pub fn parse_cli_key(&mut self, arg: &str) -> Result<()> {
        let (key, value) = match arg.strip_prefix("--") {
            Some(rest) => match rest.find('=') {
                Some(idx) => (&rest[..idx], Some(&rest[idx + 1..])),
                None => (rest, None),
            },
            None => return Err(ParseError::InvalidField),
        };
        self.replay_steps.push(ReplayStep::Arg(arg.to_string()));
        self.parse_field(key, value)
    }

    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<()> {
        let val = value.unwrap_or("");
        match key {
            "font-size" => {
                if value.is_some() && !val.is_empty() {
                    self.font_size = val.parse().map_err(|_| ParseError::InvalidValue)?;
                }
            }
            "abnormal-command-exit-runtime" => {
                self.abnormal_command_exit_runtime = val.parse().map_err(|_| ParseError::InvalidValue)?;
            }
            "background" => {
                self.background = Color::parse_cli(value)?;
            }
            "foreground" => {
                self.foreground = Color::parse_cli(value)?;
            }
            "background-opacity" => {
                self.background_opacity = val.parse().map_err(|_| ParseError::InvalidValue)?;
            }
            "maximize" => {
                self.maximize = args::parse_bool(val)?;
            }
            "font-thicken" => {
                self.font_thicken = args::parse_bool(val)?;
            }
            "window-theme" => {
                self.window_theme = match val {
                    "auto" => WindowTheme::Auto,
                    "system" => WindowTheme::System,
                    "light" => WindowTheme::Light,
                    "dark" => WindowTheme::Dark,
                    _ => return Err(ParseError::InvalidValue),
                };
            }
            "title" => {
                self.title = if val.is_empty() { None } else { Some(val.to_string()) };
            }
            "unfocused-split-fill" => {
                self.unfocused_split_fill = if val.is_empty() {
                    None
                } else {
                    Some(Color::parse_cli(Some(val))?)
                };
            }
            "cursor-color" => {
                self.cursor_color = TerminalColor::parse_cli(Some(val))?;
            }
            "cursor-text" => {
                self.cursor_text = TerminalColor::parse_cli(Some(val))?;
            }
            "selection-foreground" => {
                self.selection_foreground = TerminalColor::parse_cli(Some(val))?;
            }
            "selection-background" => {
                self.selection_background = TerminalColor::parse_cli(Some(val))?;
            }
            "bold-color" => {
                self.bold_color = ValueBoldColor::parse_cli(Some(val))?;
            }
            "scrollback-limit-bytes" => {
                self.scrollback_limit_bytes = if val.is_empty() {
                    Limit::new(50_000_000)
                } else {
                    Limit::parse_cli(value)?
                };
            }
            "scrollback-limit-lines" => {
                self.scrollback_limit_lines = if val.is_empty() {
                    Limit::new(usize::MAX)
                } else {
                    Limit::parse_cli(value)?
                };
            }
            "clipboard-write-limit-bytes" => {
                self.clipboard_write_limit_bytes = if val.is_empty() {
                    Limit::new(64 * 1024 * 1024)
                } else {
                    Limit::parse_cli(value)?
                };
            }
            // Compatibility: scrollback-limit was renamed to -bytes.
            "scrollback-limit" => {
                self.scrollback_limit_bytes = Limit::parse_cli(value)?;
            }
            "copy-on-select" => {
                self.copy_on_select = match val {
                    "true" => {
                        if cfg!(any(target_os = "linux", target_os = "freebsd", target_os = "macos")) {
                            CopyOnSelect::Primary
                        } else {
                            CopyOnSelect::Clipboard
                        }
                    }
                    "false" => CopyOnSelect::None,
                    "none" => CopyOnSelect::None,
                    "clipboard" => CopyOnSelect::Clipboard,
                    "primary" => CopyOnSelect::Primary,
                    _ => return Err(ParseError::InvalidValue),
                };
            }
            "gtk-single-instance" => {
                self.gtk_single_instance = match val {
                    "desktop" => GtkSingleInstance::Detect,
                    "true" => GtkSingleInstance::True,
                    "false" => GtkSingleInstance::False,
                    _ => return Err(ParseError::InvalidValue),
                };
            }
            "cursor-invert-fg-bg" => {
                if args::parse_bool(if val.is_empty() { "t" } else { val }).unwrap_or(false) {
                    self.cursor_color = TerminalColor::CellForeground;
                    self.cursor_text = TerminalColor::CellBackground;
                }
            }
            "selection-invert-fg-bg" => {
                if args::parse_bool(if val.is_empty() { "t" } else { val }).unwrap_or(false) {
                    self.selection_foreground = TerminalColor::CellBackground;
                    self.selection_background = TerminalColor::CellForeground;
                }
            }
            "bold-is-bright" => {
                if args::parse_bool(if val.is_empty() { "t" } else { val }).unwrap_or(false) {
                    self.bold_color = ValueBoldColor::Bright;
                }
            }
            "macos-dock-drop-behavior" => {
                self.macos_dock_drop_behavior = match val {
                    "window" => MacOSDockDropBehavior::NewWindow,
                    "new-tab" => MacOSDockDropBehavior::NewTab,
                    "new-window" => MacOSDockDropBehavior::NewWindow,
                    _ => return Err(ParseError::InvalidValue),
                };
            }
            "working-directory" => {
                let mut wd = self
                    .working_directory
                    .take()
                    .unwrap_or(WorkingDirectory::Inherit);
                wd.parse_cli(value)?;
                self.working_directory = Some(wd);
            }
            "theme" => {
                // Upstream Config.parseField only records the Theme value and
                // marks the conditional key; the light/dark replay arguments
                // are manufactured in loadTheme, not here.
                let mut theme = self
                    .theme
                    .take()
                    .unwrap_or(Theme { light: String::new(), dark: String::new() });
                theme.parse_cli(value)?;
                if theme.light != theme.dark {
                    self.conditional_set.insert(conditional::Key::Theme);
                }
                self.theme = Some(theme);
            }
            "command" => {
                self.command = Some(Command::parse_cli(value)?);
            }
            "font-family" => self.font_family.parse_cli(value)?,
            "font-family-bold" => self.font_family_bold.parse_cli(value)?,
            "font-family-italic" => self.font_family_italic.parse_cli(value)?,
            "font-family-bold-italic" => self.font_family_bold_italic.parse_cli(value)?,
            "click-repeat-interval" => {
                let interval = if val.is_empty() { 0 } else { val.parse::<u32>().map_err(|_| ParseError::InvalidValue)? };
                self.click_repeat_interval = interval;
            }
            "auto-update-channel" => {
                self.auto_update_channel = if val.is_empty() {
                    None
                } else {
                    Some(val.to_string())
                };
            }
            "font-style" => {
                self.font_style.parse_cli(value)?;
            }
            "font-variation" => {
                self.font_variation.parse_cli(value)?;
            }
            "palette" => {
                self.palette.parse_cli(value)?;
            }
            "selection-word-chars" => {
                self.selection_word_chars.parse_cli(value)?;
            }
            "env" => {
                self.repeatable_string.parse_cli(value)?;
            }
            "font-codepoint-map" => {
                self.codepoint_map.parse_cli(value)?;
            }
            "clipboard-codepoint-map" => {
                self.clipboard_codepoint_map.parse_cli(value)?;
            }
            "mouse-scroll-multiplier" => {
                self.mouse_scroll_multiplier.parse_cli(value)?;
            }
            "window-padding" => {
                self.window_padding = WindowPadding::parse_cli(value)?;
            }
            "quick-terminal-size" => {
                self.quick_terminal_size.parse_cli(value)?;
            }
            "background-blur" => {
                self.background_blur.parse_cli(value)?;
            }
            "window-decoration" => {
                self.window_decoration = ValueWindowDecoration::parse_cli(value)?;
            }
            "config-file" => {
                self.config_file.parse_cli(value)?;
            }
            "shell" => self.shell = val.to_string(),
            _ => return Err(ParseError::InvalidField),
        }
        Ok(())
    }

    /// Parse config arguments from an iterator of `--key=value` strings,
    /// recording diagnostics instead of returning errors (upstream behavior).
    pub fn load_iter<I>(&mut self, iter: I)
    where
        I: IntoIterator<Item = String>,
    {
        // Upstream `ArgsIterator.location` is 1-indexed and counts argv0.
        let located = iter
            .into_iter()
            .enumerate()
            .map(|(i, arg)| (arg, Some(Location::Cli(i + 1))));
        self.load_iter_located(located);
    }

    /// Parse entries together with the diagnostic location reported by the
    /// upstream iterator. `Config.load_reader` supplies `Location::File`;
    /// `load_iter` supplies `Location::Cli`.
    fn load_iter_located<I>(&mut self, iter: I)
    where
        I: IntoIterator<Item = (String, Option<Location>)>,
    {
        for (arg, location) in iter {
            if arg == "-e" {
                let _ = self.parse_manually_hook("-e", std::iter::empty::<String>());
                continue;
            }
            if let Err(err) = self.parse_cli_key(&arg) {
                let (key, value) = extract_key_value(&arg);
                let message = match err {
                    ParseError::InvalidField => "unknown field".to_string(),
                    ParseError::ValueRequired => args::format_value_required(&[]),
                    ParseError::InvalidValue => args::format_invalid_value(value, &[]),
                    other => format!("unknown error {:?}", other),
                };
                self.diagnostics.append(Diagnostic {
                    location: location.unwrap_or(Location::None),
                    key: key.to_string(),
                    message,
                });
            }
        }
    }

    /// Hook for special args such as `-e`.
    pub fn parse_manually_hook<I>(&mut self, arg: &str, mut iter: I) -> Result<bool>
    where
        I: Iterator<Item = String>,
    {
        if arg == "-e" {
            self.replay_steps.push(ReplayStep::DashE);
            let mut command: Vec<String> = Vec::new();
            while let Some(param) = iter.next() {
                self.replay_steps.push(ReplayStep::Arg(param.clone()));
                command.push(param);
            }
            if command.is_empty() {
                self.add_diagnostic_fmt(format!("missing command after {}", arg));
                return Ok(false);
            }
            self.initial_command = Some(Command::Direct(command));
            self.gtk_single_instance = GtkSingleInstance::False;
            return Ok(false);
        }
        self.replay_steps.push(ReplayStep::Arg(arg.to_string()));
        Ok(true)
    }

    /// Load from a reader-like string, skipping a UTF-8 BOM. Mirrors upstream
    /// `Config.loadReader` (`Config.zig:4142-4156`): each line is parsed with
    /// `Location::File { path, line }` so diagnostics carry the file prefix.
    pub fn load_reader(&mut self, contents: &str, path: &str) -> Result<()> {
        let contents = contents.strip_prefix('\u{feff}').unwrap_or(contents);
        let mut iter = args::LineIterator::new(contents, path);
        let entries: Vec<(String, Option<Location>)> = std::iter::from_fn(|| iter.next_with_line())
            .map(|(entry, line)| {
                (
                    entry,
                    Some(Location::File { path: path.to_string(), line }),
                )
            })
            .collect();
        self.load_iter_located(entries);
        let base = std::path::Path::new(path)
            .parent()
            .and_then(|p| p.to_str())
            .unwrap_or("/");
        self.config_file.expand(base);
        Ok(())
    }

    /// Load and parse every file listed in `config-file`, recursively
    /// (upstream `Config.loadRecursiveFiles`, `Config.zig:4432-4535`).
    pub fn load_recursive_files(&mut self) -> Result<()> {
        if self.config_file.value.is_empty() {
            return Ok(());
        }

        // Cycle guard: load each unique path at most once.
        let mut loaded: HashSet<String> = HashSet::new();
        // The list can grow while we iterate (nested config-file entries).
        let mut i = 0;
        while i < self.config_file.value.len() {
            let (path, optional) = match &self.config_file.value[i] {
                path::Path::Optional(path) => (path.clone(), true),
                path::Path::Required(path) => (path.clone(), false),
            };
            i += 1;
            if path.is_empty() {
                continue;
            }

            if !loaded.insert(path.clone()) {
                self.add_diagnostic_fmt(format!("config-file {path}: cycle detected"));
                continue;
            }

            let contents = match std::fs::read_to_string(&path) {
                Ok(contents) => contents,
                Err(err) => {
                    if err.kind() != std::io::ErrorKind::NotFound || !optional {
                        self.add_diagnostic_fmt(format!(
                            "error opening config-file {path}: {}",
                            zig_io_error_name(&err)
                        ));
                    }
                    continue;
                }
            };

            match std::fs::metadata(&path) {
                Ok(meta) if meta.is_file() => {}
                Ok(meta) => {
                    let kind = if meta.is_dir() {
                        "directory"
                    } else {
                        "sym_link"
                    };
                    self.add_diagnostic_fmt(format!(
                        "config-file {path}: not reading because file type is {kind}"
                    ));
                    continue;
                }
                Err(err) => {
                    if !optional {
                        self.add_diagnostic_fmt(format!(
                            "error opening config-file {path}: {}",
                            zig_io_error_name(&err)
                        ));
                    }
                    continue;
                }
            }

            // `load_reader` also expands paths relative to the file's dirname.
            self.load_reader(&contents, &path)?;
        }
        Ok(())
    }

    /// Load the configured theme file and replay the original config on top.
    /// 1:1 translation of upstream `Config.loadTheme` (`Config.zig:4657`): the
    /// theme is parsed into an empty config at lower priority than every
    /// explicit config value, and the original replay history is preserved so
    /// later conditional-state changes reload the correct theme file.
    fn load_theme(&mut self) -> Result<()> {
        let Some(theme) = self.theme.clone() else {
            return Ok(());
        };
        let path = if self.conditional_state.theme == conditional::Theme::Light {
            theme.light
        } else {
            theme.dark
        };
        // Upstream `themepkg.open` only reads absolute paths for direct loads;
        // relative theme names are searched in XDG theme dirs (out of scope).
        if !std::path::Path::new(&path).is_absolute() {
            return Ok(());
        }
        let Ok(contents) = std::fs::read_to_string(&path) else {
            return Ok(());
        };

        let saved_steps = self.replay_steps.clone();
        let saved_state = self.conditional_state;
        let saved_set = self.conditional_set.clone();
        let saved_theme = self.theme.clone();
        let saved_window_theme = self.window_theme;

        let mut base = Config::new();
        base.conditional_state = saved_state;
        base.load_reader(&contents, &path)?;

        // Config values override theme values (upstream replay after theme).
        for step in &saved_steps {
            match step {
                ReplayStep::Arg(arg) => {
                    let _ = base.parse_cli_key(arg);
                }
                ReplayStep::ConditionalArg { conditions, arg } => {
                    if conditions.iter().all(|c| self_matches(&saved_state, c)) {
                        let _ = base.parse_cli_key(arg);
                    }
                }
                ReplayStep::Expand(p) => base.config_file.expand(p),
                ReplayStep::Diagnostic(d) => base.diagnostics.append(d.clone()),
                ReplayStep::DashE => {}
            }
        }

        // Restore the original replay history so conditional changes replay.
        base.replay_steps = saved_steps;
        base.conditional_set = saved_set;
        base.theme = saved_theme;
        base.window_theme = saved_window_theme;
        *self = base;
        Ok(())
    }

    /// Finalize derived values after parsing. 1:1 translation of upstream
    /// `Config.finalize` (`Config.zig:4755-4961`), including the five
    /// environment-derived defaults that `+show-config --changes-only` emits:
    /// command ($SHELL), working-directory (inherit), click-repeat-interval
    /// (500), gtk-single-instance (false) and auto-update-channel (tip).
    pub fn finalize(&mut self) -> Result<()> {
        // Theme is finalized first because it may set other fields.
        let different = match &mut self.theme {
            Some(theme) => {
                theme.finalize();
                theme.light != theme.dark
            }
            None => false,
        };
        // Upstream finalize calls loadTheme before applying derived defaults.
        if self.theme.is_some() {
            self.load_theme()?;
        }
        if different {
            if self.window_theme == WindowTheme::Auto {
                self.window_theme = WindowTheme::System;
            }
            self.conditional_set.insert(conditional::Key::Theme);
        }

        let probable_cli = probable_cli_environment();

        // font-family aliases (upstream finalize:4784-4799).
        if self.font_family.count() > 0 {
            if self.font_family_bold.count() == 0 {
                self.font_family_bold = self.font_family.clone();
            }
            if self.font_family_italic.count() == 0 {
                self.font_family_italic = self.font_family.clone();
            }
            if self.font_family_bold_italic.count() == 0 {
                self.font_family_bold_italic = self.font_family.clone();
            }
        }

        // working-directory default (upstream finalize:4807-4811, 4894-4895).
        let mut wd = self
            .working_directory
            .take()
            .unwrap_or(if probable_cli { WorkingDirectory::Inherit } else { WorkingDirectory::Home });
        wd.finalize();
        self.working_directory = Some(wd);

        // command default from $SHELL (upstream finalize:4819-4847).
        if self.command.is_none() && probable_cli {
            if let Ok(shell) = std::env::var("SHELL") {
                if !shell.is_empty() {
                    self.command = Some(Command::Shell(shell));
                }
            }
        }

        // gtk-single-instance detection (upstream finalize:4897-4912).
        if self.gtk_single_instance == GtkSingleInstance::Detect {
            self.gtk_single_instance = if probable_cli {
                GtkSingleInstance::False
            } else {
                GtkSingleInstance::True
            };
        }

        // click-repeat-interval (upstream finalize:4914-4919).
        if self.click_repeat_interval == 0 {
            self.click_repeat_interval = 500;
        }

        // auto-update-channel (upstream finalize:4951-4955).
        if self.auto_update_channel.is_none() {
            self.auto_update_channel = Some("tip".to_string());
        }

        Ok(())
    }

    /// Apply a new conditional state by replaying recorded arguments.
    pub fn change_conditional_state(&self, new: conditional::State) -> Result<Option<Config>> {
        let relevant = self.conditional_set.iter().any(|key| match key {
            conditional::Key::Theme => self.conditional_state.theme != new.theme,
            conditional::Key::Os => self.conditional_state.os != new.os,
        });
        if !relevant {
            return Ok(None);
        }
        let mut result = self.clone();
        result.conditional_state = new;
        if self.conditional_set.contains(&conditional::Key::Theme) {
            result.theme = None;
            result.window_theme = WindowTheme::Auto;
            for step in &self.replay_steps {
                match step {
                    ReplayStep::ConditionalArg { conditions, arg } => {
                        if conditions.iter().all(|c| self_matches(&new, c)) {
                            let _ = result.parse_cli_key(arg);
                        }
                    }
                    ReplayStep::Arg(arg) => {
                        let _ = result.parse_cli_key(arg);
                    }
                    ReplayStep::DashE => {}
                    ReplayStep::Expand(base) => result.config_file.expand(base),
                    ReplayStep::Diagnostic(diag) => result.diagnostics.append(diag.clone()),
                }
            }
        }
        result.finalize()?;
        Ok(Some(result))
    }

    /// Deep clone with a fresh diagnostics list and replay history.
    pub fn clone(&self) -> Config {
        let mut result = self.clone_inner();
        result.replay_steps = self.replay_steps.clone();
        result
    }

    fn clone_inner(&self) -> Config {
        let mut result = Config::new();
        result.font_family = self.font_family.clone();
        result.font_family_bold = self.font_family_bold.clone();
        result.font_family_italic = self.font_family_italic.clone();
        result.font_family_bold_italic = self.font_family_bold_italic.clone();
        result.font_size = self.font_size;
        result.foreground = self.foreground;
        result.background = self.background;
        result.cursor_style = self.cursor_style;
        result.shell = self.shell.clone();
        result.working_directory = self.working_directory.clone();
        result.keybinds = self.keybinds.clone();
        result.errors = self.errors.clone();
        result.diagnostics = self.diagnostics.clone();
        result.conditional_state = self.conditional_state;
        result.conditional_set = self.conditional_set.clone();
        result.theme = self.theme.clone();
        result.window_theme = self.window_theme;
        result.font_thicken = self.font_thicken;
        result.background_opacity = self.background_opacity;
        result.maximize = self.maximize;
        result.title = self.title.clone();
        result.unfocused_split_fill = self.unfocused_split_fill;
        result.cursor_color = self.cursor_color;
        result.cursor_text = self.cursor_text;
        result.selection_foreground = self.selection_foreground;
        result.selection_background = self.selection_background;
        result.bold_color = self.bold_color;
        result.copy_on_select = self.copy_on_select;
        result.gtk_single_instance = self.gtk_single_instance;
        result.macos_dock_drop_behavior = self.macos_dock_drop_behavior;
        result.scrollback_limit_bytes = self.scrollback_limit_bytes;
        result.scrollback_limit_lines = self.scrollback_limit_lines;
        result.clipboard_write_limit_bytes = self.clipboard_write_limit_bytes;
        result.abnormal_command_exit_runtime = self.abnormal_command_exit_runtime;
        result.initial_command = self.initial_command.clone();
        result.command = self.command.clone();
        result.click_repeat_interval = self.click_repeat_interval;
        result.auto_update_channel = self.auto_update_channel.clone();
        result.command_palette_entry = self.command_palette_entry.clone();
        result.config_file = self.config_file.clone();
        result.font_style = self.font_style.clone();
        result.font_variation = self.font_variation.clone();
        result.palette = self.palette.clone();
        result.color_list = self.color_list.clone();
        result.selection_word_chars = self.selection_word_chars.clone();
        result.repeatable_string = self.repeatable_string.clone();
        result.codepoint_map = self.codepoint_map.clone();
        result.clipboard_codepoint_map = self.clipboard_codepoint_map.clone();
        result.mouse_scroll_multiplier = self.mouse_scroll_multiplier;
        result.window_padding = self.window_padding;
        result.quick_terminal_size = self.quick_terminal_size;
        result.quick_terminal_position = self.quick_terminal_position;
        result.background_blur = self.background_blur;
        result.split_preserve_zoom_navigation = self.split_preserve_zoom_navigation;
        result.window_decoration = self.window_decoration;
        result.duration = self.duration;
        result.io = self.io.clone();
        result
    }

    /// Field-by-field change test. Mirrors upstream `Config.changed`, which
    /// dispatches on the `Key` matching the field name.
    pub fn changed(&self, new: &Config, key: Key) -> bool {
        match key {
            Key::FontFamily => self.font_family != new.font_family,
            Key::FontFamilyBold => self.font_family_bold != new.font_family_bold,
            Key::FontFamilyItalic => self.font_family_italic != new.font_family_italic,
            Key::FontFamilyBoldItalic => self.font_family_bold_italic != new.font_family_bold_italic,
            Key::FontSize => self.font_size != new.font_size,
            Key::FontStyle => self.font_style != new.font_style,
            Key::FontVariation => self.font_variation != new.font_variation,
            Key::FontCodepointMap => self.codepoint_map != new.codepoint_map,
            Key::ClipboardCodepointMap => self.clipboard_codepoint_map != new.clipboard_codepoint_map,
            Key::FontThicken => self.font_thicken != new.font_thicken,
            Key::Foreground => self.foreground != new.foreground,
            Key::Background => self.background != new.background,
            Key::SelectionForeground => self.selection_foreground != new.selection_foreground,
            Key::SelectionBackground => self.selection_background != new.selection_background,
            Key::SelectionWordChars => self.selection_word_chars != new.selection_word_chars,
            Key::Palette => self.palette != new.palette,
            Key::CursorColor => self.cursor_color != new.cursor_color,
            Key::CursorText => self.cursor_text != new.cursor_text,
            Key::MouseScrollMultiplier => self.mouse_scroll_multiplier != new.mouse_scroll_multiplier,
            Key::BackgroundOpacity => self.background_opacity != new.background_opacity,
            Key::BackgroundBlur => self.background_blur != new.background_blur,
            Key::UnfocusedSplitFill => self.unfocused_split_fill != new.unfocused_split_fill,
            Key::SplitPreserveZoom => {
                self.split_preserve_zoom_navigation != new.split_preserve_zoom_navigation
            }
            Key::Command => self.command != new.command,
            Key::InitialCommand => self.initial_command != new.initial_command,
            Key::Io => self.io != new.io,
            Key::AbnormalCommandExitRuntime => {
                self.abnormal_command_exit_runtime != new.abnormal_command_exit_runtime
            }
            Key::ScrollbackLimitBytes => self.scrollback_limit_bytes != new.scrollback_limit_bytes,
            Key::ScrollbackLimitLines => self.scrollback_limit_lines != new.scrollback_limit_lines,
            Key::Maximize => self.maximize != new.maximize,
            Key::Title => self.title != new.title,
            Key::WorkingDirectory => self.working_directory != new.working_directory,
            Key::WindowPadding => self.window_padding != new.window_padding,
            Key::WindowDecoration => self.window_decoration != new.window_decoration,
            Key::WindowTheme => self.window_theme != new.window_theme,
            Key::ClipboardWriteLimitBytes => {
                self.clipboard_write_limit_bytes != new.clipboard_write_limit_bytes
            }
            Key::CopyOnSelect => self.copy_on_select != new.copy_on_select,
            Key::ClickRepeatInterval => self.click_repeat_interval != new.click_repeat_interval,
            Key::ConfigFile => self.config_file != new.config_file,
            Key::Env => self.repeatable_string != new.repeatable_string,
            Key::Duration => self.duration != new.duration,
            Key::QuickTerminalPosition => {
                self.quick_terminal_position != new.quick_terminal_position
            }
            Key::QuickTerminalSize => self.quick_terminal_size != new.quick_terminal_size,
            Key::CommandPaletteEntry => self.command_palette_entry != new.command_palette_entry,
            Key::MacOSDockDropBehavior => {
                self.macos_dock_drop_behavior != new.macos_dock_drop_behavior
            }
            Key::GtkSingleInstance => self.gtk_single_instance != new.gtk_single_instance,
            Key::BoldColor => self.bold_color != new.bold_color,
            Key::AutoUpdateChannel => self.auto_update_channel != new.auto_update_channel,
            Key::Theme => self.theme != new.theme,
            Key::ScrollbackLimit | Key::ShellIntegration | Key::MouseHideWhenTyping
            | Key::CursorStyle | Key::Unknown(_) => false,
        }
    }

    pub fn change_iterator(&self, new: &Config) -> ChangeIterator {
        ChangeIterator { old: self.clone(), new: new.clone(), i: 0 }
    }

    pub fn formatted(&self) -> String {
        formatter_file::format_config(self, false, false)
    }

    pub fn load_default_files(&mut self, alloc: phantom_util::Allocator) -> std::result::Result<(), Error> {
        loadDefaultFiles(self, alloc)
    }

    pub fn load_cli_args(&mut self, alloc: phantom_util::Allocator) -> std::result::Result<(), Error> {
        loadCliArgs(self, alloc)
    }
}

/// Upstream `ArgsIterator.next`: arguments starting with `+` are actions and
/// are parsed out before the config is loaded.
fn is_action_arg(arg: &str) -> bool {
    arg.starts_with('+')
}

/// Zig-style error tag names for config-file diagnostics, mirroring the
/// `{}` formatting of `std.fs.File.OpenError` in upstream `loadRecursiveFiles`.
fn zig_io_error_name(err: &std::io::Error) -> &'static str {
    match err.kind() {
        std::io::ErrorKind::NotFound => "FileNotFound",
        std::io::ErrorKind::PermissionDenied => "AccessDenied",
        std::io::ErrorKind::AlreadyExists => "PathAlreadyExists",
        std::io::ErrorKind::InvalidInput => "BadPathName",
        _ => "Unexpected",
    }
}

/// Upstream `Config.probableCliEnvironment` (`Config.zig:5358-5388`), Linux
/// path: `TERM_PROGRAM` non-empty or more than argv0 means a CLI environment.
fn probable_cli_environment() -> bool {
    if std::env::var("TERM_PROGRAM")
        .map(|value| !value.is_empty())
        .unwrap_or(false)
    {
        return true;
    }
    std::env::args().len() > 1
}

fn self_matches(state: &conditional::State, cond: &conditional::Conditional) -> bool {
    state.match_cond(cond)
}

fn extract_key_value(arg: &str) -> (&str, Option<&str>) {
    let rest = arg.strip_prefix("--").unwrap_or(arg);
    match rest.find('=') {
        Some(idx) => (&rest[..idx], Some(&rest[idx + 1..])),
        None => (rest, None),
    }
}

pub struct ChangeIterator {
    old: Config,
    new: Config,
    i: usize,
}

impl ChangeIterator {
    const KEYS: [Key; 27] = [
        Key::FontFamily,
        Key::FontSize,
        Key::FontStyle,
        Key::Foreground,
        Key::Background,
        Key::CursorStyle,
        Key::ScrollbackLimit,
        Key::ShellIntegration,
        Key::MouseHideWhenTyping,
        Key::WindowPadding,
        Key::FontThicken,
        Key::WindowTheme,
        Key::Theme,
        Key::CopyOnSelect,
        Key::GtkSingleInstance,
        Key::BoldColor,
        Key::CursorColor,
        Key::CursorText,
        Key::SelectionForeground,
        Key::SelectionBackground,
        Key::MacOSDockDropBehavior,
        Key::WorkingDirectory,
        Key::ScrollbackLimitBytes,
        Key::ScrollbackLimitLines,
        Key::ClipboardWriteLimitBytes,
        Key::Maximize,
        Key::BackgroundOpacity,
    ];

    pub fn next(&mut self) -> Option<Key> {
        while self.i < Self::KEYS.len() {
            let key = Self::KEYS[self.i];
            self.i += 1;
            if self.old.changed(&self.new, key) {
                return Some(key);
            }
        }
        None
    }
}

pub fn load(_alloc: phantom_util::Allocator) -> std::result::Result<Config, Error> {
    let mut config = default(_alloc)?;
    config.load_default_files(_alloc)?;
    config.load_cli_args(_alloc)?;
    // Upstream `Config.load`: recursively defined configuration files
    // (`Config.zig:4064-4072`).
    config.load_recursive_files()?;
    config.finalize()?;
    Ok(config)
}

pub fn default(_alloc: phantom_util::Allocator) -> std::result::Result<Config, Error> {
    Ok(Config::new())
}

pub fn deinit(config: &mut Config) {
    *config = Config::new();
}

pub fn shallowClone(config: &Config, _alloc: phantom_util::Allocator) -> Config {
    config.clone()
}

/// Base directory for XDG user configuration (upstream
/// `src/os/xdg.zig:config`: use `$XDG_CONFIG_HOME` verbatim when non-empty,
/// otherwise `$HOME/.config`).
fn xdg_config_home() -> String {
    match std::env::var("XDG_CONFIG_HOME") {
        Ok(value) if !value.is_empty() => value.trim_end_matches('/').to_string(),
        _ => {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
            format!("{}/.config", home.trim_end_matches('/'))
        }
    }
}

/// Upstream `file_load.defaultXdgPath`: `<config-home>/ghostty/config.ghostty`.
fn default_xdg_path() -> String {
    format!("{}/ghostty/config.ghostty", xdg_config_home())
}

/// Upstream `file_load.legacyDefaultXdgPath`: `<config-home>/ghostty/config`.
fn legacy_xdg_path() -> String {
    format!("{}/ghostty/config", xdg_config_home())
}

/// Upstream `file_load.open`: a path is usable only if it is a non-empty file.
fn is_nonempty_file(path: &str) -> bool {
    match std::fs::metadata(path) {
        Ok(meta) => meta.is_file() && meta.len() > 0,
        Err(_) => false,
    }
}

/// Upstream `file_load.preferredXdgPath` / `preferredDefaultFilePath` (Linux):
/// prefer the new `config.ghostty` file if it exists and is non-empty, then
/// the legacy `config` file, otherwise return the new path.
pub fn preferredDefaultFilePath() -> String {
    let preferred = default_xdg_path();
    if is_nonempty_file(&preferred) {
        return preferred;
    }
    let legacy = legacy_xdg_path();
    if is_nonempty_file(&legacy) {
        return legacy;
    }
    preferred
}

pub fn loadFile(
    config: &mut Config,
    _alloc: phantom_util::Allocator,
    path: &str,
) -> std::result::Result<(), Error> {
    let contents = std::fs::read_to_string(path).map_err(|_| Error::Io)?;
    config.load_reader(&contents, path).map_err(Error::from)
}

pub fn loadOptionalFile(
    config: &mut Config,
    alloc: phantom_util::Allocator,
    path: &str,
) -> std::result::Result<OptionalFileAction, Error> {
    match loadFile(config, alloc, path) {
        Ok(()) => Ok(OptionalFileAction::Loaded),
        Err(Error::Io) => Ok(OptionalFileAction::NotFound),
        Err(err) => Err(err),
    }
}

pub fn loadDefaultFiles(
    config: &mut Config,
    alloc: phantom_util::Allocator,
) -> std::result::Result<(), Error> {
    // Upstream `Config.loadDefaultFiles`: load the legacy XDG path first,
    // then the new `config.ghostty` path, both under `$XDG_CONFIG_HOME`.
    let legacy = legacy_xdg_path();
    let preferred = default_xdg_path();
    let _ = loadOptionalFile(config, alloc, &legacy)?;
    let _ = loadOptionalFile(config, alloc, &preferred)?;
    Ok(())
}

pub fn loadCliArgs(
    config: &mut Config,
    _alloc: phantom_util::Allocator,
) -> std::result::Result<(), Error> {
    // Upstream `cli.args.ArgsIterator.next` ignores any argument starting with
    // `+` (actions were parsed out before the config is loaded).
    let args: Vec<String> = std::env::args()
        .skip(1)
        .filter(|arg| !is_action_arg(arg))
        .collect();
    config.load_iter(args);
    Ok(())
}

/// Free-function seam mirroring upstream `Config.loadRecursiveFiles`
/// (`Config.zig:4432`); used by `+validate-config --config-file`.
pub fn loadRecursiveFiles(config: &mut Config) -> std::result::Result<(), Error> {
    config.load_recursive_files()?;
    Ok(())
}

pub fn finalize(config: &mut Config) -> std::result::Result<(), Error> {
    config.finalize()?;
    Ok(())
}

pub fn changed(old: &Config, new: &Config, key: Key) -> bool {
    old.changed(new, key)
}

// T-0122: implement the renderer's config source in the crate that owns
// `Config`. `phantom-render` stays free of any `phantom-core` dependency.
impl phantom_render::render::RendererConfigSource for Config {
    fn thread_derived(&self) -> phantom_render::render::thread::DerivedConfig {
        // Upstream `Thread.zig:106-110` reads `scrollback-compression`; the W0
        // config seam does not expose it, so the upstream default is used.
        phantom_render::render::thread::DerivedConfig { scrollback_compression: false }
    }

    fn impl_derived(
        &self,
    ) -> std::result::Result<
        phantom_render::render::options::DerivedConfig,
        phantom_render::render::Error,
    > {
        // Translation of upstream `renderer/generic.zig:627-...`: copy plain
        // values out of Config into renderer-owned storage. Never share the
        // Config pointer across a reload (generic.zig:585-587).
        Ok(phantom_render::render::options::DerivedConfig {
            antialiasing: false,
            font_thicken: self.font_thicken,
            background_opacity: self.background_opacity,
            padding: phantom_render::Padding {
                top: self.window_padding.top_left,
                left: self.window_padding.top_left,
                bottom: self.window_padding.bottom_right,
                right: self.window_padding.bottom_right,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Config {
        let mut cfg = Config::new();
        cfg.load_iter(args.iter().map(|s| s.to_string()));
        cfg
    }

    // upstream test: "handle bom in config files"
    #[test]
    fn handle_bom_in_config_files() {
        let data = "\u{feff}abnormal-command-exit-runtime = 2500\n";
        let mut cfg = Config::new();
        cfg.load_reader(data, "/home/ghostty/.config/ghostty/config.ghostty").unwrap();
        cfg.finalize().unwrap();
        assert!(cfg.diagnostics.empty());
        assert_eq!(cfg.abnormal_command_exit_runtime, 2500);

        let data = "abnormal-command-exit-runtime = 2500\n";
        let mut cfg = Config::new();
        cfg.load_reader(data, "/home/ghostty/.config/ghostty/config.ghostty").unwrap();
        cfg.finalize().unwrap();
        assert!(cfg.diagnostics.empty());
        assert_eq!(cfg.abnormal_command_exit_runtime, 2500);
    }

    // upstream test: "parse: diagnostic location" (cli/args.zig:785)
    #[test]
    fn parse_diagnostic_location() {
        // Upstream uses a synthetic struct with fields `a` and `b`; the Rust
        // Config seam uses real fields (`font-size`, `background`) so that
        // only the middle line produces a diagnostic.
        let mut cfg = Config::new();
        cfg.load_reader("font-size = 42\nwhat\nbackground = ffffff\n", "test")
            .unwrap();
        assert_eq!(cfg.font_size, 42.0);
        assert_eq!(cfg.diagnostics.items().len(), 1);
        let diag = &cfg.diagnostics.items()[0];
        assert_eq!(diag.key, "what");
        assert_eq!(diag.message, "unknown field");
        assert_eq!(
            diag.location,
            Location::File { path: "test".to_string(), line: 2 }
        );
        assert_eq!(diag.format(), "test:2:what: unknown field");
    }

    // upstream test: "ArgsIterator" (cli/args.zig:1367): `+` args are actions.
    #[test]
    fn args_iterator_ignores_action_args() {
        let args = ["--what", "+list-things", "--a=42"];
        let filtered: Vec<&str> = args.iter().copied().filter(|a| !is_action_arg(a)).collect();
        assert_eq!(filtered, vec!["--what", "--a=42"]);
    }

    // Local parity check for the five environment-derived finalize defaults.
    #[test]
    fn finalize_environment_defaults() {
        let cli = probable_cli_environment();
        let mut cfg = Config::new();
        cfg.finalize().unwrap();
        assert_eq!(
            cfg.working_directory,
            Some(if cli { WorkingDirectory::Inherit } else { WorkingDirectory::Home })
        );
        assert_eq!(
            cfg.gtk_single_instance,
            if cli { GtkSingleInstance::False } else { GtkSingleInstance::True }
        );
        assert_eq!(cfg.click_repeat_interval, 500);
        assert_eq!(cfg.auto_update_channel.as_deref(), Some("tip"));
        if cli {
            assert!(cfg.command.is_some(), "expected $SHELL-derived command");
        }
    }

    // Local parity check: nested `config-file` directives are followed once.
    #[test]
    fn load_recursive_files_follows_nested_config() {
        let dir = "/tmp/ai-agent/t0176-recursive";
        std::fs::create_dir_all(dir).unwrap();
        let nested = format!("{dir}/nested.conf");
        let root = format!("{dir}/root.conf");
        std::fs::write(&nested, "font-size = 21\n").unwrap();
        std::fs::write(&root, format!("config-file = {nested}\n")).unwrap();
        let mut cfg = Config::new();
        cfg.load_reader(&std::fs::read_to_string(&root).unwrap(), &root).unwrap();
        cfg.load_recursive_files().unwrap();
        assert_eq!(cfg.font_size, 21.0);
        assert_eq!(cfg.config_file.value.len(), 1);
    }

    // upstream test: "parse hook: invalid command"
    #[test]
    fn parse_hook_invalid_command() {
        let mut cfg = Config::new();
        let it = std::iter::once("foo".to_string());
        assert!(cfg.parse_manually_hook("--command", it).unwrap());
        assert_eq!(cfg.command, None);
    }

    // upstream test: "parse e: command only"
    #[test]
    fn parse_e_command_only() {
        let mut cfg = Config::new();
        let it = std::iter::once("foo".to_string());
        assert!(!cfg.parse_manually_hook("-e", it).unwrap());
        assert_eq!(cfg.initial_command, Some(Command::Direct(vec!["foo".into()])));
    }

    // upstream test: "parse e: command and args"
    #[test]
    fn parse_e_command_and_args() {
        let mut cfg = Config::new();
        let it = ["echo", "foo", "bar baz"].iter().map(|s| s.to_string());
        assert!(!cfg.parse_manually_hook("-e", it).unwrap());
        assert_eq!(
            cfg.initial_command,
            Some(Command::Direct(vec!["echo".into(), "foo".into(), "bar baz".into()]))
        );
    }

    // upstream test: "clone default"
    #[test]
    fn clone_default() {
        let source = Config::new();
        let dest = source.clone();
        let mut it = source.change_iterator(&dest);
        assert_eq!(it.next(), None);
    }

    // upstream test: "clone preserves conditional state"
    #[test]
    fn clone_preserves_conditional_state() {
        let mut a = Config::new();
        a.conditional_state.theme = conditional::Theme::Dark;
        let dest = a.clone();
        let mut it = a.change_iterator(&dest);
        assert_eq!(it.next(), None);
        assert_eq!(dest.conditional_state.theme, conditional::Theme::Dark);
    }

    // upstream test: "clone preserves conditional set"
    #[test]
    fn clone_preserves_conditional_set() {
        let mut cfg = parse(&["--theme=light:foo,dark:bar", "--window-theme=auto"]);
        cfg.finalize().unwrap();
        let clone = cfg.clone();
        assert!(clone.conditional_set.contains(&conditional::Key::Theme));
    }

    // upstream test: "working-directory expands tilde"
    #[test]
    fn working_directory_expands_tilde() {
        let mut cfg = Config::new();
        cfg.load_iter(std::iter::once("--working-directory=~/projects/ghostty".to_string()));
        cfg.finalize().unwrap();
        let expected = match std::env::var("HOME") {
            Ok(home) => format!("{}/projects/ghostty", home.trim_end_matches('/')),
            Err(_) => "~/projects/ghostty".to_string(),
        };
        assert_eq!(cfg.working_directory.unwrap().value().unwrap(), expected);
    }

    // upstream test: "changed"
    #[test]
    fn changed() {
        let source = Config::new();
        let mut dest = source.clone();
        dest.font_thicken = true;
        assert!(source.changed(&dest, Key::FontThicken));
        assert!(!source.changed(&dest, Key::FontSize));
    }

    // upstream test: "changeConditionalState ignores irrelevant changes"
    #[test]
    fn change_conditional_state_ignores_irrelevant_changes() {
        let mut cfg = parse(&["--theme=foo"]);
        cfg.finalize().unwrap();
        let mut new = cfg.conditional_state;
        new.theme = conditional::Theme::Dark;
        assert!(cfg.change_conditional_state(new).unwrap().is_none());
    }

    // upstream test: "changeConditionalState applies relevant changes"
    #[test]
    fn change_conditional_state_applies_relevant_changes() {
        let mut cfg = parse(&["--theme=light:foo,dark:bar"]);
        cfg.finalize().unwrap();
        let mut new = cfg.conditional_state;
        new.theme = conditional::Theme::Dark;
        let cfg2 = cfg.change_conditional_state(new).unwrap().unwrap();
        assert!(cfg2.conditional_set.contains(&conditional::Key::Theme));
    }

    // upstream test: "scrollback limits"
    #[test]
    fn scrollback_limits() {
        let mut cfg = Config::new();
        assert_eq!(cfg.scrollback_limit_bytes.value, 50_000_000);
        assert_eq!(cfg.scrollback_limit_lines.value, usize::MAX);
        cfg.load_iter(["--scrollback-limit-bytes=1234", "--scrollback-limit-lines=567"].iter().map(|s| s.to_string()));
        assert_eq!(cfg.scrollback_limit_bytes.value, 1234);
        assert_eq!(cfg.scrollback_limit_lines.value, 567);
        cfg.load_iter(["--scrollback-limit-bytes=unlimited", "--scrollback-limit-lines=unlimited"].iter().map(|s| s.to_string()));
        assert_eq!(cfg.scrollback_limit_bytes.value, usize::MAX);
        assert_eq!(cfg.scrollback_limit_lines.value, usize::MAX);
        cfg.load_iter(["--scrollback-limit-bytes=", "--scrollback-limit-lines="].iter().map(|s| s.to_string()));
        assert_eq!(cfg.scrollback_limit_bytes.value, 50_000_000);
        assert_eq!(cfg.scrollback_limit_lines.value, usize::MAX);
    }

    // upstream test: "clipboard write limit"
    #[test]
    fn clipboard_write_limit() {
        let mut cfg = Config::new();
        assert_eq!(cfg.clipboard_write_limit_bytes.value, 64 * 1024 * 1024);
        cfg.load_iter(std::iter::once("--clipboard-write-limit-bytes=1234".to_string()));
        assert_eq!(cfg.clipboard_write_limit_bytes.value, 1234);
        cfg.load_iter(std::iter::once("--clipboard-write-limit-bytes=unlimited".to_string()));
        assert_eq!(cfg.clipboard_write_limit_bytes.value, usize::MAX);
    }

    // upstream test: "compatibility: scrollback-limit renamed to bytes"
    #[test]
    fn compatibility_scrollback_limit_renamed_to_bytes() {
        let mut cfg = Config::new();
        cfg.load_iter(std::iter::once("--scrollback-limit=1234".to_string()));
        assert_eq!(cfg.scrollback_limit_bytes.value, 1234);
        cfg.load_iter(std::iter::once("--scrollback-limit=unlimited".to_string()));
        assert_eq!(cfg.scrollback_limit_bytes.value, usize::MAX);
    }

    // upstream test: "compatibility: copy-on-select true and false"
    #[test]
    fn compatibility_copy_on_select_true_and_false() {
        let mut cfg = parse(&["--copy-on-select=true"]);
        cfg.finalize().unwrap();
        assert_eq!(cfg.copy_on_select, if cfg!(any(target_os = "linux", target_os = "freebsd", target_os = "macos")) {
            CopyOnSelect::Primary
        } else {
            CopyOnSelect::Clipboard
        });
        let mut cfg = parse(&["--copy-on-select=false"]);
        cfg.finalize().unwrap();
        assert_eq!(cfg.copy_on_select, CopyOnSelect::None);
    }

    // upstream test: "copy-on-select default uses the selection clipboard on Linux and macOS"
    #[test]
    fn copy_on_select_default() {
        let cfg = Config::new();
        assert_eq!(
            cfg.copy_on_select,
            if cfg!(any(target_os = "linux", target_os = "macos")) {
                CopyOnSelect::Primary
            } else {
                CopyOnSelect::None
            }
        );
    }

    // upstream test: "compatibility: gtk-single-instance desktop"
    #[test]
    fn compatibility_gtk_single_instance_desktop() {
        let cfg = parse(&["--gtk-single-instance=desktop"]);
        assert_eq!(cfg.gtk_single_instance, GtkSingleInstance::Detect);
    }

    // upstream test: "compatibility: removed cursor-invert-fg-bg"
    #[test]
    fn compatibility_removed_cursor_invert_fg_bg() {
        let mut cfg = parse(&["--cursor-invert-fg-bg"]);
        cfg.finalize().unwrap();
        assert_eq!(cfg.cursor_color, TerminalColor::CellForeground);
        assert_eq!(cfg.cursor_text, TerminalColor::CellBackground);
    }

    // upstream test: "compatibility: removed selection-invert-fg-bg"
    #[test]
    fn compatibility_removed_selection_invert_fg_bg() {
        let mut cfg = parse(&["--selection-invert-fg-bg"]);
        cfg.finalize().unwrap();
        assert_eq!(cfg.selection_foreground, TerminalColor::CellBackground);
        assert_eq!(cfg.selection_background, TerminalColor::CellForeground);
    }

    // upstream test: "compatibility: removed bold-is-bright"
    #[test]
    fn compatibility_removed_bold_is_bright() {
        let mut cfg = parse(&["--bold-is-bright"]);
        cfg.finalize().unwrap();
        assert_eq!(cfg.bold_color, ValueBoldColor::Bright);
    }

    // upstream test: "compatibility: window new-window"
    #[test]
    fn compatibility_window_new_window() {
        let mut cfg = parse(&["--macos-dock-drop-behavior=window"]);
        cfg.finalize().unwrap();
        assert_eq!(cfg.macos_dock_drop_behavior, MacOSDockDropBehavior::NewWindow);
    }

    // upstream test: "theme specifying light/dark changes window-theme from auto"
    #[test]
    fn theme_specifying_light_dark_changes_window_theme_from_auto() {
        let mut cfg = parse(&["--theme=light:foo,dark:bar", "--window-theme=auto"]);
        cfg.finalize().unwrap();
        assert_eq!(cfg.window_theme, WindowTheme::System);
    }

    // upstream test: "theme specifying light/dark sets theme usage in conditional state"
    #[test]
    fn theme_specifying_light_dark_sets_theme_usage_in_conditional_state() {
        let mut cfg = parse(&["--theme=light:foo,dark:bar", "--window-theme=auto"]);
        cfg.finalize().unwrap();
        assert_eq!(cfg.window_theme, WindowTheme::System);
        assert!(cfg.conditional_set.contains(&conditional::Key::Theme));
    }

    // upstream test: anonymous `test {}` in src/config.zig (compile smoke).
    #[test]
    fn config_api_surface() {
        let cfg = Config::new();
        let _ = cfg.formatted();
        let _ = Key::FontSize;
        let _: Option<&dyn FormatEntry> = None;
    }

    // Theme fixtures: verbatim content of upstream testdata/{theme_simple,
    // theme_light,theme_dark}. SPDX MIT, upstream pin c4b980b, port date 2026-11-28.
    const THEME_SIMPLE: &str = "# A simple theme\nbackground = #123ABC\n";
    const THEME_LIGHT: &str = "background = #FFFFFF\n";
    const THEME_DARK: &str = "background = #EEEEEE\n";

    fn theme_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("libphantom_t195_theme_{}", name));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    fn write_theme(dir: &std::path::Path, name: &str, contents: &str) -> String {
        let path = dir.join(name);
        std::fs::write(&path, contents).unwrap();
        path.to_string_lossy().into_owned()
    }

    // upstream test: "theme loading"
    #[test]
    fn theme_loading() {
        let dir = theme_dir("loading");
        let path = write_theme(&dir, "theme", THEME_SIMPLE);
        let mut cfg = parse(&[&format!("--theme={}", path)]);
        cfg.finalize().unwrap();
        assert_eq!(cfg.background, Color { r: 0x12, g: 0x3A, b: 0xBC });
        assert!(!cfg.conditional_set.contains(&conditional::Key::Theme));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // upstream test: "theme loading preserves conditional state"
    #[test]
    fn theme_loading_preserves_conditional_state() {
        let dir = theme_dir("preserves");
        let path = write_theme(&dir, "theme", THEME_SIMPLE);
        let mut cfg = Config::new();
        cfg.conditional_state.theme = conditional::Theme::Dark;
        cfg.load_iter([format!("--theme={}", path)]);
        cfg.finalize().unwrap();
        assert_eq!(cfg.conditional_state.theme, conditional::Theme::Dark);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // upstream test: "theme priority is lower than config"
    #[test]
    fn theme_priority_is_lower_than_config() {
        let dir = theme_dir("priority");
        let path = write_theme(&dir, "theme", THEME_SIMPLE);
        let mut cfg = parse(&["--background=#ABCDEF", &format!("--theme={}", path)]);
        cfg.finalize().unwrap();
        assert_eq!(cfg.background, Color { r: 0xAB, g: 0xCD, b: 0xEF });
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn theme_pair(name: &str) -> (String, String) {
        let dir = theme_dir(name);
        let light = write_theme(&dir, "theme_light", THEME_LIGHT);
        let dark = write_theme(&dir, "theme_dark", THEME_DARK);
        (light, dark)
    }

    // upstream test: "theme loading correct light/dark"
    #[test]
    fn theme_loading_correct_light_dark() {
        let (light, dark) = theme_pair("correct_ld");
        let arg = format!("--theme=light:{},dark:{}", light, dark);

        let mut cfg = parse(&[&arg]);
        cfg.finalize().unwrap();
        assert_eq!(cfg.background, Color { r: 0xFF, g: 0xFF, b: 0xFF });

        let mut dark_cfg = Config::new();
        dark_cfg.conditional_state.theme = conditional::Theme::Dark;
        dark_cfg.load_iter([arg.clone()]);
        dark_cfg.finalize().unwrap();
        assert_eq!(dark_cfg.background, Color { r: 0xEE, g: 0xEE, b: 0xEE });

        let mut cfg2 = parse(&[&arg]);
        cfg2.finalize().unwrap();
        let new_cfg = cfg2
            .change_conditional_state(conditional::State {
                theme: conditional::Theme::Dark,
                ..Default::default()
            })
            .unwrap()
            .unwrap();
        assert_eq!(new_cfg.background, Color { r: 0xEE, g: 0xEE, b: 0xEE });
        let _ = std::fs::remove_dir_all(theme_dir("correct_ld"));
    }

    // upstream test: "clone can then change conditional state"
    #[test]
    fn clone_can_then_change_conditional_state() {
        let (light, dark) = theme_pair("clone_change");
        let arg = format!("--theme=light:{},dark:{}", light, dark);
        let mut cfg_light = parse(&[&arg]);
        cfg_light.finalize().unwrap();
        assert_eq!(cfg_light.background, Color { r: 0xFF, g: 0xFF, b: 0xFF });

        let cfg_dark = cfg_light
            .change_conditional_state(conditional::State {
                theme: conditional::Theme::Dark,
                ..Default::default()
            })
            .unwrap()
            .unwrap();
        assert_eq!(cfg_dark.background, Color { r: 0xEE, g: 0xEE, b: 0xEE });

        let cfg_clone = cfg_dark.clone();
        assert_eq!(cfg_clone.background, Color { r: 0xEE, g: 0xEE, b: 0xEE });

        let cfg_light2 = cfg_clone
            .change_conditional_state(conditional::State {
                theme: conditional::Theme::Light,
                ..Default::default()
            })
            .unwrap()
            .unwrap();
        assert_eq!(cfg_light2.background, Color { r: 0xFF, g: 0xFF, b: 0xFF });
        let _ = std::fs::remove_dir_all(theme_dir("clone_change"));
    }
}
