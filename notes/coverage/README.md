<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# Authoritative test bookkeeping (W2 housekeeping #1)

This file defines the denominators used in every W2/W3 report. W1 mixed two
different counts; that is reconciled here rather than silently changed.

## Definitions

1. **Upstream test block** (denominator for coverage): one Zig `test`
   declaration in the pinned `upstream/` tree, counted with the anchored
   regexes in `notes/area-map.md` section 0 (named `test "..."`, anonymous
   `test {}`, bare-identifier `test name {`). In-scope total: **4,846**.
   The raw `rg -c 'test "'` count (4,778) is NOT the coverage denominator;
   it misses 153 real blocks and includes 14 false positives.
2. **Ported block** (numerator for coverage): an upstream block that has a
   documented counterpart in Rust (a `#[test]`, a grouped `#[test]` covering
   several upstream cases, or a documented equivalent with a one-line note).
   Each area's `notes/coverage/T-####.md` lists ported blocks and waivers.
   W1 total: **1,129 / 4,846 (23.3%)**.
3. **Rust test function**: an actual `#[test]` compiled by cargo. This is a
   DIFFERENT unit from (1) and (2). One Rust test may cover two or more
   upstream blocks; an area agent may also add extra parity checks that are
   not upstream blocks. `#[ignore]` marks upstream `SkipZigTest` or a platform
   gate, not an unported block.
4. **Cargo result**: `cargo test --workspace` reports Rust test functions
   (passed / failed / ignored), not upstream blocks.

## W1 reconciliation (the 1,129 vs 1,108 + 47 question)

- 1,129 = mapped upstream test blocks reported by area agents.
- 1,108 + 47 = 1,155 = Rust test functions executed by the final
  `cargo test --workspace` (47 ignored mirror upstream skips/gates).
- The +26 difference is explained by area agents' extra parity checks and by
  grouping/splitting: e.g. T-0103 reports 31 ported blocks but executes 30
  tests plus 1 ignored; T-0104 reports 12 blocks but runs 13 tests (one extra
  table-equality check); T-0117 reports 57 blocks but runs 34 tests plus 25
  ignored because many upstream blocks are gated on still-`todo!()` seams.
- Therefore neither number is wrong; they measure different things.

## Rules for W2/W3 reports

- Coverage tables always use `ported blocks / upstream blocks` from this
  document's definition (1) and (2), with per-area waiver lists.
- Cargo evidence always uses Rust test function counts and the exact command.
- Track B backfill cards use the waiver tables in `notes/coverage/T-0100.md`,
  `T-0101.md`, `T-0102.md` as their checked-in batch ranges; a block waived
  twice needs a FRESH one-line reason.
- Any aggregate that mixes the two units must state both numbers explicitly.
