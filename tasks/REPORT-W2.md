<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# W2 execution report (Track A + Track B)

Date: 2026-11-28. Branch: `feat/libphantom-port`. Scope approved: Track A
(C ABI + integration) and Track B (terminal test backfill). **Stopped before W3**;
no W3 card was started. Nothing pushed or uploaded. Upstream pin remains
`c4b980bff796ec248a395241593779c5bfa08a29` (never rebased, never modified).

## 1. Track A acceptance evidence

### T-0201 (single orchestrator card, all three wiring cuts)
- T-0121: pure encoders moved to `phantom_util::input` (10 modules + tests),
  re-exported by `phantom-vt` and `phantom-core`; layouts and paste 4-byte staging preserved.
- T-0122: `RendererConfigSource` in `phantom-render`, typed `ChangeConfig { thread, impl_ }`
  payload, impl on `Config` in core; renderer-before-termio push order preserved; render has no core dep.
- T-0120: `IoSeam` injected into `Surface`, new `phantom-app` adapter owns real
  `Termio`/Thread/Exec/Mailbox; core has no termio dep; readonly write filter stays on Surface.
- Evidence: `notes/T-0201.md`; `cargo test --workspace` exit 0 (1,296 passed at that point).

### T-0202 vt C API
- `port/phantom-capi` cdylib/staticlib/rlib: `libphantom_capi.so` (1.1 MB), `.a` (32 MB), `.rlib`.
- 209/209 inventory symbols exported (`nm -D`: 209 defined, 0 missing, 0 extra): 61 implemented,
  148 `todo!()` deferrals with one-line reasons in `notes/abi/vt-symbols.md`.
- 36/36 upstream vt headers copied byte-for-byte (`cmp` clean); provenance manifest
  `port/phantom-capi/include/PROVENANCE.md`; CMake config + two pkg-config modules.
- C smoke test against verbatim headers linked to the cdylib: PASS.
- Evidence: `notes/coverage/T-0202.md`, `notes/abi/vt-symbols.md`.

### T-0203 internal embedder ABI
- 92/92 `ghostty.h` declarations exported: 57 implemented, 35 deferred (apprt-owned,
  feature-gated inspector, 6 macOS/Metal), all with symbols present.
- Total `ghostty_*` exports: 301 = 209 vt + 92 internal; 0 missing, 0 duplicates, 0 unaccounted extras.
- Config changes route through `Surface::updateConfig` / `App::updateConfig`; tests assert
  renderer `ChangeConfig` before termio and no readonly-filter bypass.
- Evidence: `notes/abi/internal-symbols.md`, `notes/coverage/T-0203.md`.

### T-0204 C ABI regression test
- Both upstream `abi_test.zig` blocks ported 1:1 plus a 209-symbol export check.
- `cargo test -p phantom-capi`: 3/3 ABI integration tests + 1 layout unit test pass.
- GCC probe of copied headers: 727 `_Static_assert`s, 0 diagnostics.
- Evidence: `notes/coverage/T-0204.md`. T-0118 conditional card cleared.

### T-0200 example embedders + symbol diff
- Compiled UNCHANGED (5/5, exit 0): `c-vt-hello`, `c-vt-cmake`, `c-vt-build-info`,
  `c-vt-allocator`, `c-vt-encode-focus`.
- Ran headlessly (2/5, exit 0): `c-vt-build-info` (full output) and `c-vt-encode-focus` (`ESC[I`).
  `c-vt-hello`, `c-vt-cmake`, `c-vt-allocator` abort (134) at their first
  `ghostty_terminal_new`, a documented T-0202 deferral (row 182), not an ABI mismatch.
- Symbol diff: CLEAN for host targets (301 exports; 183 deferred symbols still exported).
  Caveat: 5 `ghostty_wasm_*` declarations are behind `#ifdef __wasm__` and are out of scope
  per PLAN section 2; flagged in `notes/abi/symbol-diff.md`.
- Evidence: `notes/abi/example-builds.md`, `notes/abi/symbol-diff.md`, `notes/coverage/T-0200.md`.
- `upstream/` untouched; no GUI app launched on the host session.

**Track A verdict:** accepted with documented deferrals. At least one upstream embedder
compiles and runs unmodified; host-target symbol diff clean except documented deferrals;
abi_test green. Terminal-state example runtime parity is still blocked by the unported
W1 terminal bodies (Track B finding below).

## 2. Track B coverage table

Denominators: `notes/coverage/README.md` (real upstream Zig test blocks). "New" counts
blocks newly ported in W2 only; W1's 1,129 remain the baseline.

| Card | Slice | File blocks | New blocks ported | Status / note |
|---|---|---:|---:|---|
| T-130 | parser | 449 | 144 | done; OSC/APC parsers |
| T-131 | parser | 452 | 0 | superseded by T-140/T-141/T-142 |
| T-132 | screen | 457 | 4 | done; `page::cell` |
| T-133 | screen | 412 | 0 | superseded by T-143/T-144/T-145 |
| T-134 | screen | 371 | 0 | superseded by T-146 |
| T-135 | terminal | 406 | 38 | done; kitty DND, C io/sys |
| T-136 | terminal | 524 | 0 | superseded by T-147/T-148 |
| T-137 | terminal | 567 | 0 | superseded by T-149/T-150/T-151 |
| T-140 | parser sub | 220 | 189 | done; OSC 9/iTerm2/kitty clipboard, glyph |
| T-141 | parser sub | 220 | 98 | done; OSC parsers + glossary |
| T-142 | parser sub | 12 | 0 | blocked: residual blocks need unported bodies |
| T-143 | screen sub | 232 | 1 | done; Screen limits |
| T-144 | screen sub | 180 | 41 | done; Style bit layout + C style goldens |
| T-145 | screen sub | 220 | 27 | done; hash map |
| T-146 | screen sub | 151 | 23 | done; snapshot style/hyperlink/page + ref-count set |
| T-147 | terminal sub | 511 | 0 | done with zero ported: all 511 need full Terminal body |
| T-148 | terminal sub | 13 | 0 | blocked: residual blocks need unported bodies |
| T-149 | terminal sub | 214 | 9 | done; NULL-path C terminal tests |
| T-150 | terminal sub | 213 | 130 | done; tmux output/layout/control, kitty graphics command |
| T-151 | terminal sub | 140 | 41 | done; tmux control, C grid_ref |
| | **TOTAL** | **3,638** | **745** | |

