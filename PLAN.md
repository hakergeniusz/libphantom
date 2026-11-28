# LIBPHANTOM - Master Plan: Porting libghostty (Ghostty terminal core) from Zig to Rust

- Date: 2026-11-28. Status: plan only; execution happens outside ZCode. Any orchestrator (human, opencode, pi, cron-driven agents) can run it; this file is self-contained.
- Upstream: https://github.com/ghostty-org/ghostty - MIT license (confirmed via GitHub API), observed state: version 1.4.1-dev, `minimum_zig_version 0.17.0`, roughly 14.5 MB of Zig source plus C/C++ (vendored), GLSL and Metal shaders.
- Port type: NORMAL PORT, no clean room. Ghostty is MIT, so agents read the Zig source directly; the job is translation, not independent reimplementation. MIT copyright and license notices are preserved everywhere (section 1).
- Target: Rust workspace in `port/` producing the libphantom crates, with C ABI compatibility for libghostty embedders.
- Build cache: `/mnt/bad-computer/rust-build-cache/libphantom/` (user-designated; see section 9).
- Design priority: subagent-first. File-based task cards, seam-first interface skeletons, parallel module ports, and a hard machine-wide cap of 2 concurrent heavy builds.

## 0. Summary

Port the library side of Ghostty ("libghostty") from Zig to Rust: the new standalone libghostty-vt library (terminal sequence parsing + terminal state, C + Zig API), the internal embedder C ABI (`include/ghostty.h`), and every supporting subsystem (config, font, renderer, termio, input, unicode, terminfo, cli, os glue, data structures). A pinned upstream clone is the single source of truth. Subagents port module areas in parallel against seam skeletons, porting upstream tests 1:1 alongside code. Parity is proven by: ported unit tests, differential screen-state fuzzing against the upstream core, CLI output diffing, and building upstream example embedders against the new C ABI unchanged. Excluded from v1: the macOS Swift app, the GTK app runtime (apprt), the Metal renderer, the imgui inspector, and the wasm target - each explicitly deferred (section 2).

## 1. License and attribution (normal port, MIT preserved)

- Upstream license: MIT. This port is a derivative work of a permissive project, which is exactly why no clean room is needed: read, translate, and keep the notices.
- `LICENSE`: copy the upstream MIT license text. Add `NOTICE.md`: "libphantom is a Rust port of Ghostty's libghostty (https://github.com/ghostty-org/ghostty), copyright Mitchell Hashimoto and Ghostty contributors, MIT".
- Provenance header in every ported file:
  - Ported from upstream: `SPDX-License-Identifier: MIT`, `Upstream: src/<path> @ <upstream_sha>`, port date.
  - New files: `SPDX-License-Identifier: MIT` with project copyright line.
- Copied verbatim assets (GLSL shader files, shell-integration scripts, terminfo data, embedded text/data tables): keep upstream license headers where present; they are upstream files and stay attributed.
- No license scrubbing: never strip upstream copyright lines from copied content.
- Provenance headers are the audit trail (this replaces the attestation log a clean room would need; no rooms exist here).

## 2. Scope boundary ("entire libghostty")

- IN (v1):
  - `src/terminal` + `src/terminal.zig` (parser, screen, paged storage, selection, search, charsets, OSC/kitty handling), `src/simd` (SIMD parser), `src/unicode`, `src/terminfo` - the libghostty-vt substance.
  - libghostty-vt packaging surface: its public C API, headers, and the CMake consumer story (`dist/cmake`, `include/`, `example/`) so external embedders can link libphantom the same way.
  - The internal embedder ABI: `include/ghostty.h` (ghostty_config/app/surface/inspector/action surface) implemented in Rust.
  - `src/termio` (read/write/exec IO threads), `src/config`, `src/input` (key encoding), app/surface/mailbox/action core (root-level `src/*.zig` files and `src/lib` internals), `src/font` (discovery, shaping, sprites), `src/renderer` (OpenGL + GLSL), `src/os` (Linux glue), `src/cli` (+show-config and friends), `src/datastruct` and sync utilities.
