<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# W3 execution report (full approved parallel phase)

Date: 2026-11-28. Branch `feat/libphantom-port`, upstream pin unchanged at
`c4b980bff796ec248a395241593779c5bfa08a29`. No push, no upload. This phase ran
W3-1..W3-4 in parallel with the redefined shortfall closure (B1 mechanical,
B2 design decisions, B3 proposal only).

## 1. W3-1 full-core differential screen-state fuzz (T-0305)

- 4,034 inputs through both real cores: all 4,002 upstream fuzz corpus files
  plus 32 synthetic stateful streams (modes, scroll regions, charsets, saved
  cursors, Kitty storage, mixes), 24x80 with 100-byte scrollback.
- Compared grid cells, styles/colours/links, cursor, scrollback and wide-cell
  records byte-for-byte via the v1 dump contract.
- **Result: gate FAILED** (as anticipated by the blocker ruling): 90 identical,
  2,682 diffs, 1,262 documented Rust `todo!()` panics, 0 harness errors; nine
  oracle timeouts were also Rust panics and are listed explicitly.
- Diff reason histogram: CURSOR 2,669; GRID_CELLS 1,065; STYLE_RUNS 640;
  SCROLLBACK_LEN 168; WIDTH_RECORDS 22; HEADER/OTHER 0. No input silently
  skipped; dumps keyed by sha256 under `/var/cache/zstd5/t0305-results/`.
- Six precise blockers in `notes/parity/full-core-fuzz.md`: B1 cursor-visible
  default mode bit, B2 literal `todo!()` saved-cursor/restore/charset, B3
  row-granular scrollback vs whole-page snapshots, B4 cursor text pen, B5
  UTF-8/grapheme width attachment, B6 Kitty state absent on Screen.
- Evidence: `notes/parity/full-core-fuzz.md`, `notes/coverage/T-0305.md`,
  `tools/full-dump/`, `tools/full-core-fuzz.py`, `tools/full-core-synth.py`.

## 2. W3-2 all-action CLI byte-diffs (T-0306 + T-0185)

| Stage | Cases | Pass | Fail |
|---|---:|---:|---:|
| T-0302 (W2.6, two actions) | 6 | 6 | 0 |
| T-0306 first sweep (19 actions) | 35 | 11 | 24 |
| T-0185 after fixing version/list-actions/help_strings | 35 | **35** | **0** |

Final: every implemented action byte-identical with matching exit codes
(`version`, `help`, `list-actions`, `ssh-cache`, `show-config`, `explain-config`,
`validate-config`, plus all 19 `--help` cases). 12 unimplemented actions remain
documented deferrals (parse-only bodies, A9/A7 data seams, phase-2 IPC) with
exact source-line reasons. Evidence: `notes/parity/cli-all-actions.md`,
`notes/parity/evidence/all-actions/`, `notes/coverage/T-0306.md`,
`notes/coverage/T-0185.md`.

## 3. W3-3 full benchmark comparison (T-0307)

Seven criterion cases at full defaults (3 s warm-up, 5 s measurement,
100 samples); the other 12 bench executables are libtest harnesses with zero
`#[bench]` functions. Full table (median, 95% CI, ns/op, ops/s, nominal MB/s,
commands, environment, snapshot, raw output) in `notes/parity/bench-full.md`.

| Bench | Median | Notes |
|---|---:|---|
| synthetic/bytes | ~4 us | ~250k ops/s |
| synthetic/utf8 | ~38 us | ~26k ops/s |
| synthetic/kitty | ~5.7 us | ~176k ops/s |
| synthetic/osc | ~151 ns | ~6.6M ops/s |
| synthetic/styled | ~22 us | ~45k ops/s |
| LZ4 compress/decompress | ~42 / ~27 us | all-zero buffer, not a real page dump |
| aggregate nominal throughput | 0.10-17.3 GB/s | upstream release-note band 0.3-4.1 GB/s |

Order-of-magnitude sanity only: upstream has no checked-in timings, five benches
time generators upstream excludes, and 14 consumer bench families remain gated
on `todo!()` backends. No optimization was attempted. Evidence:
`notes/parity/bench-full.md`, `notes/coverage/T-0307.md`.

## 4. W3-4 GL pixel parity (T-0308)

