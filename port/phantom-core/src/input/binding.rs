// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/Binding.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Faithful Rust translation of the trigger/flags/parser/action-parsing half of
//! `src/input/Binding.zig` (T-0183, T-0195). The `Set` trie lives in the
//! additive sibling module `binding_set.rs`; no public seam in `input.rs` was
//! changed: this is an additive module with its own 1:1 tests.

use crate::input::key::Key;
use crate::input::key_mods::{Mods, ALIAS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidFormat,
    InvalidAction,
    UnexpectedChain,
    UnexpectedSequence,
    ValueRequired,
}

/// Upstream `Binding.Flags` (packed struct, bit 0 = consumed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flags {
    pub consumed: bool,
    pub all: bool,
    pub global: bool,
    pub performable: bool,
}

impl Default for Flags {
    fn default() -> Self {
        Self { consumed: true, all: false, global: false, performable: false }
    }
}

impl Flags {
    /// Upstream `Flags.cval` (raw bit cast to u8).
    pub fn cval(self) -> u8 {
        (self.consumed as u8)
            | ((self.all as u8) << 1)
            | ((self.global as u8) << 2)
            | ((self.performable as u8) << 3)
    }
}

/// Upstream `Trigger.Key` tagged union.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerKey {
    Physical(Key),
    Unicode(u32),
    CatchAll,
}

/// Upstream `Trigger`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trigger {
    pub mods: Mods,
    pub key: TriggerKey,
}

impl Default for Trigger {
    fn default() -> Self {
        Self { mods: Mods::default(), key: TriggerKey::Physical(Key::unidentified) }
    }
}

impl Trigger {
    fn is_key_unset(&self) -> bool {
        self.key == TriggerKey::Physical(Key::unidentified)
    }

    /// Upstream `Trigger.equal` (exact mods + tag + value).
    pub fn equal(&self, other: &Trigger) -> bool {
        if self.mods != other.mods {
            return false;
        }
        match (self.key, other.key) {
            (TriggerKey::Physical(a), TriggerKey::Physical(b)) => a == b,
            (TriggerKey::Unicode(a), TriggerKey::Unicode(b)) => a == b,
            (TriggerKey::CatchAll, TriggerKey::CatchAll) => true,
            _ => false,
        }
    }

    /// Upstream `Trigger.parse`: modifiers may appear before or after the key,
    /// separated by `+`; a literal `+` is a key when the part is empty.
    pub fn parse(input: &str) -> Result<Trigger, Error> {
        if input.is_empty() {
            return Err(Error::InvalidFormat);
        }
        let mut result = Trigger::default();
        let mut rem = input;
        while !rem.is_empty() {
            let idx = rem.find('+').unwrap_or(rem.len());
            let part = &rem[..idx];
            rem = if idx >= rem.len() { "" } else { &rem[idx + 1..] };

            let set_mod = |result: &mut Trigger, name: &str| -> Result<(), Error> {
                let already = match name {
                    "shift" => result.mods.shift(),
                    "ctrl" => result.mods.ctrl(),
                    "alt" => result.mods.alt(),
                    "super" => result.mods.super_key(),
                    "caps_lock" => result.mods.caps_lock(),
                    "num_lock" => result.mods.num_lock(),
                    _ => unreachable!(),
                };
                if already {
                    return Err(Error::InvalidFormat);
                }
                *result = Trigger {
                    mods: match name {
                        "shift" => result.mods.with_shift(true),
                        "ctrl" => result.mods.with_ctrl(true),
                        "alt" => result.mods.with_alt(true),
                        "super" => result.mods.with_super(true),
                        "caps_lock" => result.mods.with_caps_lock(true),
                        "num_lock" => result.mods.with_num_lock(true),
                        _ => unreachable!(),
                    },
                    ..*result
                };
                Ok(())
            };

            let mut matched = false;
            for name in ["shift", "ctrl", "alt", "super", "caps_lock", "num_lock"] {
                if part == name {
                    set_mod(&mut result, name)?;
                    matched = true;
                    break;
                }
            }
            if matched {
                continue;
            }
            for &(alias, target) in &ALIAS {
                if part == alias {
                    set_mod(&mut result, target)?;
                    matched = true;
                    break;
                }
            }
            if matched {
                continue;
            }

            if !result.is_key_unset() {
                return Err(Error::InvalidFormat);
            }
            if part.is_empty() {
                result.key = TriggerKey::Unicode('+' as u32);
                continue;
            }

            // Physical keys: exact snake_case names, excluding "unidentified".
            if part != "unidentified" {
                if let Some(key) = key_from_name(part) {
                    result.key = TriggerKey::Physical(key);
                    continue;
                }
            }
            // A single UTF-8 codepoint is a unicode key.
            let mut chars = part.chars();
            if let Some(cp) = chars.next() {
                if chars.next().is_none() {
                    result.key = TriggerKey::Unicode(cp as u32);
                    continue;
                }
            }
            // W3C names (KeyA, Digit0, ...).
            if let Some(key) = Key::from_w3c(part) {
                result.key = TriggerKey::Physical(key);
                continue;
            }
            if part == "catch_all" {
                result.key = TriggerKey::CatchAll;
                continue;
            }
            if let Some(key) = backwards_compatible(part) {
                result.key = key;
                continue;
            }
            return Err(Error::InvalidFormat);
        }
        Ok(result)
    }
}

impl Trigger {
    /// Upstream `Trigger.format`: modifiers in super/ctrl/alt/shift order,
    /// then the physical name, unicode scalar or `catch_all`.
    pub fn format(&self) -> String {
        let mut out = String::new();
        if self.mods.super_key() { out.push_str("super+"); }
        if self.mods.ctrl() { out.push_str("ctrl+"); }
        if self.mods.alt() { out.push_str("alt+"); }
        if self.mods.shift() { out.push_str("shift+"); }
        match self.key {
            TriggerKey::Physical(k) => out.push_str(crate::input::key::NAMES[k as usize]),
            TriggerKey::Unicode(cp) => {
                if let Some(ch) = char::from_u32(cp) { out.push(ch); }
            }
            TriggerKey::CatchAll => out.push_str("catch_all"),
        }
        out
    }
}

/// Exact snake_case key-name lookup, mirroring upstream's enum-field scan.
fn key_from_name(name: &str) -> Option<Key> {
    // `W3C_NAMES` is indexed by discriminant; `Key::from_w3c` lowercases the
    // input and resolves both snake_case and W3C names through the NAMES table.
    if name.len() > 128 {
        return None;
    }
    Key::from_w3c(name)
}

