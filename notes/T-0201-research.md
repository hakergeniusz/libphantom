<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT) -->
<!-- Analysis/report document, not ported source. Upstream pin: c4b980bff796ec248a395241593779c5bfa08a29 -->

# T-0201 research: resolving the three W2 wiring cuts (T-0120 / T-0121 / T-0122)

Date: 2026-11-28. Reader: orchestrator. Scope: READ-ONLY research in `upstream/`
(read-only clone pinned at `c4b980bff796ec248a395241593779c5bfa08a29`) and
`port/`. No code edits, no commits, no QUEUE.jsonl changes were made by this
card. All line ranges below refer to those two trees as they stand today.

## 0. Non-negotiable rules (repeated verbatim from the card)

- Provenance headers (SPDX MIT + Upstream: src/<path> @ c4b980b + date); upstream pin c4b980b, never rebase; tests 1:1; seam-first (cross-crate changes are separate orchestrator cards); translation not redesign; no premature optimization.
- Cache: CARGO_TARGET_DIR=/mnt/bad-computer/rust-build-cache/libphantom/target-live via zcache-fs; pre-flight `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom`; if missing or hanging, fall back to /var/cache/zstd5/libphantom-target and report; NEVER debug or remount /mnt/bad-computer; only regenerable data on the mount.
- CPU: EVERY heavy command as `nice -n 19 ionice -c 3 <cmd>`. `free -g` before builds; max 2 concurrent heavy builds machine-wide; flock on tasks/build.lock.
- Session safety: never gdm/gnome-shell/display-server/logind/swapoff/swapon/timeshift/logout; never launch GUI apps on the host session.
- Tooling: fd (never find), rg (never grep), trash (never rm), uv (never pip), bun/deno (never npm/node); timeouts everywhere; background + polling for long work; RTK-condensed output is complete.
- Local commits fine; NO push/upload without explicit user approval; no sudo; never read secrets; never --break-system-packages.

This card did no builds, so the cache and CPU rules did not fire. The three
recommendations below are seams only; each implementation must be its own W2
orchestrator card before any W1 agent touches these files.

## 1. Current crate graph and the three cut points

From `notes/T-0006.md:138-154` and the live manifests:

```
phantom-util                              (leaf; no internal deps)
   |-> phantom-vt, phantom-os, phantom-font
   |        phantom-render -> util, vt, font, os
   |        phantom-core   -> util, vt, os, font, render   (NOT termio)
   |        phantom-termio -> util, vt, core, os, render   (NOT used by core)
```

`port/phantom-core/Cargo.toml:7-12` has no `phantom-termio` edge;
`port/phantom-termio/Cargo.toml:7-12` has `phantom-core`. Adding `core -> termio`
directly would close a cycle. All three cuts are instances of the same Zig fact
recorded in `notes/area-map.md:1500`: the upstream declaration graph has 39
two-cycles after stripping tests, including `A5 <-> A8`, `A1 <-> A7` and
`A10 <-> A6/A8`.

## 2. Cut 1: App/Surface <-> termio (T-0120)

### (a) Upstream behavior that must be preserved

The edge into termio is owned by `Surface`, not by `App`:

- `upstream/src/Surface.zig:29` imports `termio.zig` directly.
- `upstream/src/Surface.zig:134-135`: `io: termio.Termio` and
  `io_thread: termio.Thread` are Surface-owned fields.
- `upstream/src/Surface.zig:608-609`: `termio.Thread.init(alloc)` is created
  during `Surface.init`, with `errdefer io_thread.deinit()`.
- `upstream/src/Surface.zig:661-721`: `termio.Exec.init` (child command, env,
  shell integration, cursor blink, working directory, term, pre/post-fork
  info), `termio.Mailbox.initSPSC`, `termio.Termio.DerivedConfig.init(alloc,
  config)` and `termio.Termio.init(...)`. The critical line is `:720`:
  `.surface_mailbox = .{ .surface = self, .app = app_mailbox }`. The IO side
  holds a live pointer back to the surface and to the app mailbox.
