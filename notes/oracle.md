# T-0002 - Zig 0.17 upstream oracle (W0)

Date: 2026-11-28. Owner: T-0002 subagent. Upstream pin: `c4b980bff796ec248a395241593779c5bfa08a29`
(1.4.1-dev, `minimum_zig_version = 0.17.0`). `upstream/` was NOT modified.

## Environment

- OS/kernel: Arch Linux, `Linux acer-archlinux 7.3.5-zen1-1-zen #1 ZEN SMP PREEMPT_DYNAMIC Tue, 17 Nov 2026 22:28:55 +0000 x86_64 GNU/Linux`
- `zig env` target: `x86_64-linux.7.3.5...7.3.5-gnu.2.44`
- No system Zig install, no sudo, no system-wide changes.
- Pre-flight `free -g`: 15 GB total, 4 GB available (baseline), 31 GB swap. Later checks: 2-5 GB available.
- 12 CPUs (`nproc`). Machine-wide cap of 2 concurrent heavy builds observed: one other
  cargo build was active at build start (with a shared `flock` queue of other agents).
- Every CPU-heavy command was run as `nice -n 19 ionice -c 3 <cmd>`.
- zcache-fs mount pre-flown as MISSING (recorded in BASELINE.md); persistent caches for this
  card live under `/var/cache/zstd5/` (not the mount). No cargo artifacts were produced here.

## Toolchain acquisition (official, checksum verified)

1. Index fetch: `curl -fsSL https://ziglang.org/download/index.json -o /tmp/ai-agent/zig-index.json`
   (exit 0, 90,290 bytes). Version keys containing 0.17: `0.17.0`, `0.17.1`.
2. Release record read with the required quoted jq key:
   `jq '.["0.17.1"]["x86_64-linux"]' /tmp/ai-agent/zig-index.json`
   ```
   {
     "tarball": "https://ziglang.org/download/0.17.1/zig-x86_64-linux-0.17.1.tar.xz",
     "shasum": "3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a",
     "size": "57411036"
   }
   ```
   Choice: 0.17.1, the latest patch satisfying `>= 0.17.0`. No fallback to 0.17.0 was needed.
   For reference, 0.17.0's index sha is
   `1cbe9df9f27e6b78d14ccbca43b6703a404ef79ef1c463de901d7f088d4e2026` (size 57,332,648);
   it matches the known sha in the task card.
3. Download: `curl -fSL --retry 2 -o /var/cache/zstd5/zig-x86_64-linux-0.17.1.tar.xz https://ziglang.org/download/0.17.1/zig-x86_64-linux-0.17.1.tar.xz`
   exit 0, 57,411,036 bytes (54.75 MiB), ~37 s.
4. Verification: checksum line from the JSON `shasum` was written to
   `/tmp/ai-agent/zig-0.17.1.sha256`, then `sha256sum -c` from `/var/cache/zstd5`:
   `zig-x86_64-linux-0.17.1.tar.xz: OK`.
5. Unpack: target dir did not exist (checked with `ls -la /var/cache/zstd5/zig-0.17/`,
   "No such file or directory"), so no verified install was overwritten.
   `mkdir -p /var/cache/zstd5/zig-0.17` then
   `nice -n 19 ionice -c 3 tar -xJf /var/cache/zstd5/zig-x86_64-linux-0.17.1.tar.xz -C /var/cache/zstd5/zig-0.17 --strip-components=1`
   exit 0, 3 s. Installed size 407 MB (`zig` binary 185,530,576 bytes).
6. Version check: `/var/cache/zstd5/zig-0.17/zig version` -> `0.17.1`, exit 0.

Absolute zig path used for all builds: `/var/cache/zstd5/zig-0.17/zig`.

## Build/test attempts

All commands were run in the pinned upstream tree
(`/home/hakergeniusz/Projects/libphantom/upstream`) via a background script
(`/tmp/ai-agent/zig-oracle-build.sh`); stdout+stderr went to
`/tmp/ai-agent/zig-oracle-test.log` (attempt 1 preserved as
`/tmp/ai-agent/zig-oracle-test.log.attempt1`). Zig 0.17 build builds a `maker`
helper in the global cache, so the process name to watch is `maker build ...`,
not `zig build ...`.

### Attempt 1: invalid global-cache flag (failed, workaround recorded)

Command:
```
nice -n 19 ionice -c 3 /var/cache/zstd5/zig-0.17/zig build test \
  --cache-dir /var/cache/zstd5/zig-cache \
  --global-cache-dir /var/cache/zstd5/zig-global-cache \
  --prefix /var/cache/zstd5/zig-out -Dtest-shards=1
```
- Exit code: 1; runtime 95 s (start 12:46:58Z, end 12:48:33Z).
- Output tail:
  ```
  info: to access the help menu: zig build -h
  error: unrecognized argument: --global-cache-dir
  ```
- Fix: `zig build --help` in 0.17.1 lists only `--cache-dir`, `-p/--prefix`, etc.
  The global cache is selected by the `ZIG_GLOBAL_CACHE_DIR` environment variable.
  Verified: `ZIG_GLOBAL_CACHE_DIR=/var/cache/zstd5/zig-global-cache zig env` reports
  `.global_cache_dir = "/var/cache/zstd5/zig-global-cache"`.

### Attempt 2: canonical oracle build/test (in progress -> see Results)