- OUT (v1), each with a stub or documented deferral:
  - `macos/` (Swift app) and `src/apprt/` (GTK/macOS app runtimes): they consume the C API; porting them is a phase-2 project (the GTK apprt compiling against libphantom is the natural follow-up).
  - Metal renderer paths (`#ifdef __APPLE__` surface in the ABI): stubbed; cannot be tested on this Linux machine.
  - `src/inspector` (imgui-based): deferred behind a cargo feature.
  - `src/wasm` / `zig_js` targets: deferred.
  - `src/crash`: minimal port or defer; `src/benchmark` becomes criterion benches instead; `src/build` (build-system helpers) becomes cargo/build.rs equivalents only where needed; `src/stb` and vendored C stay as-is if the renderer needs them.
- libghostty-vt vs internal API ordering: vt first (it is the stable public direction with its own tags), internal ABI second. The exact module boundaries of the ongoing upstream split are mapped in T-0003 and recorded in `notes/BASELINE.md`; the README says the split is in progress, so verify rather than assume which `src/lib` files belong to which library.

## 3. Repository layout

```
~/Projects/libphantom/
  PLAN.md           this file
  BASELINE.md       upstream pinned sha, version, stats, area map summary
  LICENSE NOTICE.md README.md
  upstream/         pinned git clone of ghostty (READ-ONLY reference; never modified)
  port/             the Rust cargo workspace (all crates)
  tasks/            QUEUE.jsonl + cards/T-####.md
  tools/            cache packer, differential dumpers, test runner, corpus gen
  notes/            decision records, zig-to-rust idioms guide, oracle results
```

- `upstream/` is cloned once and pinned to a commit sha recorded in BASELINE.md. Upstream drift policy: rebase only by explicit user decision.
- `port/` never contains a `target/` dir (section 9).

## 4. Subagent model

- Task cards: `tasks/QUEUE.jsonl` (one JSON object per card: id, type, area, title, status queued/claimed/done/blocked, deps, outputs, owner) plus self-contained `tasks/cards/T-####.md`. A fresh subagent must execute a card with zero other context. Atomic claim via flock on `tasks/queue.lock` or a move into `tasks/claimed/`.
- No rooms and no attestation log: every agent may read `upstream/` freely. The provenance headers (section 1) are the audit trail.
- Waves:
  - W0 baseline + decisions (T-0001..T-0006, mostly sequential, small cards).
  - W1 area ports: one card per area A1..A16 (section 6), spawned IN PARALLEL once T-0006 lands. Each card lists: upstream file inventory (paths + sha), target crate/module, upstream tests to port, and acceptance criteria.
  - W2 C ABI + integration: capi crates, app/surface assembly, example embedder builds (needs several W1 areas).
  - W3 parity + perf: differential fuzzing, terminal test suites, CLI byte-diff, benchmarks (can start per-area as soon as that area lands).
  - W4 packaging: pkg-config + CMake install compat, docs, README port-status matrix.
- Seam-first rule (critical for parallel subagents): T-0006 delivers thin COMPILING skeletons of every crate with public interfaces ported from upstream (struct/trait/enum/function signatures; bodies `todo!()` where not yet ported). W1 area cards then fill bodies inside their own crate without editing other crates' seams; a cross-crate interface change is its own orchestrator-coordinated card.
- Concurrency: no GUI observation needed in W0-W2. W3 renderer parity runs offscreen (EGL/llvmpipe under Xvfb, never the host session). Machine-wide limit: max 2 concurrent heavy builds, upstream zig oracle builds included; check `free -g` before starting any build.
- Every area card requires porting tests alongside code: acceptance = `cargo test` green AND every upstream test block in the area's files ported or explicitly waived with a one-line reason recorded in the card.

## 5. Baseline (W0 cards)

