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

**S2b (committed `a845c0a`):** reciprocal lease on `terminal*`/`stream*` to
lane B. 8 new T-0193 blocks (selection, `countTrackedPins`, inclusive
`eraseActive`, single-page `cursorScrollRegionUp`, dump blank-row preservation);
T-0193 552 remain. Guards green at 2,965 / 0 / 46.

**Secondary wave (committed `b50b01a`):** four lanes, unblocked rows only.

| Lane | Cards | New blocks | Note |
|---|---|---:|---|
| A | T-0192 | 56 | cursor motion 26, index/reverseIndex 9, tabs/margins 15, erase/insert cells 6; live `fc_cursor_left` body |
| B | T-0193 | 9 | `setSemanticContent`, prompt-click move + OSC 133 counting |
| C | T-0194 | 5 | C cursor-at-prompt, viewport/resize/grid-ref bodies; 5 failed 1:1 trials reverted |
| D | T-0195 | 4 | `Collection` getIndex/completeStyles/hasCodepoint, resolver disabled style |
| D | T-0322 | 0 | 3 rows still cross-crate/native bound |
| **Total secondary** | | **74** | |

**W8 total: 117 unique blocks** (S1 11 + S2a 24 + S2b 8 + secondary 74).
The 200-block target was not met (58.5%); no padding or waivers were used.

## 4. Secondary unblocked rows

Covered in section 3. Remaining rows need seams in other lanes' files,
allocator fault points, cross-page scroll regions and full snapshot records;
every such row has a fresh one-line structure-citing reason in the per-card
notes. Failed 1:1 trials were reverted, not weakened.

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
| **Total** | | **84** | class request, no counting effect; lane D's 55 includes the color-emoji row |

## 6. Coverage with counting basis per card

| Layer | Entry W8 | Closed in W8 | After W8 | Percent |
|---|---:|---:|---:|---:|
| All in-scope | 2,910 | +117 | 3,027 / 4,828 | 62.7% |

| Card | W8 added | Counting basis |
|---|---:|---|
| T-0192 | 58 | W7 books, 486 entry; 56 named cursor tests + 2 S2a prompt tests |
| T-0193 | 38 | W7 books, 581 entry; 21 S2a + 8 S2b + 9 secondary |
| T-0194 | 5 | C/kitty ledger, 166 entry |
| T-0195 | 15 | full 680-row ledger, 572 entry; 11 S1 native + 4 secondary |
| T-0322 | 0 | 3 rows remain, cross-crate/native bound |
| T-0323/0324/0325 | 0 | 36/10/20 rows remain |
| T-0326 | 1 | S2a unknown_sequence callback; 24 rows remain |

Gate is 4,346; shortfall is **1,319 blocks**. The host-gated class in section 5
is excluded from counting.

## 7. Guards

| Phase | Workspace | T-0300 | T-0302 | Examples |
|---|---|---|---|---|
| S1 native seam | 2,932 / 0 / 46 | 251/251 | 35/35 (no pinned env) | exit 0 |
| S2a leased screen/page | 2,957 / 0 / 46 | 251/251 | 35/35 (no pinned env) | exit 0 |
| S2b leased terminal/stream | 2,965 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Secondary A | 3,039 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Secondary B/C/D | 2,998 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Final combined (central) | 3,039 / 0 / 46 | 251/251 | 35/35 | exit 0 |

All guards use snapshot + global lock + /usr/bin/nice + /usr/bin/ionice +
fallback CARGO target dir; zcache-fs never probed.

## 8. Redefined-gate table

Filled from fresh authoritative parallel runs into `/var/cache/zstd5/w8-final`
and `/var/cache/zstd5/w8-final-verify` with
`tools/full-core-fuzz-parallel.py --workers 4 --no-resume --timeout 600`.
No comparator, dump record, reason bucket or tolerance was changed.

| Metric | W7 authoritative | W8 authoritative (`w8-final`) | Delta |
|---|---:|---:|---:|
| Rows | 4,034 | 4,034 | 0 |
| Identical | 2,590 | 2,858 | +268 |
| Diff | 1,444 | 1,176 | -268 |
| Diff rows (unique sha256) | 1,444 (1,443) | **1,176 (1,175)** | -268 (-268) |
| Harness errors / timeouts | 0 | 0 | 0 |
| Rust `todo!()` panics | 0 | 0 | 0 |
| Regressions from identical (sha-based) | - | 0 | - |
| New diff rows vs W7 | - | 0 | - |
| Unexplained diffs | 0 | 0 | 0 |

