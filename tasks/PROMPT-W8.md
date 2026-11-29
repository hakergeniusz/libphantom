<!-- SPDX-License-Identifier: MIT -->
<!-- Upstream pin c4b980bff796ec248a395241593779c5bfa08a29 -->

# W8 execution prompt (seam wave)

Date: 2026-11-29. W7 COUNTERSIGNED: parity 2,590/1,444, 0 self-consistency
changes, 0 sha regressions vs W6, duplicate 38783e44 named, commit c0b1fab.
Countersign correction applied in W7 report commit 55c9219: T-0192 remainder
486 (511-25), T-0193 remainder 581 (670-89); top-line 166 unique and
2,910/4,828 unchanged. No push.

## Target and phases

TARGET >= 200 unique blocks including seam resolutions; a seam counts only
when the rows it unblocks are actually closed. No padding or waivers. A
precise infeasibility verdict is acceptable if S1/S2 cannot land.

- **S1 (lane D, first)**: shared Cargo.lock / native-binding change blocking
  lane D's 126 cross-crate rows. One coordinated change; document the exact
  lock diff. All lanes rebase after it lands.
- **S2 (lanes A+B, after S1)**: sequential batch leasing for shared files.
  Lease screen/page state (T-0192) and terminal cursor/selection (T-0193) in
  ordered waves instead of treating them as walls.
- **Host-gated rows**: enumerate EVERY one precisely in a dedicated table and
  file the class as a REQUEST for user re-scope ruling. Do not count, close
  or self-approve them.
- Secondary: remaining unblocked rows, priority T-0193 > T-0195 > T-0192.

## Rules

SPDX MIT + pinned Upstream @ c4b980b + date; pin read-only; 1:1 tests;
seam-first; translation not redesign; no premature optimization; zcache-fs
NEVER probed; fallback CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target;
/usr/bin/nice -n 19 /usr/bin/ionice -c 3; flock -x tasks/build.lock +
tools/snapshot.sh; fd/rg/trash/uv/bun; real timeouts; no foreign kills;
no push; no waivers/ignores/comparator/tolerance changes; 28 approved
second-ledger rows untouched. Memory gate >=3 GB workspace/test.

## Guards after each phase

cargo test --workspace, T-0300 251/251, T-0302 35/35, three unmodified
examples. Fix regressions 1:1 before the next phase.

## Parity re-gate

full-core-fuzz-parallel.py --workers 4 --no-resume into fresh
/var/cache/zstd5/w8-final* dirs + self-consistency second run. Standing
four-part audit: self-consistency, rows AND unique shas with duplicates
named, git-rev-parse lineage at citation time, sha-based regression check,
per-card counting bases.

## Deliverable

tasks/REPORT-W8.md. STOP for supervisor countersign.
