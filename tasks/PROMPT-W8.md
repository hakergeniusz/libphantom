<!-- SPDX-License-Identifier: MIT -->
<!-- Standing autonomy grant: W8 and onward. Supervisor countersigns from disk. -->

# PROMPT-W8 — standing autonomous operation (libphantom)

Date: 2026-11-29. W7 COUNTERSIGNED (parity 2,590/1,444, 0 self-consistency
changes, 0 sha regressions vs W6, duplicate 38783e44 named, c0b1fab); the
W7 book correction is already applied in 55c9219 (T-0192 486, T-0193 581;
top-line 166 unique and 2,910/4,828 unchanged).

The supervisor no longer countersigns from pasted reports; it verifies the
repo on disk at next contact. Therefore: **do not STOP for countersignature
between phases.** Work the backlog below in order, lanes in parallel inside
a wave, and after every phase leave a countersign-ready state: REPORT +
evidence + ledgers + `tasks/QUEUE.md` updated, all committed locally,
guards green, workspace clean. The supervisor will revert any state that
violates these rules — honesty and gates are cheaper than speed without them.

## Non-negotiable standing rules

- Upstream pin `c4b980bff796ec248a395241593779c5bfa08a29`; `./upstream`
  read-only, never rebased. Ports carry 1:1 upstream tests; no `#[ignore]`,
  no waivers, no comparator/dump/tolerance changes, no padding.
- Authoritative gate: `tools/full-core-fuzz-parallel.py --workers 4
  --no-resume`. Standing audit format: self-consistency second fresh run
  with 0 classification changes; rows AND unique sha256s with duplicates
  named; run lineage via `git rev-parse` at citation time; per-card
  counting bases; binary mtime; sha-based regression checks.
- Second ledger (28 APPROVED rows) stays APPROVED, not reopened. New
  failing items are recorded ONLY in the marked section
  **"PENDING-SUPERVISOR (autonomous staging)"** with evidence links; never
  silently counted.
- Host-gated rows (CoreText/Metal/Oniguruma/native PNG/shm): enumerate
  precisely in a dedicated table, park as PENDING-SUPERVISOR with a one-page
  re-scope REQUEST summary; never counted, never closed, never self-approved.
- No push, ever (the repo has no remote; keep it that way).
- Host rules: `/usr/bin/nice -n 19` + `/usr/bin/ionice -c 3`, memory gate,
  max 2 heavy builds, fallback CARGO target dir, flock slot leases, no
  gdm/gnome-shell/logind/swap/timeshift ops, never kill foreign processes,
  no sudo, no reboots; `fd`, `rg`, `trash`; zcache-fs and nacre paths are
  never probed.
- Conventional Commits + `Assisted-by: ZCode` trailer.

## Backlog (in order; never start a wave while the previous is red)

TARGET W8: >= 200 unique blocks including seam resolutions; a seam counts
only when the rows it unblocks are actually closed. No padding or waivers.
A precise infeasibility verdict is acceptable if S1/S2 cannot land — then
move on to W9 with the verdict documented.

1. **W8-S1 (lane D, first)**: shared `Cargo.lock` / native-binding change
   blocking lane D's 126 cross-crate rows. One coordinated change; document
   the exact lock diff. All lanes rebase after it lands.
2. **W8-S2 (lanes A+B, after S1)**: sequential batch leasing for shared
   files — screen/page state (T-0192) and terminal cursor/selection
   (T-0193) leased in ordered waves instead of treated as walls.
3. **Host-gated enumeration** per the rule above.
4. **Secondary W8**: remaining unblocked rows, priority T-0193 > T-0195 >
   T-0192, same wave format (guards green after every batch).
5. **W9+ porting waves** on remaining unblocked rows, same priority and
   format, parity gate PASS with 0 sha regressions at every phase end,
   UNTIL EITHER coverage reaches the 90% gate (4,346 of 4,828) OR every
   remaining row is classified (closed / PENDING-SUPERVISOR / host-gated /
   oracle-limited / seam-blocked-with-plan). Then write the final state
   report and stop in a green state.
6. **Reporting**: `tasks/REPORT-W8.md` (and W9+ likewise) per phase;
   append to `tasks/QUEUE.md` (rulings needed, staged items, anomalies);
   everything committed locally.
