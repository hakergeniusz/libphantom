// SPDX-License-Identifier: MIT
// Upstream: src/input/command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-29
//! Faithful translation of upstream `src/input/command.zig` `Command`,
//! `defaults`, `defaultsC`, `Command.lessThan` and the `command defaults`
//! test block. `action_key` mirrors `@tagName(self.action)` and `action`
//! mirrors the formatted action string for each entry; titles and
//! descriptions are the verbatim upstream `i18n.N_` msgids.
//! This module is additive: no public seam in `input.rs` is changed.

/// Upstream `Command` (command.zig:19). `title`/`description` are the
/// untranslated upstream msgids (`i18n.N_`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    pub action_key: &'static str,
    pub action: &'static str,
    pub title: &'static str,
    pub description: &'static str,
}

/// Upstream `Command.C` (`ghostty_command_s`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandC {
    pub action_key: &'static str,
    pub action: &'static str,
    pub title: &'static str,
    pub description: &'static str,
}

impl Command {
    /// Upstream `Command.comptimeCval`.
    pub const fn cval(self) -> CommandC {
        CommandC {
            action_key: self.action_key,
            action: self.action,
            title: self.title,
            description: self.description,
        }
    }

    /// Upstream `Command.lessThan`: case-insensitive title ordering.
    pub fn lessThan(_: (), lhs: Command, rhs: Command) -> bool {
        lhs.title.to_ascii_lowercase() < rhs.title.to_ascii_lowercase()
    }
}

