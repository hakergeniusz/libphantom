<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# T-0308 - GL pixel parity (Zig oracle vs Rust phantom-render)

Date: 2026-11-28. Card: `tasks/cards/T-0308.md`. Upstream pin:
`c4b980bff796ec248a395241593779c5bfa08a29` (`upstream/`, READ-ONLY, unchanged).
Verdict: **PASS on the tested scope**. 15/15 offscreen RGBA8 frames are
byte-identical between the two cores; `byte_diffs=0`, `pixel_diffs=0`,
`max_channel_delta=0`. The scope is the five upstream GLSL pipelines driven by
shared synthetic state snapshots; see "What is NOT proven" below.

## Pre-flight and environment

- `free -g` before builds: 3-6 GB available (memory gate met; no build was
  started below 2 GB). `free -m` before the authoritative cargo test:
  6 GB available.
- `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom` -> exit 1
  (MISSING). Fallback `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`
  used throughout. The mount was never probed, debugged or remounted.
- `tools/snapshot.sh /var/cache/zstd5/libphantom-snapshots/t0308-gl-pixel`:
  `SNAPSHOT=.../t0308-gl-pixel`, `HEAD=b11eb5f2f9e8a9059204fb8bf24d9ce1ae091055`,
  `UNCOMMITTED_LINES=1748` (other W3 agents were editing the tree concurrently).
- Every build/run/diff command used `/usr/bin/nice -n 19 /usr/bin/ionice -c 3`
  and held `flock -x tasks/build.lock` for the full command.
- Two separate `xvfb-run -a` sandboxes were used, one per core. No GUI app was
  launched against the host session; no display/logind/swap/timeshift operation
  was performed.
- Both cores asserted `GL_RENDERER=llvmpipe (LLVM 23.1.5, 256 bits)` and
  `GL_VERSION=4.6 (Core Profile) Mesa 26.3.1-arch1.2`; env inside each sandbox:
  `DISPLAY=:103` (Rust run) / Xvfb-assigned (Zig run),
  `LIBGL_ALWAYS_SOFTWARE=1`, `GALLIUM_DRIVER=llvmpipe`, `EGL_PLATFORM=x11`.
  Without `EGL_PLATFORM=x11` the host NVIDIA EGL vendor wins (T-0304 caveat).

## Why a full upstream renderer harness is not used (structural reason)

1. Upstream's `build.zig` exports only the `ghostty-vt` Zig modules
   (`src/build/GhosttyZig.zig`). There is no exported renderer/OpenGL module to
   import into a harness.
2. Pointing a standalone Zig module at
   `upstream/src/renderer/opengl/shaders.zig` fails at compile time:
   `error: import of file outside module path` for `../../quirks.zig` and
   `../../math.zig`. `upstream/` is READ-ONLY, so a shim cannot be added there.
3. Workaround used here: byte-identical copies of the pinned upstream
   `shaders.zig`, `Pipeline.zig`, `quirks.zig`, `math.zig` and all ten GLSL
   assets live under `tools/gl-pixel/zig-oracle/upstream/src/`, with a
   harness-owned `shaders_entry.zig` module root. A harness-owned empty
   `font/main.zig` stub satisfies the unused `const font = @import(...)` in
   upstream's `quirks.zig` (Zig resolves the import file even when unused).
   The Zig core therefore runs upstream's **own** `Shaders.init` /
   `Pipeline.init` code, not a reimplementation.
4. Driving upstream's `generic.zig` (Terminal/Surface -> uniforms/vertex data)
   would additionally require the app, config, font atlas, shaping and page
   storage graph. That is deliberately out of scope for this pixel-parity card;
   the harness supplies state bytes directly instead.

## Harness (new files only; no `port/` or `upstream/` source edited)