- `upstream/src/Surface.zig:754-767`: separate OS threads spawn for
  `renderer.Thread.threadMain` and `termio.Thread.threadMain`.
- `upstream/src/Surface.zig:895-920` (`queueIo`): writes are dropped in
  readonly mode (`.write_small/.write_stable/.write_alloc`), everything else
  goes to `self.io.queueMessage(msg, mutex)`. This filter must stay on the
  surface side of any seam.
- `upstream/src/Surface.zig:1872-1892` (`updateConfig`): allocates a
  `termio.Termio.DerivedConfig` on the surface allocator, pushes
  `.change_config = .{ .alloc, .ptr }` to termio, and pushes the renderer
  `ChangeConfig` message; order is renderer push first (`:1881`), termio push
  second (`:1882-1887`), then `queueRender()` (`:1890`).
- `upstream/src/Surface.zig:1019` routes an inbound `.change_config` message to
  `updateConfig`; `upstream/src/App.zig:175` is the app-side fan-out
  (`surface.core().handleMessage(.{ .change_config = config })`). `App.zig`
  itself has no `termio` import, so only `Surface` needs the seam.

The reverse edge is just as concrete:

- `upstream/src/termio/Termio.zig:13,16,18-23` imports `termio.zig`, `global`,
  `renderer`, `apprt`, `os`, `config`; `:56` declares
  `surface_mailbox: apprt.surface.Mailbox`.
- `upstream/src/apprt/surface.zig:6-11,186-207`: that `Mailbox` contains
  `surface: *Surface` and `app: App.Mailbox`, and `push()` wraps an
  `apprt.surface.Message` into `App.Message.surface_message`.
- `upstream/src/termio/Options.zig:3-7,15,41`: `full_config: *const Config`
  and `surface_mailbox: apprt.surface.Mailbox` in termio init options.
- `upstream/src/termio/message.zig:40-43,120-132`: `change_config` carries an
  allocated `*termio.Termio.DerivedConfig` with explicit `deinit`; `:142-146`
  asserts `@sizeOf(Message) == 40` (a 1:1 test to keep).

So the Zig cycle is `Surface -> Termio -> apprt.surface.Mailbox -> Surface`
plus `Termio -> Config(phantom-core)`. Moving `Config` to a shared crate is not
minimum; the seam is.

### (b) Recommended Rust plan: injected `IoSeam` on Surface (no cycle)

Keep `phantom-termio -> phantom-core` exactly as it is. Add an integration-side
adapter that depends on both crates and inject it into `Surface`:

```rust
// new: port/phantom-core/src/io_seam.rs
pub enum IoMessage { /* 1:1 subset of termio::Message variants Surface emits:
    WriteSmall, WriteStable, WriteAlloc, ChangeConfig(config_id), Resize,
    SizeReport, ClearScreen, ScrollViewport, SelectionScroll, JumpToPrompt,
    StartSynchronizedOutput, LinefeedMode, Focused, ColorSchemeReport,
    VisibilityReport, Inspector, Crash, KittyClipboardGrant* */ }

pub trait IoSeam {
    fn init(&mut self, opts: IoOptions) -> Result<(), Error>;
    fn queue(&mut self, msg: IoMessage, mutex: MutexState);
    fn change_config(&mut self, config: &crate::config::Config) -> Result<(), Error>;
    fn spawn_threads(&mut self) -> Result<(), Error>;
    fn wake(&mut self);
    fn deinit(&mut self);
}
```

`Surface` stores `io: Option<Box<dyn IoSeam>>`; `queueIo`'s readonly filter
stays in `Surface`, and only the final `queueMessage` becomes
`self.io.queue(...)`. The adapter (new W2 crate, e.g. `port/phantom-app/`, or
part of `phantom-capi`) holds `phantom_termio::Termio` + `Thread` + `Exec` +
`Mailbox`, implements `IoSeam`, maps `IoMessage` to `termio::Message` and owns
thread join/drop. `App` needs no termio type: it keeps passing the seam into
each `Surface` it creates, matching `App.zig` having no direct termio import.

