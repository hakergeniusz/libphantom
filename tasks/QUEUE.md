<!-- SPDX-License-Identifier: MIT -->
<!-- Standing queue; append-only. Supervisor verifies from disk. -->

# QUEUE (W8 onward)

Legend: [RULING] needs a supervisor/user decision; [STAGED] parked and
uncounted; [ANOMALY] observed event; [DONE] evidence committed locally.

## W8 entry (countersigned W7 c0b1fab, correction 55c9219)

- [DONE] W7 parity gate: 2,590/1,444, 0 self-consistency changes, 0 sha
  regressions vs W6, duplicate 38783e44 named. Evidence:
  notes/parity/w7-final-gate.md.
- [DONE] W7 book correction: T-0192 486, T-0193 581; top-line 166 unique and
  2,910/4,828 unchanged. Evidence: tasks/REPORT-W7.md commit 55c9219.
- [RULING] Host-gated class REQUEST: 84 rows (T-0195 55, T-0194 28,
  T-0322 1). Re-scope out of 4,828 or supply native toolchains. Evidence:
  tasks/REPORT-W8.md section 9.1 and per-card notes.
- [STAGED] face/freetype.zig:1161 color emoji: pinned FreeType built
  --with-png=no; needs native prefix rebuild. Evidence:
  notes/coverage/T-0195.md section 15.2.
- [STAGED] T-0322 rows 23/24/27; T-0323 36, T-0324 10, T-0325 20 allocator
  fault rows need named fail points in sibling-owned bodies.
- [ANOMALY] W8-S2a agent stopped before reporting; orchestrator verified the
  tree, fixed 3 guard regressions 1:1 and counted 24 named upstream tests.
  Evidence: notes/coverage/T-0192.md, T-0193.md, T-0326.md.
- [ANOMALY] External process flipped file modes tree-wide during W8; local
  core.fileMode false set so only content changes were committed. No
  content reverted, no mass chmod.
- [DONE] W8-S1 Cargo.lock seam: 7 new packages (+61 lines), 11 font rows
  closed; exact diff in tasks/REPORT-W8.md section 2.
- [DONE] W8-S2a/S2b and secondary waves: 24 + 8 + 74 blocks; guards green.
- [DONE] W8 worktree clean at each phase end; no push, no remote.

## W8 close (W9 entry)

- [DONE] W8 authoritative gate: w8-final / w8-final-verify = 2,858/1,176,
  0 self-consistency changes, 268 sha closures vs W7, 0 regressions,
  duplicate 38783e44 named. Evidence: tasks/REPORT-W8.md section 8.
- [DONE] W8 total 117 unique blocks; coverage 3,027/4,828 = 62.7%; shortfall
  1,319; host-gated class staged (84 rows) as a re-scope REQUEST.
- [DONE] W9 prompt seeded; four lanes launched in wave 1.