- T-0001: repo init (layout above), LICENSE + NOTICE.md, BASELINE.md; clone upstream and pin (record `upstream_sha` + version 1.4.1-dev).
- T-0002: upstream oracle. Fetch the pinned Zig 0.17 toolchain tarball (verify checksum, unpack to `/var/cache/zstd5/zig-0.17/`, no system install), build ghostty (`nice -n 19 ionice -c 3`), run `zig build test` on Linux, record pass counts, runtime, and any environment caveats into `notes/oracle.md`. This is the behavioral oracle all parity work compares against.
- T-0003: mapping doc. Exact file inventory per area (`rg --files upstream/src/<area>`), LOC counts, upstream test-block counts (`rg -c 'test "'`), inter-area dependency graph, and the libghostty-vt boundary map (what lives in `src/lib`, `dist/cmake`, `include/`, `example/`, vt tags). Output: `notes/area-map.md` feeding W1 card contents.
- T-0004: decision spikes D1..D11 (small parallel cards; see section 7). Each spike: read the upstream code involved, write a tiny Rust proof, record the decision in `notes/decisions.md`.
- T-0005: tooling. Cache packer (section 9), differential screen-state dumper (same input bytes -> identical text dump of grid, styles, cursor, scrollback from both cores), test-runner script, corpus generator.
- T-0006: seam skeletons. Cargo workspace with all crates compiling, public APIs ported from upstream signatures, bodies stubbed. This is the gate that unblocks W1 parallelism.

## 6. Module areas (upstream -> crate)

| Area | Upstream | Target crate | Notes |
|---|---|---|---|
| A1 terminal core | `src/terminal.zig`, `src/terminal/` | `phantom-vt` | parser, screen, paged storage (PageList), selection, search, charsets, OSC; largest area; may split into multiple cards |
| A2 SIMD parser | `src/simd/` | `phantom-vt` | scalar-first port, optimization card later (D8) |
| A3 unicode | `src/unicode/` + uucode dep | `phantom-vt` | tables and properties; parity via upstream tests (D5) |
| A4 terminfo | `src/terminfo/` | `phantom-vt` | parsing/encoding; includes data |
| A5 termio | `src/termio/` | `phantom-termio` | read/write/exec IO threads, pty glue (D1) |
| A6 config | `src/config/` | `phantom-core` (config module) | format parsing, diagnostics; +show-config parity |
| A7 input | `src/input/` | `phantom-core` (input module) | key encoding, triggers, bindings |
| A8 app/surface core | root `src/*.zig` (App, Surface, mailbox, actions, event), `src/lib/` | `phantom-core` | the embedder object model; W0 maps `src/lib` precisely |
| A9 font | `src/font/` | `phantom-font` | discovery (fontconfig), faces (freetype), shaping (harfbuzz), sprites (D3, D4) |
| A10 renderer | `src/renderer/`, GLSL files | `phantom-render` | OpenGL backend + shaders verbatim (D9); Metal deferred |
| A11 os glue | `src/os/` | `phantom-os` | Linux platform bits; macOS parts deferred |
| A12 cli | `src/cli/` | `phantom-cli` | +show-config, +validate-config, +list-fonts, +list-keybinds, +list-actions, etc. |
| A13 data structures | `src/datastruct/`, `src/extra/` | `phantom-util` | shared containers, sync primitives, arenas (D2) |
| A14 inspector | `src/inspector/` | `phantom-inspector` (feature) | imgui-based; deferred behind cargo feature (D10) |
| A15 shell-integration | `src/shell-integration/` | copied into `phantom-termio` data | scripts stay shell; embed/ship with attribution |
| A16 misc | `src/crash`, `src/synthetic`, `src/benchmark`, `src/stb` | various | crash: minimal; synthetic: corpus gen for fuzzing; benchmark: criterion benches; stb: vendored as-is if needed |
| EXCLUDED | `src/apprt/`, `macos/` | - | phase 2; consumes the C API |

Counts and exact file lists are filled by T-0003 into `notes/area-map.md`; W1 card contents come from that map.

## 7. Decision points (resolved by T-0004 spikes)