Coverage after Track B:
- A1: 269 (W1) + 745 = **1,014 / 3,638 (27.9%)**
- All in-scope: 1,129 (W1) + 745 = **1,874 / 4,846 (38.7%)**

**Track B acceptance (>= 90%) NOT MET.** Exact reason: the remaining 2,972 blocks
are not portable as tests alone. T-147 audited all 511 `Terminal.zig` blocks and
found zero self-contained cases: each constructs a full `Terminal` whose 20,214-LOC
state machine is still a `todo!()` seam, depending on `Screen`/`PageList`/`Cell`
bodies also unimplemented. Other large residuals (`Screen.zig` 232, `PageList.zig` 317,
`formatter.zig` 127, kitty graphics storage, C ABI wrappers over terminal state) have
the same cause. Reaching 90% requires a body-implementation project, not more test
backfill cards. Every skipped block has a fresh one-line waiver in its coverage report;
nothing was silently skipped, and no test was faked with `#[ignore]`.

## 3. Housekeeping status

1. **Test bookkeeping:** `notes/coverage/README.md` defines upstream block / ported
   block / Rust test function / cargo result as distinct units and reconciles W1's
   1,129 mapped blocks against 1,108 passed + 47 ignored = 1,155 Rust test functions
   (+26 extra parity checks and grouped mappings). All W2 reports use these denominators.
2. **Pinned native libs:** `/var/cache/zstd5/libphantom-libs/` has FreeType 2.13.2
   (sha `12991c4e...484d`), fontconfig 2.18.3 (`4f7b554a...5e3e`), HarfBuzz 11.0.0
   (`f16351ba...2b9b`) plus local gperf 3.3, all checksum-verified, built under
   `flock` + `nice/ionice`. `tools/use-pinned-libs.sh` exports PKG_CONFIG_PATH/LD path;
   `notes/pinned-libs.md` records flags, exit codes and the host-lib fallback. A9 analysis:
   39 version-drift waiver reasons become obsolete but the blocks still need Rust binding work.
3. **Worktree hygiene:** `tools/snapshot.sh` snapshots source + HEAD + uncommitted patch
   to `/var/cache/zstd5/libphantom-snapshots/`; used before each authoritative test run.
   The final run was taken from snapshot `20261128T152152Z` at HEAD `4178d15` with
   `UNCOMMITTED_LINES=0`. Builds stayed serialized on `tasks/build.lock`.

**Final authoritative verification:** `cargo test --workspace` (fallback target dir,
`nice -n 19 ionice -c 3`, under lock) exit 0: **1,876 passed, 48 ignored, 0 failed**.
Provenance audit: 0 Rust files without SPDX. zcache-fs mount remained MISSING; never
debugged or remounted.

## 4. W3 readiness checklist

Ready: Zig 0.17.1 oracle (4,290 passed, 43 skipped); differential dumper with two
sample oracle dumps; seed-stable corpus generator + 4,002 upstream fuzz inputs mapped;
vt/internal C ABI with 301 exports and a clean host-target symbol diff; ABI regression
test; pinned native libraries; green workspace; `notes/coverage/README.md` denominators.

Not ready: cross-core differential fuzz (needs Terminal/Screen bodies), CLI byte-diff
(needs `+list-fonts`/terminal seams), benchmark numbers (compiled only), GL pixel parity,
native HarfBuzz/fontconfig linkage in `phantom-font`, macOS/Metal paths.

First W3 cards to spawn (after approval):
1. **T-0300** differential screen-state fuzz on the implemented subset (parser, OSC,
   charsets, encoders) using `tools/diff-dump.py` and upstream corpus, zero unexplained diffs.
2. **T-0301** corpus replay of the 4,002 upstream fuzz seeds against `phantom-vt` stream modules.
3. **T-0302** CLI byte-diff for implemented `+` actions (`+show-config`, `+validate-config`).
4. **T-0303** criterion benchmarks (record numbers, order-of-magnitude parity only).
5. **T-0304** offscreen EGL/llvmpipe GL smoke test under Xvfb (never host session).
6. **New body-implementation track (T-0160+)** for Terminal/Screen/PageList bodies; this is
   the prerequisite for the deferred W1 blocks, three aborting examples and W3 full-core parity.

## 5. Explicitly not verified

- Track B 90% target (actual 38.7%); reason and per-block waivers in section 2.
- Runtime parity of terminal-state examples (`ghostty_terminal_new` is a documented deferral).
- 5 wasm-only declarations (out of scope per PLAN section 2) in the symbol diff.
- CLI byte diffs, benchmark results, GL pixel parity, macOS/Metal/inspector runtime.
- Full cross-core screen-state fuzz (not started; W3).
- 48 ignored cargo tests mirror upstream `SkipZigTest` or platform gates, each recorded
  in the area coverage reports.
