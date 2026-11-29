<!-- SPDX-License-Identifier: MIT -->
<!-- Upstream pin c4b980bff796ec248a395241593779c5bfa08a29 -->

# W6 execution prompt (queue-to-90% push, continued)

Date: 2026-11-29. Countersigned W5 state: 2,673 / 4,828 = 55.4%; gate 4,346;
shortfall 1,673 card-owned blocks. No push. Standing rules unchanged.

## Priority order

1. T-0193 (705 rows) and T-0195 (592 rows) together are 78% of the shortfall.
2. T-0192 (528), then T-0194 (189).
3. Small B2 remainders: T-0322 8, T-0323 38, T-0324 24, T-0325 20, T-0326 28.

## Wave 1 ownership (parallel)

| Batch | Cards | Exclusive files |
|---|---|---|
| B | T-0193 | `port/phantom-vt/src/screen*`, `port/phantom-vt/src/page*` |
| D | T-0195 | `port/phantom-core/**`, `port/phantom-font/**`, `port/phantom-render/**`, `port/phantom-termio/**`, `port/phantom-util/**`, `port/phantom-cli/**` |

Later waves take T-0192/T-0323..T-0326 (`terminal*`, `stream*`) and
T-0194/T-0326 (`kitty*`, `c*`).

## Rules (all waves)

Provenance SPDX MIT + pinned `Upstream:` + date; pin never rebased; tests 1:1;
seam-first (signature changes need an orchestrator card); translation not
redesign; no premature optimization; zcache-fs MUST NOT be probed; fallback
`CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`; `/usr/bin/nice -n 19
/usr/bin/ionice -c 3`; `flock -x tasks/build.lock` + `tools/snapshot.sh`;
fd/rg/trash/uv/bun; real timeouts; no GUI/host/display/logind/swap ops;
no foreign-process kills; no commit/push from agents (orchestrator commits).
Memory gate: >=3 GB workspace/test, >=2 GB single-crate; below that write code
only. The 28 APPROVED second-ledger rows stay approved and are not reopened.
Host-gated CoreText/Metal/Oniguruma/native PNG/shm rows stay escalated with
fresh one-line reasons, never silently skipped. No waivers, no comparator or
dump-contract changes.

## Guards after every batch

`cd port && cargo test --workspace` (floor 2,685 passed / 0 failed / 46
ignored), T-0300 251/251, T-0302 35/35, three unmodified C examples exit 0.
A regressed guard must be fixed 1:1 before the next batch (W5 `ea572ce`
precedent).

## Parity re-gate

Fresh `/var/cache/zstd5/w6-final*` dirs with the recorded authoritative
parallel driver (`full-core-fuzz-parallel.py --workers 4 --no-resume
--timeout 600`), never the superseded sequential requirement. Record lineage
(snapshot commit + binary mtime per dir), rows AND unique shas with duplicate
inputs named, sha-based regression check, zero comparator/dump/tolerance
changes. W5's four audit requirements are the standing gate format.

## Deliverable

`tasks/REPORT-W6.md` with coverage on 4,828, gate table, batch counts,
guards and any new deviation requests (PROPOSALS ONLY, never self-approved).
STOP after saving; supervisor countersigns before W6 is declared done.
