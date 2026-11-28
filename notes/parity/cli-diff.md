<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT) -->
<!-- Analysis/evidence document, not ported source. Upstream pin: c4b980bff796ec248a395241593779c5bfa08a29 -->

# T-0302 - CLI byte-diff: `+show-config` and `+validate-config`

Date: 2026-11-28. Upstream pin: `c4b980bff796ec248a395241593779c5bfa08a29`
(`upstream/` HEAD verified with `git -C upstream rev-parse HEAD`; upstream tree NOT
modified). Workspace HEAD: `a8c24b81810e9ede01ebcc2f8571480eb875ff27`.

## Verdict (read first)

**Parity: NOT achieved.** 5 of 6 cases differ byte-for-byte and one case
(`validate-empty`) is an accidental empty-output match on a trivial input while
the action body is still a stub. Per the card, no parity is claimed for stubbed
actions. **All 6 differences are explained** by the exact blockers in section 6;
there are **zero unexplained diffs**. The oracle side is a real pinned Zig
binary; the Rust side is a real `phantom-cli` body invoked through a test-only
harness, not a simulated output.

## 1. Environment and pre-flight

- `free -g` before each build: 15 GB total / 4-5 GB available / 19 GB swap free.
- zcache-fs pre-flight: `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom`
  returned exit 1 (MISSING). Per BUILD-PROTOCOL.md, all cargo artifacts went to
  the fallback `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`. The mount
  was never debugged or remounted; only regenerable data was written to caches.
- Every heavy command ran under `flock -x tasks/build.lock` and
  `nice -n 19 ionice -c 3`. `tools/snapshot.sh` ran before the authoritative
  `cargo test --workspace`: snapshot at
  `/var/cache/zstd5/libphantom-snapshots/T-0302-clidiff` (HEAD `a8c24b8`,
  `UNCOMMITTED_LINES=0`; `git diff` ignores untracked new harness/evidence files).
- No GUI, no display-server/logind/session/swap/timeshift operations, no sudo,
  no secrets read, no push.

## 2. Binaries under test and how they were built

Zig oracle (pinned source, installed to regenerable cache prefix; exit 0):

```
cd /home/hakergeniusz/Projects/libphantom/upstream
ZIG_GLOBAL_CACHE_DIR=/var/cache/zstd5/zig-global-cache \
nice -n 19 ionice -c 3 /var/cache/zstd5/zig-0.17/zig build \
  --cache-dir /var/cache/zstd5/zig-cache \
  --prefix /var/cache/zstd5/zig-out \
  -Demit-exe=true -Demit-docs=false -Demit-terminfo=false \
  -Demit-test-exe=false -Demit-bench=false -Demit-helpgen=false
# ZIG_BUILD_STATUS=0; binary: /var/cache/zstd5/zig-out/bin/ghostty
```

Note: a system `/usr/bin/ghostty` exists but was NOT used; its provenance does
not match the pin. The oracle is the binary built from `upstream/` above
(Zig 0.17.1, per notes/oracle.md).

phantom-cli executor (test-only harness under `tools/`, no `port/` edits; exit 0):

```
cd /home/hakergeniusz/Projects/libphantom
flock -x tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target \
  CARGO_NET_OFFLINE=true nice -n 19 ionice -c 3 \
  cargo build --manifest-path tools/cli-parity/Cargo.toml --offline'
# binary: /var/cache/zstd5/libphantom-target/debug/phantom-cli-parity-harness
```

`tools/cli-parity/src/main.rs` calls the public seam
`phantom_cli::cli::main(&argv)` and exits with its status code. `phantom-cli` is
a library-only crate (no `src/main.rs`), so without this harness there is no
executable action to diff at all. The harness maps `RunError::ActionHelpRequested`
to exit 0; that path is not exercised by the cases below.

Byte-diff runner: `tools/cli-byte-diff.sh` (writes raw stdout/stderr, exit codes,
byte counts, sha256 and first differing byte to `notes/parity/evidence/`).

## 3. Identical inputs

All cases set `XDG_CONFIG_HOME` explicitly so the host config at
`~/.config/ghostty/config.ghostty` cannot leak into the oracle run. No
`XDG_CONFIG_DIRS` config files were found under `/etc/xdg` or `/usr/share`.

| Input | Path | sha256 |
|---|---|---|
| empty config | `/tmp/ai-agent/t0302-configs/empty/xdg/` (no `ghostty/config*`) | n/a |
| simple config | `/tmp/ai-agent/t0302-configs/simple/xdg/ghostty/config` | `3907840007d9b90721f33053c63b74156e8e0d66516c0f1e51b8f3485ee07a57` |
| invalid config | `/tmp/ai-agent/t0302-configs/invalid/xdg/ghostty/config` | `fc515dbff4f5dc006fbf90f1b7e0be7e71983d763e09e0252c03851d4bc4de1f` |

Simple config (4 lines, 92 bytes):

```
font-family = JetBrains Mono
font-size = 14
background = 0x1a1b26
window-decoration = false
```

Invalid config (2 lines, 45 bytes):