/// Upstream `Trigger.backwards_compatible_keys` (Ghostty <= 1.1.x names).
pub const BACKWARDS_COMPATIBLE: &[(&str, TriggerKey)] = &[
    ("zero", TriggerKey::Unicode('0' as u32)),
    ("one", TriggerKey::Unicode('1' as u32)),
    ("two", TriggerKey::Unicode('2' as u32)),
    ("three", TriggerKey::Unicode('3' as u32)),
    ("four", TriggerKey::Unicode('4' as u32)),
    ("five", TriggerKey::Unicode('5' as u32)),
    ("six", TriggerKey::Unicode('6' as u32)),
    ("seven", TriggerKey::Unicode('7' as u32)),
    ("eight", TriggerKey::Unicode('8' as u32)),
    ("nine", TriggerKey::Unicode('9' as u32)),
    ("plus", TriggerKey::Unicode('+' as u32)),
    ("apostrophe", TriggerKey::Unicode('\'' as u32)),
    ("grave_accent", TriggerKey::Physical(Key::backquote)),
    ("left_bracket", TriggerKey::Physical(Key::bracket_left)),
    ("right_bracket", TriggerKey::Physical(Key::bracket_right)),
    ("up", TriggerKey::Physical(Key::arrow_up)),
    ("down", TriggerKey::Physical(Key::arrow_down)),
    ("left", TriggerKey::Physical(Key::arrow_left)),
    ("right", TriggerKey::Physical(Key::arrow_right)),
    ("kp_0", TriggerKey::Physical(Key::numpad_0)),
    ("kp_1", TriggerKey::Physical(Key::numpad_1)),
    ("kp_2", TriggerKey::Physical(Key::numpad_2)),
    ("kp_3", TriggerKey::Physical(Key::numpad_3)),
    ("kp_4", TriggerKey::Physical(Key::numpad_4)),
    ("kp_5", TriggerKey::Physical(Key::numpad_5)),
    ("kp_6", TriggerKey::Physical(Key::numpad_6)),
    ("kp_7", TriggerKey::Physical(Key::numpad_7)),
    ("kp_8", TriggerKey::Physical(Key::numpad_8)),
    ("kp_9", TriggerKey::Physical(Key::numpad_9)),
    ("kp_add", TriggerKey::Physical(Key::numpad_add)),
    ("kp_subtract", TriggerKey::Physical(Key::numpad_subtract)),
    ("kp_multiply", TriggerKey::Physical(Key::numpad_multiply)),
    ("kp_divide", TriggerKey::Physical(Key::numpad_divide)),
    ("kp_decimal", TriggerKey::Physical(Key::numpad_decimal)),
    ("kp_enter", TriggerKey::Physical(Key::numpad_enter)),
    ("kp_equal", TriggerKey::Physical(Key::numpad_equal)),
    ("kp_separator", TriggerKey::Physical(Key::numpad_separator)),
    ("kp_left", TriggerKey::Physical(Key::numpad_left)),
    ("kp_right", TriggerKey::Physical(Key::numpad_right)),
    ("kp_up", TriggerKey::Physical(Key::numpad_up)),
    ("kp_down", TriggerKey::Physical(Key::numpad_down)),
    ("kp_page_up", TriggerKey::Physical(Key::numpad_page_up)),
    ("kp_page_down", TriggerKey::Physical(Key::numpad_page_down)),
    ("kp_home", TriggerKey::Physical(Key::numpad_home)),
    ("kp_end", TriggerKey::Physical(Key::numpad_end)),
    ("kp_insert", TriggerKey::Physical(Key::numpad_insert)),
    ("kp_delete", TriggerKey::Physical(Key::numpad_delete)),
    ("kp_begin", TriggerKey::Physical(Key::numpad_begin)),
    ("left_shift", TriggerKey::Physical(Key::shift_left)),
    ("right_shift", TriggerKey::Physical(Key::shift_right)),
    ("left_control", TriggerKey::Physical(Key::control_left)),
    ("right_control", TriggerKey::Physical(Key::control_right)),
    ("left_alt", TriggerKey::Physical(Key::alt_left)),
    ("right_alt", TriggerKey::Physical(Key::alt_right)),
    ("left_super", TriggerKey::Physical(Key::meta_left)),
    ("right_super", TriggerKey::Physical(Key::meta_right)),
    ("physical:zero", TriggerKey::Physical(Key::digit_0)),
    ("physical:one", TriggerKey::Physical(Key::digit_1)),
    ("physical:two", TriggerKey::Physical(Key::digit_2)),
    ("physical:three", TriggerKey::Physical(Key::digit_3)),
    ("physical:four", TriggerKey::Physical(Key::digit_4)),
    ("physical:five", TriggerKey::Physical(Key::digit_5)),
    ("physical:six", TriggerKey::Physical(Key::digit_6)),
    ("physical:seven", TriggerKey::Physical(Key::digit_7)),
    ("physical:eight", TriggerKey::Physical(Key::digit_8)),
    ("physical:nine", TriggerKey::Physical(Key::digit_9)),
    ("physical:apostrophe", TriggerKey::Physical(Key::quote)),
    ("physical:grave_accent", TriggerKey::Physical(Key::backquote)),
    ("physical:left_bracket", TriggerKey::Physical(Key::bracket_left)),
    ("physical:right_bracket", TriggerKey::Physical(Key::bracket_right)),
    ("physical:up", TriggerKey::Physical(Key::arrow_up)),
    ("physical:down", TriggerKey::Physical(Key::arrow_down)),
    ("physical:left", TriggerKey::Physical(Key::arrow_left)),
    ("physical:right", TriggerKey::Physical(Key::arrow_right)),
    ("physical:kp_0", TriggerKey::Physical(Key::numpad_0)),
    ("physical:kp_9", TriggerKey::Physical(Key::numpad_9)),
    ("physical:kp_add", TriggerKey::Physical(Key::numpad_add)),
    ("physical:kp_subtract", TriggerKey::Physical(Key::numpad_subtract)),
    ("physical:kp_multiply", TriggerKey::Physical(Key::numpad_multiply)),
    ("physical:kp_divide", TriggerKey::Physical(Key::numpad_divide)),
    ("physical:kp_decimal", TriggerKey::Physical(Key::numpad_decimal)),
    ("physical:kp_enter", TriggerKey::Physical(Key::numpad_enter)),
    ("physical:kp_equal", TriggerKey::Physical(Key::numpad_equal)),
    ("physical:kp_separator", TriggerKey::Physical(Key::numpad_separator)),
    ("physical:kp_left", TriggerKey::Physical(Key::numpad_left)),
    ("physical:kp_right", TriggerKey::Physical(Key::numpad_right)),
    ("physical:kp_up", TriggerKey::Physical(Key::numpad_up)),
    ("physical:kp_down", TriggerKey::Physical(Key::numpad_down)),
    ("physical:kp_page_up", TriggerKey::Physical(Key::numpad_page_up)),
    ("physical:kp_page_down", TriggerKey::Physical(Key::numpad_page_down)),
    ("physical:kp_home", TriggerKey::Physical(Key::numpad_home)),
    ("physical:kp_end", TriggerKey::Physical(Key::numpad_end)),
    ("physical:kp_insert", TriggerKey::Physical(Key::numpad_insert)),
    ("physical:kp_delete", TriggerKey::Physical(Key::numpad_delete)),
    ("physical:kp_begin", TriggerKey::Physical(Key::numpad_begin)),
    ("physical:left_shift", TriggerKey::Physical(Key::shift_left)),
    ("physical:right_shift", TriggerKey::Physical(Key::shift_right)),
    ("physical:left_control", TriggerKey::Physical(Key::control_left)),
    ("physical:right_control", TriggerKey::Physical(Key::control_right)),
    ("physical:left_alt", TriggerKey::Physical(Key::alt_left)),
    ("physical:right_alt", TriggerKey::Physical(Key::alt_right)),
    ("physical:left_super", TriggerKey::Physical(Key::meta_left)),
    ("physical:right_super", TriggerKey::Physical(Key::meta_right)),
];

