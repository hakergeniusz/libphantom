// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/formatter_file.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! File-like formatter (mirrors `src/config/formatter_file.zig`).

use super::{Config, Key};

/// Format the config in a file-like format with generous whitespace.
/// `docs` includes comments for each key; `changed` only includes values
/// that differ from the defaults.
pub fn format_config(config: &Config, docs: bool, changed: bool) -> String {
    let default = if changed { Some(Config::new()) } else { None };
    let mut out = String::new();
    let fields: [(&str, String, Key); 12] = [
        ("font-size", config.font_size.to_string(), Key::FontSize),
        ("background", config.background.format_buf(), Key::Background),
        ("foreground", config.foreground.format_buf(), Key::Foreground),
        ("font-thicken", config.font_thicken.to_string(), Key::FontThicken),
        ("maximize", config.maximize.to_string(), Key::Maximize),
        ("background-opacity", config.background_opacity.to_string(), Key::BackgroundOpacity),
        ("window-theme", format!("{:?}", config.window_theme).to_lowercase(), Key::WindowTheme),
        ("copy-on-select", format!("{:?}", config.copy_on_select).to_lowercase(), Key::CopyOnSelect),
        ("window-padding", format!("{},{}", config.window_padding.top_left, config.window_padding.bottom_right), Key::WindowPadding),
        ("scrollback-limit-bytes", config.scrollback_limit_bytes.value.to_string(), Key::ScrollbackLimitBytes),
        ("scrollback-limit-lines", config.scrollback_limit_lines.value.to_string(), Key::ScrollbackLimitLines),
        ("clipboard-write-limit-bytes", config.clipboard_write_limit_bytes.value.to_string(), Key::ClipboardWriteLimitBytes),
    ];
    for (name, value, key) in fields {
        if let Some(default) = &default {
            if !config.changed(default, key) {
                continue;
            }
        }
        if docs {
            out.push_str(&format!("# {}\n", name));
        }
        out.push_str(&format!("{} = {}\n", name, value));
        if docs {
            out.push('\n');
        }
    }
    out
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
    }

    // upstream test: "format default config changed"
    #[test]
    fn format_default_config_changed() {
        let mut cfg = Config::new();
        cfg.font_size = 42.0;
        let out = format_config(&cfg, false, true);
        assert!(out.contains("font-size = 42"));
    }
}
