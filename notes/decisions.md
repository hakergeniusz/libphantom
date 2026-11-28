<!-- SPDX-License-Identifier: MIT -->
<!-- libphantom decision record; copyright (c) 2026 libphantom contributors (MIT).
     Upstream reference: ghostty @ c4b980bff796ec248a395241593779c5bfa08a29 (MIT). -->

# W0 decisions D1..D11 (T-0004)

Date: 2026-11-28. Full evidence, upstream citations, alternatives and Rust
proofs live in `notes/decisions/D1.md` .. `D10.md`. D11 is the translation
guide at `notes/zig-to-rust-idioms.md`. All decisions are reversible by an
explicit user decision, but changing a pinned dependency version is a new card.

| ID | Topic | Decision (short) | Pinned versions |
|---|---|---|---|
| D1 | Event loop / IO | tokio current-thread runtimes behind a dyn-compatible `IoSeam`; keep upstream's blocking two-stage PTY read pipeline. mio/rustix remain a fallback syscall layer. | tokio 1.54.1, mio 1.2.5, rustix 1.1.6 |
| D2 | Allocators / arenas | Mirror `UntouchedPool` + PageList semantics with explicit pools, serial+epoch pins and plain ownership; arenas only for narrow short-lived cases, benchmark in W3. | bumpalo 3.20.4, typed-arena 2.0.2 |
| D3 | Shaping | Raw HarfBuzz bindings against upstream's pinned HarfBuzz, with local `hb-ft` externs; rustybuzz deferred behind a trait. | harfbuzz-sys 0.8.0, HarfBuzz 11.0.0, rustybuzz 0.20.1 (deferred) |
| D4 | Font discovery / faces | fontconfig + freetype raw bindings mirroring upstream's `fontconfig_freetype` calls; CoreText deferred with macOS. | yeslogic-fontconfig-sys 6.0.1, freetype-sys 0.20.1 |
| D5 | Unicode tables | Reuse uucode 0.2.0-derived generated tables and Ghostty's grapheme kernel verbatim; `unicode-width`/`unicode-segmentation` are dev-checks only because a proof found hard width mismatches (U+1F1E6, U+2E3B). | uucode 0.2.0 tables, unicode-width 0.2.3 (check only), unicode-segmentation 1.13.3 (check only) |
| D6 | Terminal search | Own byte-substring engine with ASCII-only case folding; no regex crate in the vt core. Oniguruma stays scoped to URL/link regex elsewhere. Syntax is literal bytes per `include/ghostty/vt/search.h:185-193`. | none |
| D7 | Images | `image` crate for PNG decode + `png`/`flate2`; upstream core never used zigimg (it uses Wuffs), so parity is gated by kitty/renderer test blocks and embedded fixtures. | image 0.25.10, png 0.18.1, flate2 1.1.11 |
| D8 | SIMD | Stable Rust scalar first + `core::arch` only after a 10k-case differential fuzz; `std::simd` rejected (E0554 on rustc 1.100.0), zero SIMD deps in v1. | none in v1 |
| D9 | GL renderer | `glow` + `glutin` headless EGL, upstream GLSL copied verbatim with include expansion done in `build.rs`; wgpu future, Metal deferred. | glow 0.18.0, glutin 0.32.3 |
| D10 | Inspector | Deferred behind a default-off `inspector` cargo feature; imgui-rs wraps the same C++ lib; renderer pin unresolved due a glow version conflict. | imgui-rs 0.12.0 + docking (renderer TBD) |
| D11 | Zig-to-Rust idioms | Translation guide written: tagged unions -> payload enums, errdefer -> disarmed drop guards, comptime tables -> const/build.rs, @atomic -> std::sync::atomic, xev callbacks -> tokio tasks/channels. | see `notes/zig-to-rust-idioms.md` |

## Cross-cutting notes for W1

- Host libraries differ from upstream pins (FreeType 2.15.0 vs 2.13.2,
  fontconfig 2.18.4 vs 2.18.3). Font parity work must record this caveat.
- Do not substitute `unicode-width`/`unicode-segmentation` semantics for
  upstream tables: measured mismatches are documented in D5.
- No nightly features anywhere in v1; every crate must build on stable
  rustc 1.100.0.
