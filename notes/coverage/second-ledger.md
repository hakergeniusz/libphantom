<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. Port date: 2026-11-28. -->
<!-- Upstream: src/terminal/stream_terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Upstream: src/terminal/dcs.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Upstream: src/terminal/PageList.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Upstream: src/terminal/c/terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->
# Second structural-deviation ledger (B2 remainder) - APPROVED

Status: **APPROVED BY USER 2026-11-29** (explicit ruling in the W5 kickoff:
"Second ledger: APPROVE"). The 28 rows below are accepted structural
deviations; no row is waived and the denominator stays 4,828 with the 90% gate
4,346. This card did not self-approve. Upstream pinned at `c4b980bff796ec248a395241593779c5bfa08a29`
(read-only, never rebased). Source: `notes/decisions/W3-B2.md` Decision 1,
`notes/coverage/T-0184.md` appendix A (28 A1 rows). No block is waived; if
approval is withheld, every row below becomes an explicit fallible-seam body
card owned by an orchestrator decision, not limbo.

## What deviates, in one paragraph

Upstream injects allocation failures with `std.testing.FailingAllocator` and
`fail_index` inside these 28 tests. W3-B2 D1 deliberately rejects a global
fault-injecting Rust allocator (no stable `std::alloc::Allocator`, and it would
redesign every crate). On these 28 bodies the Rust port uses plain `Vec` /
`Vec::insert` and `terminal::Allocator` is a zero-sized stand-in
(`port/phantom-vt/src/terminal.rs:896-897`); there is no `fail_index`, no
`Result` return on the injected branch, and no C ABI surface to carry it.
Rust OOM on that path aborts instead of returning an upstream-style error. The
deviation is therefore **structural (allocator fault injection vs Rust OOM
aborts)**, not a behavior difference in implemented paths.

## Compensating evidence (applies to every row)

1. The non-injected path of all 28 bodies is covered by the owning area's
   upstream 1:1 tests; T-0184's authoritative workspace run is green
   (2,388 passed / 0 failed / 49 ignored;
   `/tmp/ai-agent/t184-workspace-test-final.log`).
2. Where the body already returns `Result`, fallibility is explicit through
   `LimitedAllocator::alloc` / `try_reserve_exact`
   (`port/phantom-util/src/datastruct/limited_allocator.rs:42-51`); no error is
   swallowed and no stub or `#[ignore]` was introduced.
3. The central best-effort semantic path is already injected at a named
   test-only point: `TerminalHandler::fail_next_vt` at the `vtFallible`
   boundary, with the sticky `semantic_failure` diagnostic ported 1:1
   (`stream::dispatch_tests::semantic_failure_is_sticky_while_processing_continues`).
4. State-preservation assertions (resize, setPwd, setTitle, tabstops, page
   growth) are asserted through the Rust `Result` seams and the T-0180/T-0181
   effects/state tests; the injected-failure-only branch is the sole gap.
5. No ABI impact: no `extern "C"` signature or exported symbol changes.

## Proposed rows (28)

| # | Upstream block | One-line justification | Compensating evidence |
|---:|---|---|---|
| 0 | src/terminal/PageList.zig:8647 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 1 | src/terminal/PageList.zig:8905 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 2 | src/terminal/PageList.zig:9401 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 3 | src/terminal/PageList.zig:9429 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 4 | src/terminal/PageList.zig:9924 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 5 | src/terminal/PageList.zig:10457 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 6 | src/terminal/PageList.zig:13156 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 7 | src/terminal/PageList.zig:13226 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 8 | src/terminal/PageList.zig:13287 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 9 | src/terminal/PageList.zig:13331 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 10 | src/terminal/PageList.zig:18053 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 11 | src/terminal/PageList.zig:18149 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 12 | src/terminal/PageList.zig:18283 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 13 | src/terminal/PageList.zig:20612 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 14 | src/terminal/PageList.zig:21168 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 15 | src/terminal/PageList.zig:22510 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |
| 16 | src/terminal/Screen.zig:4570 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Non-injected resize/title/Pwd/tabstop state tests stay green; `fail_next_vt` covers the central fault boundary. |
| 17 | src/terminal/Screen.zig:8223 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Non-injected resize/title/Pwd/tabstop state tests stay green; `fail_next_vt` covers the central fault boundary. |
| 18 | src/terminal/Screen.zig:11542 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Non-injected resize/title/Pwd/tabstop state tests stay green; `fail_next_vt` covers the central fault boundary. |
| 19 | src/terminal/Tabstops.zig:281 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Non-injected resize/title/Pwd/tabstop state tests stay green; `fail_next_vt` covers the central fault boundary. |
| 20 | src/terminal/Terminal.zig:5425 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Non-injected resize/title/Pwd/tabstop state tests stay green; `fail_next_vt` covers the central fault boundary. |
| 21 | src/terminal/Terminal.zig:5442 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Non-injected resize/title/Pwd/tabstop state tests stay green; `fail_next_vt` covers the central fault boundary. |
| 22 | src/terminal/Terminal.zig:5579 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Non-injected resize/title/Pwd/tabstop state tests stay green; `fail_next_vt` covers the central fault boundary. |
| 23 | src/terminal/Terminal.zig:5607 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Non-injected resize/title/Pwd/tabstop state tests stay green; `fail_next_vt` covers the central fault boundary. |
| 24 | src/terminal/Terminal.zig:5652 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Non-injected resize/title/Pwd/tabstop state tests stay green; `fail_next_vt` covers the central fault boundary. |
| 25 | src/terminal/Terminal.zig:5668 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Non-injected resize/title/Pwd/tabstop state tests stay green; `fail_next_vt` covers the central fault boundary. |
| 26 | src/terminal/Terminal.zig:5700 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Non-injected resize/title/Pwd/tabstop state tests stay green; `fail_next_vt` covers the central fault boundary. |
| 27 | src/terminal/compress/Page.zig:329 | A1: `FailingAllocator` fault index has no Rust fail point on this thin `Vec`-backed seam (zero-sized `terminal::Allocator`); W3-B2 D1 forbids a global fault allocator. | Page growth/reflow invariant tests in T-0160/T-0174 stay green; transactional effects are asserted on the Result seam. |

## Approval mechanics

- USER decision: **APPROVE**, recorded 2026-11-29. Consequence: 28 structural
  deviations; the denominator stays 4,828 and the gate 4,346 under the
  standing instruction. DECLINE was not taken, so no fallible-seam card is
  opened.
- Condition on approval: evidence items 1-3 must remain green in every W4
  phase gate; if a compensating test is removed, the affected row lapses and
  returns to the queue (B3 precedent in `notes/coverage/shortfall.md`).
- Approval was granted by the user, not self-approval; this file was changed
  from REQUEST to APPROVED only after that explicit ruling.