Why not the alternatives: moving `Config` to `phantom-util` drags the 11,451
LOC `config/Config.zig` plus cli/os edges into the leaf crate (violates
"minimum"); making `Surface` generic over a termio type still requires `core`
to name `termio` traits/types and closes the cycle. The injected trait is the
only option that leaves both manifests unchanged in dependency direction.

### (c) Exact port files/signatures affected

- `port/phantom-core/src/surface.rs:124-145`: add
  `pub io: Option<Box<dyn crate::io_seam::IoSeam>>` to `Surface` (upstream
  fields `io`/`io_thread` live in the adapter instead).
- `port/phantom-core/src/surface.rs:151-156` (`Surface::init`): add a seam
  parameter; replace the current no-op init with `io.init(...)` and
  `io.spawn_threads()` at the upstream points (`:608-721`, `:754-767`).
- `port/phantom-core/src/surface.rs:197-225` (`handleMessage`, `updateConfig`):
  call `io.change_config(config)` in the same position as upstream
  `:1872-1892`; keep renderer push before IO push.
- `port/phantom-core/src/app.rs:101-136` (`App::create` / `App::init`): accept
  a seam factory or pass-through so new surfaces receive their adapter.
- `port/phantom-core/src/lib.rs`: add `pub mod io_seam;` and re-export
  `IoSeam`, `IoMessage`, `MutexState`.
- New `port/phantom-app/src/lib.rs` (+ `Cargo.toml` depending on core, termio,
  vt, render): the only place that names both `phantom_core` and
  `phantom_termio`.
- `port/phantom-termio/src/termio/message.rs:63-107`: no signature change
  required; optionally add `impl From<core::io_seam::IoMessage> for Message`
  in the adapter, never inside `phantom-termio` (that would reintroduce
  `termio -> core` on a new type).

### (d) C ABI parity risk (T-0202 / T-0203)

Low symbol risk, medium behavior risk. The internal ABI entry points
`ghostty_app_new`, `ghostty_app_update_config`, `ghostty_surface_new`,
`ghostty_surface_update_config` (`upstream/include/ghostty.h:1188,1197,1204,1210`)
keep their signatures because only `Surface`'s private field changes. The
danger is behavioral: if the readonly write filter
(`Surface.zig:904-916`) is moved into the adapter or bypassed, an embedder can
write to the PTY in readonly mode. The `Message` size-40 test
(`termio/message.zig:142-146`) is not a C ABI golden but must stay green, so do
not add variants to `termio::Message`; `IoMessage` lives in core. Thread
startup/deinit order (`:754-767`, `:723-725`) must be preserved so
`ghostty_app_new`/`ghostty_surface_new` do not return before IO is live.

## 3. Cut 2: vt C API input encoders (T-0121)

### (a) Upstream behavior that must be preserved

`upstream/src/lib_vt.zig:122-161` defines `pub const input` and imports only
targeted files (`:128-131`): `input/paste.zig`, `input/key.zig`,
`input/key_encode.zig`, `input/mouse_encode.zig`, plus focus from
`terminal.focus` and mouse action/button from `input/mouse.zig` (`:156-157`).
The re-exports at `:134-160` are the Zig vt public API; `:551-565` runs
`refAllDecls(input)`. The C side force-exports 30+ encoder symbols at
`lib_vt.zig:195-236` (key_event_*, key_encoder_*, focus_encode, paste_is_safe,
paste_encode, terminal_paste, mouse_event_*, mouse_encoder_*), re-exported via
`upstream/src/terminal/c/main.zig:40-44,132-176` and declared in
`include/ghostty/vt/key/encoder.h`, `key/event.h`, `mouse/encoder.h`,
`mouse/event.h`, `paste.h`, `focus.h`.

