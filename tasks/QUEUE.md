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

## W9 wave 1 (partial, lanes reported so far)

- [DONE] W9 wave 1 lane D: 3 T-0195 blocks closed 1:1 (T-0195 126/680,
  554 remain); workspace 3,043/0/46, T-0300 251/251, T-0302 35/35, examples
  exit 0. No new PENDING-SUPERVISOR item; 55 host-gated T-0195 rows parked.
- [DONE] W9 wave 1 lane C: 1 T-0194 block closed 1:1 (point_from_grid_ref
  roundtrip viewport; T-0194 160 remain, T-0326 24 remain); guards green.
  Three failed 1:1 trials reverted whole and staged PENDING-SUPERVISOR
  (history ref origin, invalid OSC 22 mouse shape, scrollback_rows getter).
- [PENDING] W9 wave 1 lanes A (T-0192) and B (T-0193) still working; no
  blocks from them counted until they report and are verified.

- [DONE] W9 wave 1 lane B: 8 T-0193 blocks closed 1:1 (soft-wrap prompt
  clicks; 535 remain); guards verified in serialized tree 3,075/0/46,
  T-0300 251/251, T-0302 35/35, examples exit 0.
- [PENDING] Lane B staged: real-tree workspace gate cannot compile while lane A
  has in-flight terminal/delete_scroll_tests.rs:72 (ScrollingRegion lacks
  PartialEq). Fix 1:1 after lane A settles; no foreign file touched.

- [DONE] W9 wave 1 lane A: 20 T-0192 blocks closed 1:1 (margin/erase/print/
  index/decaln 18, soft reset 2); workspace now green 3,071/0/46 in the real
  tree, T-0300 251/251, T-0302 35/35, examples exit 0. The earlier
  ScrollingRegion PartialEq compile blocker is resolved in lane A's tree.
- [STAGED] Lane A PENDING-SUPERVISOR: scrollUp simple (10289), scrollDown
  simple (10803) blocked by screen::dumpStringAlloc retaining one history row
  upstream plainString excludes; deleteChars resets pending wrap (14644)
  blocked by fc_delete_chars consuming an extra cell. Uncounted, no waiver.
- [DONE] W9 wave 1 total: 32 unique blocks (D 3 + C 1 + B 8 + A 20);
  real-tree workspace 3,071/0/46.

## W9 wave 2 (partial)

- [DONE] W9 wave 2 lane D: 0 new blocks; infeasible inside owned crates.
  554 T-0195 rows remain, all classified in notes/coverage/T-0195.md
  sections 18.2/18.4: 55 host-gated (PENDING-SUPERVISOR class REQUEST),
  49 cross-crate with ordered unblock plans and exact owners, 446 vt-side
  other lanes, 1 sprite PNG. T-0322 3 rows staged. Guards green 3,079/0/46.

- [DONE] W9 wave 2 lane B: 8 T-0193 blocks closed 1:1 (PageList capacity/
  increase_capacity family; 527 remain); real-tree guards 3,081/0/46,
  T-0300 251/251, T-0302 35/35, examples exit 0. PENDING-SUPERVISOR empty.

- [DONE] W9 wave 2 lane C: 2 T-0194 blocks closed 1:1 (get invalid,
  compression invalid arguments; 158 remain, T-0326 24 remain); guards
  3,073/0/46, T-0300 251/251, T-0302 35/35, examples exit 0. Three W9 wave-1
  reverted trials and host-gated PNG/shm/file loads stay PENDING-SUPERVISOR.

- [DONE] W9 wave 2 lane A: 17 T-0192 blocks closed 1:1 (display/saved-cursor/
  soft-reset families; 17 new 1:1 tests); guards 3,098/0/46, T-0300 251/251,
  T-0302 35/35, examples exit 0. Three wave-1 PENDING-SUPERVISOR items remain;
  no new failing item. Memory dipped to 146 MB from foreign processes; lane
  waited for recovery, killed nothing.
- [DONE] W9 wave 2 total: 27 unique blocks (A 17 + B 8 + C 2 + D 0);
  W9 cumulative 59; coverage 3,086/4,828 = 63.9%; shortfall 1,260.

## W9 wave 3 (partial)

- [DONE] W9 wave 3 lane D: 0 new blocks (T-0195 126/680, T-0322 3 remain);
  FULL classification complete in notes/coverage/T-0195.md sections 19.2-19.5:
  57 PENDING-SUPERVISOR host-gated, 497 seam-blocked-with-plan with exact
  owners, 0 oracle-limited. Guards 3,100/0/46, T-0300 251/251, T-0302 35/35,
  examples exit 0. No source change in this lane.

- [DONE] W9 wave 3 lane C: 0 new blocks (T-0194 158, T-0326 24 remain);
  FULL classification complete in notes/coverage/T-0194.md and T-0326.md:
  PENDING-SUPERVISOR 28 host-gated + 5 reverted trials, seam-blocked-with-plan
  with named owners, oracle-limited 10; row-by-row T-0326 classification and
  a ten-block group-sum discrepancy called out explicitly. Guards 3,100/0/46,
  T-0300 251/251, T-0302 35/35, examples exit 0.

- [DONE] W9 wave 3 lane B: 4 T-0193 blocks closed 1:1 (dense grapheme/string/
  hyperlink projection + utilization_capacity; 523 remain); guards 3,109/0/46,
  T-0300 251/251, T-0302 35/35, examples exit 0. FULL classification of all
  523 rows in notes/coverage/T-0193.md: 423 seam-blocked-with-plan, 100
  PENDING-SUPERVISOR, 0 host-gated. No new failing item.

- [DONE] W9 wave 3 lane A: 7 T-0192 blocks closed 1:1 (cursor-relative,
  DECSTR modes, eraseDisplay, softReset palette; 386 remain); guards
  3,109/0/46, T-0300 251/251, T-0302 35/35, examples exit 0. FULL
  classification of all remaining T-0192/T-0323/T-0324/T-0325 rows with
  fresh reasons and named owners in per-card notes.
- [DONE] W9 wave 3 total: 11 unique blocks (A 7 + B 4 + C 0 + D 0).
- [DONE] W9 total 70 unique blocks; coverage 3,097/4,828 = 64.1%; shortfall
  1,249. Every remaining row is now classified (closed / PENDING-SUPERVISOR /
  host-gated / oracle-limited / seam-blocked-with-plan). Stop condition met
  by full row classification; 90% coverage NOT met.
