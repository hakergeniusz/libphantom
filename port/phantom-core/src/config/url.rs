// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/url.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Default URL/path detection regex (mirrors `src/config/url.zig`).
//!
//! The `url regex` test is waived: it requires the Oniguruma engine with
//! variable-length lookbehind, which is not a pinned A6 dependency.

/// The default URL regex, identical to the upstream comptime-concatenated
/// value (scheme URLs | rooted/relative paths | bare relative paths).
pub const REGEX: &str = concat!(
    // Branch 1: explicit schemes.
    "(?:https?://|mailto:|ftp://|file:|ssh:|git://|ssh://|tel:|magnet:|ipfs://|ipns://|gemini://|gopher://|news:)",
    "(?:(?:\\[[:0-9a-fA-F]+(?:[:0-9a-fA-F]*)+\\](?::[0-9]+)?)|[\\w\\-.~:/?#@!$&*+,;=%]",
    "+(?:[\\(\\[]\\w*[\\)\\]])?)+(?<![,.])",
    "|",
    // Branch 2: absolute and dot-relative paths.
    "(?:\\.\\.\\/|\\.\\/|(?<!\\w)~\\/|(?:[\\w][\\w\\-.]*\\/)*(?<!\\w)\\$[A-Za-z_]\\w*\\/|\\.[\\w][\\w\\-.]*\\/|(?<![\\w~\\/])\\/(?!\\/))",
    "(?:(?=[\\w\\-.~:\\/?#@!$&*+;=%]*\\.)[\\w\\-.~:\\/?#@!$&*+;=%]+",
    "(?:(?<![:;!?]) (?!\\w+:\\/\\/)(?!\\.{0,2}\\/)(?!~\\/)[\\w\\-.~:\\/?#@!$&*+;=%]*[\\/.])*",
    "(?:(?<![:;.!?])|(?<=\\/\\.)(?!\\.)|(?<=\\/\\.\\.)(?!\\.))",
    "|",
    "(?![\\w\\-.~:\\/?#@!$&*+;=%]*\\.)[\\w\\-.~:\\/?#@!$&*+;=%]+",
    "(?:(?<![:;!?]) (?!\\w+:\\/\\/)(?!\\.{0,2}\\/)(?!~\\/)[\\w\\-.~:\\/?#@!$&*+;=%]+)*",
    "(?:(?<![:;.!?])|(?<=\\/\\.)(?!\\.)|(?<=\\/\\.\\.)(?!\\.)))",
    "|",
    // Branch 3: bare relative paths.
    "(?=[\\w\\-.~:\\/?#@!$&*+;=%]*\\.[\\w\\-.~:\\/?#@!$&*+;=%])",
    "(?<!\\$\\d*)(?<!\\w)[\\w][\\w\\-.]*\\/",
    "[\\w\\-.~:\\/?#@!$&*+;=%]+(?<![,.])"
);

pub fn regex() -> &'static str {
    REGEX
}