- D1 event loop / IO: upstream uses libxev (read/write threads per terminal). Options: tokio vs mio+rustix. Recommendation: tokio for velocity, behind an IO trait seam so a mio backend stays possible.
- D2 allocators/arenas: Zig arena/GeneralPurposeAllocator patterns -> bumpalo + typed-arena where lifetime-safe, plain Rust ownership where the Zig arena was just convenience. Paged storage (PageList): mirror upstream's page semantics in safe Rust first, benchmark in W3.
- D3 shaping: upstream harfbuzz -> harfbuzz bindings first for shaping parity; rustybuzz (pure Rust) as a later experiment. Pin harfbuzz version in BASELINE.md.
- D4 font discovery/faces: fontconfig + freetype via bindings (freetype-rs, fontconfig-rs) for parity; CoreText path deferred with macOS.
- D5 unicode tables: upstream uses uucode. Decide: reuse generated tables vs unicode-segmentation/unicode-width. Parity gate: grapheme/width decisions must match upstream test expectations exactly.
- D6 terminal search: check upstream's engine (own implementation vs regex dep) in T-0003; match the same behavior; if regex syntax differs, document or use onig crate.
- D7 images: zigimg -> image crate; kitty graphics protocol decode parity tests.
- D8 SIMD: Rust stable first (scalar + core::arch where trivially safe); std::simd is nightly, avoid unless user opts in. Differential fuzz proves the scalar port before any SIMD optimization card.
- D9 GL renderer: glow + upstream GLSL files used verbatim (attributed); offscreen EGL/llvmpipe for tests; wgpu is a future option, not v1.
- D10 inspector: imgui-rs wraps the same C++ lib; defer behind cargo feature, optional late card.
- D11 Zig-to-Rust idiom guide: W0 deliverable `notes/zig-to-rust-idioms.md` so every area agent translates consistently: tagged unions -> enums with payloads, errdefer -> drop guards, comptime tables -> const generics or build.rs generation, @atomic ops -> std::sync::atomic, xev callbacks -> tokio tasks/channels.

## 8. Testing and parity strategy

- Unit: 1:1 port of upstream `test` blocks into Rust `#[test]`s, same names, same cases. Per-area coverage percentage (ported / total upstream blocks) reported in the area card.
- Differential fuzz: corpus from upstream test data, `src/synthetic` generators, and generated edge cases; run identical byte streams through the upstream core (zig harness with a state dumper) and `phantom-vt` (same dump format); diff. W3 gate: zero unexplained diffs.
- Terminal suites: map `upstream/test/` contents in T-0003 (esctest/vttest if present) and run them against a headless surface.
- CLI parity: byte-diff `+show-config`, `+validate-config`, `+list-keybinds`, `+list-actions`, `+list-fonts` outputs between upstream ghostty and phantom-cli on identical inputs.
- C ABI parity: symbol diff (`nm`/`objdump`) of libphantom's exported surface vs `ghostty.h` declarations; then build upstream `example/` embedders (and Ghostling if feasible) UNMODIFIED against libphantom via pkg-config/CMake. They must compile and run unchanged.
- Performance: criterion benches on parser/shaping/render hot paths vs upstream zig benchmark numbers (order-of-magnitude sanity; strict perf parity is a W3+ goal, not a gate).

## 9. Build cache

- GOAL (user directive, 2026-11-28): cargo points DIRECTLY at the mount: `CARGO_TARGET_DIR=/mnt/bad-computer/rust-build-cache/libphantom/target-live`, with files compressed on the fly (zstd level 5) and files under 1 MiB grouped into ~1 MiB chunks.
- Mechanism: the shared **zcache-fs** FUSE filesystem (spec: `~/Projects/zcache-fs/PLAN.md`) is mounted over that path; its backing store lives on the same sshfs mount under `rust-build-cache/.raw/libphantom/`. Do NOT point cargo at the raw sshfs path, and do not probe or reconfigure the `/mnt/bad-computer` mount itself.
- Fallback (gate = zcache-fs T-0007 benchmarks): local live target `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target` plus the pack-and-move flow (`cache-pack.sh`: `zstd -5`; files >= 1 MiB individually; smaller files tarred together until ~1 MiB per chunk; content-hash-keyed `manifest.json`; archives moved in batches; `nice -n 19 ionice -c 3`, never while cargo runs).
- Zig toolchain and upstream build caches: `/var/cache/zstd5/zig-0.17/` and Zig's cache dir under `/var/cache/zstd5/` (optionally through zcache-fs; see zcache-fs T-0008).