- `tools/gl-pixel/gen_states.py`: deterministic generator of one shared input
  (`states.bin`). Three 64x32 states: `blank`, `cursor-contrast` (cursor-wide,
  linear blending/correction, min-contrast 4.5, padding) and `atlas-color`
  (color atlas, alpha backgrounds, repeated bg image). Uniform block (144 B,
  std140), cell backgrounds, `CellText` (32 B), `Image` (48 B), `BgImage` (8 B)
  vertices and three fixed 16x16 textures come from this one file, so both
  cores consume identical bytes.
- `tools/gl-pixel/rust/`: glow 0.18 + glutin 0.32 EGL harness. Compiles/links
  the five pipelines via `phantom_render::PIPELINE_DESCS[i].init_pipeline`
  (port `build.rs`-expanded upstream GLSL), asserts `Uniforms` size/offsets,
  uploads the shared bytes, renders each pipeline in isolation into an offscreen
  RGBA8 FBO, reads pixels and writes `s<state>_<pipeline>.rgba` plus
  `input_echo.bin`.
- `tools/gl-pixel/zig-oracle/`: Zig 0.17 harness. Creates EGL context through
  upstream's `opengl` package (glad EGL, pinned C sources statically linked),
  builds all five pipelines through upstream `Shaders.init`, then performs the
  same draw/read/dump sequence.
- `tools/gl-pixel/compare.py`: byte-exact pixel diff, nonblank check, SHA-256
  per frame, input-echo equality check.
- `tools/gl-pixel/shader_identity.py`: verbatim GLSL and `#include` expansion
  identity check across `upstream/`, `port/` and the Zig harness copy.
- `tools/gl-pixel/run.sh`: one-command reproduction of build + both runs +
  both verifiers. `tools/gl-pixel/.gitignore` excludes Zig's regenerated
  `zig-pkg/` dependency unpack directory (16 MB of third-party sources).
- Files are new harness code: SPDX MIT + project copyright. Copied upstream
  Zig/GLSL assets are byte-identical to the pin and are labelled as such; no
  upstream copyright line was stripped.

### Rust harness build pin

The working tree of `port/` was being edited concurrently by other W3 cards and
failed to compile (`phantom-vt` errors changed from run to run: missing
`Selection::init` argument, missing `DeviceStatus`). The Rust harness therefore
builds against `git archive HEAD port` unpacked at
`/var/cache/zstd5/libphantom-gl-pixel/head/`; verification showed this snapshot
equals commit `b11eb5f2f9e8a9059204fb8bf24d9ce1ae091055` (same hash for
`port/phantom-vt/src/c.rs`). No `port/` file was edited by this card.

## Exact commands and exit codes

```bash
cd /home/hakergeniusz/Projects/libphantom
free -g
mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom   # exit 1 = missing
/usr/bin/nice -n 19 /usr/bin/ionice -c 3 bash tools/snapshot.sh \
  /var/cache/zstd5/libphantom-snapshots/t0308-gl-pixel

/usr/bin/nice -n 19 /usr/bin/ionice -c 3 uv run python \
  tools/gl-pixel/gen_states.py /var/cache/zstd5/libphantom-gl-pixel/states.bin
# generated ... states=3 size=64x32 ; sha256
# de9308a021060a184fbe811e458541bf65d3c40d123e0bfd98347da52f640c8b

flock -x tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target \
  CARGO_NET_OFFLINE=true /usr/bin/nice -n 19 /usr/bin/ionice -c 3 \
  cargo build --manifest-path tools/gl-pixel/rust/Cargo.toml'   # exit 0

cd tools/gl-pixel/zig-oracle
flock -x tasks/build.lock -c 'ZIG_GLOBAL_CACHE_DIR=/var/cache/zstd5/zig-global-cache \
  /usr/bin/nice -n 19 /usr/bin/ionice -c 3 /var/cache/zstd5/zig-0.17/zig build \
  --cache-dir /var/cache/zstd5/zig-cache-gl-pixel \
  --prefix /var/cache/zstd5/zig-out-gl-pixel --summary none'   # exit 0
cd /home/hakergeniusz/Projects/libphantom

flock -x tasks/build.lock -c '/usr/bin/nice -n 19 /usr/bin/ionice -c 3 xvfb-run -a \
  env LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe EGL_PLATFORM=x11 \
  /var/cache/zstd5/zig-out-gl-pixel/bin/zig-gl-pixel'           # exit 0
# ZIG frames=15 result=PASS

flock -x tasks/build.lock -c '/usr/bin/nice -n 19 /usr/bin/ionice -c 3 xvfb-run -a \
  env LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe EGL_PLATFORM=x11 \
  /var/cache/zstd5/libphantom-target/debug/gl-pixel-rust'       # exit 0
# RUST frames=15 result=PASS
# One earlier attempt failed with Device::init: OpenGLFailed (transient EGL
# contention); the retry above succeeded with no code change.

/usr/bin/nice -n 19 /usr/bin/ionice -c 3 uv run python \
  tools/gl-pixel/shader_identity.py                             # exit 0
/usr/bin/nice -n 19 /usr/bin/ionice -c 3 uv run python \
  tools/gl-pixel/compare.py /var/cache/zstd5/libphantom-gl-pixel/zig \
  /var/cache/zstd5/libphantom-gl-pixel/rust                     # exit 0
```