The encoders themselves are nearly dependency-free byte transforms:

- `upstream/src/input/paste.zig:1-119`: `Options`, `max_frame_size`,
  `isSafe`, `encode` (`[]u8` and `[]const u8` forms), `encodeWriter`; only
  `Terminal` (`:2`) is used by `Options.fromTerminal` (`:16-21`).
- `upstream/src/input/key.zig:1-120,542-...`: `KeyEvent`, `Action`, `Key`,
  `Mods`, `bindingHash`, `effectiveMods`. The `dcimgui` import (`:4`) is only
  for `Key.imguiKey` (`:542-543`), an inspector convenience, not encoding.
- `upstream/src/input/key_encode.zig:1-10,14-82,86-...`: `Options` (modes,
  `KittyFlags`, `macos_option_as_alt`), `fromTerminal` (`:59`), `encode`
  (`:82`). Imports `terminal/kitty/key.zig`, `config.zig` (`OptionAsAlt`),
  `terminal/Terminal.zig`, `function_keys.zig`, `key.zig`, `kitty.zig`.
- `upstream/src/input/mouse_encode.zig:1-51,81-...`: `Options`, `Event`,
  `Pos`, `encode`; imports `renderer/size.zig`, `terminal/point.zig`,
  `key.zig`, `mouse.zig`, `terminal/main.zig`; `fromTerminal` at `:41-50`.
- `upstream/src/input/key_mods.zig`, `input/mouse.zig`,
  `input/function_keys.zig`, `input/kitty.zig`, `input/keycodes.zig`,
  `input/config.zig` are sibling data/type modules.

This is exactly the `A1 -> A7` edge counted 17 times in
`notes/area-map.md:1497`, and `notes/T-0006.md:187-191` records the local stub.

### (b) Recommended Rust plan: move the pure encoders into `phantom-util`

`phantom-util` is a leaf and is already a dependency of both `phantom-vt`
(`port/phantom-vt/Cargo.toml`) and `phantom-core`
(`port/phantom-core/Cargo.toml:8`). The Rust encoders are currently self
contained: `rg` over `port/phantom-core/src/input/` found no `phantom_vt`,
`phantom_render`, `crate::config` or `crate::surface` references in
`{key,paste,key_encode,mouse_encode}.rs`. So the move is mechanical:

1. New `phantom_util::input` with submodules copied from
   `port/phantom-core/src/input/{key,key_mods,keycodes,function_keys,kitty,mouse,mouse_encode,paste,key_encode,config}.rs`.
   Keep all `#[repr(...)]` attributes: `Action`/`Key`/`OptionAsAlt` are
   `#[repr(i32)]` in the port (`input/config.rs:9-16`, `input.rs:38-44`),
   which matches the C enums.
2. Leave `Binding`, `Trigger`, `Parser`, `Command`, `InspectorMode`,
   `ctrl_or_super` and the app-facing `KeyEncodeOptions`/`PasteOptions`/
   `MouseEncodeEvent` wrappers in `phantom-core::input`
   (`port/phantom-core/src/input.rs:79-155`): they are app semantics, not vt
   API.
3. Do **not** port `Key.imguiKey` into `phantom-util`; that would pull
   `dcimgui` into the leaf crate. Keep it feature-gated in
   `phantom-inspector` if parity requires it (the current port omits it).
4. Keep the `fromTerminal`-style helpers out of `phantom-util`: upstream
   `paste.Options::fromTerminal` (`paste.zig:16-21`),
   `key_encode.Options::fromTerminal` (`key_encode.zig:59`) and
   `mouse_encode.Options::fromTerminal` (`mouse_encode.zig:41-50`) take vt
   `Terminal`/render size. Re-add thin adapters in `phantom-core` or
   `phantom-vt` that read vt state and fill the util `Options` structs. This is
   a translation seam, not a behavior change: the encoded bytes are unchanged.
