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
## shortfall.md v3 (W4, 2026-11-28, T-0321) - clean (a)/(b) split

This section **supersedes the classification** of the W3 B2 ledger; it does not
renumber the approved denominator or the gate. Denominator stays **4,828**
(4,846 minus the 18 APPROVED B3 items); the 90% gate stays **4,346** blocks.
Ported stays **2,400 / 4,828 (49.7%)** until a card actually ports a block.
B1 remains **2,220** queued in T-0192..T-0195; B3 remains 18 approved; NO block
is waived or left in limbo by this card.

### Accounting (all 208 W3 ledger rows, no waiver, no silent drop)

| W3 B2 row group | Rows | Ported by T-0184 | Remaining | Disposition |
|---|---:|---:|---:|---|
| Allocator fault injection | 96 | 0 (5 older blocks already ported, pre-ledger) | 96 | 68 -> (a) T-0322/T-0323; 28 -> (b) second ledger |
| `semantic_failure` | 38 | 1 | 37 | -> (a) T-0324 (13 unique keyword blocks + 24 ledger rows re-counted from T-0172 effects/flag waivers) |
| DECRQSS lifetime | 32 | 5 | 27 | -> (a) T-0325 (7 unique keyword blocks + 20 ledger rows re-counted from T-0100 and T-0163f) |
| Persistent C parser state | 48 | 0 (T-0177 implemented the decision; 3 new Rust tests, not upstream blocks) | 48 | -> (a) T-0326 |
| **B2 total** | **214** | **6** | **208** | **(a) 180 rows / (b) 28 rows** |

The W3 counts are aggregate waiver rows, not a partition of unique upstream
blocks (T-0184 already proved this for the 38 and 32 rows). v3 keeps every row:
116 unique unported keyword blocks (96 allocator + 13 semantic + 7 DECRQSS)
plus 92 legacy rows (24 + 20 re-counted rows and 48 parser-state rows) are all
assigned below. Rows shared between buckets are labelled as such, which is why
`37 + 27 + 48 + 96 = 208` ledger rows but fewer unique upstream tests. Nothing
is silently skipped and nothing is counted twice as new work.

### (a) Implementable under the recorded decisions - 180 rows, dependency order

| Card (proposed) | Rows | Content | Decision applied | Deps |
|---|---:|---|---|---|
| T-0322 | 30 | Non-terminal A2 allocator fault rows (config, datastruct, font, input, renderer, termio, cli ssh-cache) | W3-B2 D1: explicit `Result` / `try_reserve_exact` seams + named `#[cfg(test)]` fail points; no global allocator | T-0195 |
| T-0323 | 38 | Terminal A2 allocator fault rows (Page, stream, snapshot, search, kitty, tmux, osc) | W3-B2 D1, same rule | T-0192, T-0193, T-0194 |
| T-0324 | 37 | `semantic_failure` rows: response delivery via `Effects.write_pty` and Kitty clipboard/query paths | W3-B2 D2: sticky diagnostic coexists with `Result`; no error swallowed silently | T-0192, T-0194 |
| T-0325 | 27 | DECRQSS rows: continuation/DCS split state and response delivery | W3-B2 D3: buffer owns slice, fixed request buffer, no self-reference | T-0192, T-0194, T-0324 (shared effects seam) |
| T-0326 | 48 | Persistent parser / continuation / C-effect trampoline rows | T-0177 decision (already implemented): `RefCell<VtParserState>` in opaque handle; no C ABI change | T-0177 (done), T-0192, T-0197 |

Seam-first: all five cards fill bodies and add only test-only fail points inside
bodies that already return `Result`. Any cross-crate public signature change is
a separate orchestrator card, not part of T-0322..T-0326. Tests are 1:1 with
the upstream blocks named in the appendices; no `#[ignore]` except upstream
`SkipZigTest`/platform gates. No premature optimization.

#### Appendix A1 - 68 A2 allocator rows routable to an explicit fallible seam

