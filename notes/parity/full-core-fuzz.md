<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# T-0305 - full-core differential screen-state fuzz

Date: 2026-11-28. Upstream pin:
`c4b980bff796ec248a395241593779c5bfa08a29`, read-only at `./upstream`, never
modified. Worktree HEAD at snapshot: `00059c0cb016873704f0d718e54f3623bfd03536`.

## 1. Scope

This card is the first *full-core* differential: real `Terminal` lifecycle,
`vtStream` byte replay, printed grid, scrollback, per-cell styles, cursor and
Kitty/hyperlink state. It supersedes the implemented-surface-only claim in
`notes/parity/diff-fuzz.md` (251/251 parser-surface inputs identical) but does
not replace it.

Compared state (v1 contract in `tools/README.md`, emitted by both cores):

| Surface | Zig oracle source | Rust source |
|---|---|---|
| terminal setup / stream drive | `tools/oracle-dump/src/dump.zig` (mirrors `test/fuzz-libghostty/src/fuzz_stream.zig`) | `tools/full-dump/src/main.rs` via `Terminal::init` + `vtStream` |
| grid cells + escaping | `PageList.Pin.cells(.all)` | `Page.cells[y*cols+x]` |
| styles / colours / attrs / hyperlinks | `Pin.style` + `Page.hyperlink_set` | `Page.styles.items[cell.styleId()]` + `Page.hyperlink_set.items` |
| cursor (row, col, visible) | `Screen.cursor`, `modes.get(.cursor_visible)` | same Rust fields |
| scrollback | `rowIterator(.history)` roots | all rows of `PageList.pages[..last]` |
| wide/continuation cells | `cell.wide` -> `W` records | `Cell::wide()` -> `W` records |

No input is silently skipped. Every diff is retained with its sha256 key, both
raw dumps and an ASCII unified diff. Inputs whose Rust body panics in a
documented `todo!()` are recorded as `rust-todo-panic`, not as a pass.

## 2. New harness files (SPDX MIT + project copyright; no port/ edits)

- `tools/full-dump/Cargo.toml`, `tools/full-dump/src/main.rs` - Rust full-core
  dumper, standalone `[workspace]`, path-depends on `../../port/phantom-vt`,
  `sha2 = 0.10` for the contract's SHA-256 digests. Provenance comments name
  `tools/oracle-dump/src/dump.zig` and upstream `fuzz_stream.zig` at the pin.
- `tools/full-core-fuzz.py` - batch driver. Runs both dumpers on identical
  bytes, compares dumps byte-for-byte, buckets diff lines into `CURSOR`,
  `SCROLLBACK_LEN`, `GRID_CELLS`, `STYLE_RUNS`, `WIDTH_RECORDS`, `HEADER`,
  `OTHER`, and keeps raw evidence keyed by input sha256. A Rust panic whose
  stderr contains `not yet implemented` is classified `rust-todo-panic` with
  the exact panic site; anything else is a `harness-error` and fails the gate.
- `tools/full-core-synth.py` - 32 deterministic stateful streams: modes,
  scroll regions, charsets, saved cursors, Kitty storage and mixed sequences.
  Every stream starts with byte `0x00` so `auto` picks the slice path; no
  randomness. Output lives outside the repo at
  `/var/cache/zstd5/t0305-synthetic/`.

`tools/diff-dump.py` and `tools/surface-fuzz.py` were read but not modified:
`diff-dump.py` validates the v1 dump contract and compares any two dumps;
`surface-fuzz.py` covers the parser surface only.

## 3. Pre-flight and cache

- `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom` was MISSING at
  the T-0300 pre-flight and is not probed further per the card. All cargo
  artifacts use the fallback `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`.
- `free -g` before builds and authoritative runs: 15 GB total, 5 GB available
  (later 3 GB available), above the 3 GB workspace-build gate. Every compile,
  dump and test command ran under `nice -n 19 ionice -c 3`; all compiles/tests
  held `flock -x tasks/build.lock`.
- Snapshot before authoritative runs:
  `nice -n 19 ionice -c 3 tools/snapshot.sh` -> exit 0,
  `SNAPSHOT=/var/cache/zstd5/libphantom-snapshots/20261128T192652Z`,
  HEAD `00059c0cb016873704f0d718e54f3623bfd03536`, 1711 uncommitted lines.