5. Re-export, do not duplicate: `port/phantom-vt/src/lib.rs:37-86` replaces
   its stub `pub mod input` with `pub use phantom_util::input;`-style
   re-exports; `port/phantom-core/src/input.rs:19-35` re-exports the same
   modules so there is one source of truth and one copy of the 1:1 tests.

Duplicating the encoders behind the vt C ABI (the alternative in T-0121) is
rejected: two copies of 105+24+17 upstream test blocks will drift, and
`ghostty_key_encoder_encode` would stop matching `phantom_core::input::encodeKey`.

### (c) Exact port files/signatures affected

- `port/phantom-util/src/lib.rs:13-16`: add `pub mod input;` plus the ten
  submodule declarations above.
- New files under `port/phantom-util/src/input/`: `mod.rs`, `key.rs`,
  `key_mods.rs`, `keycodes.rs`, `function_keys.rs`, `kitty.rs`, `mouse.rs`,
  `mouse_encode.rs`, `paste.rs`, `key_encode.rs`, `config.rs` (all with
  provenance headers naming the matching `src/input/*.zig @ c4b980b`).
- `port/phantom-vt/src/lib.rs:37-86`: delete the local stub (`FocusEvent`,
  `Key`, `KeyEvent`, `KeyMods`, `MouseAction`, `MouseButton`, `encodeFocus`,
  `isSafePaste`, `encodePaste`, `encodeKey`, `encodeMouse`, `PasteError`) and
  re-export `phantom_util::input` under the same names; keep
  `max_focus_encode_size` (upstream `focus.max_encode_size`) sourced from the
  vt focus module.
- `port/phantom-core/src/input.rs:19-35,156-203`: change `use` paths to
  `phantom_util::input::*`; keep the seam-level wrappers at `:56-93` and the
  `ref_all_decls` test at `:205-228`.
- `port/phantom-core/src/input/{key,paste,key_encode,mouse_encode,config}.rs`
  and the other seven sibling files: `pub use` shims only, no logic duplication.
- `port/phantom-vt/src/c.rs:78-90` and the W2 encoder functions: call
  `phantom_util::input` directly; no signature changes to the `extern "C"`
  functions.

Tests to move 1:1 with the code: `input/paste.zig` 17 blocks,
`input/key.zig` 4, `input/key_encode.zig` 105, `input/mouse_encode.zig` 24,
`input/key_mods.zig` 24, `input/mouse.zig` 1, `input/function_keys.zig` 1,
`input/kitty.zig` 1 (counts from `notes/area-map.md:463-480`).

### (d) C ABI parity risk (T-0202 / T-0203)

Highest of the three cuts. This is the only cut that touches the public vt C
ABI directly. The exported symbol set from `lib_vt.zig:195-236` and the sized
struct/enum layouts in `include/ghostty/vt/{key,key/encoder,key/event,mouse,
mouse/encoder,mouse/event,paste,focus}.h` must be byte-identical: keep
`ghostty_key_event_s`, `ghostty_mouse_event_s` sized-struct rules and all
`_MAX_VALUE` enum sentinels. Specific hazards:

- A type moving crates must not change `repr`, field order or enum backing
  integers (`OptionAsAlt` is `#[repr(i32)]` today; C reads a `c_int`).
- `KittyFlags`/`key.Mods` bit layout feeds `ghostty_key_encoder_set` and
  must not be recomputed differently in the two call paths.
- `paste.encodeWriter`'s 4-byte staging behavior
  (`port/phantom-core/src/input/paste.rs:73-90`) must remain the same so
  `ghostty_paste_encode` writes identical bytes for chunk boundaries.
- Because both C ABI and app path call the same `phantom-util` functions, any
  bug affects both; that is preferable to divergence but means the W2 export
  test must run the upstream 1:1 encoder tests, not just symbol diffing.

## 4. Cut 3: renderer `Message::ChangeConfig` payload (T-0122)

### (a) Upstream behavior that must be preserved