A2 means the owning Rust model already covers the non-injected path and exposes
`LimitedAllocator::alloc` / `try_reserve_exact` or already returns `Result`; a
named test-only fail point can be added without a global fault allocator. The
keyword scan also picked up a few ordinary tests (e.g. `key_mods.zig:169`,
`osc.zig:296`, `style.zig:1143`): these need a plain 1:1 port, not a fail point.

T-0322 - non-terminal A2 (30 rows):

| # | Upstream block | Code |
|---:|---|---|
| 1 | src/config/Config.zig:5658 | A2 |
| 2 | src/config/Config.zig:5894 | A2 |
| 3 | src/config/Config.zig:6041 | A2 |
| 4 | src/config/Config.zig:6495 | A2 |
| 5 | src/config/Config.zig:6621 | A2 |
| 6 | src/config/Config.zig:8190 | A2 |
| 7 | src/config/Config.zig:8463 | A2 |
| 8 | src/config/Config.zig:8778 | A2 |
| 9 | src/config/Config.zig:9246 | A2 |
| 10 | src/config/Config.zig:9495 | A2 |
| 11 | src/config/Config.zig:10113 | A2 |
| 12 | src/config/Config.zig:10233 | A2 |
| 13 | src/config/path.zig:346 | A2 |
| 14 | src/datastruct/circ_buf.zig:333 | A2 |
| 15 | src/datastruct/circ_buf.zig:804 | A2 |
| 16 | src/datastruct/circ_buf.zig:931 | A2 |
| 17 | src/datastruct/circ_buf.zig:943 | A2 |
| 18 | src/datastruct/untouched_pool.zig:240 | A2 |
| 19 | src/font/Atlas.zig:780 | A2 |
| 20 | src/font/Atlas.zig:826 | A2 |
| 21 | src/font/Atlas.zig:840 | A2 |
| 22 | src/font/Atlas.zig:858 | A2 |
| 23 | src/font/SharedGrid.zig:692 | A2 |
| 24 | src/font/SharedGrid.zig:740 | A2 |
| 25 | src/input/Binding.zig:1101 | A2 |
| 26 | src/input/key_mods.zig:169 | A2 |
| 27 | src/renderer/link.zig:278 | A2 |
| 28 | src/termio/Exec.zig:2311 | A2 |
| 29 | src/cli/ssh-cache/DiskCache.zig:697 | A2 |
| 30 | src/cli/ssh-cache/DiskCache.zig:746 | A2 |

T-0323 - terminal A2 (38 rows):

| # | Upstream block | Code |
|---:|---|---|
| 1 | src/terminal/bitmap_allocator.zig:537 | A2 |
| 2 | src/terminal/bitmap_allocator.zig:740 | A2 |
| 3 | src/terminal/color.zig:1125 | A2 |
| 4 | src/terminal/hash_map.zig:1157 | A2 |
| 5 | src/terminal/hash_map.zig:1354 | A2 |
| 6 | src/terminal/hash_map.zig:1704 | A2 |
| 7 | src/terminal/osc.zig:296 | A2 |
| 8 | src/terminal/page.zig:3343 | A2 |
| 9 | src/terminal/page.zig:3351 | A2 |
| 10 | src/terminal/page.zig:5082 | A2 |
| 11 | src/terminal/page.zig:5384 | A2 |
| 12 | src/terminal/page.zig:5428 | A2 |
| 13 | src/terminal/ref_counted_set.zig:988 | A2 |
| 14 | src/terminal/render.zig:6059 | A2 |
| 15 | src/terminal/stream.zig:7141 | A2 |
| 16 | src/terminal/stream.zig:7543 | A2 |
| 17 | src/terminal/stream_continuation.zig:789 | A2 |
| 18 | src/terminal/stream_terminal.zig:2735 | A2 |
| 19 | src/terminal/stream_terminal.zig:2838 | A2 |
| 20 | src/terminal/stream_terminal.zig:4618 | A2 |
| 21 | src/terminal/stream_terminal.zig:5539 | A2 |
| 22 | src/terminal/style.zig:1143 | A2 |
| 23 | src/terminal/c/paste.zig:511 | A2 |
| 24 | src/terminal/c/snapshot.zig:1349 | A2 |
| 25 | src/terminal/kitty/graphics_command.zig:1305 | A2 |
| 26 | src/terminal/kitty/graphics_image.zig:2165 | A2 |
| 27 | src/terminal/kitty/graphics_storage.zig:2443 | A2 |
| 28 | src/terminal/search/screen.zig:1867 | A2 |
| 29 | src/terminal/search/screen.zig:1914 | A2 |
| 30 | src/terminal/search/viewport.zig:301 | A2 |
| 31 | src/terminal/snapshot/continuation.zig:266 | A2 |
| 32 | src/terminal/snapshot/screen.zig:2335 | A2 |
| 33 | src/terminal/snapshot/screen.zig:2423 | A2 |
| 34 | src/terminal/snapshot/snapshot.zig:2189 | A2 |
| 35 | src/terminal/snapshot/terminal.zig:1797 | A2 |
| 36 | src/terminal/tmux/control.zig:730 | A2 |
| 37 | src/terminal/osc/parsers/unknown.zig:275 | A2 |
| 38 | src/terminal/osc/parsers/unknown.zig:286 | A2 |