Command:
```
ZIG_GLOBAL_CACHE_DIR=/var/cache/zstd5/zig-global-cache \
nice -n 19 ionice -c 3 /var/cache/zstd5/zig-0.17/zig build test \
  --cache-dir /var/cache/zstd5/zig-cache \
  --prefix /var/cache/zstd5/zig-out -Dtest-shards=1
```
- Start: 2026-11-28T12:49:56Z.
- `-Dtest-shards=1` is deliberate: `build.zig` defaults shards to the CPU count
  (12 here), which would run 12 test processes concurrently. With only 2-5 GB
  available this risks OOM/systemd-oomd killing the user cgroup. The build.zig
  comment explicitly documents `-Dtest-shards=1` as the single-process mode.
- `--prefix /var/cache/zstd5/zig-out` keeps any install artifacts out of `upstream/`.
- Progress: dependency fetch + compile completed silently; `ghostty-test`
  (`/var/cache/zstd5/zig-cache/o/613abbe2ae3afddcd2b4e6c7b7668908/ghostty-test`)
  started running tests at about 12:53Z at ~95% CPU, low priority (nice 19).

## Results

### Canonical run (attempt 2): `zig build test`

- Start 2026-11-28T12:49:56Z; end 2026-11-28T13:09:12Z; **runtime 1156 s (19m16s)**.
- **Exit code: 0** (captured by `/tmp/ai-agent/zig-oracle-build.sh` into
  `/tmp/ai-agent/zig-oracle-test.status`; full log at `/tmp/ai-agent/zig-oracle-test.log`).
- No `FAIL`, no `N passed; N skipped; N failed`, no "errors were logged" or "tests
  leaked memory" line appeared in the captured output. The build runner suppresses
  successful run-step stdout.
- The log does contain:
  ```
  test
  +- run test ghostty-test stderr
  terminal-snapshot tag=terminal records=1 payload=912
  ... (11 more terminal-snapshot diagnostic lines) ...
  failed command: /var/cache/zstd5/zig-cache/o/613abbe2ae3afddcd2b4e6c7b7668908/ghostty-test --cache-dir=/var/cache/zstd5/zig-cache --seed=0xd775dc8a --listen=-
  ```
  Interpretation: this is **not a real test failure**. Those `terminal-snapshot`
  lines are ordinary diagnostic stderr printed by
  `src/benchmark/TerminalSnapshot.zig:490` during a passing test; Zig's run step
  surfaces uncaptured stderr (see `src/build/SharedDeps.zig:1122`) with the
  misleading "failed command" footer. The build still exited 0, and the independent
  count run below found zero failing tests. Treat the line as a cosmetic build-runner
  artifact, not an oracle failure.

### Independent count verification (direct sharded run)

Because the build runner hides per-test counts on success, the already-compiled test
binary was run directly with 4 shards (`--shard=I/4`), which `src/build/test_runner.zig`
documents as equivalent to the build runner's sharding. Script
`/tmp/ai-agent/zig-oracle-shards.sh`, logs `/tmp/ai-agent/zig-shards/shard-{0..3}.log`.

- Start 2026-11-28T13:17:02Z; end 13:23:00Z; runtime 358 s (5m58s); all four exit codes 0.
- Per shard (`N passed; N skipped; N failed`):
  - shard 0: 1074 passed, 10 skipped, 0 failed (of 1084)
  - shard 1: 1075 passed, 8 skipped, 0 failed (of 1083)
  - shard 2: 1071 passed, 12 skipped, 0 failed (of 1083)
  - shard 3: 1070 passed, 13 skipped, 0 failed (of 1083)
- **Totals: 4333 tests, 4290 passed, 43 skipped, 0 failed.**
  No logged errors, no memory leaks. Shard sums 4290 + 43 = 4333 exactly.
- All commands ran under `nice -n 19 ionice -c 3`. At most one other heavy build
  was active concurrently (machine cap of 2 respected).

### Workaround / caveat discovered (cwd for fixtures)

A first direct-shard attempt at 13:10:47Z (346 s) was launched from the project root
instead of `upstream/` and produced 28 `FileNotFound` failures (golden fixtures under
`src/terminal/snapshot/testdata/*.hex` and `src/font/testdata/glyf_rasterize.png`
are addressed by repository-relative paths). Its summary is preserved at
`/tmp/ai-agent/zig-shards/summary.wrongcwd.txt` (its per-shard logs were overwritten by
the corrected run). Re-running with
`cd /home/hakergeniusz/Projects/libphantom/upstream` gave 0 failures. **Any manual
`ghostty-test` invocation must set cwd to the upstream root.** The canonical
`zig build test` run already does this correctly.

### Verdict

**Oracle usable: YES.** The pinned upstream builds and its full Linux native test
suite passes (4290 passed, 43 skipped, 0 failed) with Zig 0.17.1. No source patch
was needed, so `/var/cache/zstd5/oracle-src` was not created; `upstream/` is clean
(`git status --porcelain` empty). No sudo, no system install.

Caveats for W3 parity work:

- The `test` build step does not include libghostty-vt tests; `build.zig:585` has
  `//test_step.dependOn(test_lib_vt_step);` commented out. A separate
  `zig build test-lib-vt` step exists and was not run by this card.
- Only the native x86_64-linux target was exercised; no cross targets, valgrind,
  or GUI/offscreen renderer runs. Some tests are inherently skipped (43).
- `-Dtest-shards=1` was used for the canonical run to avoid OOM at 2-5 GB available;
  the sharded count run used 4 processes for speed. Both agree: no failures.
- All toolchain, cache and fixture paths live under `/var/cache/zstd5/` or `/tmp/ai-agent/`;
  nothing was installed system-wide.