`upstream/src/renderer/message.zig:4,10-53` imports `config.zig` (`:4`) and
defines `change_config` with `alloc`, `thread: *Thread.DerivedConfig` and
`impl: *Renderer.DerivedConfig` (`:49-53`). `initChangeConfig(alloc, config)`
(`:86-104`) allocates both derived configs, calls
`renderer.Thread.DerivedConfig.init(config)` and
`renderer.Renderer.DerivedConfig.init(alloc, config)`, with `errdefer` cleanup;
`deinit` (`:106-116`) destroys both.

- `upstream/src/renderer/Thread.zig:103-111`: thread-derived config is just
  `scrollback_compression: bool` read from `config.@"scrollback-compression"`.
- `upstream/src/renderer/generic.zig:585-639`: impl-derived config has ~30
  fields (font thicken/features/styles, cursor colors and opacity,
  background/foreground/selection/search colors, padding color, custom
  shaders, background image, links, vsync, colorspace, blending, blur,
  `scroll_to_bottom_on_output`, custom shader animation, ...) copied out of
  `*const configpkg.Config` into an arena. The comment at `:585-587` states the
  intent: avoid passing `Config` pointers around because of memory management.
- `upstream/src/Surface.zig:1872-1892` is the only producer: it calls
  `rendererpkg.Message.initChangeConfig(self.alloc, config)` and pushes the
  message to `self.renderer_thread.mailbox` before queueing the termio change.
- `upstream/src/Surface.zig:1019` and `upstream/src/App.zig:175` are the
  inbound config-change path; `include/ghostty.h:880,1076,1197,1210` are the
  corresponding embedder-facing config actions.

`renderer/message.zig` has **zero** upstream test blocks
(`notes/area-map.md:713`), so no test waiver is needed for this seam; parity is
proven through the config-change path and renderer state tests instead.

### (b) Recommended Rust plan: trait seam with derived-config payload

Do not move `config::Config` (11,451 LOC) into `phantom-util`, and do not make
`phantom-render` depend on `phantom-core`. Keep the derived config types where
they belong (`phantom-render`) and make the *source* of their fields abstract:

```rust
// new: port/phantom-render/src/render/config_seam.rs
pub trait RendererConfigSource {
    fn thread_derived(&self) -> crate::render::thread::DerivedConfig;
    fn impl_derived(&self) -> Result<crate::render::options::DerivedConfig,
                                     crate::render::Error>;
}

// port/phantom-render/src/render/message.rs
pub enum Message {
    // ...
    ChangeConfig {
        thread: Box<thread::DerivedConfig>,
        impl_: Box<options::DerivedConfig>,
    },
}

impl Message {
    pub fn init_change_config<S: RendererConfigSource>(source: &S)
        -> Result<Message, Error> { /* mirror upstream :86-104 */ }
}
```

Implement `RendererConfigSource for phantom_core::config::Config` in
`phantom-core` (it already depends on `phantom-render`, so no cycle and no
orphan-rule problem). The implementation is the translation of
`generic.zig:627-...` and `Thread.zig:106-110`: field reads from `Config` into
the renderer-owned derived structs. Make sure those derived structs stay
**self-contained in `phantom-render`** (plain Rust colors/paths, no
`phantom_core::config::*` field types); this is already the shape of
`port/phantom-render/src/render/options.rs:16-21` and
`port/phantom-render/src/render/generic.rs:14-21`.

Fallback if W1 lands derived configs with core-typed fields: use an opaque
handle plus derive callback in `phantom-util`
(`struct ConfigHandle(*const c_void); type DeriveFn = fn(*const c_void) -> ...`).
This keeps the graph acyclic but loses type safety and is therefore second
choice. It mirrors the precedent already used for termio in
`port/phantom-termio/src/termio/message.rs:75-79` (`ChangeConfig { config_id }`).

### (c) Exact port files/signatures affected