#### Appendix A2 - 37 `semantic_failure` rows (T-0324)

Unique keyword blocks (13, from T-0184 appendix B, minus the ported block):

| # | Upstream block | Fresh one-line reason (T-0184) |
|---:|---|---|
| 1 | src/terminal/stream_terminal.zig:3098 | E1: response delivery needs the `Effects.write_pty` callback path; the Rust pump returns `Result` and has no handler-local response sink for this block (T-0172 E1). |
| 2 | src/terminal/stream_terminal.zig:3160 | E1: response delivery needs the `Effects.write_pty` callback path; the Rust pump returns `Result` and has no handler-local response sink for this block (T-0172 E1). |
| 3 | src/terminal/stream_terminal.zig:3175 | E1: response delivery needs the `Effects.write_pty` callback path; the Rust pump returns `Result` and has no handler-local response sink for this block (T-0172 E1). |
| 4 | src/terminal/stream_terminal.zig:3241 | E1: response delivery needs the `Effects.write_pty` callback path; the Rust pump returns `Result` and has no handler-local response sink for this block (T-0172 E1). |
| 5 | src/terminal/stream_terminal.zig:3257 | E1: response delivery needs the `Effects.write_pty` callback path; the Rust pump returns `Result` and has no handler-local response sink for this block (T-0172 E1). |
| 6 | src/terminal/stream_terminal.zig:3428 | E1: query/report actions have no `Effects.write_pty` trampoline on `TerminalHandler`; no response is generated, so the `!semantic_failure` assertion is vacuous. |
| 7 | src/terminal/stream_terminal.zig:4618 | D1: `TerminalHandler` has no Kitty clipboard transaction/grant state and no clipboard effect callback; the `!semantic_failure` assertion cannot be exercised. |
| 8 | src/terminal/stream_terminal.zig:5257 | D1: `TerminalHandler` has no Kitty clipboard transaction/grant state and no clipboard effect callback; the `!semantic_failure` assertion cannot be exercised. |
| 9 | src/terminal/stream_terminal.zig:5317 | D1: `TerminalHandler` has no Kitty clipboard transaction/grant state and no clipboard effect callback; the `!semantic_failure` assertion cannot be exercised. |
| 10 | src/terminal/stream_terminal.zig:5394 | D1: `TerminalHandler` has no Kitty clipboard transaction/grant state and no clipboard effect callback; the `!semantic_failure` assertion cannot be exercised. |
| 11 | src/terminal/stream_terminal.zig:5431 | D1: `TerminalHandler` has no Kitty clipboard transaction/grant state and no clipboard effect callback; the `!semantic_failure` assertion cannot be exercised. |
| 12 | src/terminal/stream_terminal.zig:5492 | D1: `TerminalHandler` has no Kitty clipboard transaction/grant state and no clipboard effect callback; the `!semantic_failure` assertion cannot be exercised. |
| 13 | src/terminal/stream_terminal.zig:5539 | D1: `TerminalHandler` has no Kitty clipboard transaction/grant state and no clipboard effect callback; the `!semantic_failure` assertion cannot be exercised. |

