// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio/shell_integration.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/shell-integration/README.md @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Upstream `Shell`, `ShellIntegration`, `setup`, `setupFeatures` (A5 seam), plus
//! the A15 shell-integration data loader.
//!
//! The seven upstream files under `src/shell-integration/` are copied verbatim
//! into this directory (see `MANIFEST.md`); their original license/copyright
//! headers are intentionally untouched. `include_str!` and `include_bytes!`
//! embed those copies at compile time so no runtime data path is required by
//! embedders.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    Bash,
    Elvish,
    Fish,
    Nushell,
    Zsh,
}

#[derive(Debug, Clone, Copy)]
pub struct ShellIntegration {
    pub shell: Shell,
    pub features: u32,
}

pub fn setup(shell: Shell) -> ShellIntegration {
    todo!()
}

pub fn setupFeatures(shell: Shell, features: u32) -> ShellIntegration {
    todo!()
}

/// The six executable upstream scripts (README.md is documentation).
pub const SCRIPT_PATHS: [&str; 6] = [
    "src/shell-integration/bash/bash-preexec.sh",
    "src/shell-integration/bash/ghostty.bash",
    "src/shell-integration/elvish/lib/ghostty-integration.elv",
    "src/shell-integration/fish/vendor_conf.d/ghostty-shell-integration.fish",
    "src/shell-integration/nushell/vendor/autoload/ghostty.nu",
    "src/shell-integration/zsh/ghostty-integration",
];

/// One verbatim upstream asset, embedded both as UTF-8 text and as raw bytes.
#[derive(Debug, Clone, Copy)]
pub struct EmbeddedScript {
    /// Basename used for lookup, e.g. `ghostty.bash`.
    pub name: &'static str,
    /// Pinned upstream path relative to the repository root.
    pub upstream_path: &'static str,
    /// Verbatim contents as text.
    pub text: &'static str,
    /// Verbatim contents as bytes.
    pub bytes: &'static [u8],
}

macro_rules! embedded_script {
    ($name:expr, $upstream_path:expr, $local_path:expr) => {
        EmbeddedScript {
            name: $name,
            upstream_path: $upstream_path,
            text: include_str!($local_path),
            bytes: include_bytes!($local_path),
        }
    };
}

/// All seven files copied from upstream `src/shell-integration/` at the pinned
/// sha, in the same order as `MANIFEST.md`.
pub const EMBEDDED_SCRIPTS: [EmbeddedScript; 7] = [
    embedded_script!(
        "README.md",
        "src/shell-integration/README.md",
        "README.md"
    ),
    embedded_script!(
        "bash-preexec.sh",
        "src/shell-integration/bash/bash-preexec.sh",
        "bash/bash-preexec.sh"
    ),
    embedded_script!(
        "ghostty.bash",
        "src/shell-integration/bash/ghostty.bash",
        "bash/ghostty.bash"
    ),
    embedded_script!(
        "ghostty-integration.elv",
        "src/shell-integration/elvish/lib/ghostty-integration.elv",
        "elvish/lib/ghostty-integration.elv"
    ),
    embedded_script!(
        "ghostty-shell-integration.fish",
        "src/shell-integration/fish/vendor_conf.d/ghostty-shell-integration.fish",
        "fish/vendor_conf.d/ghostty-shell-integration.fish"
    ),
    embedded_script!(
        "ghostty.nu",
        "src/shell-integration/nushell/vendor/autoload/ghostty.nu",
        "nushell/vendor/autoload/ghostty.nu"
    ),
    embedded_script!(
        "ghostty-integration",
        "src/shell-integration/zsh/ghostty-integration",
        "zsh/ghostty-integration"
    ),
];

/// Look up an embedded shell-integration file by its upstream basename.
pub fn script(name: &str) -> Option<&'static EmbeddedScript> {
    EMBEDDED_SCRIPTS.iter().find(|asset| asset.name == name)
}

/// UTF-8 view of an embedded script, by basename.
pub fn script_text(name: &str) -> Option<&'static str> {
    script(name).map(|asset| asset.text)
}

/// Raw bytes of an embedded script, by basename.
pub fn script_bytes(name: &str) -> Option<&'static [u8]> {
    script(name).map(|asset| asset.bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compile-time read of the pinned, read-only upstream source tree. The
    /// path is relative to this file: <root>/port/phantom-termio/src/data/shell_integration/.
    macro_rules! upstream_bytes {
        ($path:expr) => {
            include_bytes!(concat!("../../../../../upstream/src/shell-integration/", $path))
        };
    }

    #[test]
    fn embedded_scripts_match_upstream_verbatim() {
        let upstream: [&[u8]; 7] = [
            upstream_bytes!("README.md"),
            upstream_bytes!("bash/bash-preexec.sh"),
            upstream_bytes!("bash/ghostty.bash"),
            upstream_bytes!("elvish/lib/ghostty-integration.elv"),
            upstream_bytes!("fish/vendor_conf.d/ghostty-shell-integration.fish"),
            upstream_bytes!("nushell/vendor/autoload/ghostty.nu"),
            upstream_bytes!("zsh/ghostty-integration"),
        ];

        assert_eq!(EMBEDDED_SCRIPTS.len(), upstream.len());
        let data_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join("data")
            .join("shell_integration");

        for (asset, pinned) in EMBEDDED_SCRIPTS.iter().zip(upstream.iter()) {
            assert!(!asset.bytes.is_empty(), "{}: embedded bytes are empty", asset.name);
            assert!(!asset.text.is_empty(), "{}: embedded text is empty", asset.name);
            assert_eq!(
                asset.text.as_bytes(),
                asset.bytes,
                "{}: include_str!/include_bytes! views differ",
                asset.name
            );
            assert_eq!(
                asset.bytes, *pinned,
                "{}: embedded copy differs from pinned upstream {}",
                asset.name, asset.upstream_path
            );

            let local_rel = asset
                .upstream_path
                .strip_prefix("src/shell-integration/")
                .unwrap();
            let disk = std::fs::read(data_dir.join(local_rel))
                .unwrap_or_else(|err| panic!("{}: cannot read on-disk copy: {err}", asset.name));
            assert_eq!(
                asset.bytes,
                disk.as_slice(),
                "{}: embedded copy differs from on-disk source copy",
                asset.name
            );
        }
    }

    #[test]
    fn scripts_are_exposed_by_name() {
        for name in [
            "README.md",
            "bash-preexec.sh",
            "ghostty.bash",
            "ghostty-integration.elv",
            "ghostty-shell-integration.fish",
            "ghostty.nu",
            "ghostty-integration",
        ] {
            let asset = script(name).unwrap_or_else(|| panic!("script {name} not found"));
            assert_eq!(asset.name, name);
            assert_eq!(script_text(name), Some(asset.text));
            assert_eq!(script_bytes(name), Some(asset.bytes));
        }
        assert!(script("does-not-exist").is_none());
    }
}