```
font-size = not-a-number
not-a-real-key = 42
```

The "empty" case still yields 133 bytes from the oracle because upstream's
`--changes-only` includes options whose defaults are environment-derived
(`command`, `working-directory`, `gtk-single-instance`, `auto-update-channel`,
`click-repeat-interval`). Both binaries ran with the same environment, so the
comparison is fair.

## 4. Exact commands

For each row, `XDG_CONFIG_HOME=<shown>` was set and stdout/stderr were captured
to separate files. `--no-pager` is passed to both sides for `+show-config`.

| Case | Zig oracle command | phantom-cli harness command |
|---|---|---|
| show-empty | `XDG_CONFIG_HOME=/tmp/ai-agent/t0302-configs/empty/xdg /var/cache/zstd5/zig-out/bin/ghostty +show-config --no-pager` | `XDG_CONFIG_HOME=/tmp/ai-agent/t0302-configs/empty/xdg /var/cache/zstd5/libphantom-target/debug/phantom-cli-parity-harness +show-config --no-pager` |
| show-simple | same with `XDG_CONFIG_HOME=/tmp/ai-agent/t0302-configs/simple/xdg` | same with `XDG_CONFIG_HOME=/tmp/ai-agent/t0302-configs/simple/xdg` |
| show-invalid | same with `XDG_CONFIG_HOME=/tmp/ai-agent/t0302-configs/invalid/xdg` | same with `XDG_CONFIG_HOME=/tmp/ai-agent/t0302-configs/invalid/xdg` |
| validate-empty | `XDG_CONFIG_HOME=/tmp/ai-agent/t0302-configs/empty/xdg /var/cache/zstd5/zig-out/bin/ghostty +validate-config` | `XDG_CONFIG_HOME=/tmp/ai-agent/t0302-configs/empty/xdg /var/cache/zstd5/libphantom-target/debug/phantom-cli-parity-harness +validate-config` |
| validate-simple | `XDG_CONFIG_HOME=/tmp/ai-agent/t0302-configs/empty/xdg /var/cache/zstd5/zig-out/bin/ghostty +validate-config --config-file=/tmp/ai-agent/t0302-configs/simple/xdg/ghostty/config` | same with `.../phantom-cli-parity-harness +validate-config --config-file=/tmp/ai-agent/t0302-configs/simple/xdg/ghostty/config` |
| validate-invalid | `XDG_CONFIG_HOME=/tmp/ai-agent/t0302-configs/empty/xdg /var/cache/zstd5/zig-out/bin/ghostty +validate-config --config-file=/tmp/ai-agent/t0302-configs/invalid/xdg/ghostty/config` | same with `.../phantom-cli-parity-harness +validate-config --config-file=/tmp/ai-agent/t0302-configs/invalid/xdg/ghostty/config` |

Runner: `nice -n 19 ionice -c 3 bash tools/cli-byte-diff.sh`.
Raw evidence: `notes/parity/evidence/{case}.{zig,rust}.{out,err}` and
`notes/parity/evidence/summary.tsv` (machine-readable; tab-separated).

## 5. Exact results

`E3B0C442...` below is the sha256 of the empty string
(`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`).
All stderr streams were empty (0 bytes) on both sides in all 6 cases.

| Case | Zig exit | Rust exit | Zig stdout bytes / sha256 | Rust stdout bytes / sha256 | First differing stdout byte |
|---|---:|---:|---|---|---|
| show-empty | 0 | 0 | 133 / `d720262490c3f8c2b97f1036b059ecc990028d33205213114f99090cac82dc10` | 0 / `e3b0c442...` | byte 1: `0x63` (`c`, EOF on Rust side) |
| show-simple | 0 | 0 | 313 / `ec5767ffe0bd0f52c6464d9e718a2921714435237f85ef5e3e446fc38fc9a6c2` | 0 / `e3b0c442...` | byte 1: `0x66` (`f`, EOF on Rust side) |
| show-invalid | 0 | 0 | 133 / `d720262490c3f8c2b97f1036b059ecc990028d33205213114f99090cac82dc10` | 0 / `e3b0c442...` | byte 1: `0x63` (`c`, EOF on Rust side) |
| validate-empty | 0 | 0 | 0 / `e3b0c442...` | 0 / `e3b0c442...` | identical (accidental; stubbed action) |
| validate-simple | 1 | 0 | 93 / `c5d2491b1e1b768962acd0f6b1997cab6d405bfdb79cc2501204d5e5dd57d18e` | 0 / `e3b0c442...` | byte 1: `0x2F` (`/`, EOF on Rust side) |
| validate-invalid | 1 | 0 | 184 / `eded3b7de1b5a68a518fec067dc9e816018ef0dbd5e42408ca7e817b0737b442` | 0 / `e3b0c442...` | byte 1: `0x2F` (`/`, EOF on Rust side) |

`cmp -l` prints no byte rows when one file is a strict prefix of the other, so
the runner reports the first out-of-range byte as `byte N: EOF-vs-decimal:V
(extra data in <file>)`; decimal 99 = `0x63`, 102 = `0x66`, 47 = `0x2F`.