## 10. Host machine rules (mandatory for every agent on this machine)

- CPU priority: ALWAYS `nice -n 19 ionice -c 3` for compiling, running, testing, packing, or any other CPU-intensive work. No exceptions (user rule, 2026-11-28).
- Session safety: never `gdm`/`gnome-shell`/display-server/logind/`swapoff`/`swapon`/timeshift/logout operations; never launch GUI apps on the host session; W3 rendering runs offscreen under Xvfb. Context: on 2026-11-28 a session died minutes after a 27 GB swapoff with 4 cargo builds active; gdm itself never restarted.
- Memory guard: `free -g` before heavy builds; max 2 concurrent heavy builds machine-wide (upstream zig oracle builds count).
- Tooling: `fd` not find, `rg` not grep, `trash` not rm, `uv` not pip, `bun`/`deno` not npm/node; every Bash call has a timeout; long work goes to background with polling; RTK-condensed output is complete.
- Files: work in `~/Projects/libphantom/`; scratch in `/tmp/ai-agent/`; persistent caches in `/var/cache/zstd5/`.
- Secrets and privileges: never read `.env*`, `*.key`, `*.pem`, `.ssh`, `.zsh_secrets`; never use sudo; never `--break-system-packages`; never reboot/shutdown.
- Network: cloning upstream, fetching the Zig tarball, and fetching crate deps are expected; verify checksums; nothing gets pushed anywhere without explicit user approval.

## 11. Risks

- Scale: ~14.5 MB of Zig is a multi-week W1. Mitigation: small cards, seam skeletons, per-area acceptance, no area card spanning multiple crates.
- Zig 0.17 toolchain: very new; the oracle build may hit environment issues. Mitigation: pinned tarball, record every workaround in `notes/oracle.md`.
- Semantic translation gaps: comptime, allocators, errdefer, libxev callback model. Mitigation: D11 idiom guide + T-0004 spikes before W1.
- Performance-sensitive storage (paged terminal state, SIMD parser): correctness first, perf cards in W3; do not prematurely optimize during porting.
- Renderer parity without a real GPU: llvmpipe validates correctness, not performance; strict GL perf parity is out of v1 scope.
- Upstream drift: pinned sha; rebase only by explicit user decision (record in BASELINE.md).
- Dependency version drift (harfbuzz, freetype, fontconfig): pin versions, record in BASELINE.md.

## 12. Task queue seed

- T-0001 repo init + pin upstream; T-0002 zig oracle; T-0003 area map; T-0004 D-spikes (parallel); T-0005 tooling; T-0006 seam skeletons.
- T-0100..: W1 area cards A1..A16 (from `notes/area-map.md`; A1 may split into several cards).
- T-0200..: W2 capi + integration cards (vt C API packaging, internal ABI, example embedder builds).
- T-0300..: W3 parity/perf cards (differential fuzz, suites, CLI diff, benches, SIMD optimization).
- T-0400..: W4 packaging (pkg-config, CMake compat, docs, port-status matrix).

## 13. Definition of done and handoff report

1. Every in-scope area ported with upstream tests ported 1:1 (coverage % reported per area), `cargo test` green.
2. Differential fuzzing: zero unexplained screen-state diffs vs the upstream oracle.
3. Upstream `example/` embedders compile and run against libphantom's C ABI unchanged; ABI symbol diff clean vs `ghostty.h` (excluding documented deferrals).
4. CLI parity byte-diffs green for the ported `+` actions.
5. Benchmarks recorded; performance deviations documented.
6. LICENSE + NOTICE.md + provenance headers complete; `rg -L` audit that no ported file lacks an SPDX line.
7. Port-status matrix in README: per area, ported/tested/deferred; deferred items (Metal, apprt, inspector, wasm, macOS font paths) listed explicitly.
8. Handoff report saved to `tasks/REPORT.md`: license finding (MIT port, notices preserved), parity evidence (unit coverage, fuzz, suites, CLI diff, ABI), performance notes, and the explicit list of what was NOT verified.