/// Upstream `defaults` (command.zig:97): the `actionCommands` table,
/// sorted case-insensitively by title. 95 entries at pin c4b980b.
pub static DEFAULTS: &[Command] = &[
    Command { action_key: "prompt_tab_title", action: "prompt_tab_title,", title: "Change Tab Title…", description: "Prompt for a new title for the current tab." },
    Command { action_key: "prompt_surface_title", action: "prompt_surface_title,", title: "Change Terminal Title…", description: "Prompt for a new title for the current terminal." },
    Command { action_key: "prompt_window_title", action: "prompt_window_title,", title: "Change Window Title…", description: "Prompt for a new title for the current window." },
    Command { action_key: "check_for_updates", action: "check_for_updates,", title: "Check for Updates", description: "Check for updates to the application." },
    Command { action_key: "clear_screen", action: "clear_screen,", title: "Clear Screen", description: "Clear the screen and scrollback." },
    Command { action_key: "close_all_windows", action: "close_all_windows,", title: "Close All Windows", description: "Close all windows." },
    Command { action_key: "close_tab", action: "close_tab=other},", title: "Close Other Tabs", description: "Close all tabs in this window except the current one." },
    Command { action_key: "close_tab", action: "close_tab=this},", title: "Close Tab", description: "Close the current tab." },
    Command { action_key: "close_tab", action: "close_tab=right},", title: "Close Tabs to the Right", description: "Close all tabs to the right of the current one." },
    Command { action_key: "close_surface", action: "close_surface,", title: "Close Terminal", description: "Close the current terminal." },
    Command { action_key: "close_window", action: "close_window,", title: "Close Window", description: "Close the current window." },
    Command { action_key: "write_screen_file", action: "emit=vt", title: "Copy Screen as ANSI Sequences to Temporary File and Copy Path", description: "Copy the screen contents as ANSI escape sequences to a temporary file and copy the path to the clipboard." },
    Command { action_key: "write_screen_file", action: "emit=vt", title: "Copy Screen as ANSI Sequences to Temporary File and Open", description: "Copy the screen contents as ANSI escape sequences to a temporary file and open it." },
    Command { action_key: "write_screen_file", action: "emit=vt", title: "Copy Screen as ANSI Sequences to Temporary File and Paste Path", description: "Copy the screen contents as ANSI escape sequences to a temporary file and paste the path to the file." },
    Command { action_key: "write_screen_file", action: "emit=html", title: "Copy Screen as HTML to Temporary File and Copy Path", description: "Copy the screen contents as HTML to a temporary file and copy the path to the clipboard." },
    Command { action_key: "write_screen_file", action: "emit=html", title: "Copy Screen as HTML to Temporary File and Open", description: "Copy the screen contents as HTML to a temporary file and open it." },
    Command { action_key: "write_screen_file", action: "emit=html", title: "Copy Screen as HTML to Temporary File and Paste Path", description: "Copy the screen contents as HTML to a temporary file and paste the path to the file." },
    Command { action_key: "write_screen_file", action: "write_screen_file=copy},", title: "Copy Screen to Temporary File and Copy Path", description: "Copy the screen contents to a temporary file and copy the path to the clipboard." },
    Command { action_key: "write_screen_file", action: "write_screen_file=open},", title: "Copy Screen to Temporary File and Open", description: "Copy the screen contents to a temporary file and open it." },
    Command { action_key: "write_screen_file", action: "write_screen_file=paste},", title: "Copy Screen to Temporary File and Paste Path", description: "Copy the screen contents to a temporary file and paste the path to the file." },
    Command { action_key: "copy_to_clipboard", action: "copy_to_clipboard=vt},", title: "Copy Selection as ANSI Sequences to Clipboard", description: "Copy the selected text as ANSI escape sequences to the clipboard." },
    Command { action_key: "write_selection_file", action: "emit=vt", title: "Copy Selection as ANSI Sequences to Temporary File and Copy Path", description: "Copy the selection contents as ANSI escape sequences to a temporary file and copy the path to the clipboard." },
    Command { action_key: "write_selection_file", action: "emit=vt", title: "Copy Selection as ANSI Sequences to Temporary File and Open", description: "Copy the selection contents as ANSI escape sequences to a temporary file and open it." },
    Command { action_key: "write_selection_file", action: "emit=vt", title: "Copy Selection as ANSI Sequences to Temporary File and Paste Path", description: "Copy the selection contents as ANSI escape sequences to a temporary file and paste the path to the file." },
    Command { action_key: "copy_to_clipboard", action: "copy_to_clipboard=html},", title: "Copy Selection as HTML to Clipboard", description: "Copy the selected text as HTML to the clipboard." },
    Command { action_key: "write_selection_file", action: "emit=html", title: "Copy Selection as HTML to Temporary File and Copy Path", description: "Copy the selection contents as HTML to a temporary file and copy the path to the clipboard." },
    Command { action_key: "write_selection_file", action: "emit=html", title: "Copy Selection as HTML to Temporary File and Open", description: "Copy the selection contents as HTML to a temporary file and open it." },
    Command { action_key: "write_selection_file", action: "emit=html", title: "Copy Selection as HTML to Temporary File and Paste Path", description: "Copy the selection contents as HTML to a temporary file and paste the path to the file." },
    Command { action_key: "copy_to_clipboard", action: "copy_to_clipboard=plain},", title: "Copy Selection as Plain Text to Clipboard", description: "Copy the selected text as plain text to the clipboard." },
    Command { action_key: "write_selection_file", action: "write_selection_file=copy},", title: "Copy Selection to Temporary File and Copy Path", description: "Copy the selection contents to a temporary file and copy the path to the clipboard." },
    Command { action_key: "write_selection_file", action: "write_selection_file=open},", title: "Copy Selection to Temporary File and Open", description: "Copy the selection contents to a temporary file and open it." },
    Command { action_key: "write_selection_file", action: "write_selection_file=paste},", title: "Copy Selection to Temporary File and Paste Path", description: "Copy the selection contents to a temporary file and paste the path to the file." },
    Command { action_key: "copy_title_to_clipboard", action: "copy_title_to_clipboard,", title: "Copy Terminal Title to Clipboard", description: "Copy the terminal title to the clipboard. If the terminal title is not set this has no effect." },
    Command { action_key: "copy_to_clipboard", action: "copy_to_clipboard=mixed},", title: "Copy to Clipboard", description: "Copy the selected text to the clipboard in both plain and styled formats." },
    Command { action_key: "copy_url_to_clipboard", action: "copy_url_to_clipboard,", title: "Copy URL to Clipboard", description: "Copy the URL under the cursor to the clipboard." },
    Command { action_key: "decrease_font_size", action: "decrease_font_size=1},", title: "Decrease Font Size", description: "Decrease the font size by 1 point." },
    Command { action_key: "end_search", action: "end_search,", title: "End Search", description: "End the current search if any and hide any GUI elements." },
    Command { action_key: "equalize_splits", action: "equalize_splits,", title: "Equalize Splits", description: "Equalize the size of all splits." },
    Command { action_key: "goto_split", action: "goto_split=down},", title: "Focus Split: Down", description: "Focus the split below, if it exists." },
    Command { action_key: "goto_split", action: "goto_split=left},", title: "Focus Split: Left", description: "Focus the split to the left, if it exists." },
    Command { action_key: "goto_split", action: "goto_split=next},", title: "Focus Split: Next", description: "Focus the next split, if any." },
    Command { action_key: "goto_split", action: "goto_split=previous},", title: "Focus Split: Previous", description: "Focus the previous split, if any." },
    Command { action_key: "goto_split", action: "goto_split=right},", title: "Focus Split: Right", description: "Focus the split to the right, if it exists." },
    Command { action_key: "goto_split", action: "goto_split=up},", title: "Focus Split: Up", description: "Focus the split above, if it exists." },
    Command { action_key: "goto_window", action: "goto_window=next},", title: "Focus Window: Next", description: "Focus the next window, if any." },
    Command { action_key: "goto_window", action: "goto_window=previous},", title: "Focus Window: Previous", description: "Focus the previous window, if any." },
    Command { action_key: "text", action: "text=\"👻\"},", title: "Ghostty", description: "Put a little Ghostty in your terminal." },
    Command { action_key: "increase_font_size", action: "increase_font_size=1},", title: "Increase Font Size", description: "Increase the font size by 1 point." },
    Command { action_key: "move_tab", action: "move_tab=-1},", title: "Move Tab Left", description: "Move the current tab to the left." },
    Command { action_key: "move_tab", action: "move_tab=1},", title: "Move Tab Right", description: "Move the current tab to the right." },
    Command { action_key: "move_tab_to_new_window", action: "move_tab_to_new_window,", title: "Move Tab to New Window", description: "Move the current tab to a new window." },
    Command { action_key: "new_tab", action: "new_tab,", title: "New Tab", description: "Open a new tab." },
    Command { action_key: "new_window", action: "new_window,", title: "New Window", description: "Open a new window." },
    Command { action_key: "navigate_search", action: "navigate_search=next},", title: "Next Search Result", description: "Navigate to the next search result, if any." },
    Command { action_key: "open_config", action: "open_config=new_window},", title: "Open Config in New Terminal Window", description: "Open the config file in a new window using $EDITOR or $VISUAL." },
    Command { action_key: "open_config", action: "open_config=os_open},", title: "Open Config Using OS editor", description: "Open the config file with the OS's default editor." },
    Command { action_key: "paste_from_clipboard", action: "paste_from_clipboard,", title: "Paste from Clipboard", description: "Paste the contents of the main clipboard." },
    Command { action_key: "paste_from_selection", action: "paste_from_selection,", title: "Paste from Selection", description: "Paste the contents of the selection clipboard." },
    Command { action_key: "navigate_search", action: "navigate_search=previous},", title: "Previous Search Result", description: "Navigate to the previous search result, if any." },
    Command { action_key: "quit", action: "quit,", title: "Quit", description: "Quit the application." },
    Command { action_key: "redo", action: "redo,", title: "Redo", description: "Redo the last undone action." },
    Command { action_key: "reload_config", action: "reload_config,", title: "Reload Config", description: "Reload the config file." },
    Command { action_key: "reset_font_size", action: "reset_font_size,", title: "Reset Font Size", description: "Reset the font size to the default." },
    Command { action_key: "reset", action: "reset,", title: "Reset Terminal", description: "Reset the terminal to a clean state." },
    Command { action_key: "reset_window_size", action: "reset_window_size,", title: "Reset Window Size", description: "Reset the window size to the default." },
    Command { action_key: "scroll_page_down", action: "scroll_page_down,", title: "Scroll Page Down", description: "Scroll the screen down by a page." },
    Command { action_key: "scroll_page_up", action: "scroll_page_up,", title: "Scroll Page Up", description: "Scroll the screen up by a page." },
    Command { action_key: "scroll_to_bottom", action: "scroll_to_bottom,", title: "Scroll to Bottom", description: "Scroll to the bottom of the screen." },
    Command { action_key: "scroll_to_selection", action: "scroll_to_selection,", title: "Scroll to Selection", description: "Scroll to the selected text." },
    Command { action_key: "scroll_to_top", action: "scroll_to_top,", title: "Scroll to Top", description: "Scroll to the top of the screen." },
    Command { action_key: "search_selection", action: "search_selection,", title: "Search Selection", description: "Start a search for the current text selection." },
    Command { action_key: "select_all", action: "select_all,", title: "Select All", description: "Select all text on the screen." },
    Command { action_key: "show_on_screen_keyboard", action: "show_on_screen_keyboard,", title: "Show On-Screen Keyboard", description: "Show the on-screen keyboard if present." },
    Command { action_key: "show_gtk_inspector", action: "show_gtk_inspector,", title: "Show the GTK Inspector", description: "Show the GTK inspector." },
    Command { action_key: "new_split", action: "new_split=down},", title: "Split Down", description: "Split the terminal down." },
    Command { action_key: "new_split", action: "new_split=left},", title: "Split Left", description: "Split the terminal to the left." },
    Command { action_key: "new_split", action: "new_split=right},", title: "Split Right", description: "Split the terminal to the right." },
    Command { action_key: "new_split", action: "new_split=up},", title: "Split Up", description: "Split the terminal up." },
    Command { action_key: "start_search", action: "start_search,", title: "Start Search", description: "Start a search if one isn't already active." },
    Command { action_key: "set_window_theme", action: "set_window_theme=config},", title: "Switch to Configured Appearance", description: "Use the application appearance from the configuration." },
    Command { action_key: "set_window_theme", action: "set_window_theme=dark},", title: "Switch to Dark Appearance", description: "Use a dark application appearance for this session." },
    Command { action_key: "set_window_theme", action: "set_window_theme=light},", title: "Switch to Light Appearance", description: "Use a light application appearance for this session." },
    Command { action_key: "set_window_theme", action: "set_window_theme=system},", title: "Switch to System Appearance", description: "Use the system application appearance for this session." },
    Command { action_key: "toggle_background_opacity", action: "toggle_background_opacity,", title: "Toggle Background Opacity", description: "Toggle the background opacity of a window that started transparent." },
    Command { action_key: "toggle_window_float_on_top", action: "toggle_window_float_on_top,", title: "Toggle Float on Top", description: "Toggle the float on top state of the current window." },
    Command { action_key: "toggle_fullscreen", action: "toggle_fullscreen,", title: "Toggle Fullscreen", description: "Toggle the fullscreen state of the current window." },
    Command { action_key: "inspector", action: "inspector=toggle},", title: "Toggle Inspector", description: "Toggle the inspector." },
    Command { action_key: "toggle_maximize", action: "toggle_maximize,", title: "Toggle Maximize", description: "Toggle the maximized state of the current window." },
    Command { action_key: "toggle_mouse_reporting", action: "toggle_mouse_reporting,", title: "Toggle Mouse Reporting", description: "Toggle whether mouse events are reported to terminal applications." },
    Command { action_key: "toggle_readonly", action: "toggle_readonly,", title: "Toggle Read-Only Mode", description: "Toggle read-only mode for the current surface." },
    Command { action_key: "toggle_secure_input", action: "toggle_secure_input,", title: "Toggle Secure Input", description: "Toggle secure input mode." },
    Command { action_key: "toggle_split_zoom", action: "toggle_split_zoom,", title: "Toggle Split Zoom", description: "Toggle the zoom state of the current split." },
    Command { action_key: "toggle_tab_overview", action: "toggle_tab_overview,", title: "Toggle Tab Overview", description: "Toggle the tab overview." },
    Command { action_key: "toggle_window_decorations", action: "toggle_window_decorations,", title: "Toggle Window Decorations", description: "Toggle the window decorations." },
    Command { action_key: "undo", action: "undo,", title: "Undo", description: "Undo the last action." },
];