PASS on tested scope: 3 synthetic terminal-state snapshots x 5 upstream GLSL
pipelines = 15 frames per core, rendered in two separate `xvfb-run -a`
llvmpipe sandboxes (never the host session). `frames=15 byte_diffs=0
pixel_diffs=0 max_channel_delta=0`, all frames nonblank, per-frame SHA-256
matches; shader-byte and `#include` expansion identity PASS for all ten GLSL
assets. `tools/gl-pixel/run.sh` reproduces it end-to-end (exit 0).
Not proven: full upstream `generic.zig` terminal-to-uniform computation, real
glyph atlas, or all possible terminal states (structural reason documented).
Evidence: `notes/parity/gl-pixel.md`, `notes/coverage/T-0308.md`.

## 5. Bucket ledger after W3

Authoritative ledger: `notes/coverage/shortfall.md`.

| Bucket | Initial | Closed in W3 | Remaining | Status |
|---|---:|---:|---:|---|
| B1 portable with modest seam work | 2,391 | 139 | 2,252 | T-0180 57 (effects/SemanticPrompt/charset/saved-cursor), T-0181 22 (snapshot codecs + Screen seams), T-0182 23 (C colour structs), T-0183 37 (Binding parser); remainder precisely queued/waived with exact Rust-structure reasons |
| B2 needs a design decision | 214 | 6 | 208 | T-0184 recorded 3 decisions in `notes/decisions/W3-B2.md`: no global fault-injecting allocator (explicit `Result`/`try_reserve_exact` seams), `semantic_failure` as sticky diagnostic, DECRQSS response buffer owns its slice; 6 blocks ported, rest freshly waived |
| B3 structurally Zig-idiom-only | 18 | 0 | 18 | 18-item proposal list with one-line justifications ready for user approval (nacre precedent); NO work done on B3 |

## 6. Updated coverage (new denominator)

Approved denominator = 4,846 - 18 (B3) = **4,828**.

| Layer | Before W3 | New in W3 | After W3 | Percent |
|---|---:|---:|---:|---:|
| All in-scope (approved denominator) | 2,223 | +145 | **2,368 / 4,828** | **49.0%** |

90% gate requires 4,346 blocks; shortfall 1,978 (all explained in
`notes/coverage/shortfall.md` and the per-card coverage reports).

## 7. Final workspace gate and housekeeping

- Snapshot `tools/snapshot.sh` before the authoritative run; HEAD `e03c0e2`
  then `322fd0f` after the final T-0180 commit, 0 uncommitted lines at run time.
- `cargo test --workspace` under `flock` + `nice -n 19 ionice -c 3` with
  `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`: exit 0,
  **2,393 passed / 49 ignored / 0 failed**.
- Provenance audit: 0 of 417 Rust files lack SPDX; upstream pin unchanged and
  `upstream/` untouched.
- zcache-fs mount stayed MISSING; fallback target used, `/mnt/bad-computer`
  never probed, debugged or remounted. Memory gate checked before each build;
  no process killed, no swap/oomd/session/display operation.
- Several OpenCode server restarts interrupted subagent sessions in the last
  phase; surviving file edits were verified directly and committed by the
  orchestrator rather than re-running completed work.

## 8. Acceptance verdict and W3-full readiness

| Criterion | Verdict |
|---|---|
| W3-1 fuzz green | FAIL: 2,682 diffs + 1,262 todo panics, six precise blockers |
| W3-2 CLI all-action byte-identical | **PASS** 35/35 |
| W3-3 full bench table | **PASS** with documented comparison caveats |
| W3-4 GL pixel parity | **PASS on tested scope** (15/15 frames), with documented structural caveat |
| B1 closed or precisely queued | **PASS** (139 closed, 2,252 precisely queued/waived) |
| B2 decisions recorded + implemented where ABI | **PASS** (3 decisions, 6 blocks) |
| B3 proposal list for approval | **PASS** (18 items) |
| Workspace green + provenance clean | **PASS** |

Full-core differential fuzz is the only W3 gate not green. It is blocked by
B1/B2 seams (not by fuzz tooling): cursor defaults, saved-cursor/charset,
row-granular scrollback, cursor text pen, grapheme width and Kitty state.
W3-full completion requires closing those seams or approving them as structural
deviations; no W3-full work beyond the approved parallel tracks was started.

## 9. Explicitly not verified

- Full-core screen-state parity (gate failed with a precise blocker histogram).
- 90% coverage of the approved denominator (actual 49.0%).
- B3's 18 structural blocks (awaiting user approval; no work done).
- 96 allocator fault-injection blocks (decision recorded, Rust OOM divergence
  remains a structural deviation).
- Full upstream renderer pixel parity beyond the 15 tested synthetic states.
- macOS/Metal paths, wasm actions, inspector runtime.