fn backwards_compatible(name: &str) -> Option<TriggerKey> {
    BACKWARDS_COMPATIBLE
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| *value)
}

/// Upstream `Binding.Action` subset used by the parser: the variant names and
/// parameter types follow `Binding.zig` exactly for every action exercised by
/// the ported tests. Set-specific actions that need `Set` remain unported.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Ignore,
    Unbind,
    Csi(String),
    Esc(String),
    Text(String),
    Reset,
    CopyToClipboard(CopyToClipboard),
    PasteFromClipboard,
    PasteFromSelection,
    CopyUrlToClipboard,
    CopyTitleToClipboard,
    IncreaseFontSize(f32),
    DecreaseFontSize(f32),
    ResetFontSize,
    SetFontSize(f32),
    Search(String),
    SearchSelection,
    NavigateSearch(NavigateSearch),
    StartSearch,
    EndSearch,
    ClearScreen,
    SelectAll,
    ScrollToTop,
    ScrollToBottom,
    ScrollToSelection,
    ScrollToRow(usize),
    ScrollPageUp,
    ScrollPageDown,
    ScrollPageFractional(f32),
    ScrollPageLines(i16),
    AdjustSelection(AdjustSelection),
    JumpToPrompt(i16),
    WriteScrollbackFile(WriteScreen),
    WriteScreenFile(WriteScreen),
    WriteSelectionFile(WriteScreen),
    NewWindow,
    NewTab,
    CloseSurface,
    CloseWindow,
    SetSurfaceTitle(String),
    SetTabTitle(String),
    SetWindowTitle(String),
    NewSplit(SplitDirection),
    GotoSplit(SplitFocusDirection),
    ResizeSplit(SplitResizeDirection, u16),
    Inspector(InspectorMode),
    // Additive actions required by the default keybind table and the
    // Config.zig keybind table tests (upstream Binding.zig field names).
    GotoTab(usize),
    LastTab,
    PreviousTab,
    NextTab,
    ActivateKeyTable(String),
    DeactivateKeyTable,
    ReloadConfig,
    OpenConfig(String),
    ToggleFullscreen,
    ToggleSplitZoom,
    ToggleCommandPalette,
    Quit,
    CloseTab(String),
    MoveTab(i16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyToClipboard { Plain, Vt, Html, Mixed }
impl CopyToClipboard { pub const DEFAULT: Self = Self::Mixed; }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigateSearch { Previous, Next }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdjustSelection {
    Left, Right, Up, Down, PageUp, PageDown, Home, End, BeginningOfLine, EndOfLine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDirection { Right, Down, Left, Up, Auto }
impl SplitDirection { pub const DEFAULT: Self = Self::Auto; }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitFocusDirection { Previous, Next, Up, Left, Down, Right }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitResizeDirection { Up, Down, Left, Right }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorMode { Toggle, Show, Hide }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteScreen {
    pub action: WriteScreenAction,
    pub emit: WriteScreenFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteScreenAction { Copy, Paste, Open }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteScreenFormat { Plain, Vt, Html }

impl WriteScreen {
    /// Upstream `WriteScreen.parse` (no comma means plain emit format).
    pub fn parse(param: &str) -> Result<Self, Error> {
        match param.find(',') {
            None => Ok(Self {
                action: parse_enum(WriteScreenAction::parse, param)?,
                emit: WriteScreenFormat::Plain,
            }),
            Some(idx) => Ok(Self {
                action: parse_enum(WriteScreenAction::parse, &param[..idx])?,
                emit: parse_enum(WriteScreenFormat::parse, &param[idx + 1..])?,
            }),
        }
    }

    /// Upstream `WriteScreen.format`: `{action},{emit}`.
    pub fn format(&self) -> String {
        format!("{},{}", self.action.as_str(), self.emit.as_str())
    }
}

macro_rules! enum_parse {
    ($ty:ident, { $($name:literal => $variant:ident),+ $(,)? }) => {
        impl $ty {
            pub fn parse(input: &str) -> Result<Self, Error> {
                match input {
                    $($name => Ok(Self::$variant),)+
                    _ => Err(Error::InvalidFormat),
                }
            }
            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)+
                }
            }
        }
    };
}

enum_parse!(CopyToClipboard, {"plain" => Plain, "vt" => Vt, "html" => Html, "mixed" => Mixed});
enum_parse!(NavigateSearch, {"previous" => Previous, "next" => Next});
enum_parse!(AdjustSelection, {
    "left" => Left, "right" => Right, "up" => Up, "down" => Down,
    "page_up" => PageUp, "page_down" => PageDown, "home" => Home, "end" => End,
    "beginning_of_line" => BeginningOfLine, "end_of_line" => EndOfLine,
});
enum_parse!(SplitDirection, {"right" => Right, "down" => Down, "left" => Left, "up" => Up, "auto" => Auto});
enum_parse!(SplitFocusDirection, {
    "previous" => Previous, "next" => Next, "up" => Up, "left" => Left, "down" => Down, "right" => Right,
});
enum_parse!(SplitResizeDirection, {"up" => Up, "down" => Down, "left" => Left, "right" => Right});
enum_parse!(InspectorMode, {"toggle" => Toggle, "show" => Show, "hide" => Hide});
enum_parse!(WriteScreenAction, {"copy" => Copy, "paste" => Paste, "open" => Open});
enum_parse!(WriteScreenFormat, {"plain" => Plain, "vt" => Vt, "html" => Html});

fn parse_enum<T>(f: fn(&str) -> Result<T, Error>, input: &str) -> Result<T, Error> {
    f(input)
}

impl SplitFocusDirection {
    /// Upstream `SplitFocusDirection.parse` with the top/bottom aliases.
    pub fn parse_backcompat(input: &str) -> Result<Self, Error> {
        match input {
            "top" => Ok(Self::Up),
            "bottom" => Ok(Self::Down),
            _ => Self::parse(input),
        }
    }
}