`tools/gl-pixel/run.sh` was then executed end-to-end (exit 0) and reproduced
the same shader-identity and zero-diff results; raw log at
`/tmp/ai-agent/t0308-run-sh.log`.

Raw logs: `/tmp/ai-agent/t0308-zig-run.log`, `t0308-rust-run.log`,
`t0308-shader-identity.log`, `t0308-pixel-diff.log`, `t0308-rust-build.log`,
`t0308-cargo-test.log` (all ephemeral; the dumps themselves are under
`/var/cache/zstd5/libphantom-gl-pixel/`).

## Results

### Shader-byte identity (exit 0)

All ten upstream GLSL assets are byte-identical across `upstream/`,
`port/phantom-render/shaders/glsl/` and the Zig harness copy. SHA-256 of the
verbatim files:

| File | sha256 |
|---|---|
| `bg_color.f.glsl` | `fdbaf6009a460ce029b1e1f7ac9b242d44986e5ba2177c194e0a6bc177313a42` |
| `bg_image.f.glsl` | `b5390d69cfdacca036ec9d7795ea0381aaa94cd0ef15aa3764f95ea3d742eea1` |
| `bg_image.v.glsl` | `68e72909d1eb8fb6eba194ae8394e98276e1466cf9a63c671b47184a1c51191e` |
| `cell_bg.f.glsl` | `fa3b1f4129e4d697c505f36678471f7a9a8481dd150f10465f5a44675df96ab9` |
| `cell_text.f.glsl` | `14b22d7160df7203e33573a7174a4ff9f886f2ef3e2f4c8cb7e329e9bf2b1eea` |
| `cell_text.v.glsl` | `95a12a0f6059e28210e3f7690c574e2c91243204c870aa156024f88f6f8d4404` |
| `common.glsl` | `1950572690a2ddc73fbbdc7082c487082bce2a07f75a45a4bfc248922e3fa92f` |
| `full_screen.v.glsl` | `81c0fa37516a56c1fc23ab3b2e207055287cb2dfacaada3945f170bf8a150441` |
| `image.f.glsl` | `aa73482e456b06583fca805c6732d12a4b2c2937c27c45396cb84b4c63850a4c` |
| `image.v.glsl` | `d4874d0af710c0b3dba631ac3bcda1fc903cce2f0c8bdfbce5b9545a911bab67` |

`#include "common.glsl"` expansion was also compared byte-for-byte for all nine
pipeline shader sources (upstream `processIncludes` vs port `build.rs`), all
identical. Expanded hashes: `bg_color.f` `12634c43...`, `cell_bg.f` `21bf9fa7...`,
`cell_text.v` `c27b72a5...`, `cell_text.f` `30265259...`, `image.v` `f7b734d2...`,
`image.f` `909d0da2...`, `bg_image.v` `3545bc0c...`, `bg_image.f` `95578e2b...`,
`full_screen.v` `81c0fa37...` (full digest list in
`/tmp/ai-agent/t0308-shader-identity.log`).

