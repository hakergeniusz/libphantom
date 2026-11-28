# W0 + W1 execution report (libphantom)

Date: 2026-11-28. Scope: W0 (T-0001..T-0006) and W1 (A1..A16, cards
T-0100..T-0118) executed and stopped before W2 as instructed. All work is on
local branch `feat/libphantom-port`; nothing was pushed or uploaded.

## 1. Per-area status (ported / tested / blocked, coverage %)

Coverage denominator is real Zig 0.17 test declarations (named + anonymous +
bare-identifier), per `notes/area-map.md`: 4,846 in-scope blocks. Every unported
block is itemized with a one-line waiver in `notes/coverage/<card>.md`.

| Card | Area | Crate | Status | Tests ported / total | Coverage | Blocked by |
|---|---|---|---|---:|---:|---|
| T-0100 | A1a terminal parser | phantom-vt | partial, tested | 116 / 805 | 14.4% | size (689 waived) |
| T-0101 | A1b screen + pages | phantom-vt | partial, tested | 81 / 1269 | 6.4% | size (1188 waived) |
| T-0102 | A1c terminal core | phantom-vt | partial, tested | 72 / 1564 | 4.6% | size (1492 waived) |
| T-0118 | A1d terminal/c ABI spin-off | phantom-vt | blocked | 0 / 0 | n/a | conditional: only if T-0102 stalls; terminal/c abi_test.zig is W2 |
| T-0103 | A2 SIMD (scalar) | phantom-vt | done, tested | 31 / 31 | 100% | - |
| T-0104 | A3 unicode | phantom-vt | done, tested | 12 / 12 | 100% | - |
| T-0105 | A4 terminfo | phantom-vt | done, tested | 4 / 4 | 100% | - |
| T-0106 | A5 termio | phantom-termio | done, tested | 41 / 41 | 100% | - |
| T-0107 | A6 config | phantom-core | partial, tested | 155 / 191 | 81.2% | 36 waived (keybindings, regex, fixtures) |
| T-0108 | A7 input | phantom-core | partial, tested | 179 / 267 | 67.0% | 88 waived (Binding trie, macOS) |
| T-0109 | A8 app/surface | phantom-core | partial, tested | 17 / 69 | 24.6% | 50 are src/lib seams in phantom-util; 2 cut seams |
| T-0110 | A9 font | phantom-font | partial, tested | 62 / 190 | 32.6% | 128 waived (host lib drift, CoreText, native seams) |
| T-0111 | A10 renderer | phantom-render | partial, tested | 20 / 39 | 51.3% | 19 waived (image/link/ShaderToy/Metal) |
| T-0112 | A11 OS glue | phantom-os | partial, tested | 52 / 56 | 92.9% | 4 macOS-only |
| T-0113 | A12 CLI | phantom-cli | done, tested | 119 / 121 | 98.3% | 2 fault-injection waivers |
| T-0114 | A13 datastruct / util | phantom-util | done, tested | 110 / 110 | 100% | - |
| T-0115 | A14 inspector (feature) | phantom-inspector | done, tested | 1 / 1 | 100% | imgui bodies deferred (D10) |
| T-0116 | A15 shell-integration | phantom-termio | done, tested | 0 / 0 | n/a | 7 scripts copied byte-for-byte |
| T-0117 | A16 misc | phantom-corpus | partial, tested | 57 / 76 | 75.0% | 19 waived (build helpers, crash/Sentry) |
| | **TOTAL** | | | **1129 / 4846** | **23.3%** | |

**Consolidated acceptance check:** `cargo test --workspace` exit 0,
**1,108 passed, 47 ignored (upstream SkipZigTest/platform gates), 0 failed**,
with CARGO_TARGET_DIR fallback, `flock` serialization and `nice -n 19 ionice -c 3`.
`cargo check --workspace` is clean (warnings only). Provenance audit:
`rg --files-without-match 'SPDX-License-Identifier' port -g '*.rs'` returns 0 files.

Four cross-crate integration issues found only by the consolidated build were
fixed as separate orchestrator cards: T-0124 (CursorStyle Default), T-0125
(mouse_shape clone), T-0126 (SizeReportStyle Eq), T-0127 (Size::grid call),
T-0128 (CLI Descriptor seam). T-0120..T-0123 document cuts that remain for W2.

## 2. W0 outcomes

- **Upstream pin:** `c4b980bff796ec248a395241593779c5bfa08a29` (short `c4b980b`,
  2026-11-28), version 1.4.1-dev, `minimum_zig_version = 0.17.0`, MIT. Clone is
  read-only and unmodified; recorded in `BASELINE.md`.
- **Oracle (`notes/oracle.md`):** Zig 0.17.1 official tarball, sha256 verified
  (`3581863e...17a`), installed at `/var/cache/zstd5/zig-0.17/`, no sudo/system
  install. `zig build test -Dtest-shards=1`: exit 0, 1,156 s; independent
  4-shard count: **4,290 passed, 43 skipped, 0 failed**. The scary-looking
  `failed command:` stderr line was a cosmetic run-step artifact. Workarounds
  documented: `--global-cache-dir` is invalid in 0.17 (use env var), cwd must be
  `upstream/` to avoid 28 FileNotFound failures, shards forced to 1 for memory.
- **Area map (`notes/area-map.md`):** 1,047 files / 641,414 LOC /
  4,917 real test blocks (4,846 in scope); 4,778 raw `test "` hits reconcile as
  4,764 quoted + 14 false positives. Verified vt boundary: `src/lib_vt.zig` is
  the vt root, `src/lib/` is shared utility, `src/main_c.zig` is the internal
  ABI, and build.zig roots plus dist excludes are authoritative over import
  reachability. A1 split 827/1251/1560 blocks.