- Two early rebuilds failed (exit 101) while a sibling card was mid-edit in
  `port/phantom-vt/src/c/color.rs` and `screen.rs` (`E0308 X11Table vs
  Vec<GhosttyColorX11Entry>`, `E0061 Selection::init` arity). No T-0305 file
  was edited in `port/`. A retry loop after the sibling settled built cleanly.

## 4. Exact commands and exit codes

All commands were run from `/home/hakergeniusz/Projects/libphantom`; shell tool
timeouts were 120000-900000 ms. Exact stdout/stderr is in
`/tmp/ai-agent/t0305-*.log` (ephemeral); durable dumps, diffs and `results.json`
are under `/var/cache/zstd5/t0305-results/`.

1. Build the Rust full-core dumper:
   ```
   flock -x tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo build --offline --manifest-path tools/full-dump/Cargo.toml'
   ```
   exit **0** after the sibling edits settled. Binary:
   `/var/cache/zstd5/libphantom-target/debug/phantom-full-dump`.
2. Generate synthetic stateful streams (32 files):
   ```
   nice -n 19 ionice -c 3 uv run --script tools/full-core-synth.py --out /var/cache/zstd5/t0305-synthetic
   ```
   exit **0**, stdout `full-core-synth: wrote 32 files to ...`.
3. Oracle dumper was already built at
   `/var/cache/zstd5/oracle-dump-out/bin/oracle-dump` (T-0005b, exit 0 then).
4. Simple probe (`/tmp/ai-agent/t0305/simple.seed`, 6x20, slice):
   ```
   /var/cache/zstd5/oracle-dump-out/bin/oracle-dump ...simple.seed ...simple.zig.dump 6 20 100 slice
   /var/cache/zstd5/libphantom-target/debug/phantom-full-dump ...simple.seed ...simple.rust.dump 6 20 100 slice
   diff -u ...simple.zig.dump ...simple.rust.dump
   ```
   dumpers exit 0; diff exit 1 with one line: `cursor 3 7 1` vs
   `cursor 3 7 0`. Grid, styles and hash are byte-identical. This proves the
   harness emits matching v1 dumps and isolates blocker B1 below.
5. Rich probe (`/tmp/ai-agent/t0305/rich.seed`, 3x12, slice): both dumpers
   exit 0, diff exit 1 with cursor, scrollback_len, grid, W and T records
   differing (blockers B1, B2, B3, B4 below).
6. Smoke run (3 corpus + 3 synthetic inputs):
   ```
   nice -n 19 ionice -c 3 uv run --script tools/full-core-fuzz.py --corpus /var/cache/zstd5/t0300-corpus/upstream --synthetic /var/cache/zstd5/t0305-synthetic --out /tmp/ai-agent/t0305-smoke --limit 3 --keep-diffs 10
   ```
   exit **1** (expected: diffs plus one `rust-todo-panic`). The panic is
   `terminal.rs:1332 saveCursor` from synthetic `01-decsc-decrc.vt`.
7. Authoritative full run (4,002 upstream corpus files, including the
   `sanitize-filenames.sh` helper counted as a raw byte stream, plus 32
   synthetic stateful streams; 4,034 inputs):
   ```
   nohup nice -n 19 ionice -c 3 uv run --script tools/full-core-fuzz.py \
     --corpus upstream/test/fuzz-libghostty/corpus \
     --synthetic /var/cache/zstd5/t0305-synthetic \
     --out /var/cache/zstd5/t0305-results \
     --rows 24 --cols 80 --scrollback 100 --mode auto --keep-diffs 150 \
     > /tmp/ai-agent/t0305-full.log 2>&1 &
   ```
   PID file `/tmp/ai-agent/t0305-full.pid`. The process completed and wrote
   `/var/cache/zstd5/t0305-results/results.json`; driver exit **1** (its gate
   returns 0 only when identical counts are zero-diff, zero-panic and
   zero-harness-error; verified by the smoke and synthetic runs that exited 1
   under the same conditions). Stdout summary is in
   `/tmp/ai-agent/t0305-full.log`.
