// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/extra/vim.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Vim support files ported from upstream/src/extra/vim.zig.
//! `ftdetect`, `ftplugin`, and `compiler` are copied verbatim (upstream
//! copyright/license notices preserved where present). `syntax` is generated
//! upstream from `Config` field names in `phantom-core`; W1 may not edit that
//! crate, so its generator is an explicit `todo!()` (cross-crate card).

/// Generated syntax file (upstream `comptimeGenSyntax`). Needs the Config
/// field list from phantom-core, which is outside this card's crate boundary.
pub fn generate_syntax() -> String {
    todo!("needs phantom_core::config::Config field list; cross-crate orchestrator card")
}

/// Placeholder kept for API compatibility with the W0 seam.
pub const syntax: &str = "";

/// " Vim filetype detect file (verbatim from upstream)
pub const ftdetect: &str = r#"" Vim filetype detect file
" Language: Ghostty config file
" Maintainer: Ghostty <https://github.com/ghostty-org/ghostty>
"
" THIS FILE IS AUTO-GENERATED

au BufRead,BufNewFile */ghostty/config,*/*.ghostty/config,*/ghostty/themes/*,*.ghostty setf ghostty
"#;

/// " Vim filetype plugin file (verbatim from upstream)
pub const ftplugin: &str = r#"" Vim filetype plugin file
" Language: Ghostty config file
" Maintainer: Ghostty <https://github.com/ghostty-org/ghostty>
"
" THIS FILE IS AUTO-GENERATED

if exists('b:did_ftplugin')
  finish
endif
let b:did_ftplugin = 1

setlocal commentstring=#\ %s
setlocal iskeyword+=-

" Use syntax keywords for completion
setlocal omnifunc=syntaxcomplete#Complete

" Ask ghostty to explain config keywords
setlocal keywordprg=ghostty\ +explain-config

let b:undo_ftplugin = 'setl cms< isk< ofu< kp<'

if !exists('current_compiler')
  compiler ghostty
  let b:undo_ftplugin .= " makeprg< errorformat<"
endif
"#;

/// " Vim compiler file (verbatim from upstream)
pub const compiler: &str = r#"" Vim compiler file
" Language: Ghostty config file
" Maintainer: Ghostty <https://github.com/ghostty-org/ghostty>
"
" THIS FILE IS AUTO-GENERATED

if exists("current_compiler")
  finish
endif
let current_compiler = "ghostty"

CompilerSet makeprg=ghostty\ +validate-config\ --config-file=%:S
CompilerSet errorformat=%f:%l:%m,%m
"#;

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: <anonymous test block> (vim.zig:119-121), `_ = syntax;`.
    #[test]
    fn vim_test_named_public_items() {
        let _ = syntax;
        let _ = ftdetect;
        let _ = ftplugin;
        let _ = compiler;
    }
}
