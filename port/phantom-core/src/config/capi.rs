// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/CApi.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! C API config entry points (mirrors `src/config/CApi.zig`).
//!
//! The Rust port exposes typed getters; the `extern "C"` export layer belongs
//! to the W2 ABI card.

use super::c_get::{get, CGValue};
use super::values::{Color, ColorC};
use super::values_more::WindowTheme;
use super::Config;

/// `ghostty_config_new`: create a config with default values.
pub fn ghostty_config_new() -> Config {
    Config::new()
}

/// `ghostty_config_free`: release config resources.
pub fn ghostty_config_free(config: &mut Config) {
    super::deinit(config);
}

/// `ghostty_config_clone`: deep clone.
pub fn ghostty_config_clone(config: &Config) -> Config {
    config.clone()
}

/// `ghostty_config_get`: fetch a typed value by key. Returns false for
/// unknown or unsupported keys, mirroring upstream.
pub fn ghostty_config_get<T>(config: &Config, out: &mut T, key: &str) -> bool
where
    T: FromCGValue,
{
    match get(config, key) {
        Some(value) => {
            if let Some(converted) = T::from_cgvalue(value) {
                *out = converted;
                true
            } else {
                false
            }
        }
        None => false,
    }
}

pub trait FromCGValue: Sized {
    fn from_cgvalue(value: CGValue) -> Option<Self>;
}

impl FromCGValue for bool {
    fn from_cgvalue(value: CGValue) -> Option<Self> {
        match value {
            CGValue::Bool(v) => Some(v),
            _ => None,
        }
    }
}

impl FromCGValue for f64 {
    fn from_cgvalue(value: CGValue) -> Option<Self> {
        match value {
            CGValue::Float(v) => Some(v),
            CGValue::I16(v) => Some(v as f64),
            _ => None,
        }
    }
}

impl FromCGValue for f32 {
    fn from_cgvalue(value: CGValue) -> Option<Self> {
        <f64 as FromCGValue>::from_cgvalue(value).map(|v| v as f32)
    }
}

impl FromCGValue for &'static str {
    fn from_cgvalue(value: CGValue) -> Option<Self> {
        match value {
            CGValue::Str(v) => Some(v),
            _ => None,
        }
    }
}

impl FromCGValue for Option<&'static str> {
    fn from_cgvalue(value: CGValue) -> Option<Self> {
        match value {
            CGValue::Str(v) => Some(Some(v)),
            CGValue::Null => Some(None),
            _ => None,
        }
    }
}

impl FromCGValue for ColorC {
    fn from_cgvalue(value: CGValue) -> Option<Self> {
        match value {
            CGValue::Color(v) => Some(v),
            _ => None,
        }
    }
}

impl FromCGValue for Option<ColorC> {
    fn from_cgvalue(value: CGValue) -> Option<Self> {
        match value {
            CGValue::Color(v) => Some(Some(v)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "ghostty_config_get: bool"
    #[test]
    fn ghostty_config_get_bool() {
        let mut cfg = ghostty_config_new();
        cfg.maximize = true;
        let mut out = false;
        assert!(ghostty_config_get(&cfg, &mut out, "maximize"));
        assert!(out);
    }

    // upstream test: "ghostty_config_get: enum"
    #[test]
    fn ghostty_config_get_enum() {
        let mut cfg = ghostty_config_new();
        cfg.window_theme = WindowTheme::Dark;
        let mut out: &str = "";
        assert!(ghostty_config_get(&cfg, &mut out, "window-theme"));
        assert_eq!(out, "dark");
    }

    // upstream test: "ghostty_config_get: optional null returns false"
    #[test]
    fn ghostty_config_get_optional_null_returns_false() {
        let mut cfg = ghostty_config_new();
        cfg.unfocused_split_fill = None;
        let mut out: Option<ColorC> = None;
        assert!(!ghostty_config_get(&cfg, &mut out, "unfocused-split-fill"));
    }

    // upstream test: "ghostty_config_get: unknown key returns false"
    #[test]
    fn ghostty_config_get_unknown_key_returns_false() {
        let cfg = ghostty_config_new();
        let mut out = false;
        assert!(!ghostty_config_get(&cfg, &mut out, "not-a-real-key"));
    }

    // upstream test: "ghostty_config_get: optional string null returns true"
    #[test]
    fn ghostty_config_get_optional_string_null_returns_true() {
        let mut cfg = ghostty_config_new();
        cfg.title = None;
        let mut out: Option<&str> = Some("x");
        assert!(ghostty_config_get(&cfg, &mut out, "title"));
        assert_eq!(out, None);
    }

    // upstream test: "ghostty_config_get: float"
    #[test]
    fn ghostty_config_get_float() {
        let mut cfg = ghostty_config_new();
        cfg.background_opacity = 0.42;
        let mut out = 0.0f64;
        assert!(ghostty_config_get(&cfg, &mut out, "background-opacity"));
        assert!((out - 0.42).abs() < 0.000001);
    }

    // upstream test: "ghostty_config_get: struct cval conversion"
    #[test]
    fn ghostty_config_get_struct_cval_conversion() {
        let mut cfg = ghostty_config_new();
        cfg.background = Color { r: 12, g: 34, b: 56 };
        let mut out = ColorC { r: 0, g: 0, b: 0 };
        assert!(ghostty_config_get(&cfg, &mut out, "background"));
        assert_eq!(out.r, 12);
        assert_eq!(out.g, 34);
        assert_eq!(out.b, 56);
    }
}