Ledger-only rows (24, re-counted from T-0172 E1/D1/E2 waiver rows; exact
report line and upstream block identified). These are already-owned effects or
clipboard bodies; T-0324 ports them once each when the effects seam lands.

| # | Source row | Reconciliation |
|---:|---|---|
| 1 | T-0172.md:2735 (upstream stream_terminal.zig:2735, `resize failure preserves terminal state and does not write`, E1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 2 | T-0172.md:3241 (upstream stream_terminal.zig:3241, `XTGETTCAP without write effect is ignored`, E1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 3 | T-0172.md:3428 (upstream stream_terminal.zig:3428, `ignores query actions`, E2) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 4 | T-0172.md:4046 (upstream stream_terminal.zig:4046, `resize_window without effect`, E1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 5 | T-0172.md:4892 (upstream stream_terminal.zig:4892, `kitty clipboard write without clipboard effect responds ENOSYS`, D1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 6 | T-0172.md:4919 (upstream stream_terminal.zig:4919, `kitty clipboard read without effect is denied with EPERM`, D1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 7 | T-0172.md:5317 (upstream stream_terminal.zig:5317, `kitty clipboard invalid write packets abort with EINVAL`, D1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 8 | T-0172.md:5362 (upstream stream_terminal.zig:5362, `kitty clipboard invalid read text does not abort a write`, D1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 9 | T-0172.md:5394 (upstream stream_terminal.zig:5394, `kitty clipboard oversized text write aborts with EFBIG`, D1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 10 | T-0172.md:5431 (upstream stream_terminal.zig:5431, `kitty clipboard invalid wdata chunk aborts with EINVAL`, D1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 11 | T-0172.md:5492 (upstream stream_terminal.zig:5492, `kitty clipboard unpadded wdata stream aborts at commit`, D1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 12 | T-0172.md:5571 (upstream stream_terminal.zig:5571, `kitty clipboard without write_pty still commits writes`, D1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 13 | T-0172.md:5988 (upstream stream_terminal.zig:5988, `mode 2048 enable reports current geometry and disable is silent`, E1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 14 | T-0172.md:6163 (upstream stream_terminal.zig:6163, `size report no effect callback`, E1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 15 | T-0172.md:6296 (upstream stream_terminal.zig:6296, `XTCHECKSUM ignored without xt checksum report`, E1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 16 | T-0172.md:6308 (upstream stream_terminal.zig:6308, `enquiry no effect`, E1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 17 | T-0172.md:6588 (upstream stream_terminal.zig:6588, `device status: color scheme without callback`, E1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 18 | T-0172.md:6876 (upstream stream_terminal.zig:6876, `kitty graphics APC cancelled or aborted is discarded`, D1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 19 | T-0172.md:7051 (upstream stream_terminal.zig:7051, `kitty dnd: ignored without drop effect`, D1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 20 | T-0172.md:7175 (upstream stream_terminal.zig:7175, `kitty dnd: state updates work without write_pty effect`, D1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 21 | T-0172.md:7401 (upstream stream_terminal.zig:7401, `paste: unsafe text is refused unless allowed`, E1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 22 | T-0172.md:7637 (upstream stream_terminal.zig:7637, `paste: reader failure writes nothing`, E1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 23 | T-0172.md:7794 (upstream stream_terminal.zig:7794, `paste: mode 5522 without clipboard_read pastes text`, E1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |
| 24 | T-0172.md:7836 (upstream stream_terminal.zig:7836, `paste: mode 5522 without entropy fails and records no grant`, E1) | counted once for effects and once for the sticky flag in the W3 ledger; no new upstream block |

#### Appendix A3 - 27 DECRQSS rows (T-0325)

Unique keyword blocks (7, from T-0184 appendix C, minus the 5 ported blocks):

| # | Upstream block | Fresh one-line reason (T-0184) |
|---:|---|---|
| 1 | src/terminal/stream.zig:6721 | C1: block drives continuation/parser split state across DCS boundaries; `Stream` parser state is owned by the C wrapper (`T-0177`) and no Rust test seam exposes it for this DECRQSS-specific assertion. |
| 2 | src/terminal/stream.zig:7580 | C1: block drives continuation/parser split state across DCS boundaries; `Stream` parser state is owned by the C wrapper (`T-0177`) and no Rust test seam exposes it for this DECRQSS-specific assertion. |
| 3 | src/terminal/stream_terminal.zig:3098 | E1: needs `Effects.write_pty` delivery through `TerminalHandler`; the Rust DCS pump currently exposes no write effect for this block (T-0172 E1). |
| 4 | src/terminal/stream_terminal.zig:3160 | E1: needs `Effects.write_pty` delivery through `TerminalHandler`; the Rust DCS pump currently exposes no write effect for this block (T-0172 E1). |
| 5 | src/terminal/c/snapshot.zig:1159 | C1: block drives continuation/parser split state across DCS boundaries; `Stream` parser state is owned by the C wrapper (`T-0177`) and no Rust test seam exposes it for this DECRQSS-specific assertion. |
| 6 | src/terminal/c/terminal.zig:5241 | E1: needs `Effects.write_pty` delivery through `TerminalHandler`; the Rust DCS pump currently exposes no write effect for this block (T-0172 E1). |
| 7 | src/terminal/snapshot/snapshot.zig:1546 | C1: block drives continuation/parser split state across DCS boundaries; `Stream` parser state is owned by the C wrapper (`T-0177`) and no Rust test seam exposes it for this DECRQSS-specific assertion. |

Ledger-only rows (20): T-0100's 10-block `dcs.zig` waiver group and T-0163f's
`printAttributes`/attribute family. Exact rows:

| # | Source row | Reconciliation |
|---:|---|---|
| 1 | T-0100 dcs.zig group: `unknown DCS command` | 10-block DCS waiver group re-counted in the DECRQSS ledger (4 already ported by T-0184; 6 remain) |
| 2 | T-0100 dcs.zig group: `XTGETTCAP command` | 10-block DCS waiver group re-counted in the DECRQSS ledger (4 already ported by T-0184; 6 remain) |
| 3 | T-0100 dcs.zig group: `XTGETTCAP mixed case` | 10-block DCS waiver group re-counted in the DECRQSS ledger (4 already ported by T-0184; 6 remain) |
| 4 | T-0100 dcs.zig group: `XTGETTCAP command multiple keys` | 10-block DCS waiver group re-counted in the DECRQSS ledger (4 already ported by T-0184; 6 remain) |
| 5 | T-0100 dcs.zig group: `XTGETTCAP command invalid data` | 10-block DCS waiver group re-counted in the DECRQSS ledger (4 already ported by T-0184; 6 remain) |
| 6 | T-0100 dcs.zig group: `DECRQSS command` | 10-block DCS waiver group re-counted in the DECRQSS ledger (4 already ported by T-0184; 6 remain) |
| 7 | T-0100 dcs.zig group: `DECRQSS invalid command` | 10-block DCS waiver group re-counted in the DECRQSS ledger (4 already ported by T-0184; 6 remain) |
| 8 | T-0100 dcs.zig group: `DECRQSS response encoding` | 10-block DCS waiver group re-counted in the DECRQSS ledger (4 already ported by T-0184; 6 remain) |
| 9 | T-0100 dcs.zig group: `DECRQSS largest response fits fixed buffer` | 10-block DCS waiver group re-counted in the DECRQSS ledger (4 already ported by T-0184; 6 remain) |
| 10 | T-0100 dcs.zig group: `tmux enter and implicit exit` | 10-block DCS waiver group re-counted in the DECRQSS ledger (4 already ported by T-0184; 6 remain) |
| 11 | T-0163f.md line 16130: `Terminal: printSliceAscii matches printSlice` (Terminal.zig) | printAttributes/attribute family re-counted in the DECRQSS ledger |
| 12 | T-0163f.md line 16909: `Terminal: printSlice styled mixed width onto a new page mid-slice` (Terminal.zig) | printAttributes/attribute family re-counted in the DECRQSS ledger |
| 13 | T-0163f.md line 17104: `Terminal: printAttributes` (Terminal.zig) | printAttributes/attribute family re-counted in the DECRQSS ledger |
| 14 | T-0163f.md line 17220: `Terminal: blank bit with colored blank cells` (Terminal.zig) | printAttributes/attribute family re-counted in the DECRQSS ledger |
| 15 | T-0163f.md line 17356: `Terminal: eraseChars on a blank row keeps it blank` (Terminal.zig) | printAttributes/attribute family re-counted in the DECRQSS ledger |
| 16 | T-0163f.md line 17373: `Terminal: protected erases on a blank row keep it blank` (Terminal.zig) | printAttributes/attribute family re-counted in the DECRQSS ledger |
| 17 | T-0163f.md line 17420: `Terminal: eraseDisplay erase below preserves SGR bg` (Terminal.zig) | printAttributes/attribute family re-counted in the DECRQSS ledger |
| 18 | T-0163f.md line 17508: `Terminal: eraseDisplay below protected attributes ignored with dec most recent` (Terminal.zig) | printAttributes/attribute family re-counted in the DECRQSS ledger |
| 19 | T-0163f.md line 17610: `Terminal: eraseDisplay erase above preserves SGR bg` (Terminal.zig) | printAttributes/attribute family re-counted in the DECRQSS ledger |
| 20 | T-0163f.md line 17865: `Terminal: eraseDisplay complete preserves cursor` (Terminal.zig) | printAttributes/attribute family re-counted in the DECRQSS ledger |

#### Appendix A4 - 48 persistent parser-state rows (T-0326)

Exact re-bucketing of the W3 48-row group from `notes/coverage/T-0165.md`:
6 continuation-export + 15 VT-write/parser + the first 27 C-callback-effect
rows in that report's order. The remaining 12 C-effect rows stay with the B1
kitty/C card T-0194 and are not in this B2 bucket.

| # | Upstream block (T-0165 waiver name) |
|---:|---|
| 1 | continuation option and data |
| 2 | continuation buffer and allocator export exact suffix |
| 3 | continuation export tracks split UTF-8 |
| 4 | continuation callback writer reports success and failure |
| 5 | continuation runtime reconfiguration recovers safely |
| 6 | continuation internal allocation and restoration |
| 7 | vt_write |
| 8 | vt_write_until ground stops at the first ground byte |
| 9 | vt_write_until ground handles UTF-8 and abort boundaries |
| 10 | vt_write_until invokes effects only for consumed input |
| 11 | vt_write_until result contract |
| 12 | vt_write_until kitty apc start and end |
| 13 | vt_write_until split introducer |
| 14 | vt_write_until c1 introducer |
| 15 | vt_write_until string end that reaches ground |
| 16 | vt_write_until sos and pm report as apc |
| 17 | vt_write_until osc start and bel end |
| 18 | vt_write_until dcs start and end |
| 19 | vt_write_until string end that is also a string start |
| 20 | vt_write split escape sequence |
| 21 | vt_write split combining mark after base at right edge |
| 22 | set write_pty callback DECRQM |
| 23 | write_pty receives DECRQSS response |
| 24 | write_pty receives OSC color query response |
| 25 | set write_pty without callback ignores queries |
| 26 | set write_pty null clears callback |
| 27 | set bell callback |
| 28 | bell without callback is silent |
| 29 | set enquiry callback |
| 30 | enquiry without callback is silent |
| 31 | set xtversion callback |
| 32 | xtversion without callback reports default |
| 33 | set terminfo_name option |
| 34 | set title_changed callback |
| 35 | set render_hold callback |
| 36 | title_changed without callback is silent |
| 37 | kitty_image_medium_temp_file empty output |
| 38 | set desktop_notification callback |
| 39 | set resize_window callback |
| 40 | set progress_report callback |
| 41 | set program_status callback |
| 42 | set semantic_prompt callback |
| 43 | set reset callback |
| 44 | set unknown_sequence callback |
| 45 | set pwd_changed callback |
| 46 | set clipboard_write callback |
| 47 | clipboard_write without callback is unsupported and silent |
| 48 | kitty clipboard write via C effects |

### (b) Structurally deviating under a recorded decision - 28 rows

These are the A1 allocator rows: the `FailingAllocator.fail_index` branch is
unrepresentable on the thin Rust seam because `Vec` growth is infallible and
`terminal::Allocator` is a zero-sized stand-in (W3-B2 D1). They are **not
waived**: they were proposed to `notes/coverage/second-ledger.md` and
**APPROVED BY THE USER 2026-11-29** as 28 structural deviations, with one-line
justifications and compensating evidence. The denominator stays 4,828 and the
90% gate 4,346; no fallible-seam card was opened.

| # | Upstream block | Code |
|---:|---|---|
| 1 | src/terminal/PageList.zig:8647 | A1 |
| 2 | src/terminal/PageList.zig:8905 | A1 |
| 3 | src/terminal/PageList.zig:9401 | A1 |
| 4 | src/terminal/PageList.zig:9429 | A1 |
| 5 | src/terminal/PageList.zig:9924 | A1 |
| 6 | src/terminal/PageList.zig:10457 | A1 |
| 7 | src/terminal/PageList.zig:13156 | A1 |
| 8 | src/terminal/PageList.zig:13226 | A1 |
| 9 | src/terminal/PageList.zig:13287 | A1 |
| 10 | src/terminal/PageList.zig:13331 | A1 |
| 11 | src/terminal/PageList.zig:18053 | A1 |
| 12 | src/terminal/PageList.zig:18149 | A1 |
| 13 | src/terminal/PageList.zig:18283 | A1 |
| 14 | src/terminal/PageList.zig:20612 | A1 |
| 15 | src/terminal/PageList.zig:21168 | A1 |
| 16 | src/terminal/PageList.zig:22510 | A1 |
| 17 | src/terminal/Screen.zig:4570 | A1 |
| 18 | src/terminal/Screen.zig:8223 | A1 |
| 19 | src/terminal/Screen.zig:11542 | A1 |
| 20 | src/terminal/Tabstops.zig:281 | A1 |
| 21 | src/terminal/Terminal.zig:5425 | A1 |
| 22 | src/terminal/Terminal.zig:5442 | A1 |
| 23 | src/terminal/Terminal.zig:5579 | A1 |
| 24 | src/terminal/Terminal.zig:5607 | A1 |
| 25 | src/terminal/Terminal.zig:5652 | A1 |
| 26 | src/terminal/Terminal.zig:5668 | A1 |
| 27 | src/terminal/Terminal.zig:5700 | A1 |
| 28 | src/terminal/compress/Page.zig:329 | A1 |

### Gate arithmetic after decomposition

- Start: 2,400 / 4,828 (49.7%).
- (a) 180 rows ported 1:1 -> 2,580 / 4,828 (53.4%) if every card lands.
- (b) 28 rows APPROVED 2026-11-29 as structural deviations (second ledger);
  they are NOT counted as ported and the denominator is NOT changed. The
  standing instruction keeps 4,828 / 4,346.
- The 90% gate (4,346) still needs the B1 cards T-0192..T-0195 (2,220 rows).
  Decomposition itself changes no coverage number.
