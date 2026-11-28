// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/c_get.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! C-compatible config value getter (mirrors `src/config/c_get.zig`).
//!
//! Rust uses a typed enum instead of the untyped `*anyopaque` output pointer
//! while preserving the upstream conversion rules and false-on-null behavior.

use super::values::ColorC;
use super::Config;

#[derive(Debug, Clone, PartialEq)]
pub enum CGValue {
    Bool(bool),
    Float(f64),
    Str(&'static str),
    Color(ColorC),
    I16(i16),
    U32(u32),
    Null,
}

/// Get a value from the config by key. Returns `None` if the key is not
/// supported by the C API yet, or if an optional value is null.
pub fn get<'a>(config: &'a Config, key: &str) -> Option<CGValue> {
    match key {
        "font-size" => Some(CGValue::Float(config.font_size as f64)),
        "background-opacity" => Some(CGValue::Float(config.background_opacity)),
        "window-theme" => Some(CGValue::Str(match config.window_theme {
            super::values_more::WindowTheme::Auto => "auto",
            super::values_more::WindowTheme::System => "system",
            super::values_more::WindowTheme::Light => "light",
            super::values_more::WindowTheme::Dark => "dark",
        })),
        "background" => Some(CGValue::Color(config.background.cval())),
        "foreground" => Some(CGValue::Color(config.foreground.cval())),
        "maximize" => Some(CGValue::Bool(config.maximize)),
        "title" => match &config.title {
            Some(v) => Some(CGValue::Str(Box::leak(v.clone().into_boxed_str()))),
            None => Some(CGValue::Null),
        },
        "unfocused-split-fill" => config.unfocused_split_fill.map(|v| CGValue::Color(v.cval())),
        "background-blur" => Some(CGValue::I16(config.background_blur.cval())),
        "split-preserve-zoom" => {
            // Packed struct bit representation: navigation is bit 0.
            Some(CGValue::U32(u32::from(config.split_preserve_zoom_navigation)))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::values::Color;
    use super::super::values_more::{BackgroundBlur, WindowTheme};

    // upstream test: "c_get: u8"
    #[test]
    fn c_get_u8() {
        let mut c = Config::new();
        c.font_size = 24.0;
        assert_eq!(get(&c, "font-size"), Some(CGValue::Float(24.0)));
    }

    // upstream test: "c_get: enum"
    #[test]
    fn c_get_enum() {
        let mut c = Config::new();
        c.window_theme = WindowTheme::Dark;
        assert_eq!(get(&c, "window-theme"), Some(CGValue::Str("dark")));
    }

    // upstream test: "c_get: color"
    #[test]
    fn c_get_color() {
        let mut c = Config::new();
        c.background = Color { r: 255, g: 0, b: 0 };
        assert_eq!(get(&c, "background"), Some(CGValue::Color(ColorC { r: 255, g: 0, b: 0 })));
    }

    // upstream test: "c_get: optional"
    #[test]
    fn c_get_optional() {
        let mut c = Config::new();
        c.unfocused_split_fill = None;
        assert_eq!(get(&c, "unfocused-split-fill"), None);
        c.unfocused_split_fill = Some(Color { r: 255, g: 0, b: 0 });
        assert_eq!(
            get(&c, "unfocused-split-fill"),
            Some(CGValue::Color(ColorC { r: 255, g: 0, b: 0 }))
        );
    }

    // upstream test: "c_get: background-blur"
    #[test]
    fn c_get_background_blur() {
        let mut c = Config::new();
        c.background_blur = BackgroundBlur::False;
        assert_eq!(get(&c, "background-blur"), Some(CGValue::I16(0)));
        c.background_blur = BackgroundBlur::True;
        assert_eq!(get(&c, "background-blur"), Some(CGValue::I16(20)));
        c.background_blur = BackgroundBlur::Radius(42);
        assert_eq!(get(&c, "background-blur"), Some(CGValue::I16(42)));
        c.background_blur = BackgroundBlur::MacosGlassRegular;
        assert_eq!(get(&c, "background-blur"), Some(CGValue::I16(-1)));
        c.background_blur = BackgroundBlur::MacosGlassClear;
        assert_eq!(get(&c, "background-blur"), Some(CGValue::I16(-2)));
    }

    // upstream test: "c_get: split-preserve-zoom"
    #[test]
    fn c_get_split_preserve_zoom() {
        let mut c = Config::new();
        assert_eq!(get(&c, "split-preserve-zoom"), Some(CGValue::U32(0)));
        c.split_preserve_zoom_navigation = true;
        assert_eq!(get(&c, "split-preserve-zoom"), Some(CGValue::U32(1)));
    }
}