- `port/phantom-render/src/render/message.rs:40-42`: replace
  `ChangeConfig,` (payload-less) with the two-box payload above; restore
  `init_change_config` and make `deinit` (`:55-58`) drop the boxes.
- New `port/phantom-render/src/render/config_seam.rs` with the trait;
  `port/phantom-render/src/render.rs:34-35` re-exports it alongside `Message`
  and `RendererDerivedConfig`.
- `port/phantom-render/src/render/thread.rs:8-14` and
  `port/phantom-render/src/render/options.rs:16-21`: keep `DerivedConfig::init`
  but make the fields constructible from the trait's results; no change to
  `Thread` or `Renderer` signatures.
- New `port/phantom-core/src/config/render_seam.rs` (or an impl block in
  `port/phantom-core/src/config.rs`): `impl phantom_render::render::RendererConfigSource
  for Config`.
- `port/phantom-core/src/surface.rs:220-225` (`updateConfig`): call
  `Message::init_change_config(config)` and push to the renderer mailbox at
  the point corresponding to `Surface.zig:1874-1881`, before the termio seam
  call from cut 1.
- `port/phantom-render/Cargo.toml:7-11`: unchanged (must NOT gain
  `phantom-core`).

### (d) C ABI parity risk (T-0202 / T-0203)

Lowest of the three cuts. `renderer::Message` is an internal Rust enum, not a
`ghostty.h` or `include/ghostty/vt/*.h` type, so no exported symbol or struct
layout changes. The visible risk is behavior of
`ghostty_surface_update_config` / `ghostty_app_update_config`
(`include/ghostty.h:1197,1210`): a stale or partially derived config would
change colors, fonts, padding or vsync after a reload. Mitigations: (1) keep
the two-message push order from `Surface.zig:1881-1887`; (2) derive both
structs on every config change, never cache the pointer upstream warns about
(`generic.zig:585-587`); (3) drop the old payload on message handling or
`deinit` so no Arc/box leaks across reloads. No new `#[repr(C)]` types are
introduced; if the fallback opaque handle is chosen, keep it entirely inside
the Rust crates and never expose it via an `extern "C"` function.

## 5. Recommended resolution order and cross-cutting cautions

1. T-0121 first (`phantom-util::input`): unblocks the vt C ABI card T-0202
   with no changes to the other two seams, and the Rust code is already free of
   cross-crate references, so the move is low risk.
2. T-0122 second (renderer trait seam): small, local, no C symbol impact.
3. T-0120 last (`IoSeam` + integration adapter): it is the only cut that needs
   a new crate/thread assembly and therefore belongs immediately before the
   internal ABI card (T-0203).

Cross-cutting cautions:

- Keep upstream pin `c4b980b`; do not "fix" the cycle by rebasing upstream.
- Translation, not redesign: all three plans preserve upstream variant order,
  field values and byte-level encodings; the only new items are a trait seam,
  a module move and one integration adapter.
- No premature optimization: do not combine crates, do not inline encoders
  into the C ABI, and do not change `MessageData(u8, 38/255)` sizing to make
  the wiring easier.
- Seam-first: after this research, each cut needs its own implementation card;
  no W1 agent should edit `port/phantom-vt/src/lib.rs`,
  `port/phantom-render/src/render/message.rs`,
  `port/phantom-core/src/surface.rs` or the `input/` files for wiring reasons.
- Provenance: every moved or new `.rs` file needs SPDX MIT, project copyright,
  `Upstream: src/<path> @ c4b980bff796ec248a395241593779c5bfa08a29` and port
  date; genuinely new seam files use the SPDX + project copyright form only
  (per PLAN.md section 1 and `notes/T-0006.md:213-215`).

Open question for the orchestrator (non-blocking): choose the integration
crate name for the T-0120 adapter (`phantom-app` vs folding it into
`phantom-capi`). Default in this research is a dedicated `phantom-app` crate so
the C ABI crate stays a thin surface. No user input is needed to proceed with
T-0121 or T-0122.
