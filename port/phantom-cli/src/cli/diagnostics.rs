// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/diagnostics.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! Diagnostic messages produced by CLI parsing.
//!
//! Mirrors upstream `src/cli/diagnostics.zig`. All messages are owned strings;
//! the upstream arena allocation is replaced by Rust ownership (D2/D11).

use std::fmt::Write as _;

/// The possible locations for a diagnostic message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Location {
    None,
    Cli(usize),
    File { path: String, line: usize },
}

impl Default for Location {
    fn default() -> Self {
        Self::None
    }
}

impl Location {
    /// Mirrors `Location.fromIter`: iterators without a `location` decl return
    /// `.none`; in Rust the iterator exposes `location()` through `ArgIter`.
    pub fn from_iter(loc: Option<Location>) -> Location {
        loc.unwrap_or(Location::None)
    }
}

/// A diagnostic message from parsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub location: Location,
    pub key: String,
    pub message: String,
}

impl Diagnostic {
    /// Mirrors `Diagnostic.format`: writes the full user-friendly message.
    pub fn format(&self) -> String {
        let mut out = String::new();
        match &self.location {
            Location::None => {}
            Location::Cli(index) => {
                let _ = write!(out, "cli:{index}:");
            }
            Location::File { path, line } => {
                let _ = write!(out, "{path}:{line}:");
            }
        }

        if !self.key.is_empty() {
            let _ = write!(out, "{}: ", self.key);
        } else if self.location != Location::None {
            out.push(' ');
        }

        out.push_str(&self.message);
        out
    }
}

/// A list of diagnostics. Precomputed messages mirror upstream's `Precompute`
/// (enabled for the library artifact upstream); keeping both in sync is done
/// by `append`, exactly as upstream does.
#[derive(Debug, Default, Clone)]
pub struct DiagnosticList {
    list: Vec<Diagnostic>,
    pub precompute: Vec<String>,
}

impl DiagnosticList {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a diagnostic and its precomputed formatted message.
    pub fn append(&mut self, diag: Diagnostic) {
        self.precompute.push(diag.format());
        self.list.push(diag);
        debug_assert_eq!(self.precompute.len(), self.list.len());
    }

    pub fn empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn items(&self) -> &[Diagnostic] {
        &self.list
    }

    pub fn items_mut(&mut self) -> &mut Vec<Diagnostic> {
        &mut self.list
    }

    /// True if any diagnostic has the given location tag (upstream compares
    /// only the union tag, so all `cli` indices count as one key).
    pub fn contains_location(&self, location: Location) -> bool {
        self.list.iter().any(|d| {
            std::mem::discriminant(&d.location) == std::mem::discriminant(&location)
        })
    }
}
