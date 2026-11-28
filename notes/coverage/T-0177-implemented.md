<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT) -->
<!-- Upstream: src/terminal/c/terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Upstream: src/terminal/stream.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Upstream: src/terminal/Parser.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Port date: 2026-11-28. -->

# T-0177 - Persistent VT parser state across `ghostty_terminal_vt_write` calls

Date: 2026-11-28. Worktree `feat/libphantom-port`, upstream pinned at
`c4b980bff796ec248a395241593779c5bfa08a29` (never rebased). No commit, no push
and no upstream modification by this card.

## Decision (as assigned, not redesigned)

Interior mutability in the opaque C handle. `GhosttyTerminalImpl` gains one
field, `vt_parser: RefCell<VtParserState>`, where `VtParserState` owns exactly
the state `Stream::init` otherwise creates: `Parser`, `UTF8Decoder` and
`Option<Tracker>` (continuation). `ghostty_terminal_new` initialises it with
the same defaults as `Stream::init`.

Each `ghostty_terminal_vt_write` now:

1. takes the state out of the `RefCell` with `std::mem::take` (short borrow),
2. builds a temporary `Stream` that owns that state plus a per-call
   `TerminalHandler` borrowing `wrapper.terminal`,
3. feeds the C byte slice through the real dispatch pump, and
4. destructures the stream (dropping the handler), moves the parser state back
   into the `RefCell`, and returns.

There is no self-referential struct, the `RefCell` is never borrowed while the
bytes are processed, and `ghostty_terminal_vt_write`'s C signature is
unchanged. No public seam in `phantom-vt` changed: `port/phantom-vt/src/stream.rs`
was **not** edited, and none of the other T-0177 seam requests (effects /
`semantic_failure` fields, `SemanticPrompt` conversion, missing `Charset`
value) were introduced here; they remain separate orchestrator cards.

## Files touched

| File | Change |
|---|---|
| `port/phantom-capi/src/lib.rs` | `VtParserState` + `Default`, new handle field, `ghostty_terminal_new` initialisation, live `ghostty_terminal_vt_write` body, 3 new tests + 2 handle helpers |

The file's existing provenance header already carries the pinned upstream
paths, SHA and port date.

## Rust tests (all new, not upstream Zig blocks)

Targeted command: `cargo test -p phantom-capi terminal_vt_write_tests`.

| Test | What it proves |
|---|---|
| `vt_write_split_csi_preserves_parser_state` | `CSI ? 7` in call 1 plus `h` in call 2 sets `Mode::wraparound`; the same `h` alone on a fresh handle does not. A per-call fresh stream fails this test. |
| `vt_write_split_stream_matches_single_write` | `ab ESC [ ? 7 h ESC [ 5 ; 10 H cd` split at every 3-byte boundary gives the same modes, cursor `(x, y)` and `plainString()` as one write. |
| `vt_write_split_utf8_matches_single_write` | A 3-byte UTF-8 scalar split one byte per call gives the same `plainString()` as one write (decoder state persists too). |

Targeted result: **5 passed / 0 failed** (the 2 pre-existing T-0172 vt-write
tests still pass).

## Authoritative build and test evidence

Cache pre-flight: `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom`
returned 1 (MISSING). The mount was not probed or remounted; all builds used
`CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`.

Snapshot under `flock -x tasks/build.lock`:
`/var/cache/zstd5/libphantom-snapshots/T-0177-authoritative`, HEAD
`e24ebc1819d712f5caa1631f42f11d7f1421f37f`, 189 uncommitted patch lines
(includes concurrent sibling work elsewhere in the worktree).

Authoritative workspace command (900000 ms timeout, under lock,
`nice -n 19 ionice -c 3`, `free -g` gate checked at 3 GB available):

```
flock -x tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target TMPDIR=/var/tmp/ai-agent-t177 nice -n 19 ionice -c 3 cargo test --workspace --manifest-path port/Cargo.toml'
```

**EXIT 0. 2,263 passed / 49 ignored / 0 failed.** The `phantom-capi` ABI tests
(209 pinned vt symbols linked, header/layout checks) are included and green;
`nm -D --defined-only` on the rebuilt cdylib exports 301 `ghostty_` names
(209 vt symbols from `symbols.txt` plus 92 internal embedder ABI symbols),
i.e. no C ABI symbol change from this card.

Full log: `/tmp/ai-agent/t177-workspace-test.log`.

## C example runtime (sources UNMODIFIED, freshly recopied from pinned upstream)

The cdylib was rebuilt from this worktree under the lock (single-crate
incremental build; `free -g` read 2 GB, which meets the >= 2 GB incremental
gate) and staged at `/tmp/ai-agent/t0200/stage/lib/libphantom_capi.so`. The
three example `src/main.c` files were recopied from
`upstream/example/c-vt-{hello,cmake,allocator}/src/main.c` and `cmp`-verified
byte-identical; no source was edited. CMake also used the unmodified upstream
`CMakeLists.txt`. Binaries ran headlessly with
`LD_LIBRARY_PATH=/tmp/ai-agent/t0200/stage/lib`, `timeout 15s` and
`nice -n 19 ionice -c 3`.

| Example | Compile/CMake build | Run exit | Output |
|---|---:|---:|---|
| `c-vt-hello` | 0 | **0** | `Hello, world!` |
| `c-vt-cmake` | 0 | **0** | plain-text formatter dump (3 lines) |
| `c-vt-allocator` | 0 | **0** | `Allocations: 1`, live bytes 2216 before free / 0 after |

Evidence: `/tmp/ai-agent/t177-examples.log` (build/compile/run exit codes and
source `cmp` checks), `/tmp/ai-agent/t177-ex/` (stdout/stderr per example).

## Gate / provenance / safety

- `free -g` checked before every heavy command; the full-workspace test ran at
  3 GB available, the incremental cdylib rebuild at 2 GB. No build was started
  below its gate and no process was killed.
- All compile/test commands held `flock -x tasks/build.lock` and ran under
  `nice -n 19 ionice -c 3` with real shell timeouts. Swap, oomd/sysctl, logind
  and display/session lifecycle were left untouched; no GUI app was launched,
  no sudo used, no secrets read.
- `fd`/`rg`/`trash`/`uv`/`bun` tooling rules observed; no commit and no push.
