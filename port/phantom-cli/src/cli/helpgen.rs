// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/helpgen.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! Help-string generator, ported from upstream `src/helpgen.zig` (0 upstream
//! test blocks).
//!
//! Upstream walks a Zig AST looking for identifiers and `fn run` declarations
//! preceded by doc comments. The Rust port works on the source text of the
//! pinned upstream files with an equivalent line/token scan; the output shape
//! (`Config`, `Action`, `KeybindAction` structs of `[:0]const u8` string
//! constants) is preserved.

use std::fmt::Write;

/// Generate the whole help string module. Mirrors `main`.
pub fn generate(
    config_src: &str,
    action_sources: &[(&str, &str)],
    keybind_src: &str,
) -> String {
    let mut out = String::new();
    out.push_str("// THIS FILE IS AUTO GENERATED\n\n");
    gen_config(&mut out, config_src);
    gen_actions(&mut out, action_sources);
    gen_keybind_actions(&mut out, keybind_src);
    out
}

/// Mirrors `genConfig`.
pub fn gen_config(out: &mut String, config_src: &str) {
    out.push_str("/// Configuration help\npub const Config = struct {\n\n");
    // Upstream iterates @typeInfo(Config).field_names; we discover fields as
    // identifiers preceded by doc comments, skipping underscore-prefixed ones.
    for name in doc_declared_names(config_src, true) {
        gen_config_field(out, config_src, &name);
    }
    out.push_str("};\n");
}

/// Mirrors `genConfigField`.
pub fn gen_config_field(out: &mut String, src: &str, field: &str) {
    if let Some(comment) = extract_doc_comments(src, field) {
        let _ = write!(out, "pub const {field}: [:0]const u8 = \n{comment}\n");
    }
}

/// Mirrors `genActions`: find `run` preceded by a doc comment in each action
/// file and emit its documentation.
pub fn gen_actions(out: &mut String, action_sources: &[(&str, &str)]) {
    out.push_str("\n/// Actions help\npub const Action = struct {\n\n");
    for (name, src) in action_sources {
        let comment = extract_run_doc_comments(src);
        let _ = write!(out, "pub const @\"{name}\" = \n{comment}\n\n");
    }
    out.push_str("};\n");
}

/// Mirrors `genKeybindActions`.
pub fn gen_keybind_actions(out: &mut String, keybind_src: &str) {
    out.push_str("\n/// keybind actions help\npub const KeybindAction = struct {\n\n");
    for name in doc_declared_names(keybind_src, true) {
        gen_config_field(out, keybind_src, &name);
    }
    out.push_str("};\n");
}

/// Find names declared immediately after a `///` doc comment block. Mirrors
/// the `tokens[i-1] == .doc_comment` check in upstream `genConfigField`.
fn doc_declared_names(src: &str, skip_underscore: bool) -> Vec<String> {
    let mut names = Vec::new();
    let lines: Vec<&str> = src.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if i == 0 || !lines[i - 1].trim_start().starts_with("///") {
            continue;
        }
        let Some(ident) = declared_identifier(line) else {
            continue;
        };
        if skip_underscore && ident.starts_with('_') {
            continue;
        }
        names.push(ident);
    }
    names
}

/// Extract the identifier declaration from a source line, stripping Zig's
/// `@"quoted identifier"` form.
fn declared_identifier(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix("pub const ") {
        let name = rest.split([':', ' ', '=']).next().unwrap_or("");
        return unquote(name);
    }
    if let Some(rest) = trimmed.strip_prefix("pub fn ") {
        let name = rest.split(['(', ' ']).next().unwrap_or("");
        return unquote(name);
    }
    // Field declarations such as `foo: T = ...`.
    if let Some((name, _)) = trimmed.split_once(':') {
        if name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '@' || c == '"') {
            return unquote(name);
        }
    }
    None
}

fn unquote(name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    if let Some(rest) = name.strip_prefix("@\"") {
        return rest.strip_suffix('"').map(str::to_owned);
    }
    Some(name.to_owned())
}

/// Extract the doc comment block immediately preceding `fn run`.
fn extract_run_doc_comments(src: &str) -> String {
    let lines: Vec<&str> = src.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if !trimmed.starts_with("pub fn run(") && !trimmed.starts_with("fn run(") {
            continue;
        }
        if i >= 2 && !lines[i - 1].trim_start().starts_with("///") {
            // Upstream requires the doc comment two tokens before `fn run`.
            // Accept a block ending on the line before the function too.
            if !lines[i.saturating_sub(1)].trim_start().starts_with("///") {
                return String::new();
            }
        }
        return collect_doc_block(&lines, i);
    }
    String::new()
}

fn extract_doc_comments(src: &str, field: &str) -> Option<String> {
    let lines: Vec<&str> = src.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if declared_identifier(line).as_deref() != Some(field) {
            continue;
        }
        if i > 0 && lines[i - 1].trim_start().starts_with("///") {
            return Some(collect_doc_block(&lines, i));
        }
    }
    None
}

/// Convert a `///` doc block into the multiline string shape upstream emits
/// (`    \\<text>` lines), trimming the common leading whitespace.
fn collect_doc_block(lines: &[&str], decl_index: usize) -> String {
    let mut start = decl_index;
    while start > 0 && lines[start - 1].trim_start().starts_with("///") {
        start -= 1;
    }
    let raw: Vec<&str> = lines[start..decl_index]
        .iter()
        .map(|line| {
            let t = line.trim_start();
            t.strip_prefix("///").unwrap_or(t)
        })
        .collect();
    let prefix = raw
        .iter()
        .map(|line| line.bytes().take_while(|&b| b == b' ').count())
        .min()
        .unwrap_or(0);
    let mut out = String::new();
    for line in raw {
        let _ = writeln!(out, "    \\\\{}", &line[prefix.min(line.len())..]);
    }
    out.push_str(";\n");
    out
}

/// Mirrors `findCommonPrefix`.
pub fn find_common_prefix(lines: &[&str]) -> usize {
    lines
        .iter()
        .map(|line| line.bytes().take_while(|&b| b == b' ').count())
        .min()
        .unwrap_or(usize::MAX)
}