### Raw oracle stdout (all phantom stdout files are 0 bytes)

`show-empty.zig.out` and `show-invalid.zig.out` (identical, 133 bytes):

```
command = /usr/bin/zsh
working-directory = inherit
click-repeat-interval = 500
gtk-single-instance = false
auto-update-channel = tip
```

`show-simple.zig.out` (313 bytes):

```
font-family = JetBrains Mono
font-family-bold = JetBrains Mono
font-family-italic = JetBrains Mono
font-family-bold-italic = JetBrains Mono
font-size = 14
command = /usr/bin/zsh
working-directory = inherit
window-decoration = none
click-repeat-interval = 500
gtk-single-instance = false
auto-update-channel = tip
```

`validate-simple.zig.out` (93 bytes):

```
/tmp/ai-agent/t0302-configs/simple/xdg/ghostty/config:3:background: invalid value "0x1a1b26"
```

`validate-invalid.zig.out` (184 bytes):

```
/tmp/ai-agent/t0302-configs/invalid/xdg/ghostty/config:1:font-size: invalid value "not-a-number"
/tmp/ai-agent/t0302-configs/invalid/xdg/ghostty/config:2:not-a-real-key: unknown field
```

## 6. Exact blockers (all diffs explained)

1. **`+show-config` body is a stub.** `port/phantom-cli/src/cli/show_config.rs:74`
   calls `show_config_text(...)`; that function (`:83-97`) only emits two
   optional `# key: doc` comment lines when `--docs` is set and otherwise
   returns `String::new()`. `show_config_from()` (`:99-102`) ignores its
   `&Config` argument and delegates to the same stub. The already-ported A6
   formatter `port/phantom-core/src/config/formatter_file.rs:12`
   (`format_config(config, docs, changed)`) is never called by the CLI. The
   CLI also never loads a `Config` (compare upstream
   `upstream/src/cli/show_config.zig:81-92`: `Config.default/load` then
   `FileFormatter.format`). This is a missing body/wiring, not a formatting
   bug; fixing it requires an A12 body card (or orchestrator card) editing
   `port/phantom-cli`, which T-0302 may not do (no cross-crate edits/bodies).

2. **`+validate-config` body is a stub.** `port/phantom-cli/src/cli/validate_config.rs:63`
   hardcodes `let diagnostics: Vec<Diagnostic> = Vec::new();`; `run_inner`
   (`:60-77`) only calls `std::fs::canonicalize` on the `--config-file` path and
   then returns 0. It never calls `phantom_core::config::{load,loadFile,finalize}`
   nor reads `Config::diagnostics` / `Config::errors`, so it cannot produce the
   oracle's diagnostic lines or exit 1. The façade seam
   `validate_config()` (`:83-87`) also returns `Vec::new()` unconditionally.

3. **Config path seam needs an orchestrator decision before wiring.** A6's
   `port/phantom-core/src/config.rs:904` (`preferredDefaultFilePath`) and
   `:930-938` (`loadDefaultFiles`) build paths from `$HOME/.config/ghostty/...`
   and ignore `XDG_CONFIG_HOME`, whereas the pinned oracle uses
   `$XDG_CONFIG_HOME/ghostty/{config.ghostty,config}` (upstream
   `src/config/file_load.zig:10-60`). `--config-file=...` handling also needs a
   CLI-to-A6 path override seam. Changing those public seams is explicitly out
   of scope for this body card (seam-first rule).

4. **Harness limitation (not an action defect):** the harness maps
   `RunError::ActionHelpRequested` to exit 0 without printing help, unlike
   Zig's `Action.run()`. No case here triggers that path.

## 7. Cargo evidence (card step 4)

Snapshot first: `nice -n 19 ionice -c 3 bash tools/snapshot.sh
/var/cache/zstd5/libphantom-snapshots/T-0302-clidiff` (exit 0).

```
flock -x tasks/build.lock -c 'cd /home/hakergeniusz/Projects/libphantom/port && \
  CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target CARGO_NET_OFFLINE=true \
  nice -n 19 ionice -c 3 cargo test --workspace --offline'
```

Exit **0**; 25 `test result:` lines totaling **1876 passed, 0 failed, 48
ignored**. Full log: `/tmp/ai-agent/t0302-cargo-test.log`. These Rust tests do
not exercise the two stubbed CLI action bodies end-to-end; the byte evidence
above is the authoritative parity result.

## 8. Acceptance

- Parity evidence: **FAIL** (5/6 byte-diff cases differ; 1 accidental match on
  a stub). Unexplained diffs: **0**.
- No upstream modification (`git -C upstream status --porcelain` clean), no seam
  changes, no `port/` crate edits by this card.
- Follow-up needed: an A12/orchestrator body card wiring A6 Config load + A6
  formatter + A6 diagnostics into `show_config.rs` / `validate_config.rs`,
  including correct `XDG_CONFIG_HOME` and `--config-file` handling, then re-run
  `tools/cli-byte-diff.sh`.
