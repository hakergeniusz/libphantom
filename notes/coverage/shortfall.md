<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# Shortfall bucket ledger (W3 ruling, 2026-11-28)

Total shortfall after W2.6: **2,623** upstream test blocks (4,846 in scope minus
2,223 ported). Every block already has a per-block one-line waiver in
`notes/coverage/T-01*.md`; this ledger classifies those waivers by the kind of
work needed. Counts are derived from the cited coverage reports, which remain
the per-block source of truth.

## B1 - portable with modest seam work (2,391 blocks)

| Seam work | Blocks | Source |
|---|---:|---|
| `effects` trampolines + `semantic_failure` handler fields where no design choice is needed | 148 | `notes/coverage/T-0172.md` |
| Saved-cursor / charset / text-pen state, Kitty image state on Screen, Selection rect flags, stateful search cursors | ~400 | `notes/coverage/T-0173.md` |
| Screen accessors, hyperlink return types, RenderState row cache, cursor text-style fields | 215 | `notes/coverage/T-0174.md` |
| PageList/page pin-table and metadata bodies | 399 | `notes/coverage/T-0174.md` |
| Snapshot grid/history/terminal record codecs | 142 | `notes/coverage/T-0174.md` |
| `Screen.kitty_images`, kitty placement/animation seam types | 158 | `notes/coverage/T-0175.md` |
| C colour/selection structs, tracked pins, live-handle wrappers | 116 | `notes/coverage/T-0175.md` |
| `SemanticPrompt` conversion + missing `Charset` value + residual small seams | 813 | W1/W2/W2.5 coverage reports (config/input/font/render + earlier vt waivers) |
| **B1 total** | **2,391** | |

B1 is queued as mechanical orchestrator/body cards; no design decision is
required, only field/type additions and the tests they unlock.

## B2 - needs a design decision (214 blocks)

| Decision | Blocks | Source |
|---|---:|---|
| Allocator fault injection vs Rust OOM aborts (`FailingAllocator`) | 96 | `notes/coverage/T-0173.md`, `T-0160.md`, `T-0140.md` |
| Self-referential persistent C parser state (`ghostty_terminal_vt_write`) | 48 | `notes/coverage/T-0172.md` (highest functional priority, T-0177) |
| `semantic_failure` handler field semantics (error vs report) | 38 | `notes/coverage/T-0172.md` |
| DECRQSS lifetime plumbing | 32 | `notes/coverage/T-0173.md` |
| **B2 total** | **214** | |

Decisions are recorded in orchestrator cards; blocks are ported once the
decision is implemented. T-0177 (persistent parser state) is PRIORITY 1.

## B3 - structurally Zig-idiom-only (18 blocks)

NO WORK is done on B3. Each block gets a one-line justification and becomes
part of the structural-deviation ledger for user approval (nacre precedent).

| # | Upstream test / construct | One-line justification |
|---:|---|---|
| 1 | `terminal/paste.zig` anonymous `refAllDecls` | Zig reflection over all declarations has no Rust equivalent; behavior is covered end-to-end by stream tests. |
| 2 | `terminal/c/result.zig` C ABI reification `test Action` | Compile-time reification of C enum values is already asserted by the Rust ABI layout tests. |
| 3 | `input.zig` `refAllDecls` | Compile-smoke reflection; Rust compilation plus `phantom_util::input` tests cover the surface. |
| 4 | `input/kitty.zig` comptime resolution test | Comptime key-code resolution has no stable Rust equivalent; runtime encoder tests cover the values. |
| 5 | `unicode/main.zig` `refAllDecls` | Already mirrored by a Rust compile-smoke touch test; counted as structural twice by upstream. |
| 6 | `simd/main.zig` `refAllDecls` | Upstream reflection smoke; D11 maps it to named public-item tests. |
| 7 | `terminfo/main.zig` `refAllDecls` | Already ported as a compile-smoke test; counted as structural by upstream only. |
| 8 | `renderer.zig` `refAllDecls` | Same: compiler checks public items in Rust without a reflection test. |
| 9 | `os/main.zig` `refAllDecls` | Same. |
| 10 | `inspector/main.zig` `refAllDecls` | Same; inspector is feature-gated. |
| 11 | `crash/main.zig` `refAllDecls` | Crash reporter is a v1 exclusion (PLAN section 2). |
| 12 | `terminal/snapshot/main.zig` `refAllDecls` | Same compile-smoke pattern; snapshot codec tests cover behavior. |
| 13 | `datastruct/comptime_int_set.zig` comptime-set tests | Zig comptime integer set has no stable-Rust analog; runtime set semantics are covered. |
| 14 | `StringMap searchIterator` oniguruma-gated test | `comptime !build_options.oniguruma` + D6 excludes Oniguruma from vt core. |
| 15 | `config.zig` comptime `Key`/`Value()` tests | Zig comptime-generated config metadata maps to the Rust `CliArgs` trait. |
| 16 | `cli.zig` comptime struct reflection test | Same trait-based mapping; no Rust reflection needed. |
| 17 | `os/i18n.zig` compile-time `_()` msgid test | Zig comptime string lookup has no Rust equivalent; runtime message tests cover it. |
| 18 | `terminal/Window` @hasDecl Linux warmup guard | Compile-time declaration probes are replaced by Rust `cfg` compilation. |
| **B3 total** | **18** | structural-deviation ledger, submit for user approval |

