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

_PENDING S1 result and exact lock diff._

## 3. S2 sequential batch leasing

_PENDING S2 result._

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
| **Total** | | **81** | class request, no counting effect |

## 6. Coverage with counting basis per card

_PENDING final counts._

## 7. Guards

_PENDING per-phase evidence._

## 8. Redefined-gate table

_PENDING fresh w8-final* parallel runs._

## 9. New deviation requests

The host-gated class above is a REQUEST for a user re-scope ruling. No
structural deviation is self-approved; the 28 approved second-ledger rows
remain approved and untouched.

## 10. Verdict / feasibility

_PENDING. STOP for supervisor countersign._
