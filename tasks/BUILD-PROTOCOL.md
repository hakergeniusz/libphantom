# Build protocol (mandatory for every agent)

The machine has ~4 GB available RAM. Machine-wide cap: at most 2 concurrent
heavy builds (zig oracle builds count). To keep the parallel W1 wave safe, ALL
cargo/zig commands that compile must go through the global lock:

```bash
flock -x /home/hakergeniusz/Projects/libphantom/tasks/build.lock -c \
  'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo test -p <crate>'
```

The zcache-fs mount `/mnt/bad-computer/rust-build-cache/libphantom` is MISSING
(pre-flight 2026-11-28); never debug or remount it. The fallback target dir is
`/var/cache/zstd5/libphantom-target`. Only regenerable artifacts go there.

Rules:
- `free -g` before any build. If available memory < 3 GB, do not start a build.
- Hold the lock for the whole build/test command, not just its start.
- Work over 30 minutes goes to background with a PID file and short poll slices.
- Shell tool `timeout` is in milliseconds (60000 = 60s); always pass a real one.
- No GUI apps, no display-server/logind/swap/timeshift operations, no sudo.