## Recomputed gate

Approved denominator = 4,846 - 18 (B3) = **4,828**.
Current ported = 2,223 / 4,828 = **46.0%**.
90% requires 4,346 blocks, so closing B1 (2,391) and B2 (214) yields
4,828 / 4,828 = 100% of the approved denominator (subject to each card's
fresh-waiver audit).

## W3 update (2026-11-28, REPORT-W3)

| Bucket | Initial | Closed in W3 | Remaining | Where |
|---|---:|---:|---:|---|
| B1 | 2,391 | 139 | 2,252 | T-0180 57, T-0181 22, T-0182 23, T-0183 37; remainder precisely waived in the T-0172/0173/0174/0175/0181/0182/0183 coverage reports |
| B2 | 214 | 6 | 208 | T-0184 recorded 3 decisions and ported 6 blocks; remaining fault-injection/DECRQSS blocks have fresh one-line waivers in T-0184 |
| B3 | 18 | 0 | 18 | structural-deviation ledger above, submitted for user approval; NO work done |

Approved denominator remains 4,828 (4,846 minus 18 B3). Ported after W3:
2,223 + 145 = **2,368 / 4,828 = 49.0%**. 90% gate requires 4,346 blocks, so
1,978 blocks remain before the gate passes.

## shortfall.md v2 (W3.5, 2026-11-28)

### B3 ledger RULING (recorded, not re-argued)

All 18 B3 items above are **APPROVED 2026-11-28** as the structural-deviation
ledger (nacre precedent). Condition: item 2 (`c/result.zig` C ABI reification)
and item 4 (`input/kitty.zig` comptime resolution) assert real C-ABI/key-code
values; their compensating Rust tests (`notes/coverage/T-0204.md` ABI layout
tests, `phantom_util::input` kitty encoder tests) must stay green in every phase
gate. If a compensating test is ever removed, that item's approval lapses and
the block returns to the queue.

### B1 v2: waiving is not allowed

The 2,252 remaining B1 blocks are NOT waived. They are QUEUED work in
dependency order (denominator stays 4,828; 90% gate stays 4,346):

| Card | B1 area | Queued blocks | Source waivers |
|---|---|---:|---|
| T-0192 | vt dispatch/effects/charset residual | 542 | T-0172/T-0173/T-0180 fresh waivers |
| T-0193 | Screen/Page/snapshot residual | 756 | T-0174/T-0181 fresh waivers |
| T-0194 | kitty/C live-handle residual | 274 | T-0175/T-0182 fresh waivers |
| T-0195 | config/input/font/render residual | 680 | T-0183 re-bucketed blocks |
| | **Total queued** | **2,252** | |

B3 escalation proposals from B1: **0**. Every B1 block is portable with modest
seam work by definition; none needs structural-deviation approval. W4 will
execute T-0192..T-0195 toward the 90% gate after W3.5 closes.

## W3.5 update (2026-11-28)

Seam cards T-0186..T-0191 plus T-0196/T-0197 closed six fuzz blockers with
32 new upstream test blocks (T-0187 11, T-0188 2, T-0189 4, T-0190 13,
T-0191 2; T-0186 added a pinning test, no new upstream block). B1 closed in W3.5:
32 -> remaining 2,220. B2 remains 208; B3 remains 18 APPROVED.
Ported on the 4,828 approved denominator: 2,223 + 145 (W3) + 32 (W3.5) =
2,400 / 4,828 = 49.7%. The 90% gate (4,346) still requires the W4 B1 cards.