impl Action {
    /// Upstream `Binding.Action.parse`, a 1:1 translation of the comptime
    /// field-name scan into an explicit name table.
    pub fn parse(input: &str) -> Result<Action, Error> {
        let colon = input.find(':');
        let name = match colon { Some(i) => &input[..i], None => input };
        if name.is_empty() {
            return Err(Error::InvalidFormat);
        }
        let param = colon.map(|i| &input[i + 1..]);
        let no_param = || match param { Some(_) => Err(Error::InvalidFormat), None => Ok(()) };
        let need_param = || param.ok_or(Error::InvalidFormat);
        Ok(match name {
            "ignore" => { no_param()?; Action::Ignore }
            "unbind" => { no_param()?; Action::Unbind }
            "reset" => { no_param()?; Action::Reset }
            "paste_from_clipboard" => { no_param()?; Action::PasteFromClipboard }
            "paste_from_selection" => { no_param()?; Action::PasteFromSelection }
            "copy_url_to_clipboard" => { no_param()?; Action::CopyUrlToClipboard }
            "copy_title_to_clipboard" => { no_param()?; Action::CopyTitleToClipboard }
            "reset_font_size" => { no_param()?; Action::ResetFontSize }
            "search_selection" => { no_param()?; Action::SearchSelection }
            "start_search" => { no_param()?; Action::StartSearch }
            "end_search" => { no_param()?; Action::EndSearch }
            "clear_screen" => { no_param()?; Action::ClearScreen }
            "select_all" => { no_param()?; Action::SelectAll }
            "scroll_to_top" => { no_param()?; Action::ScrollToTop }
            "scroll_to_bottom" => { no_param()?; Action::ScrollToBottom }
            "scroll_to_selection" => { no_param()?; Action::ScrollToSelection }
            "scroll_page_up" => { no_param()?; Action::ScrollPageUp }
            "scroll_page_down" => { no_param()?; Action::ScrollPageDown }
            "new_window" => { no_param()?; Action::NewWindow }
            "new_tab" => { no_param()?; Action::NewTab }
            "close_surface" => { no_param()?; Action::CloseSurface }
            "close_window" => { no_param()?; Action::CloseWindow }
            "csi" => Action::Csi(need_param()?.to_string()),
            "esc" => Action::Esc(need_param()?.to_string()),
            "text" => Action::Text(need_param()?.to_string()),
            "search" => Action::Search(need_param()?.to_string()),
            "set_surface_title" => Action::SetSurfaceTitle(need_param()?.to_string()),
            "set_tab_title" => Action::SetTabTitle(need_param()?.to_string()),
            "set_window_title" => Action::SetWindowTitle(need_param()?.to_string()),
            "increase_font_size" => Action::IncreaseFontSize(parse_f32(need_param()?)?),
            "decrease_font_size" => Action::DecreaseFontSize(parse_f32(need_param()?)?),
            "set_font_size" => Action::SetFontSize(parse_f32(need_param()?)?),
            "scroll_page_fractional" => Action::ScrollPageFractional(parse_f32(need_param()?)?),
            "scroll_page_lines" => Action::ScrollPageLines(parse_int(need_param()?)?),
            "jump_to_prompt" => Action::JumpToPrompt(parse_int(need_param()?)?),
            "scroll_to_row" => Action::ScrollToRow(need_param()?.parse().map_err(|_| Error::InvalidFormat)?),
            "copy_to_clipboard" => Action::CopyToClipboard(match param {
                None => CopyToClipboard::DEFAULT,
                Some(p) => CopyToClipboard::parse(p)?,
            }),
            "navigate_search" => Action::NavigateSearch(match param {
                None => return Err(Error::InvalidFormat),
                Some(p) => NavigateSearch::parse(p)?,
            }),
            "adjust_selection" => Action::AdjustSelection(match param {
                None => return Err(Error::InvalidFormat),
                Some(p) => AdjustSelection::parse(p)?,
            }),
            "new_split" => Action::NewSplit(match param {
                None => SplitDirection::DEFAULT,
                Some(p) => SplitDirection::parse(p)?,
            }),
            "goto_split" => Action::GotoSplit(match param {
                None => return Err(Error::InvalidFormat),
                Some(p) => SplitFocusDirection::parse_backcompat(p)?,
            }),
            "inspector" => Action::Inspector(match param {
                None => return Err(Error::InvalidFormat),
                Some(p) => InspectorMode::parse(p)?,
            }),
            "goto_tab" => Action::GotoTab(need_param()?.parse().map_err(|_| Error::InvalidFormat)?),
            "last_tab" => { no_param()?; Action::LastTab }
            "previous_tab" => { no_param()?; Action::PreviousTab }
            "next_tab" => { no_param()?; Action::NextTab }
            "deactivate_key_table" => { no_param()?; Action::DeactivateKeyTable }
            "activate_key_table" => Action::ActivateKeyTable(need_param()?.to_string()),
            "reload_config" => { no_param()?; Action::ReloadConfig }
            "open_config" => Action::OpenConfig(param.unwrap_or("default").to_string()),
            "toggle_fullscreen" => { no_param()?; Action::ToggleFullscreen }
            "toggle_split_zoom" => { no_param()?; Action::ToggleSplitZoom }
            "toggle_command_palette" => { no_param()?; Action::ToggleCommandPalette },
            "quit" => { no_param()?; Action::Quit },
            "close_tab" => Action::CloseTab(need_param()?.to_string()),
            "move_tab" => Action::MoveTab(parse_int(need_param()?)?),
            "write_screen_file" => Action::WriteScreenFile(WriteScreen::parse(need_param()?)?),
            "write_scrollback_file" => Action::WriteScrollbackFile(WriteScreen::parse(need_param()?)?),
            "write_selection_file" => Action::WriteSelectionFile(WriteScreen::parse(need_param()?)?),
            "resize_split" => {
                let p = need_param()?;
                let mut it = p.split(',');
                let dir = SplitResizeDirection::parse(it.next().ok_or(Error::InvalidFormat)?)?;
                let amount: u16 = it.next().ok_or(Error::InvalidFormat)?.parse().map_err(|_| Error::InvalidFormat)?;
                if it.next().is_some() {
                    return Err(Error::InvalidFormat);
                }
                Action::ResizeSplit(dir, amount)
            }
            // Upstream defines more actions (font/GTK/OS-specific). Their
            // parser entries are not exercised by the ported parser blocks;
            // the Set trie and reverse map remain waived in T-0183.md.
            _ => return Err(Error::InvalidAction),
        })
    }

