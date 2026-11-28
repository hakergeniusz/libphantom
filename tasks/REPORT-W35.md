<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# W3.5 execution report (parity closure)

Date: 2026-11-28. Branch `feat/libphantom-port`, upstream pin unchanged at
`c4b980bff796ec248a395241593779c5bfa08a29`. No push, no upload. B3 structural
ledger (18 items) is APPROVED as written.

## 1. Per-card status (six fuzz blockers)

| Card | Blocker | What landed | New upstream blocks | Status |
|---|---|---|---:|---|
| T-0186 | B1 DECTCEM default | `ModePacked::default()` sets upstream cursor_visible bit; no comparator change | 0 (1 pinning test) | done |
| T-0187 | B2 saved cursor + charset | real `saved: ?SavedCursor`, DECSC/DECRC/SCS/SI/SO; all 1,262 rust-todo-panics retired | 11 | done |
| T-0188 | B3 row-granular scrollback | one-row-per-scroll history, rotation fix, pending-wrap limits | 2 | done (caveat below) |
| T-0189 | B4 cursor pen | style_id/protected/hyperlink_id/semantic pen, 1:1 interning | 4 | done |
| T-0190 | B5 UTF-8/grapheme/width | upstream zero-width `left`, grapheme key/base, VS15/VS16 transitions | 13 | done |
| T-0191 | B6 Kitty observability | `Screen.kitty_images: ImageStorage`, dump v1 -> v2 `K` record in BOTH cores | 2 | done (B6 now observable, execution still deferred) |
| T-0196 | residual DECBI/DECFI | `ESC 6`/`ESC 9` dispatch per upstream | 0 | done (orchestrator) |
| T-0197 | tooling v2 | diff-dump accepts v1/v2 headers; `KITTY` diff bucket; comparator unchanged | 0 | done (orchestrator) |

Total new upstream blocks in W3.5: **32**.

Important follow-up: the original `st_pending` byte-eater from T-0180 was
removed because upstream ends a string at ESC and dispatches the following
backslash as DECALN; this restored T-0300 to 251/251. Two T-0180 tests that
asserted the old (wrong) screen text were corrected to upstream semantics.

## 2. T-0310 full-core re-gate

Baseline T-0305: 4,034 inputs; 90 identical / 2,682 diffs / 1,262 rust-todo
panics / 0 harness errors; reasons CURSOR 2,669, GRID_CELLS 1,065, STYLE_RUNS
640, SCROLLBACK_LEN 168, WIDTH_RECORDS 22.

_PENDING the background re-gate result. Fill with identical/panic/diff counts,
reason histogram and panic-site histogram before finalizing._

Known caveat from T-0188: on a 1,032-input subset, `SCROLLBACK_LEN` reasons
rose 30 -> 277 because the row-granular history is correct in isolation but
later scrolls retain different rows while B1/B4/B5 cursor states diverge.
No comparator leniency was added.

## 3. No-regression guards

| Guard | Result |
|---|---|
| T-0300 surface fuzz | **251/251 identical**, 0 unexplained |
| T-0302 all-action CLI byte diff | **35/35 PASS** |
| Three unmodified examples | c-vt-hello 0, c-vt-cmake 0, c-vt-allocator 0 |
| `cargo test --workspace` | exit 0, **2,428 passed / 49 ignored / 0 failed** (floor 2,393 cleared) |
| Provenance audit | 0 of 420 Rust files lack SPDX |

All guards were run with snapshot, `flock`, `nice -n 19 ionice -c 3` and the
fallback `CARGO_TARGET_DIR`; the zcache-fs mount stayed MISSING and was never
probed or remounted.

## 4. Shortfall v2 summary and B3 ruling

- B1: initial 2,391, closed 139 in W3 + 32 in W3.5 = 171; remaining **2,220**
  are QUEUED work cards T-0192..T-0195 in dependency order, NOT waived.
- B2: initial 214, closed 6; remaining **208** with recorded decisions
  (`notes/decisions/W3-B2.md`) and fresh one-line waivers.
- B3: all **18 APPROVED 2026-11-28** as the structural-deviation ledger
  (nacre precedent), with the compensating-test condition for items 2 and 4
  recorded in `notes/coverage/shortfall.md`; no work done on B3.

## 5. Updated coverage (approved denominator 4,828)

| Layer | Before W3.5 | New | After W3.5 | Percent |
|---|---:|---:|---:|---:|
| All in-scope | 2,368 | +32 | **2,400 / 4,828** | **49.7%** |

90% gate remains 4,346 of 4,828; 1,946 blocks remain (B1 2,220 queued minus
overlap with B2/B3 accounting, B2 208). W4 will execute the B1 queue.

## 6. W3-full final verdict

_PENDING T-0310 result. On a green re-gate plus the green guards above, the
W3-full final verdict can be requested; W4 (bulk B1 porting toward 90%) is
planned separately._

## 7. Explicitly not verified

- Full-core differential parity until T-0310 is green.
- 90% coverage gate (actual 49.7%).
- Kitty command execution (state is observable; `graphics_exec` still deferred).
- Fault-injected allocator paths (decision recorded; Rust OOM divergence).
- macOS/Metal, wasm, inspector runtime.