/// Upstream `defaultsC` (command.zig:125): C-compatible form of `defaults`.
pub static DEFAULTS_C: &[CommandC] = &[
    CommandC { action_key: "prompt_tab_title", action: "prompt_tab_title,", title: "Change Tab Title…", description: "Prompt for a new title for the current tab." },
    CommandC { action_key: "prompt_surface_title", action: "prompt_surface_title,", title: "Change Terminal Title…", description: "Prompt for a new title for the current terminal." },
    CommandC { action_key: "prompt_window_title", action: "prompt_window_title,", title: "Change Window Title…", description: "Prompt for a new title for the current window." },
    CommandC { action_key: "check_for_updates", action: "check_for_updates,", title: "Check for Updates", description: "Check for updates to the application." },
    CommandC { action_key: "clear_screen", action: "clear_screen,", title: "Clear Screen", description: "Clear the screen and scrollback." },
    CommandC { action_key: "close_all_windows", action: "close_all_windows,", title: "Close All Windows", description: "Close all windows." },
    CommandC { action_key: "close_tab", action: "close_tab=other},", title: "Close Other Tabs", description: "Close all tabs in this window except the current one." },
    CommandC { action_key: "close_tab", action: "close_tab=this},", title: "Close Tab", description: "Close the current tab." },
    CommandC { action_key: "close_tab", action: "close_tab=right},", title: "Close Tabs to the Right", description: "Close all tabs to the right of the current one." },
    CommandC { action_key: "close_surface", action: "close_surface,", title: "Close Terminal", description: "Close the current terminal." },
    CommandC { action_key: "close_window", action: "close_window,", title: "Close Window", description: "Close the current window." },
    CommandC { action_key: "write_screen_file", action: "emit=vt", title: "Copy Screen as ANSI Sequences to Temporary File and Copy Path", description: "Copy the screen contents as ANSI escape sequences to a temporary file and copy the path to the clipboard." },
    CommandC { action_key: "write_screen_file", action: "emit=vt", title: "Copy Screen as ANSI Sequences to Temporary File and Open", description: "Copy the screen contents as ANSI escape sequences to a temporary file and open it." },
    CommandC { action_key: "write_screen_file", action: "emit=vt", title: "Copy Screen as ANSI Sequences to Temporary File and Paste Path", description: "Copy the screen contents as ANSI escape sequences to a temporary file and paste the path to the file." },
    CommandC { action_key: "write_screen_file", action: "emit=html", title: "Copy Screen as HTML to Temporary File and Copy Path", description: "Copy the screen contents as HTML to a temporary file and copy the path to the clipboard." },
    CommandC { action_key: "write_screen_file", action: "emit=html", title: "Copy Screen as HTML to Temporary File and Open", description: "Copy the screen contents as HTML to a temporary file and open it." },
    CommandC { action_key: "write_screen_file", action: "emit=html", title: "Copy Screen as HTML to Temporary File and Paste Path", description: "Copy the screen contents as HTML to a temporary file and paste the path to the file." },
    CommandC { action_key: "write_screen_file", action: "write_screen_file=copy},", title: "Copy Screen to Temporary File and Copy Path", description: "Copy the screen contents to a temporary file and copy the path to the clipboard." },
    CommandC { action_key: "write_screen_file", action: "write_screen_file=open},", title: "Copy Screen to Temporary File and Open", description: "Copy the screen contents to a temporary file and open it." },
    CommandC { action_key: "write_screen_file", action: "write_screen_file=paste},", title: "Copy Screen to Temporary File and Paste Path", description: "Copy the screen contents to a temporary file and paste the path to the file." },
    CommandC { action_key: "copy_to_clipboard", action: "copy_to_clipboard=vt},", title: "Copy Selection as ANSI Sequences to Clipboard", description: "Copy the selected text as ANSI escape sequences to the clipboard." },
    CommandC { action_key: "write_selection_file", action: "emit=vt", title: "Copy Selection as ANSI Sequences to Temporary File and Copy Path", description: "Copy the selection contents as ANSI escape sequences to a temporary file and copy the path to the clipboard." },
    CommandC { action_key: "write_selection_file", action: "emit=vt", title: "Copy Selection as ANSI Sequences to Temporary File and Open", description: "Copy the selection contents as ANSI escape sequences to a temporary file and open it." },
    CommandC { action_key: "write_selection_file", action: "emit=vt", title: "Copy Selection as ANSI Sequences to Temporary File and Paste Path", description: "Copy the selection contents as ANSI escape sequences to a temporary file and paste the path to the file." },
    CommandC { action_key: "copy_to_clipboard", action: "copy_to_clipboard=html},", title: "Copy Selection as HTML to Clipboard", description: "Copy the selected text as HTML to the clipboard." },
    CommandC { action_key: "write_selection_file", action: "emit=html", title: "Copy Selection as HTML to Temporary File and Copy Path", description: "Copy the selection contents as HTML to a temporary file and copy the path to the clipboard." },
    CommandC { action_key: "write_selection_file", action: "emit=html", title: "Copy Selection as HTML to Temporary File and Open", description: "Copy the selection contents as HTML to a temporary file and open it." },
    CommandC { action_key: "write_selection_file", action: "emit=html", title: "Copy Selection as HTML to Temporary File and Paste Path", description: "Copy the selection contents as HTML to a temporary file and paste the path to the file." },
    CommandC { action_key: "copy_to_clipboard", action: "copy_to_clipboard=plain},", title: "Copy Selection as Plain Text to Clipboard", description: "Copy the selected text as plain text to the clipboard." },
    CommandC { action_key: "write_selection_file", action: "write_selection_file=copy},", title: "Copy Selection to Temporary File and Copy Path", description: "Copy the selection contents to a temporary file and copy the path to the clipboard." },
    CommandC { action_key: "write_selection_file", action: "write_selection_file=open},", title: "Copy Selection to Temporary File and Open", description: "Copy the selection contents to a temporary file and open it." },
    CommandC { action_key: "write_selection_file", action: "write_selection_file=paste},", title: "Copy Selection to Temporary File and Paste Path", description: "Copy the selection contents to a temporary file and paste the path to the file." },
    CommandC { action_key: "copy_title_to_clipboard", action: "copy_title_to_clipboard,", title: "Copy Terminal Title to Clipboard", description: "Copy the terminal title to the clipboard. If the terminal title is not set this has no effect." },
    CommandC { action_key: "copy_to_clipboard", action: "copy_to_clipboard=mixed},", title: "Copy to Clipboard", description: "Copy the selected text to the clipboard in both plain and styled formats." },
    CommandC { action_key: "copy_url_to_clipboard", action: "copy_url_to_clipboard,", title: "Copy URL to Clipboard", description: "Copy the URL under the cursor to the clipboard." },
    CommandC { action_key: "decrease_font_size", action: "decrease_font_size=1},", title: "Decrease Font Size", description: "Decrease the font size by 1 point." },
    CommandC { action_key: "end_search", action: "end_search,", title: "End Search", description: "End the current search if any and hide any GUI elements." },
    CommandC { action_key: "equalize_splits", action: "equalize_splits,", title: "Equalize Splits", description: "Equalize the size of all splits." },
    CommandC { action_key: "goto_split", action: "goto_split=down},", title: "Focus Split: Down", description: "Focus the split below, if it exists." },
    CommandC { action_key: "goto_split", action: "goto_split=left},", title: "Focus Split: Left", description: "Focus the split to the left, if it exists." },
    CommandC { action_key: "goto_split", action: "goto_split=next},", title: "Focus Split: Next", description: "Focus the next split, if any." },
    CommandC { action_key: "goto_split", action: "goto_split=previous},", title: "Focus Split: Previous", description: "Focus the previous split, if any." },
    CommandC { action_key: "goto_split", action: "goto_split=right},", title: "Focus Split: Right", description: "Focus the split to the right, if it exists." },
    CommandC { action_key: "goto_split", action: "goto_split=up},", title: "Focus Split: Up", description: "Focus the split above, if it exists." },
    CommandC { action_key: "goto_window", action: "goto_window=next},", title: "Focus Window: Next", description: "Focus the next window, if any." },
    CommandC { action_key: "goto_window", action: "goto_window=previous},", title: "Focus Window: Previous", description: "Focus the previous window, if any." },
    CommandC { action_key: "text", action: "text=\"👻\"},", title: "Ghostty", description: "Put a little Ghostty in your terminal." },
    CommandC { action_key: "increase_font_size", action: "increase_font_size=1},", title: "Increase Font Size", description: "Increase the font size by 1 point." },
    CommandC { action_key: "move_tab", action: "move_tab=-1},", title: "Move Tab Left", description: "Move the current tab to the left." },
    CommandC { action_key: "move_tab", action: "move_tab=1},", title: "Move Tab Right", description: "Move the current tab to the right." },
    CommandC { action_key: "move_tab_to_new_window", action: "move_tab_to_new_window,", title: "Move Tab to New Window", description: "Move the current tab to a new window." },
    CommandC { action_key: "new_tab", action: "new_tab,", title: "New Tab", description: "Open a new tab." },
    CommandC { action_key: "new_window", action: "new_window,", title: "New Window", description: "Open a new window." },
    CommandC { action_key: "navigate_search", action: "navigate_search=next},", title: "Next Search Result", description: "Navigate to the next search result, if any." },
    CommandC { action_key: "open_config", action: "open_config=new_window},", title: "Open Config in New Terminal Window", description: "Open the config file in a new window using $EDITOR or $VISUAL." },
    CommandC { action_key: "open_config", action: "open_config=os_open},", title: "Open Config Using OS editor", description: "Open the config file with the OS's default editor." },
    CommandC { action_key: "paste_from_clipboard", action: "paste_from_clipboard,", title: "Paste from Clipboard", description: "Paste the contents of the main clipboard." },
    CommandC { action_key: "paste_from_selection", action: "paste_from_selection,", title: "Paste from Selection", description: "Paste the contents of the selection clipboard." },
    CommandC { action_key: "navigate_search", action: "navigate_search=previous},", title: "Previous Search Result", description: "Navigate to the previous search result, if any." },
    CommandC { action_key: "quit", action: "quit,", title: "Quit", description: "Quit the application." },
    CommandC { action_key: "redo", action: "redo,", title: "Redo", description: "Redo the last undone action." },
    CommandC { action_key: "reload_config", action: "reload_config,", title: "Reload Config", description: "Reload the config file." },
    CommandC { action_key: "reset_font_size", action: "reset_font_size,", title: "Reset Font Size", description: "Reset the font size to the default." },
    CommandC { action_key: "reset", action: "reset,", title: "Reset Terminal", description: "Reset the terminal to a clean state." },
    CommandC { action_key: "reset_window_size", action: "reset_window_size,", title: "Reset Window Size", description: "Reset the window size to the default." },
    CommandC { action_key: "scroll_page_down", action: "scroll_page_down,", title: "Scroll Page Down", description: "Scroll the screen down by a page." },
    CommandC { action_key: "scroll_page_up", action: "scroll_page_up,", title: "Scroll Page Up", description: "Scroll the screen up by a page." },
    CommandC { action_key: "scroll_to_bottom", action: "scroll_to_bottom,", title: "Scroll to Bottom", description: "Scroll to the bottom of the screen." },
    CommandC { action_key: "scroll_to_selection", action: "scroll_to_selection,", title: "Scroll to Selection", description: "Scroll to the selected text." },
    CommandC { action_key: "scroll_to_top", action: "scroll_to_top,", title: "Scroll to Top", description: "Scroll to the top of the screen." },
    CommandC { action_key: "search_selection", action: "search_selection,", title: "Search Selection", description: "Start a search for the current text selection." },
    CommandC { action_key: "select_all", action: "select_all,", title: "Select All", description: "Select all text on the screen." },
    CommandC { action_key: "show_on_screen_keyboard", action: "show_on_screen_keyboard,", title: "Show On-Screen Keyboard", description: "Show the on-screen keyboard if present." },
    CommandC { action_key: "show_gtk_inspector", action: "show_gtk_inspector,", title: "Show the GTK Inspector", description: "Show the GTK inspector." },
    CommandC { action_key: "new_split", action: "new_split=down},", title: "Split Down", description: "Split the terminal down." },
    CommandC { action_key: "new_split", action: "new_split=left},", title: "Split Left", description: "Split the terminal to the left." },
    CommandC { action_key: "new_split", action: "new_split=right},", title: "Split Right", description: "Split the terminal to the right." },
    CommandC { action_key: "new_split", action: "new_split=up},", title: "Split Up", description: "Split the terminal up." },
    CommandC { action_key: "start_search", action: "start_search,", title: "Start Search", description: "Start a search if one isn't already active." },
    CommandC { action_key: "set_window_theme", action: "set_window_theme=config},", title: "Switch to Configured Appearance", description: "Use the application appearance from the configuration." },
    CommandC { action_key: "set_window_theme", action: "set_window_theme=dark},", title: "Switch to Dark Appearance", description: "Use a dark application appearance for this session." },
    CommandC { action_key: "set_window_theme", action: "set_window_theme=light},", title: "Switch to Light Appearance", description: "Use a light application appearance for this session." },
    CommandC { action_key: "set_window_theme", action: "set_window_theme=system},", title: "Switch to System Appearance", description: "Use the system application appearance for this session." },
    CommandC { action_key: "toggle_background_opacity", action: "toggle_background_opacity,", title: "Toggle Background Opacity", description: "Toggle the background opacity of a window that started transparent." },
    CommandC { action_key: "toggle_window_float_on_top", action: "toggle_window_float_on_top,", title: "Toggle Float on Top", description: "Toggle the float on top state of the current window." },
    CommandC { action_key: "toggle_fullscreen", action: "toggle_fullscreen,", title: "Toggle Fullscreen", description: "Toggle the fullscreen state of the current window." },
    CommandC { action_key: "inspector", action: "inspector=toggle},", title: "Toggle Inspector", description: "Toggle the inspector." },
    CommandC { action_key: "toggle_maximize", action: "toggle_maximize,", title: "Toggle Maximize", description: "Toggle the maximized state of the current window." },
    CommandC { action_key: "toggle_mouse_reporting", action: "toggle_mouse_reporting,", title: "Toggle Mouse Reporting", description: "Toggle whether mouse events are reported to terminal applications." },
    CommandC { action_key: "toggle_readonly", action: "toggle_readonly,", title: "Toggle Read-Only Mode", description: "Toggle read-only mode for the current surface." },
    CommandC { action_key: "toggle_secure_input", action: "toggle_secure_input,", title: "Toggle Secure Input", description: "Toggle secure input mode." },
    CommandC { action_key: "toggle_split_zoom", action: "toggle_split_zoom,", title: "Toggle Split Zoom", description: "Toggle the zoom state of the current split." },
    CommandC { action_key: "toggle_tab_overview", action: "toggle_tab_overview,", title: "Toggle Tab Overview", description: "Toggle the tab overview." },
    CommandC { action_key: "toggle_window_decorations", action: "toggle_window_decorations,", title: "Toggle Window Decorations", description: "Toggle the window decorations." },
    CommandC { action_key: "undo", action: "undo,", title: "Undo", description: "Undo the last action." },
];

/// Upstream `defaults` accessor.
pub fn defaults() -> &'static [Command] { DEFAULTS }

/// Upstream `defaultsC` accessor.
pub fn defaults_c() -> &'static [CommandC] { DEFAULTS_C }

#[cfg(test)]
mod tests {
    use super::*;

    // Upstream: test "command defaults" (src/input/command.zig:786).
    // This just ensures that defaults is analyzed and works.
    #[test]
    fn command_defaults() {
        assert!(!defaults().is_empty());
        assert_eq!(defaults().len(), defaults_c().len());
    }

    // Support check: every entry converts to its C form (upstream
    // `defaultsC` is built from `Command.comptimeCval`).
    #[test]
    fn defaults_c_matches_defaults() {
        for (a, b) in DEFAULTS.iter().zip(DEFAULTS_C.iter()) {
            let c = a.cval();
            assert_eq!(c.action_key, b.action_key);
            assert_eq!(c.title, b.title);
        }
    }
}