    /// Upstream `Action.format`: tag plus `:value`, reversed by `parse`.
    pub fn format(&self) -> String {
        let (name, value) = match self {
            Action::Ignore => ("ignore", None),
            Action::Unbind => ("unbind", None),
            Action::Csi(v) => ("csi", Some(v.clone())),
            Action::Esc(v) => ("esc", Some(v.clone())),
            Action::Text(v) => ("text", Some(v.clone())),
            Action::Reset => ("reset", None),
            Action::CopyToClipboard(v) => ("copy_to_clipboard", Some(v.as_str().to_string())),
            Action::PasteFromClipboard => ("paste_from_clipboard", None),
            Action::PasteFromSelection => ("paste_from_selection", None),
            Action::CopyUrlToClipboard => ("copy_url_to_clipboard", None),
            Action::CopyTitleToClipboard => ("copy_title_to_clipboard", None),
            Action::IncreaseFontSize(v) => ("increase_font_size", Some(v.to_string())),
            Action::DecreaseFontSize(v) => ("decrease_font_size", Some(v.to_string())),
            Action::ResetFontSize => ("reset_font_size", None),
            Action::SetFontSize(v) => ("set_font_size", Some(v.to_string())),
            Action::Search(v) => ("search", Some(v.clone())),
            Action::SearchSelection => ("search_selection", None),
            Action::NavigateSearch(v) => ("navigate_search", Some(v.as_str().to_string())),
            Action::StartSearch => ("start_search", None),
            Action::EndSearch => ("end_search", None),
            Action::ClearScreen => ("clear_screen", None),
            Action::SelectAll => ("select_all", None),
            Action::ScrollToTop => ("scroll_to_top", None),
            Action::ScrollToBottom => ("scroll_to_bottom", None),
            Action::ScrollToSelection => ("scroll_to_selection", None),
            Action::ScrollToRow(v) => ("scroll_to_row", Some(v.to_string())),
            Action::ScrollPageUp => ("scroll_page_up", None),
            Action::ScrollPageDown => ("scroll_page_down", None),
            Action::ScrollPageFractional(v) => ("scroll_page_fractional", Some(v.to_string())),
            Action::ScrollPageLines(v) => ("scroll_page_lines", Some(v.to_string())),
            Action::AdjustSelection(v) => ("adjust_selection", Some(v.as_str().to_string())),
            Action::JumpToPrompt(v) => ("jump_to_prompt", Some(v.to_string())),
            Action::WriteScrollbackFile(v) => ("write_scrollback_file", Some(v.format())),
            Action::WriteScreenFile(v) => ("write_screen_file", Some(v.format())),
            Action::WriteSelectionFile(v) => ("write_selection_file", Some(v.format())),
            Action::NewWindow => ("new_window", None),
            Action::NewTab => ("new_tab", None),
            Action::CloseSurface => ("close_surface", None),
            Action::CloseWindow => ("close_window", None),
            Action::SetSurfaceTitle(v) => ("set_surface_title", Some(v.clone())),
            Action::SetTabTitle(v) => ("set_tab_title", Some(v.clone())),
            Action::SetWindowTitle(v) => ("set_window_title", Some(v.clone())),
            Action::NewSplit(v) => ("new_split", Some(v.as_str().to_string())),
            Action::GotoSplit(v) => ("goto_split", Some(v.as_str().to_string())),
            Action::ResizeSplit(d, n) => ("resize_split", Some(format!("{},{}", d.as_str(), n))),
            Action::Inspector(v) => ("inspector", Some(v.as_str().to_string())),
            Action::GotoTab(v) => ("goto_tab", Some(v.to_string())),
            Action::LastTab => ("last_tab", None),
            Action::PreviousTab => ("previous_tab", None),
            Action::NextTab => ("next_tab", None),
            Action::ActivateKeyTable(v) => ("activate_key_table", Some(v.clone())),
            Action::DeactivateKeyTable => ("deactivate_key_table", None),
            Action::ReloadConfig => ("reload_config", None),
            Action::OpenConfig(v) => ("open_config", Some(v.clone())),
            Action::ToggleFullscreen => ("toggle_fullscreen", None),
            Action::ToggleSplitZoom => ("toggle_split_zoom", None),
            Action::ToggleCommandPalette => ("toggle_command_palette", None),
            Action::Quit => ("quit", None),
            Action::CloseTab(v) => ("close_tab", Some(v.clone())),
            Action::MoveTab(v) => ("move_tab", Some(v.to_string())),
        };
        match value { Some(v) => format!("{name}:{v}"), None => name.to_string() }
    }

    /// Upstream `Action.clone` (owned data; no allocator needed in Rust).
    pub fn clone_action(&self) -> Action { self.clone() }
}

fn parse_int<T: std::str::FromStr>(input: &str) -> Result<T, Error> {
    input.parse().map_err(|_| Error::InvalidFormat)
}

fn parse_f32(input: &str) -> Result<f32, Error> {
    // Upstream std.fmt.parseFloat accepts a leading '+'.
    input.trim_start_matches('+').parse().map_err(|_| Error::InvalidFormat)
}

/// Upstream `Binding`.
#[derive(Debug, Clone, PartialEq)]
pub struct Binding {
    pub trigger: Trigger,
    pub action: Action,
    pub flags: Flags,
}

impl Default for Binding {
    fn default() -> Self {
        Self { trigger: Trigger::default(), action: Action::Ignore, flags: Flags::default() }
    }
}

/// Upstream `Parser.Elem`.
#[derive(Debug, Clone, PartialEq)]
pub enum Elem {
    Leader(Trigger),
    Binding(Binding),
    Chain(Action),
}

/// Upstream `SequenceIterator`: non-allocating `>`-separated trigger iterator.
#[derive(Debug, Clone)]
pub struct SequenceIterator {
    pub input: String,
    pub i: usize,
}

impl SequenceIterator {
    pub fn new(input: &str) -> Self { Self { input: input.to_string(), i: 0 } }

    pub fn next(&mut self) -> Result<Option<Trigger>, Error> {
        if self.done() {
            return Ok(None);
        }
        let rem = &self.input[self.i..];
        let idx = rem.find('>').unwrap_or(rem.len());
        self.i += idx + 1;
        Trigger::parse(&rem[..idx]).map(Some)
    }

    pub fn done(&self) -> bool { self.i > self.input.len() }
}

/// Upstream `Parser`: yields leaders, the final binding, or a chain action.
#[derive(Debug, Clone)]
pub struct Parser {
    pub trigger_it: SequenceIterator,
    pub action: Action,
    pub flags: Flags,
    pub chain: bool,
}

