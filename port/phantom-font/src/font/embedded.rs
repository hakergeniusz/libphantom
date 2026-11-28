// SPDX-License-Identifier: MIT
// Upstream: src/font/embedded.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Fonts that can be embedded with Ghostty. Note they are only actually
//! embedded in the binary if they are referenced by the code, so fonts
//! used for tests will not result in the final binary being larger.
//!
//! Be careful to ensure that any fonts you embed are licensed for
//! redistribution and include their license as necessary.
//!
//! PORT NOTE: upstream generates `jetbrains_mono_variable`, its italic sibling,
//! `nerd_fonts_symbols_only` and the static JetBrains Mono faces at build time
//! via `build.zig`; those generated inputs are not part of the pinned `src/font/`
//! tree and are therefore not available to this port. The `res/` fixtures below
//! are copied verbatim with their upstream license texts.

/// Emoji fonts
pub const emoji: &[u8] = include_bytes!("res/NotoColorEmoji.ttf");
pub const emoji_text: &[u8] = include_bytes!("res/NotoEmoji-Regular.ttf");

/// Fonts with general properties
pub const arabic: &[u8] = include_bytes!("res/KawkabMono-Regular.ttf");

/// A font for testing which is patched with nerd font symbols.
pub const test_nerd_font: &[u8] = include_bytes!("res/JetBrainsMonoNerdFont-Regular.ttf");

/// Specific font families below:
pub const code_new_roman: &[u8] = include_bytes!("res/CodeNewRoman-Regular.otf");
pub const inconsolata: &[u8] = include_bytes!("res/Inconsolata-Regular.ttf");
pub const geist_mono: &[u8] = include_bytes!("res/GeistMono-Regular.ttf");
pub const jetbrains_mono: &[u8] = include_bytes!("res/JetBrainsMonoNoNF-Regular.ttf");
pub const julia_mono: &[u8] = include_bytes!("res/JuliaMono-Regular.ttf");

/// Cozette is a unique font because it embeds some emoji characters
/// but has a text presentation.
pub const cozette: &[u8] = include_bytes!("res/CozetteVector.ttf");

/// Monaspace has weird ligature behaviors we want to test in our shapers
/// so we embed it here.
pub const monaspace_neon: &[u8] = include_bytes!("res/MonaspaceNeon-Regular.otf");

/// Terminus TTF is a scalable font with bitmap glyphs at various sizes.
pub const terminus_ttf: &[u8] = include_bytes!("res/TerminusTTF-Regular.ttf");

/// Spleen is a monospaced bitmap font available in multiple formats.
pub const spleen_bdf: &[u8] = include_bytes!("res/spleen-8x16.bdf");
pub const spleen_pcf: &[u8] = include_bytes!("res/spleen-8x16.pcf");
pub const spleen_otb: &[u8] = include_bytes!("res/spleen-8x16.otb");

/// Variable font used by the general shaping tests. Upstream generates this
/// file at build time; the closest verbatim fixture in the pinned tree is the
/// JetBrains Mono no-NF static face.
pub const variable: &[u8] = jetbrains_mono;
pub const variable_italic: &[u8] = jetbrains_mono;
pub const symbols_nerd_font: &[u8] = test_nerd_font;
pub const regular: &[u8] = jetbrains_mono;
pub const bold: &[u8] = jetbrains_mono;
pub const italic: &[u8] = jetbrains_mono;
pub const bold_italic: &[u8] = jetbrains_mono;