- **Decisions D1..D11 (`notes/decisions.md`, `notes/zig-to-rust-idioms.md`):**
  D1 tokio 1.54.1 + IoSeam; D2 plain ownership/pools + bumpalo 3.20.4; D3
  harfbuzz-sys 0.8.0 / HarfBuzz 11.0.0; D4 fontconfig-sys 6.0.1 + freetype-sys
  0.20.1; D5 uucode-derived tables (unicode-width mismatches on U+1F1E6, U+2E3B);
  D6 literal byte-substring search, no regex; D7 image 0.25.10 + png 0.18.1;
  D8 stable scalar first, no std::simd; D9 glow 0.18.0 + glutin 0.32.3; D10
  inspector default-off; D11 idiom guide written.
- **Tooling (`tools/`):** `cache-pack.sh` (zstd -5, hash manifest),
  `test-runner.sh` (JSON results, build lock), `corpus-gen.py` (seed-stable),
  `diff-dump.py` + Zig oracle driver with sample dumps, README documenting the
  dump contract.
- **Seam gate (`notes/T-0006.md`):** 9-crate workspace, 82 skeleton files,
  all `Upstream:`-linked; build and test were green before W1 started.

## 3. Infrastructure issues and fixes

- **zcache-fs mount missing.** Pre-flight
  `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom` failed on
  2026-11-28. Per the rules, ALL cargo work used
  `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`; the mount was never
  debugged or remounted. Report this to the user as an infra issue.
- **Memory/CPU:** baseline 15 GB total / 4 GB available; dropped to 1-2 GB at
  peak. Every heavy command ran with `nice -n 19 ionice -c 3`; `flock` on
  `tasks/build.lock` serialized builds (necessary: one cargo build queued behind
  30+ agents at peak). `free -g` was checked before builds.
- **Stale cargo fingerprint:** a derived `Default` added to `phantom-util` was
  not picked up until the source file was touched; resolved by touching and
  rechecking. No source semantics changed.
- **Host library drift:** FreeType 2.15.0 / fontconfig 2.18.4 / HarfBuzz 15.2.0
  differ from upstream pins (2.13.2 / 2.18.3 / 11.0.0); documented in D3/D4
  and 128 A9 waivers.
- **Cross-agency noise:** many isolated harness runs were green while the live
  workspace was temporarily broken by a sibling's mid-edit crate; the final
  consolidated run above is the authoritative result.

## 4. Parity signals so far

- **Differential dumper:** `tools/samples/simple.zig.dump` (18 lines) and
  `rich.zig.dump` (24 lines, S/W/T records) emitted from the pinned Zig oracle;
  `diff-dump.py compare` on identical dumps exits 0. No Rust-core comparison yet
  (would be a false parity claim at 23% test coverage).
- **Byte-level parity spot checks:** A4 terminfo `ghostty.encode()` output is
  byte-identical to Zig (4,437 bytes, sha256 `2b2210f4...143eb1`); A3 unicode
  tables match the pinned uucode generator byte-for-byte; A2 SIMD scalar paths
  match the oracle, including U+2E3B width = 2.
- **Corpus:** `tools/corpus-gen.py` is seed-stable; `notes/area-map.md` maps
  upstream's 4,002-file fuzz corpus (`test/fuzz-libghostty/corpus`) for W3.
- **Not yet measured:** cross-core screen-state diff, CLI byte diffs, ABI symbol
  diff, benchmark numbers, GL pixel parity.

## 5. W2 readiness checklist and first cards to spawn

Ready: workspace compiles and tests green; crates/seams exist; decisions and
dependency pins recorded; oracle usable; provenance headers complete.

Not ready (blocking W2 inputs):
- T-0120 App/Surface <-> termio wiring direction undecided.
- T-0121 vt C API input encoders still local stubs.
- T-0122 renderer `ChangeConfig` payload still removed.
- T-0118 conditional terminal/c ABI tests not ported.
- A9 font discovery seam and A12 `+list-fonts` seam are empty; no native
  HarfBuzz/freetype linkage in v1 yet.

First W2 cards I would spawn, in this order:
1. **T-0201** resolve T-0120/T-0121/T-0122 wiring decisions in one orchestrator
   card (move shared encoders/types to phantom-util; choose the termio callback
   direction).
2. **T-0202** vt C API packaging: `include/ghostty/vt*.h`, `dist/cmake`,
   pkg-config modules, header/ABI symbol inventory from `src/lib_vt.zig` and
   `src/terminal/c/`.
3. **T-0203** internal embedder ABI from `include/ghostty.h`
   (`ghostty_config_*`, `ghostty_app_*`, `ghostty_surface_*`, `ghostty_action_*`).
4. **T-0200** build upstream `example/` embedders UNCHANGED against the new C
   ABI and run the `nm`/`objdump` symbol diff.
5. **T-0204** port `src/terminal/c/abi_test.zig` as the C ABI regression test
   (the A1d waiver).

## 6. Explicitly not verified

- No cross-core differential fuzz: 23.3% test coverage is not enough to claim parity.
- No CLI `+` action byte-diff against the Zig binary (W3).
- No ABI symbol diff and no upstream example embedder builds (W2).
- No criterion benchmark results (benches compile only; `cargo bench --no-run` green).
- No GL pixel parity; headless EGL/llvmpipe render tests were not run in W1.
- macOS/CoreText, Metal, apprt, wasm and inspector runtime bodies are deferred.
- 47 ignored tests are ignored only where upstream uses `SkipZigTest` or a
  platform gate; each is recorded in the area coverage reports.
- Host native library versions differ from upstream pins, so font parity is
  partially unverified.