impl Parser {
    pub fn init(raw_input: &str) -> Result<Parser, Error> {
        let (flags, start_idx) = parse_flags(raw_input)?;
        let input = &raw_input[start_idx..];

        // Skip '=+ctrl' and '==action' while locating the action separator.
        let mut offset = 0usize;
        let eql_idx = loop {
            let rest = &input[offset..];
            let found = rest.find('=').ok_or(Error::InvalidFormat)?;
            let idx = offset + found;
            if idx < input.len().saturating_sub(1)
                && (input.as_bytes()[idx + 1] == b'+' || input.as_bytes()[idx + 1] == b'=')
            {
                offset = idx + 1;
                continue;
            }
            break idx;
        };

        let chain = &input[..eql_idx] == "chain";
        if chain && start_idx > 0 {
            return Err(Error::InvalidFormat);
        }
        Ok(Parser {
            trigger_it: SequenceIterator::new(if chain { "a" } else { &input[..eql_idx] }),
            action: Action::parse(&input[eql_idx + 1..])?,
            flags,
            chain,
        })
    }

    pub fn next(&mut self) -> Result<Option<Elem>, Error> {
        let Some(trigger) = self.trigger_it.next()? else { return Ok(None) };
        if !self.trigger_it.done() {
            if self.flags.global || self.flags.all {
                return Err(Error::InvalidFormat);
            }
            return Ok(Some(Elem::Leader(trigger)));
        }
        if self.chain {
            return Ok(Some(Elem::Chain(self.action.clone())));
        }
        Ok(Some(Elem::Binding(Binding {
            trigger,
            action: self.action.clone(),
            flags: self.flags,
        })))
    }

    pub fn reset(&mut self) { self.trigger_it.i = 0; }
}

fn parse_flags(raw_input: &str) -> Result<(Flags, usize), Error> {
    let mut flags = Flags::default();
    let mut start_idx = 0usize;
    let mut input = raw_input;
    loop {
        let Some(idx) = input.find(':') else { break };
        let prefix = &input[..idx];
        match prefix {
            "all" => {
                if flags.all { return Err(Error::InvalidFormat); }
                flags.all = true;
            }
            "global" => {
                if flags.global { return Err(Error::InvalidFormat); }
                flags.global = true;
            }
            "unconsumed" => {
                if !flags.consumed { return Err(Error::InvalidFormat); }
                flags.consumed = false;
            }
            "performable" => {
                if flags.performable { return Err(Error::InvalidFormat); }
                flags.performable = true;
            }
            _ => break,
        }
        start_idx += idx + 1;
        input = &input[idx + 1..];
    }
    Ok((flags, start_idx))
}