8. Authoritative workspace test after the sibling refactor settled (snapshot
   already taken):
   ```
   flock -x tasks/build.lock -c 'cd port && CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo test --workspace'
   ```
   exit **0**: 25 `test result: ok` lines, 2,388 passed, 0 failed, 49 ignored.
   Log: `/tmp/ai-agent/t0305-workspace-test-final.log`. Three earlier attempts
   exited 101 because a sibling card was editing `stream.rs`/`style.rs`
   (`ConfigureCharset.charset`, `DeviceStatus`, `Rgb`, `Style::from_bits`);
   their logs are `/tmp/ai-agent/t0305-workspace-test{, -2, -3}.log`.
9. Dedicated synthetic-only batch (32 inputs, so no raw diff is crowded out by
   corpus diffs):
   ```
   /usr/bin/nice -n 19 /usr/bin/ionice -c 3 uv run --script tools/full-core-fuzz.py --corpus /tmp/ai-agent/t0305-empty --synthetic /var/cache/zstd5/t0305-synthetic --out /var/cache/zstd5/t0305-synthetic-results --rows 24 --cols 80 --scrollback 100 --mode auto --keep-diffs 64
   ```
   exit **1**, summary `{"diff": 23, "identical": 1, "rust-todo-panic": 8}`.

## 5. Results

Full run (`results.json`, 4,034 rows: 4,002 corpus + 32 synthetic):

| Class | Count |
|---|---:|
| identical | 90 |
| diff | 2,682 |
| rust-todo-panic | 1,262 |
| harness-error | 0 |

Exit codes per core pair: `(zig=0, rust=0)` 2,772; `(zig=0, rust=101)`
1,253; `(zig=-1 timeout, rust=101)` 9. The 9 timed-out oracle runs
(`timeout=60s`, large `parser-cmin` seeds) all also panicked in a documented
Rust `todo!()`, so they are recorded as precise blockers rather than skipped;
their sha256 prefixes are `2b2f9694bb20ff93`, `69f81ae4b4b9e0fb`,
`7733511fc1035593`, `1102d708286e54d4`, `0eae5e46fa2a61cc`,
`a4810df9fadf5e64`, `268b35c4d0baab00`, `1c6b6a427f398445`,
`9e2cf2f8836911af`.

Diff reason histogram (an input may carry several reasons):

| Reason | Inputs |
|---|---:|
| CURSOR | 2,669 |
| GRID_CELLS | 1,065 |
| STYLE_RUNS | 640 |
| SCROLLBACK_LEN | 168 |
| WIDTH_RECORDS | 22 |
| HEADER / OTHER | 0 |

Thirteen corpus diffs have no `CURSOR` reason: six `GRID_CELLS` only, four
`GRID_CELLS+STYLE_RUNS`, two `STYLE_RUNS` only, one
`GRID_CELLS+SCROLLBACK_LEN+STYLE_RUNS`. They are all in `stream-cmin` and are
attributable to B4/B5 (text pen, hyperlink IDs, grapheme/width attachment).
Both dumps for every input remain under `/var/cache/zstd5/t0305-results/` keyed
by sha256; the first 150 raw unified diffs are retained as `<sha>.diff`.

Panic-site histogram (documented `todo!()` sites, all on the Rust side):

| Site | Function | Count |
|---|---|---:|
| `terminal.rs:1332:9` | `Terminal::saveCursor` | 113 |
| `terminal.rs:1335:9` | `Terminal::restoreCursor` | 204 |
| `terminal.rs:1413:9` | `Terminal::invokeCharset` | 945 |

Representative raw diff (cursor-only, the dominant class):
```
--- zig
+++ rust
@@ -3,3 +3,3 @@
 size 24 80
-cursor 0 13 1
+cursor 0 13 0
 scrollback_len 0
```
Representative stateful diff (synthetic `13-su-sd.vt`): Zig has
`scrollback_len 2` plus two `S` lines, Rust has `scrollback_len 0` and the
grid rows never scroll; see
`/var/cache/zstd5/t0305-synthetic-results/<sha>.diff` keyed by
`results.json`. Representative style-only diff (sha `3e5de314c8d0...`): Zig
emits `T G 0 0 13 default|default|blink|none` and a hyperlinked run, Rust emits
none.

## 6. Blockers (precise, not silently skipped)

Each blocker cites the exact Rust structure and the coverage report that owns
the seam. No `port/` file was edited by this card; all require orchestrator
cards.

