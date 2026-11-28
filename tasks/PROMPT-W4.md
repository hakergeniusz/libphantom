<!-- Paste-ready orchestrator prompt for libphantom phase W4 (parity-completion + bulk B1 porting), decided 2026-11-28 after REPORT-W35 acceptance. -->

Phase W4: decomposition-driven parity completion and the B1 queue toward the
90% gate. REPORT-W35 is ACCEPTED as executed (identical 90 -> 1,948, all 1,262
panics retired, zero comparator leniency, guards green). "Accept current parity
state" is REJECTED as an option: a diff in IMPLEMENTED behavior is a parity bug
to fix, not an approvable deviation. W4 is approved with the structure below.
Branch feat/libphantom-port continues; local commits fine; NO push without
explicit user approval.

1. T-0320 - decompose the T-0310 residuals FIRST (this orders everything else):
   For each of the 2,078 diff inputs (sha-keyed, results.json) and the 8 oracle
   timeouts, attribute a root cause in notes/parity/t0310-decomposition.md:
   - IMPLEMENTED-DIVERGENCE: both cores run the relevant body and still differ.
     These are parity bugs -> fix immediately, highest priority.
   - BLOCKED-ON-QUEUED-FUNCTION: the diff traces to a body that is not yet
     ported (e.g. Kitty graphics_exec). Route to the owning queue card.
   - ORACLE-LIMITED: Zig dumper timeout. Re-run these 8 once with a 600 s
     budget. If the oracle still cannot finish, record the class with the
     reason (never silently skipped; not gate-fatal).
   Deliverable: a bucket -> count -> owning card table. Verify the KITTY
   attribution: every K-record diff should trace to graphics_exec deferral;
   any Kitty diff on an input WITHOUT graphics sequences is a real state bug -
   separate parity card.

2. T-0321 - decompose the B2 remainder (208 blocks):
   Split into (a) implementable under the recorded decisions -> queue cards,
   and (b) structurally deviating under a recorded decision (e.g. allocator
   fault injection vs Rust OOM aborts) -> SECOND structural-deviation ledger
   (B3 style, one-line justifications + compensating evidence) submitted for
   USER approval. No waivers, no limbo. Update shortfall.md v3.

3. W4 bulk queue - draft and execute T-0192..T-0195 properly:
   They are currently single QUEUE.jsonl entries; draft real cards from the
   shortfall.md B1 rows (seam work, block counts, per-block lists, dependency
   order). Execution priority:
   a. parity bugs from T-0320 (implemented-divergence),
   b. Kitty execution seam (T-0175 family) - likely closes the KITTY bucket,
      the largest single residual (~1,004 of 2,078),
   c. remaining B1 rows in dependency order toward 90% (4,346 of 4,828;
      the current queue + B2-queue suffices arithmetically if fully executed).

4. Gate redefinition for W4 (steady-state, replaces "all 4,034 identical"):
   T-0310 passes when EVERY residual diff is attributed - to a queued card
   (closes when the body lands), an approved deviation, or the oracle-limited
   class - and implemented-behavior divergence is ZERO. Re-run the full
   T-0310 at phase end; after every batch run the regression guards
   (T-0300 251/251, T-0302 35/35, three examples exit 0, workspace green -
   floor now 2,428 passed).

5. Acceptance for W4: T-0310 zero unexplained diffs; B1 queue empty (closed or
   escalated); B2 decomposed with the second ledger submitted; coverage >= 90%
   of 4,828 or the precise documented remainder; provenance clean; workspace
   green. The second approval ledger is a REQUEST - do not self-approve.

RULES: all standing rules - pinned upstream oracle, SPDX on every new file,
snapshot before authoritative runs, memory gate (>=3 GB workspace, >=2 GB
single-crate incremental, wait in slices rather than skipping), flock +
nice -n 19 ionice -c 3, never touch /mnt/bad-computer, never kill foreign
processes, timeouts everywhere, no push.

REPORT: tasks/REPORT-W4.md - decomposition table, per-card status, T-0310
final numbers under the redefined gate, coverage on the 4,828 denominator,
second-ledger proposal list for user approval.