Reason histogram: CURSOR 380; GRID_CELLS 955; KITTY 488; SCROLLBACK_LEN 309;
STYLE_RUNS 674; WIDTH_RECORDS 94. Attribution is on **1,175 unique sha256
values**: T-0322 829 + T-0324 230 + T-0323 111 + oracle-limited 5 = 1,175,
accounting for **1,176 diff rows**. The extra row is the duplicate-sha input
`38783e44f2b157f68f562256d639f0973aca6333d81f3d7cfabd57d12f29d6fd`, present
as both `osc-cmin/04-osc52-large-payload` and
`osc-initial/04-osc52-large-payload`.

### Standing audit

| Results dir | Snapshot (UTC) | HEAD at snapshot (`git rev-parse --short`) | `phantom-full-dump` mtime (CET) | Summary |
|---|---|---|---|---|
| `w8-final` | 20261129T191514Z | `b50b01a` | 2026-11-29 20:15:14.015214849 | 2,858 / 1,176 |
| `w8-final-verify` | 20261129T193333Z | `e13688e` | 2026-11-29 20:15:14.015214849 | 2,858 / 1,176 |

Both dirs used the same rebuilt binary; the second is a fresh full-corpus
`--no-resume` run. Citation shas re-verified with `git rev-parse --short` at
citation time: HEAD `db0331d`, W7 countersigned `c0b1fab`, W8 prompt
`8c2b37f`, gate snapshots `b50b01a` / `e13688e`. A later commit moves HEAD;
re-read `git rev-parse --short HEAD` at verification time.

**Self-consistency:** `w8-final` vs `w8-final-verify` agree on all 4,034 rows;
0 classification changes by `(sha, path)` and 0 by sha256. Both report 1,176
diff rows / 1,175 unique shas and 0 unattributed diffs.

## 9. PENDING-SUPERVISOR (autonomous staging)

Nothing in this section is counted, closed or self-approved. Every item has
evidence in the cited note.

### 9.1 Re-scope REQUEST: host-gated class (84 rows)

| Class | Rows | Evidence |
|---|---:|---|
| T-0195 CoreText/Windows | 43 | `notes/coverage/T-0195.md` section 12 |
| T-0195 KeymapDarwin | 2 | `notes/coverage/T-0195.md` section 12 |
| T-0195 Oniguruma URL regex / renderer link | 1 + 1 | `notes/coverage/T-0195.md`, `T-0322.md` |
| T-0195 rasterizer PNG / color emoji (pinned FT built `--with-png=no`) | 2 + 1 | `notes/coverage/T-0195.md` sections 12/15 |
| T-0195 shadertoy / Metal | 5 + 1 | `notes/coverage/T-0195.md` section 12 |
| T-0194 Kitty PNG/shm/file loads | 28 | `notes/coverage/T-0194.md` W7/W8 escalations |

Request: re-scope these 84 rows out of the 4,828 denominator, or supply the
missing native toolchains/SDKs. Until the supervisor rules, they remain
PENDING-SUPERVISOR and uncounted.

### 9.2 Other staged items

| Item | Status | Evidence |
|---|---|---|
| `face/freetype.zig:1161 color emoji` (12th S1 row) | infeasible on pinned FreeType 2.13.2 built `--with-png=no`; needs native prefix rebuild | `notes/coverage/T-0195.md` section 15.2 |
| S2a agent stopped before reporting | orchestrator verified its tree, fixed 3 guard regressions 1:1, counted 24 named upstream tests | `notes/coverage/T-0192.md`, `T-0193.md`, `T-0326.md` W8-S2a sections |
| T-0322 rows 23/24/27 | cross-crate SharedGrid/render-link seams; no fail point on infallible `Vec` | `notes/coverage/T-0322.md` section 8 |
| Remaining allocator-fault rows (T-0323 36, T-0324 10, T-0325 20) | named fail points required in sibling-owned bodies; not waived | per-card notes |

No structural deviation is self-approved; the 28 approved second-ledger rows
remain approved and untouched.

## 10. Verdict / feasibility

**Redefined parity gate: PASS.** 268 sha-based closures against W7, 0
regressions, 0 unexplained diffs, 0 harness/todo errors; all residual diffs
are attributed to queued cards or the oracle-limited class.

**Supervisor 200-block target: NOT MET.** W8 closed 117 unique blocks (58.5%).
S1 and S2 landed; secondary rows were exhausted without padding. Remaining
rows need other lanes' seams, allocator fault points, cross-page scroll
regions, full snapshot records, or are in the host-gated class REQUEST.

**90% coverage gate: NOT MET.** Coverage is 3,027 / 4,828 = 62.7%, 1,319
blocks short of 4,346. No push, no new self-approved deviation, no waivers.

Autonomy grant in `tasks/PROMPT-W8.md` is in force: continue W9+ porting waves
in priority order until 90% coverage or full row classification. W8 phase
state is countersign-ready; work continues in the next phase.