- **B1 - cursor visibility default.** Oracle default is
  `cursor <y> <x> 1`; Rust emits `0`. `terminal::Options::default()`
  (`terminal.rs:1047-1062`) sets `default_modes: ModePacked::default()` (all
  bits zero) and `ModePacked` derives `Default` from 0
  (`stream/modes.rs:107-112`). Upstream's default terminal modes include
  DECTCEM (`Mode::cursor_visible = 25`). This affects essentially every input
  with an otherwise identical grid. Needs the default-mode bit set on the
  `Terminal::Options`/`ModeState` seam (orchestrator).
- **B2 - saved cursor / charsets are `todo!()`.** `terminal.rs:1332
  saveCursor`, `:1335 restoreCursor`, `:1404 configureCharset`,
  `:1413 invokeCharset` are literal `todo!()` sites. Reached by DECSC/DECRC,
  `ESC ( X` and SI/SO. Waiver S1/P1 in `notes/coverage/T-0173.md:91-99`:
  `TerminalCursor` has no `saved: ?SavedCursor` field and `screen::Cursor`
  has no charset state. Synthetic families 17-19 and 21-23 panic; these are
  precise blockers, not skipped inputs.
- **B3 - scrollback retention and wrap/scroll grid divergence.** The rich
  probe has `scrollback_len 2` on Zig vs `0` on Rust, rows 0/1 not scrolled
  out, and cursor x 11 vs 4. `notes/coverage/T-0173.md:39` ports row/cell
  rotation but the Rust `PageList` stores history as whole-page snapshots
  (`terminal/function_cluster.rs:643-659` inserts a cloned viewport page),
  which does not reproduce upstream's row-granular history. Pending-wrap
  handling also differs (rich probe cursor x). See waiver H1
  (`T-0173.md:122-124`) and the PageList seam in `T-0174.md`.
- **B4 - pending text style / wide-cell state on the cursor seam.** Styles
  and `W` records diverge because `screen::Cursor` (`screen.rs:113-120`) has
  only `x`, `y`, shape and `pending_wrap`; no `style_id`, `protected`,
  `hyperlink_id` or semantic state. `Screen::intern_pending_style`
  (`screen.rs:323-354`) approximates the pen by the style ID of the cell at
  `page.cells[cursor.x]` (row 0), and clears the whole style table on reset.
  Waiver T1 in `T-0173.md:100-105`; see also `T-0174.md:117`.
- **B5 - UTF-8 decoder / invalid-sequence handling.** Several corpus diffs
  show a shifted `U+FFFD` position (for example Zig `[...][c][p][\ufffd][G]`
  vs Rust `[...][c][p][r][\ufffd][G]`) and cursor x differing by 1-2. The
  byte-in stream is shared (`stream/engine.rs`) but grapheme clustering and
  width attachment in `fc_print` (`function_cluster.rs:215-270`) waive
  VS15/VS16 width transitions (T1). Needs a decoder/cluster seam decision.
- **B6 - Kitty graphics state not exposed on Screen.** Synthetic Kitty
  streams cannot compare image/placement state because `screen::Screen`
  has no `kitty_images: ImageStorage` field. Waiver K1 in
  `T-0173.md:111-113`; `T-0175.md:77,96` records the missing wiring. The
  v1 dump contract has no Kitty record, so this is reported as a coverage
  blocker rather than a diff; the byte stream still reaches both cores.

## 7. Claim

**Gate FAILED: 2,682 unexplained-by-code diffs plus 1,262 documented Rust
`todo!()` panics on 4,034 inputs; only 90 byte-identical.** No input was
silently skipped: every non-identical input carries a retained dump pair, a
reason list and a mapping to a precise blocker below. Zero diff lines fell in
`HEADER` or `OTHER`, so every observed difference maps to B1-B5; B6 is a
coverage blocker for Kitty state that the v1 dump contract cannot express.
Zero harness errors (aside from the 9 oracle timeouts that are also Rust
`todo!()` panics and are listed above).

Full screen-state parity is **not** achievable while B1-B6 remain. The
`todo!()` panics (B2) require orchestrator seam cards adding `saved` cursor
state and charset state to `Terminal`/`Screen`; the mode default (B1),
scrollback page model (B3), text pen (B4) and grapheme/width handling (B5)
likewise require seam changes. This card deliberately did not edit `port/`.
