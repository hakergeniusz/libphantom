// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/conditional.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Typed conditional state (mirrors `src/config/conditional.zig`).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub fn tag(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OsTag {
    Linux,
    MacOS,
    Windows,
    Other,
}

impl OsTag {
    pub fn tag(self) -> &'static str {
        match self {
            OsTag::Linux => "linux",
            OsTag::MacOS => "macos",
            OsTag::Windows => "windows",
            OsTag::Other => "other",
        }
    }

    pub fn host() -> Self {
        #[cfg(target_os = "linux")]
        {
            OsTag::Linux
        }
        #[cfg(target_os = "macos")]
        {
            OsTag::MacOS
        }
        #[cfg(target_os = "windows")]
        {
            OsTag::Windows
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            OsTag::Other
        }
    }
}

/// Conditionals in Ghostty configuration are based on a static, typed state
/// of the world instead of a dynamic key-value set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    pub theme: Theme,
    pub os: OsTag,
}

impl Default for State {
    fn default() -> Self {
        Self {
            theme: Theme::Light,
            os: OsTag::host(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    Theme,
    Os,
}

impl Key {
    pub fn tag(self) -> &'static str {
        match self {
            Key::Theme => "theme",
            Key::Os => "os",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conditional {
    pub key: Key,
    pub op: Op,
    pub value: String,
}

impl State {
    /// Test the conditional against the state; true if it matches.
    pub fn match_cond(&self, cond: &Conditional) -> bool {
        let raw = match cond.key {
            Key::Theme => self.theme.tag(),
            Key::Os => self.os.tag(),
        };
        match cond.op {
            Op::Eq => raw == cond.value,
            Op::Ne => raw != cond.value,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "conditional enum match"
    #[test]
    fn conditional_enum_match() {
        let state = State {
            theme: Theme::Dark,
            os: OsTag::Linux,
        };
        assert!(state.match_cond(&Conditional {
            key: Key::Theme,
            op: Op::Eq,
            value: "dark".into(),
        }));
        assert!(!state.match_cond(&Conditional {
            key: Key::Theme,
            op: Op::Ne,
            value: "dark".into(),
        }));
        assert!(state.match_cond(&Conditional {
            key: Key::Theme,
            op: Op::Ne,
            value: "light".into(),
        }));
    }
}
