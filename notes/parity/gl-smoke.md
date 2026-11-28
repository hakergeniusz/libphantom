<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# T-0304 - Offscreen EGL/llvmpipe GL smoke evidence

Date: 2026-11-28. Card: `tasks/cards/T-0304.md`. Upstream pin:
`c4b980bff796ec248a395241593779c5bfa08a29`. This is a **smoke test only**:
it proves context creation, GL loader wiring and shader compile/link on a
software renderer. **It makes no pixel-parity claim**; no frame was compared
against the upstream oracle.

## Pre-flight

- `free -g`: 4 GB available at card start; `free -m` immediately before each
  build/test showed 5995-6298 MB available (rule: do not build below 3 GB).
- `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom` -> **MISSING**
  (as recorded in `tasks/BUILD-PROTOCOL.md` and D9). Fallback target dir used:
  `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`. The mount was never
  probed beyond the pre-flight, never debugged or remounted.
- `tools/snapshot.sh` run before each authoritative run:
  `SNAPSHOT=/var/cache/zstd5/libphantom-snapshots/20261128T153426Z` (build)
  and `.../20261128T153521Z` (GL smoke), `HEAD=a8c24b81810e9ede01ebcc2f8571480eb875ff27`,
  `UNCOMMITTED_LINES=0` (new files were untracked at snapshot time).
- All builds/tests ran with `nice -n 19 ionice -c 3` and held
  `flock -x tasks/build.lock` for the whole command. No GUI app was launched
  against the host session; only `xvfb-run -a` sandboxes were used.
- Host GLX sanity check (`nice -n 19 ionice -c 3 xvfb-run -a env
  LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe glxinfo -B`): vendor Mesa,
  renderer `llvmpipe (LLVM 23.1.5, 256 bits)`, core profile 4.6, Mesa 26.3.1.
- EGL platform check (`nice -n 19 ionice -c 3 xvfb-run -a env
  LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe EGL_PLATFORM=x11 eglinfo -B`):
  EGL vendor `Mesa Project`, core renderer `llvmpipe (LLVM 23.1.5, 256 bits)`.
  Without `EGL_PLATFORM=x11` the host NVIDIA EGL vendor won, so the run below
  explicitly pins the X11 platform inside the Xvfb sandbox.

## Harness (new files, no port sources edited)

- `tools/gl-smoke/Cargo.toml`, `tools/gl-smoke/src/main.rs`.
- Both are new files: `SPDX-License-Identifier: MIT` + project copyright, no
  upstream provenance line needed (they are harness code, not ported source).
- The harness calls the port's own code paths:
  `phantom_render::render::Device::init(...)` (glutin EGL display + config,
  upstream `src/renderer/opengl/Device.zig` seam), then
  `glutin::display::GlDisplay::create_context` with OpenGL 4.3 core,
  `make_current_surfaceless()` (no window, no host surface),
  `glow::Context::from_loader_function_cstr(|name| display.get_proc_address(name))`,
  and finally the port's `PIPELINE_DESCS[i].init_pipeline(&gl)`
  (`pipeline.rs`, upstream `src/renderer/opengl/Pipeline.zig`), which checks
  `get_shader_compile_status` and `get_program_link_status`.
- The GLSL sources are the verbatim upstream assets expanded by
  `port/phantom-render/build.rs` from `port/phantom-render/shaders/glsl/`.
- No `port/` source, Cargo manifest, public seam or upstream file was changed.

## Exact commands and results

Build (exit 0, tail: `Finished dev profile [unoptimized] target(s) in 0.14s`):

```bash
cd /home/hakergeniusz/Projects/libphantom
flock -x tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target CARGO_NET_OFFLINE=true nice -n 19 ionice -c 3 cargo build --manifest-path tools/gl-smoke/Cargo.toml'
```

Authoritative smoke run (**exit code 0**):

```bash
cd /home/hakergeniusz/Projects/libphantom
flock -x tasks/build.lock -c 'nice -n 19 ionice -c 3 xvfb-run -a env LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe EGL_PLATFORM=x11 /var/cache/zstd5/libphantom-target/debug/gl-smoke'
```

Raw stdout/stderr of that run (verbatim):

```text
ENV DISPLAY=:102
ENV LIBGL_ALWAYS_SOFTWARE=1
ENV GALLIUM_DRIVER=llvmpipe
ENV EGL_PLATFORM=x11
SMOKE device=ok backend=EGL
SMOKE context_created=ok api=OpenGL-4.3-core
SMOKE glow_loader=ok
GL_VENDOR=Mesa
GL_RENDERER=llvmpipe (LLVM 23.1.5, 256 bits)
GL_VERSION=4.6 (Core Profile) Mesa 26.3.1-arch1.2
GL_SHADING_LANGUAGE_VERSION=4.60
SHADER bg_color compile=ok link=ok
SHADER cell_bg compile=ok link=ok
SHADER cell_text compile=ok link=ok
SHADER image compile=ok link=ok
SHADER bg_image compile=ok link=ok
SMOKE shaders_linked=5/5
SMOKE context_released=ok
SMOKE result=PASS
```

Workspace test (exit 0, 1876 passed / 0 failed / 48 ignored across all
crates; full log at `/tmp/ai-agent/t0304-cargo-test.log`):

```bash
cd /home/hakergeniusz/Projects/libphantom
flock -x tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target CARGO_NET_OFFLINE=true nice -n 19 ionice -c 3 cargo test --workspace --manifest-path port/Cargo.toml'
```

## Result summary

| Check | Result |
|---|---|
| zcache-fs mount | MISSING; fallback target dir used |
| EGL display + config via port `Device::init` | ok |
| EGL context 4.3 core, surfaceless current | ok (`DISPLAY=:102`, Xvfb sandbox) |
| glow loader via glutin `get_proc_address` | ok |
| GL vendor / renderer | `Mesa` / `llvmpipe (LLVM 23.1.5, 256 bits)` |
| GL version / GLSL | `4.6 (Core Profile) Mesa 26.3.1-arch1.2` / `4.60` |
| Upstream GLSL pipelines compiled + linked | 5/5 (`bg_color`, `cell_bg`, `cell_text`, `image`, `bg_image`) |
| Context released symmetrically | ok |
| `cargo test --workspace` | exit 0, 1876 passed, 0 failed, 48 ignored |
| Pixel parity | **not tested, not claimed** |
| Unexplained diffs | none (no comparison performed) |

## Blockers

None. One environment caveat: EGL_PLATFORM must be set to `x11` inside Xvfb,
otherwise the host NVIDIA EGL library is selected instead of Mesa llvmpipe.
The harness asserts that the renderer string contains `llvmpipe`, so a driver
mix-up fails loudly rather than silently reporting a false pass.
