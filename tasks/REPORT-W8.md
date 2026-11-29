<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# W8 seam-wave report

Date: 2026-11-29. W7 COUNTERSIGNED (c0b1fab). Countersign correction folded
into `tasks/REPORT-W7.md` commit `55c9219`: T-0192 remainder 486
(511 - 25), T-0193 remainder 581 (670 - 89); top-line 166 unique and
2,910 / 4,828 unchanged. No push.

## 1. Entry and rules

- `tasks/PROMPT-W8.md` seeded the seam phases (`8c2b37f`).
- Supervisor target: >= 200 unique blocks including seam resolutions; a seam
  counts only when the rows it unblocks are actually closed. No padding, no
  waivers, no comparator/dump/tolerance changes, no self-approved deviations.
- Standing tools: fallback CARGO target dir, /usr/bin/nice + /usr/bin/ionice,
  flock + snapshot, zcache-fs never probed, memory gate, no foreign kills.

## 2. S1 native-binding / Cargo.lock seam

Landed in commit `7416a9c`. Exact diff:

- `port/phantom-font/Cargo.toml`: +2 lines,
  `freetype-sys = "0.20.1"`, `yeslogic-fontconfig-sys = "6.0.1"`.
- `port/Cargo.lock`: 1,058 -> 1,119 lines (+61, -0), 7 new packages, no
  removals or upgrades: `cc 1.12.0`, `dlib 0.5.3`, `find-msvc-tools 0.1.16`,
  `freetype-sys 0.20.1`, `pkg-config 0.3.34`, `shlex 2.0.1`,
  `yeslogic-fontconfig-sys 6.0.1`. Full checksums in `notes/coverage/T-0195.md`
  section 15.1. `libc`/`once_cell`/`libloading` were already present.

Rows closed: **11** (8 FreeType face/render/bitmap bodies, 3 fontconfig
discovery/codepoint/DeferredFace). Guards green at 2,932 passed / 0 failed /
46 ignored, T-0300 251/251, T-0302 35/35 (without pinned env), examples exit 0.
Infeasible 12th row: `face/freetype.zig:1161 color emoji` - pinned FreeType
2.13.2 is built `--with-png=no`, so CBDT/PNG glyphs return
`Unimplemented_Feature`; rebuilding the native prefix is outside S1 and is
escalated, not waived.

Operational note: T-0302 must run WITHOUT the pinned-libs env; pinned HarfBuzz
11 breaks the Zig oracle's GTK symbol and causes 35 artificial FAILs.

## 3. S2 sequential batch leasing

**S2a (committed `2161e28`):** lane A held the exclusive lease on `screen*`/
`page*`. The agent stopped before reporting; the orchestrator verified its
tree, fixed three guard regressions 1:1 and counted only named upstream
tests: T-0193 21 (17 highlight + 4 jump), T-0192 2 (`cursorIsAtPrompt` and
alternate screen), T-0326 1 (`set unknown_sequence callback`) = **24 blocks**.
Regressions fixed 1:1: APC capture state persisted across split `vt_write`;
all six upstream default modes enabled with the stale C-API assertion updated;
OSC unknown truncation propagated; event-path `semanticPrompt` now sets cursor
semantic content. Workspace 2,957 / 0 / 46, T-0300 251/251, CLI 35/35, examples
exit 0.

**S2b:** reciprocal lease on `terminal*`/`stream*` to lane B for T-0193
cursor/selection seams, lane A idle. _PENDING result._

## 4. Secondary unblocked rows

_PENDING counts._

## 5. Host-gated class - REQUEST for user re-scope ruling

These rows are enumerated precisely and filed as a CLASS REQUEST. They are
NOT counted as closed, NOT closed by this phase, and NOT self-approved.

| Card | Host-gated group | Rows | Exact reason / source |
|---|---|---:|---|
| T-0195 | KeymapDarwin | 2 | macOS-only keymap; no Apple SDK / CoreText-HCG bridge on Linux (T-0195.md section 12) |
| T-0195 | URL regex (Oniguruma) | 1 | `config/url.rs` lacks Oniguruma engine and variable-length lookbehind; D6 excludes it |
| T-0195 | Font CoreText / Windows | 43 | macOS/Windows-only paths; no Apple SDK or Win32 headers on this Linux host |
| T-0195 | Rasterizer PNG | 2 | z2d byte-exact PNG encoder + exact multisample alpha reference PNG unavailable |
| T-0195 | Render shadertoy | 5 | glslang + SPIRV-Cross not pinned by D9 |
| T-0195 | Metal shaders | 1 | Metal backend deferred on Linux; no Metal toolchain / Apple SDK |
| T-0194 | Kitty PNG / shm / file loads | 28 | `LoadingImage::complete` rejects PNG/zlib; Windows/UNC cases are `SkipZigTest` off Windows; needs real `shm_open`/`ftruncate`/`mmap` |
| T-0322 | renderer/link | 1 | Oniguruma excluded by D6 plus missing live `RenderState`/cell map |
| T-0195 | color emoji (native PNG prefix) | 1 | pinned FreeType 2.13.2 built `--with-png=no`; CBDT/PNG glyphs return `Unimplemented_Feature`; rebuilding the native prefix is outside W8 |
| **Total** | | **82** | class request, no counting effect |

## 6. Coverage with counting basis per card

_PENDING final counts._

## 7. Guards

| Phase | Workspace | T-0300 | T-0302 | Examples |
|---|---|---|---|---|
| S1 native seam | 2,932 / 0 / 46 | 251/251 | 35/35 (no pinned env) | exit 0 |
| S2a leased screen/page | 2,957 / 0 / 46 | 251/251 | 35/35 (no pinned env) | exit 0 |
| S2b leased terminal/stream | _pending_ | _pending_ | _pending_ | _pending_ |
| Secondary | _pending_ | _pending_ | _pending_ | _pending_ |

All guards use snapshot + global lock + /usr/bin/nice + /usr/bin/ionice +
fallback CARGO target dir; zcache-fs never probed.

## 8. Redefined-gate table

_PENDING fresh w8-final* parallel runs._

## 9. New deviation requests

The host-gated class above is a REQUEST for a user re-scope ruling. No
structural deviation is self-approved; the 28 approved second-ledger rows
remain approved and untouched.

## 10. Verdict / feasibility

_PENDING. STOP for supervisor countersign._