/// Upstream `parseSingle` test helper.
#[cfg(test)]
fn parse_single(raw_input: &str) -> Result<Binding, Error> {
    let mut p = Parser::init(raw_input)?;
    match p.next()? {
        Some(Elem::Binding(b)) => Ok(b),
        Some(Elem::Leader(_)) => Err(Error::UnexpectedSequence),
        Some(Elem::Chain(_)) => Err(Error::UnexpectedChain),
        None => Err(Error::InvalidFormat),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::key::W3C_NAMES;

    // upstream test "cval" (Flags)
    #[test]
    fn flags_cval() {
        assert_eq!(0b0001, Flags::default().cval());
        assert_eq!(0b0000, Flags { consumed: false, ..Flags::default() }.cval());
        assert_eq!(0b0011, Flags { all: true, ..Flags::default() }.cval());
        assert_eq!(0b0101, Flags { global: true, ..Flags::default() }.cval());
        assert_eq!(0b1001, Flags { performable: true, ..Flags::default() }.cval());
        assert_eq!(0b1111, Flags { consumed: true, all: true, global: true, performable: true }.cval());
    }

    // upstream test "parse" (SplitFocusDirection)
    #[test]
    fn split_focus_direction_parse() {
        assert_eq!(Ok(SplitFocusDirection::Previous), SplitFocusDirection::parse_backcompat("previous"));
        assert_eq!(Ok(SplitFocusDirection::Next), SplitFocusDirection::parse_backcompat("next"));
        assert_eq!(Ok(SplitFocusDirection::Up), SplitFocusDirection::parse_backcompat("up"));
        assert_eq!(Ok(SplitFocusDirection::Left), SplitFocusDirection::parse_backcompat("left"));
        assert_eq!(Ok(SplitFocusDirection::Down), SplitFocusDirection::parse_backcompat("down"));
        assert_eq!(Ok(SplitFocusDirection::Right), SplitFocusDirection::parse_backcompat("right"));
        assert_eq!(Ok(SplitFocusDirection::Up), SplitFocusDirection::parse_backcompat("top"));
        assert_eq!(Ok(SplitFocusDirection::Down), SplitFocusDirection::parse_backcompat("bottom"));
        assert_eq!(Err(Error::InvalidFormat), SplitFocusDirection::parse_backcompat(""));
        assert_eq!(Err(Error::InvalidFormat), SplitFocusDirection::parse_backcompat("green"));
    }

    fn binding(trigger: &str, action: &str) -> Binding {
        parse_single(&format!("{trigger}={action}")).unwrap()
    }

    // upstream test "parse: triggers"
    #[test]
    fn parse_triggers() {
        assert_eq!(binding("a", "ignore"), Binding {
            trigger: Trigger { mods: Mods::default(), key: TriggerKey::Unicode('a' as u32) },
            action: Action::Ignore, flags: Flags::default(),
        });
        assert_eq!(binding("shift+a", "ignore").trigger.mods, Mods::default().with_shift(true));
        assert_eq!(binding("ctrl+a", "ignore").trigger.mods, Mods::default().with_ctrl(true));
        let multi = binding("shift+ctrl+a", "ignore");
        assert!(multi.trigger.mods.shift() && multi.trigger.mods.ctrl());
        assert_eq!(binding("a+shift", "ignore").trigger.mods, Mods::default().with_shift(true));
        assert_eq!(binding("shift+key_a", "ignore").trigger.key, TriggerKey::Physical(Key::key_a));
        assert_eq!(binding("shift+ö", "ignore").trigger.key, TriggerKey::Unicode('ö' as u32));
        assert!(!binding("unconsumed:shift+a", "ignore").flags.consumed);
        assert!(!binding("unconsumed:key_a+shift", "ignore").flags.consumed);
        assert!(binding("performable:shift+a", "ignore").flags.performable);
        assert_eq!(Err(Error::InvalidFormat), parse_single("foo=ignore"));
        assert_eq!(Err(Error::InvalidFormat), parse_single("shift+shift+a=ignore"));
        assert_eq!(Err(Error::InvalidFormat), parse_single("a+b=ignore"));
    }

    // upstream test "parse: w3c key names"
    #[test]
    fn parse_w3c_key_names() {
        assert_eq!(binding("KeyA", "ignore").trigger.key, TriggerKey::Physical(Key::key_a));
        assert_eq!(Err(Error::InvalidFormat), parse_single("Keya=ignore"));
    }

    // upstream test "parse: catch_all"
    #[test]
    fn parse_catch_all() {
        assert_eq!(binding("catch_all", "ignore").trigger.key, TriggerKey::CatchAll);
        let t = binding("ctrl+catch_all", "ignore").trigger;
        assert_eq!(t.key, TriggerKey::CatchAll);
        assert!(t.mods.ctrl());
    }

    // upstream test "parse: plus sign"
    #[test]
    fn parse_plus_sign() {
        assert_eq!(binding("+", "ignore").trigger.key, TriggerKey::Unicode('+' as u32));
        let t = binding("ctrl++", "ignore").trigger;
        assert_eq!(t.key, TriggerKey::Unicode('+' as u32));
        assert!(t.mods.ctrl());
        assert_eq!(Err(Error::InvalidFormat), parse_single("++=ignore"));
    }

    // upstream test "parse: equals sign"
    #[test]
    fn parse_equals_sign() {
        assert_eq!(binding("=", "ignore").trigger.key, TriggerKey::Unicode('=' as u32));
        let t = binding("ctrl+=", "ignore").trigger;
        assert_eq!(t.key, TriggerKey::Unicode('=' as u32));
        assert!(t.mods.ctrl());
        assert_eq!(Err(Error::InvalidFormat), parse_single("=ignore"));
    }

    // upstream test "parse: text action equals sign"
    #[test]
    fn parse_text_action_equals_sign() {
        assert_eq!(binding("=", "text:=").action, Action::Text("=".into()));
        assert_eq!(binding("=", "text:=hello").action, Action::Text("=hello".into()));
    }

    // upstream test "parse: backwards compatibility with <= 1.1.x"
    #[test]
    fn parse_backwards_compatibility() {
        assert_eq!(binding("zero", "ignore").trigger.key, TriggerKey::Unicode('0' as u32));
        assert_eq!(binding("physical:zero", "ignore").trigger.key, TriggerKey::Physical(Key::digit_0));
        assert_eq!(Err(Error::InvalidFormat), parse_single("zero+one=ignore"));
        for &(name, key) in BACKWARDS_COMPATIBLE {
            assert_eq!(binding(name, "ignore").trigger.key, key, "backcompat key {name}");
        }
    }

    // upstream test "parse: global triggers"
    #[test]
    fn parse_global_triggers() {
        let b = binding("global:shift+a", "ignore");
        assert!(b.flags.global);
        assert_eq!(b.trigger.mods, Mods::default().with_shift(true));
        let b = binding("global:key_a+shift", "ignore");
        assert!(b.flags.global);
        assert_eq!(b.trigger.key, TriggerKey::Physical(Key::key_a));
        let b = binding("unconsumed:global:a+shift", "ignore");
        assert!(b.flags.global && !b.flags.consumed);
        let mut p = Parser::init("global:a>b=ignore").unwrap();
        assert_eq!(Err(Error::InvalidFormat), p.next());
    }

    // upstream test "parse: all triggers"
    #[test]
    fn parse_all_triggers() {
        let b = binding("all:shift+a", "ignore");
        assert!(b.flags.all);
        assert_eq!(b.trigger.mods, Mods::default().with_shift(true));
        let b = binding("all:key_a+shift", "ignore");
        assert!(b.flags.all);
        assert_eq!(b.trigger.key, TriggerKey::Physical(Key::key_a));
        let b = binding("unconsumed:all:a+shift", "ignore");
        assert!(b.flags.all && !b.flags.consumed);
        let mut p = Parser::init("all:a>b=ignore").unwrap();
        assert_eq!(Err(Error::InvalidFormat), p.next());
    }

    // upstream test "Trigger: equal"
    #[test]
    fn trigger_equal() {
        let t1 = Trigger { mods: Mods::default().with_ctrl(true), key: TriggerKey::Physical(Key::arrow_up) };
        let t2 = t1;
        assert!(t1.equal(&t2));
        let t3 = Trigger { key: TriggerKey::Physical(Key::arrow_down), ..t1 };
        assert!(!t1.equal(&t3));
        let t4 = Trigger { mods: Mods::default().with_shift(true), ..t1 };
        assert!(!t1.equal(&t4));
        let u1 = Trigger { mods: Mods::default(), key: TriggerKey::Unicode('a' as u32) };
        let u2 = u1;
        assert!(u1.equal(&u2));
        let u3 = Trigger { key: TriggerKey::Unicode('b' as u32), ..u1 };
        assert!(!u1.equal(&u3));
        assert!(!u1.equal(&Trigger { key: TriggerKey::Physical(Key::key_a), ..u1 }));
        let c1 = Trigger { mods: Mods::default(), key: TriggerKey::CatchAll };
        assert!(c1.equal(&c1));
        assert!(!c1.equal(&Trigger { mods: Mods::default().with_alt(true), ..c1 }));
    }

    // upstream test "parse: modifier aliases"
    #[test]
    fn parse_modifier_aliases() {
        for alias in ["cmd", "command"] {
            assert_eq!(binding(&format!("{alias}+a"), "ignore").trigger.mods, Mods::default().with_super(true));
        }
        for alias in ["opt", "option"] {
            assert_eq!(binding(&format!("{alias}+a"), "ignore").trigger.mods, Mods::default().with_alt(true));
        }
        assert_eq!(binding("control+a", "ignore").trigger.mods, Mods::default().with_ctrl(true));
    }

    // upstream test "parse: action invalid"
    #[test]
    fn parse_action_invalid() {
        assert_eq!(Err(Error::InvalidAction), parse_single("a=nopenopenope"));
    }

    // upstream test "parse: action no parameters"
    #[test]
    fn parse_action_no_parameters() {
        assert_eq!(binding("a", "ignore").action, Action::Ignore);
        assert_eq!(Err(Error::InvalidFormat), parse_single("a=ignore:A"));
    }

    // upstream test "parse: action with string"
    #[test]
    fn parse_action_with_string() {
        assert_eq!(binding("a", "csi:A").action, Action::Csi("A".into()));
        assert_eq!(binding("a", "esc:A").action, Action::Esc("A".into()));
        assert_eq!(binding("a", "set_surface_title:surface").action, Action::SetSurfaceTitle("surface".into()));
        assert_eq!(binding("a", "set_tab_title:tab").action, Action::SetTabTitle("tab".into()));
    }

    // upstream test "parse: action with enum"
    #[test]
    fn parse_action_with_enum() {
        assert_eq!(binding("a", "new_split:right").action, Action::NewSplit(SplitDirection::Right));
    }

    // upstream test "parse: action with enum with default"
    #[test]
    fn parse_action_with_enum_with_default() {
        assert_eq!(binding("a", "new_split").action, Action::NewSplit(SplitDirection::Auto));
    }

    // upstream test "parse: action with int"
    #[test]
    fn parse_action_with_int() {
        assert_eq!(binding("a", "jump_to_prompt:-1").action, Action::JumpToPrompt(-1));
        assert_eq!(binding("a", "jump_to_prompt:10").action, Action::JumpToPrompt(10));
    }

    // upstream test "parse: action with float"
    #[test]
    fn parse_action_with_float() {
        assert_eq!(binding("a", "scroll_page_fractional:-0.5").action, Action::ScrollPageFractional(-0.5));
        assert_eq!(binding("a", "scroll_page_fractional:+0.5").action, Action::ScrollPageFractional(0.5));
    }

    // upstream test "parse: action with a tuple"
    #[test]
    fn parse_action_with_a_tuple() {
        assert_eq!(binding("a", "resize_split:up,10").action, Action::ResizeSplit(SplitResizeDirection::Up, 10));
        assert_eq!(Err(Error::InvalidFormat), parse_single("a=resize_split:up"));
        assert_eq!(Err(Error::InvalidFormat), parse_single("a=resize_split:up,10,12"));
        assert_eq!(Err(Error::InvalidFormat), parse_single("a=resize_split:up,four"));
    }

    // upstream test "parse: chain"
    #[test]
    fn parse_chain() {
        let mut p = Parser::init("chain=new_tab").unwrap();
        assert_eq!(Some(Elem::Chain(Action::NewTab)), p.next().unwrap());
        assert_eq!(None, p.next().unwrap());
        assert!(matches!(Parser::init("global:chain=ignore"), Err(Error::InvalidFormat)));
        let mut p = Parser::init("a>chain=ignore").unwrap();
        assert!(p.next().unwrap().is_some());
        assert_eq!(Err(Error::InvalidFormat), p.next());
    }

    // upstream test "sequence iterator"
    #[test]
    fn sequence_iterator() {
        let mut it = SequenceIterator::new("a");
        assert_eq!(Some(Trigger { mods: Mods::default(), key: TriggerKey::Unicode('a' as u32) }), it.next().unwrap());
        assert_eq!(None, it.next().unwrap());
        let mut it = SequenceIterator::new("a>b");
        assert_eq!(TriggerKey::Unicode('a' as u32), it.next().unwrap().unwrap().key);
        assert_eq!(TriggerKey::Unicode('b' as u32), it.next().unwrap().unwrap().key);
        assert_eq!(None, it.next().unwrap());
        assert_eq!(Err(Error::InvalidFormat), SequenceIterator::new("").next());
        assert_eq!(Err(Error::InvalidFormat), SequenceIterator::new(">a").next());
        let mut it = SequenceIterator::new("a>");
        assert_eq!(TriggerKey::Unicode('a' as u32), it.next().unwrap().unwrap().key);
        assert_eq!(Err(Error::InvalidFormat), it.next());
    }

    // upstream test "parse: sequences"
    #[test]
    fn parse_sequences() {
        let mut p = Parser::init("ctrl+a=ignore").unwrap();
        assert_eq!(Some(Elem::Binding(binding("ctrl+a", "ignore"))), p.next().unwrap());
        assert_eq!(None, p.next().unwrap());
        let mut p = Parser::init("a>b=ignore").unwrap();
        assert_eq!(Some(Elem::Leader(Trigger { mods: Mods::default(), key: TriggerKey::Unicode('a' as u32) })), p.next().unwrap());
        assert_eq!(Some(Elem::Binding(binding("b", "ignore"))), p.next().unwrap());
        assert_eq!(None, p.next().unwrap());
    }

    // upstream test "Action: clone"
    #[test]
    fn action_clone() {
        assert_eq!(Action::Ignore, Action::Ignore.clone_action());
        assert_eq!(Action::Text("foo".into()), Action::Text("foo".into()).clone_action());
    }

    // upstream test "parse: increase_font_size"
    #[test]
    fn parse_increase_font_size() {
        assert_eq!(binding("a", "increase_font_size:1.5").action, Action::IncreaseFontSize(1.5));
    }

    // upstream test "parse: decrease_font_size"
    #[test]
    fn parse_decrease_font_size() {
        assert_eq!(binding("a", "decrease_font_size:1.5").action, Action::DecreaseFontSize(1.5));
    }

    // upstream test "parse: reset_font_size"
    #[test]
    fn parse_reset_font_size() {
        assert_eq!(binding("a", "reset_font_size").action, Action::ResetFontSize);
    }

    // upstream test "parse: set_font_size"
    #[test]
    fn parse_set_font_size() {
        assert_eq!(binding("a", "set_font_size:13.5").action, Action::SetFontSize(13.5));
    }

    // upstream test "parse: copy to clipboard default"
    #[test]
    fn parse_copy_to_clipboard_default() {
        assert_eq!(binding("a", "copy_to_clipboard").action, Action::CopyToClipboard(CopyToClipboard::Mixed));
    }

    // upstream test "parse: copy to clipboard explicit"
    #[test]
    fn parse_copy_to_clipboard_explicit() {
        assert_eq!(binding("a", "copy_to_clipboard:html").action, Action::CopyToClipboard(CopyToClipboard::Html));
    }

    // upstream test "parse: write screen file no format"
    #[test]
    fn parse_write_screen_file_no_format() {
        assert_eq!(binding("a", "write_screen_file:copy").action, Action::WriteScreenFile(WriteScreen {
            action: WriteScreenAction::Copy, emit: WriteScreenFormat::Plain,
        }));
    }

    // upstream test "parse: write screen file format"
    #[test]
    fn parse_write_screen_file_format() {
        assert_eq!(binding("a", "write_screen_file:copy,html").action, Action::WriteScreenFile(WriteScreen {
            action: WriteScreenAction::Copy, emit: WriteScreenFormat::Html,
        }));
    }

    // upstream test "parse: write screen file format as string"
    #[test]
    fn parse_write_screen_file_format_as_string() {
        assert_eq!("write_screen_file:copy,html", binding("a", "write_screen_file:copy,html").action.format());
    }

    // upstream test "parse: write screen file invalid"
    #[test]
    fn parse_write_screen_file_invalid() {
        for input in ["a=write_screen_file:", "a=write_screen_file:,", "a=write_screen_file:copy,", "a=write_screen_file:copy,html,extra"] {
            assert_eq!(Err(Error::InvalidFormat), parse_single(input), "input {input}");
        }
    }

    // upstream test "action: format"
    #[test]
    fn action_format() {
        let a = Action::Text("👻Ghostty'\"".into());
        let encoded = a.format();
        assert_eq!(a, Action::parse(&encoded).unwrap());
    }

    // upstream test "action: format set title"
    #[test]
    fn action_format_set_title() {
        assert_eq!("set_tab_title:foo bar", Action::SetTabTitle("foo bar".into()).format());
    }

    // Touch the W3C table so the compile-smoke refAllDecls counterpart covers
    // the same public item (no extra upstream block claimed).
    #[test]
    fn w3c_table_touch() {
        assert!(W3C_NAMES.len() > 100);
    }
}