### Input identity and pixel diff (exit 0)

`input_echo.bin` (global textures + every state's uniform/vertex bytes) is
byte-identical: 3344 bytes, SHA-256
`df2d43237f423ece355db222bb486e16d19927342930b5d5a934c857fa3afa3f` in both
cores. Rust layout assertion: `Uniforms size=144 offsets=ok pipelines=5`;
Zig: `uniforms_size=144 celltext_size=32`.

Each frame is a 64x32 RGBA8 buffer (8192 bytes) rendered with a cleared FBO and
one pipeline. All 15 frames are nonblank. Pixel-diff summary (per frame:
`byte_diffs / pixel_diffs / max_delta`, all zero):

| State | bg_color | cell_bg | cell_text | image | bg_image |
|---|---|---|---|---|---|
| 0 blank | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 |
| 1 cursor-contrast | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 |
| 2 atlas-color | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 |

Totals: `frames=15 byte_diffs=0 pixel_diffs=0 max_channel_delta=0`. Both cores'
SHA-256 digests match for every frame; e.g. `s0_cell_text`
`93f78a2b8a0d54dc9b85e5dc7c9cca1bd471db8271e39fa0f15aaaa3bf2730c1`,
`s1_image` `87472dff050bfa28afdde6fc30b32c01284981583c0c2016848588ffa77ad806`,
`s2_cell_text` `dec1cd6b3eb7e6afef291b3efefc63747426814df9622dbe90e64a75f2a1cb87`.
Full 15-line table with all digests is in `/tmp/ai-agent/t0308-pixel-diff.log`.

### Mandated workspace gate (blocked by concurrent edits, not by this card)

```bash
cd /home/hakergeniusz/Projects/libphantom
flock -x tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target \
  CARGO_NET_OFFLINE=true /usr/bin/nice -n 19 /usr/bin/ionice -c 3 \
  cargo test --workspace --manifest-path port/Cargo.toml'   # exit 101
```

Failure is in another agent's in-flight `phantom-vt` edit:
`error[E0425]: cannot find type DeviceStatus in module super` at
`phantom-vt/src/stream.rs:723:52` (and the corresponding lib target). No file
was changed to work around it. The same `port/` sources at committed HEAD
`b11eb5f2...` compile and link successfully in the Rust pixel harness.
Orchestrator should rerun this gate once the concurrent edit lands.

## What is NOT proven

- Not a full upstream renderer comparison: upstream `generic.zig`,
  `Frame.zig`/`RenderPass.zig` state-to-uniform/vertex computation, terminal
  size/padding metrics, cursor rendering policy and selection overlays were not
  exercised. The three states are handcrafted snapshots, not outputs of a
  terminal grid processed by upstream's renderer.
- Glyph atlas and image textures are synthetic deterministic patterns, not
  freetype/harfbuzz rasterized glyphs or decoded Kitty images.
- Each pipeline is rendered alone after a clear. The final composited frame
  (multi-pass blending order across pipelines) is not compared.
- No parser, config, font, or app/surface code is involved; terminal byte
  streams are out of scope.
- llvmpipe on Xvfb validates functional bit-level behavior, not GPU performance
  or vendor-specific driver differences. Metal is deferred by PLAN.md section 2.
- The Rust harness uses committed HEAD, not any uncommitted worktree changes
  made by other agents after the snapshot.
- The workspace `cargo test --workspace` gate did not pass because of a
  concurrent edit (details above).

## Seams / blockers for the orchestrator

- No seam change is needed from this card. The Zig shader module is not
  exported by upstream's build system; the harness works around it with
  verbatim copies. If a future card wants upstream's `generic.zig` pipeline
  driven directly, it needs an orchestrator card to add a reusable upstream
  renderer test module (do not patch `upstream/` locally).
- Rerun the workspace test gate after `phantom-vt/src/stream.rs` compiles again.
