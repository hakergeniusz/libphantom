<!-- SPDX-License-Identifier: MIT -->
<!-- libphantom idiom guide; copyright (c) 2026 libphantom contributors (MIT).
     Upstream reference: ghostty @ c4b980bff796ec248a395241593779c5bfa08a29 (MIT). -->

# Zig-to-Rust translation recipes (D11)

Purpose: every W1 area agent translates the pinned upstream Zig the same way. This is a **port**,
not a redesign: keep names, field order, discriminants, error cases and test cases. Line numbers
below refer to `upstream/` at sha `c4b980bff796ec248a395241593779c5bfa08a29`. Where upstream uses
comptime magic Rust has no direct equivalent for, prefer an explicit/static structure over clever
macros; the goal is a reviewer who can diff the two files side by side.

Quick map:

| Zig | Rust | Watch out |
|---|---|---|
| `union(enum)` / `union(Tag)` | `enum` with payload variants | preserve variant names and payload types; unit variants for payload-less cases |
| `errdefer` | RAII local + `Drop` guard (disarm on success) | `defer` runs on success too; `errdefer` must not |
| comptime table / `@embedFile` / `@Struct` | `const fn` + `const` array, `build.rs` generation, const generics, explicit named structs | keep data byte-identical; no nightly |
| `@atomicLoad`/`@cmpxchgStrong`/`std.atomic.Value` | `std::sync::atomic::{Atomic*, Ordering}` | map `.unordered` to `Relaxed`, `.acq_rel` to `AcqRel` |
| libxev callbacks + `Completion` + `CallbackAction` | `tokio::spawn` + `mpsc`/`Notify` + `select!` | `.rearm` = stay in loop, `.disarm` = break |
| `ArenaAllocator` | `bumpalo::Bump` / `typed_arena::Arena` / plain ownership | `std::alloc::Allocator` is unstable |
| `error{...}` / `Allocator.Error || error{...}` | `enum Error` + `Result<T, E>` + `From` impls | Rust OOM aborts; use `try_reserve` where upstream returns `OutOfMemory` |
| `test "name"` | `#[test] fn name()` in `#[cfg(test)] mod tests` | port every block 1:1, same cases |

---

## 1. Tagged unions -> enums with payloads

Upstream examples:

- `upstream/src/terminal/stream.zig:34-117`: `pub const Action = union(Key)` with ~90 variants;
  payload-less (`bell`, `linefeed`, `tab_set`) and payload-carrying (`print: Print`,
  `cursor_up: CursorMovement`, `erase_display_below: bool`, `apc_put_slice: ApcPutSlice`).
- `upstream/src/renderer/message.zig:9-60`: `pub const Message = union(enum)` with `crash`,
  `focus: bool`, `font_grid: struct { grid, set, new_key, old_key }`, `resize: renderer.Size`.
- `upstream/src/termio/mailbox.zig:18-45`: `pub const Mailbox = union(enum) { spsc: struct { queue, wakeup } }`
  with `switch (self.*)` dispatch and `errdefer` inside an associated init.

Rust recipe:

```rust
// Mirrors upstream/src/terminal/stream.zig:36-117 (Action).
pub enum Action {
    Print(Print),
    PrintSlice(PrintSlice),
    PrintRepeat(usize),
    Bell,                        // payload-less variant
    EraseDisplayBelow(bool),     // single payload: tuple variant
    CursorUp(CursorMovement),
    ApcPutSlice(ApcPutSlice),
}

// Mirrors upstream/src/renderer/message.zig:31-43 (anonymous struct payload).
pub enum Message {
    Crash,
    Focus(bool),
    FontGrid {
        grid: Arc<SharedGrid>,
        set: Arc<SharedGridSet>,
        new_key: SharedGridSetKey,
        old_key: SharedGridSetKey,
    },
}

fn handle(msg: Message) {
    match msg {
        Message::FontGrid { new_key, old_key, .. } => { /* ... */ }
        Message::Focus(focused) => { /* ... */ }
        Message::Crash => { /* ... */ }
    }
}
```

Rules: anonymous Zig struct payloads become named struct variants; `switch` becomes exhaustive
`match` (no default arm unless upstream has an `else`); `if (x == .variant)` becomes `matches!` or
`if let`. Do **not** add `#[repr(...)]` unless the enum crosses the C ABI (`include/ghostty.h`),
where discriminants must match the C enum values exactly.

---

## 2. `errdefer` -> RAII locals / drop guards

Upstream examples:

- `upstream/src/renderer/opengl/Pipeline.zig:40-70`: after each `gl.Program.createVF`,
  `gl.Framebuffer.create`, `gl.VertexArray.create` there is an `errdefer ...destroy()`; `defer`
  is used for the *bind guards* that must always unbind.
- `upstream/src/renderer/opengl/shaders.zig:103-141`: `errdefer` loops over only the pipelines
  initialized so far; postprocess failure is downgraded to a warning.
- `upstream/src/Surface.zig:361-385`: arena `errdefer arena.deinit()` plus a scoped block whose
  `errdefer` frees a `toOwnedSlice` result.
- `upstream/src/Surface.zig:662-673`: a bare `{ ... }` block deliberately bounds an `errdefer`;
  Rust's lexical drop scope is the direct equivalent.
- `upstream/src/termio/mailbox.zig:37-45`: init queue, `errdefer` destroy, init wakeup,
  `errdefer` deinit, then return both.

Rust recipe (two idioms, choose the smallest one that preserves behavior):

```rust
// (a) Natural ownership: bind each resource, move it into the result only at the end.
// Each local is dropped automatically if a later `?` returns early.
let program = Program::create_vf(vs, fs)?;
let fbo = Framebuffer::create()?;
let vao = VertexArray::create()?;
Ok(Pipeline { program, fbo, vao, stride })

// (b) Explicit drop guard when resources need a manual destroy call and must
//     only be destroyed on the error path. Mirrors Pipeline.zig:40-59.
struct DestroyOnErr<T>(Option<T>, fn(T));
impl<T> Drop for DestroyOnErr<T> {
    fn drop(&mut self) {
        if let Some(v) = self.0.take() { self.1(v); }
    }
}
impl<T> DestroyOnErr<T> {
    fn disarm(mut self) -> T { self.0.take().expect("guard already disarmed") }
}

let mut program_guard = DestroyOnErr(Some(Program::create_vf(vs, fs)?), Program::destroy);
let mut fbo_guard = DestroyOnErr(Some(Framebuffer::create()?), Framebuffer::destroy);
// any `?` here drops both guards
Ok(Pipeline {
    program: program_guard.disarm(),
    fbo: fbo_guard.disarm(),
    ..
})
```

Notes: Zig `defer` (always) maps to a normal `Drop`/`RAII` guard, not to `DestroyOnErr`. For
"only the first N items succeeded" loops (`shaders.zig:111-115`), keep a `Vec` of initialized items
and let its `Drop` clear them, or use a guard holding the `Vec`. Never use `std::mem::forget` on a
guard except in `disarm`.

---

## 3. comptime tables -> `const fn`, const generics, build.rs generation

Upstream examples:

- `upstream/src/simd/base64_scalar.zig:4-7, 18-56`: `scalar_decoder` is a comptime-constructed
  `Base64Decoder` with a `[256]u8` `char_to_index` and `[4][256]u32` `fast_char_to_index`, filled
  by `init(alphabet_chars, pad_char)`.
- `upstream/src/unicode/props_table.zig:1-18`: `table = @import("unicode_tables").Tables(Properties)`
  - a generated two-level LUT, only available after the Zig build runs a generator
  (`:6-10`). Consumers: `props_uucode.zig:82-87`, `symbols_uucode.zig:52-55`,
  `grapheme.zig:72, 104, 412`.
- `upstream/src/renderer/opengl/shaders.zig:64-76`: `@Struct` builds a `PipelineCollection` type
  from the comptime `pipeline_descs` array (`:10-43`).

Rust recipes:

```rust
// (a) Small deterministic tables: const fn + associated const (base64_scalar.zig:34-56).
const INVALID: u8 = 0xff;
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

const fn char_to_index() -> [u8; 256] {
    let mut table = [INVALID; 256];
    let mut i = 0;
    while i < ALPHABET.len() {
        table[ALPHABET[i] as usize] = i as u8;
        i += 1;
    }
    table
}
static CHAR_TO_INDEX: [u8; 256] = char_to_index();

// (b) Generated unicode LUT: build.rs writes $OUT_DIR/tables.rs; include it.
//     build.rs: read the upstream generator output, emit `pub const STAGE1: [u16; N] = [...]`.
//     props_table.zig:11 -> generated.stage1 / stage2 / stage3.
include!(concat!(env!("OUT_DIR"), "/unicode_tables.rs"));
pub struct Tables<T, const S1: usize, const S2: usize, const S3: usize> {
    pub stage1: [u16; S1],
    pub stage2: [T; S2],
    pub stage3: [T; S3],
}

// (c) No Rust @Struct: mirror shaders.zig:64-76 with an explicit named struct and
//     a macro_rules! initializer so the pipeline table lives in one place.
struct PipelineCollection {
    bg_color: Pipeline,
    cell_bg: Pipeline,
    cell_text: Pipeline,
    image: Pipeline,
    bg_image: Pipeline,
}
```

Rules: generate from data, not from hand-copied literals when upstream generates; do not hand-edit
generated tables. Keep the `#include` expansion for GLSL in `build.rs` (D9), not at runtime. `const
fn` is stable; no nightly features.

---

## 4. `@atomic` -> `std::sync::atomic`

Upstream examples:

- `upstream/src/terminal/stream.zig:3745-3766`: `Static.seen: [16]u32`,
  `@atomicLoad(u32, slot, .acquire)` then `@cmpxchgStrong(..., .acq_rel, .acquire)` to claim a
  "already warned" slot; benign duplicate race is intentional (`:3751-3753`).
- `upstream/src/font/Atlas.zig:46-51`: `modified: std.atomic.Value(usize) = .{ .raw = 0 }`,
  `resized: std.atomic.Value(usize) = .{ .raw = 0 }`.
- `upstream/src/renderer/State.zig:40-45`: `demand: std.atomic.Value(u32)`, `handoff_gen`.
- `upstream/src/lib/tinyio/posix.zig:553`: `@atomicLoad(u32, ptr, .seq_cst)`.
- `upstream/src/os/mach.zig:98`: `.unordered` load (map to `Relaxed`).

Rust recipe:

```rust
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

// stream.zig:3747-3766 - inline const initializer keeps all 16 slots independent.
static SEEN: [AtomicU32; 16] = [const { AtomicU32::new(u32::MAX) }; 16];
const EMPTY: u32 = u32::MAX;

fn warn_once(key: u32) -> bool {
    for slot in &SEEN {
        match slot.load(Ordering::Acquire) {
            cur if cur == key => return false,       // already logged
            cur if cur != EMPTY => continue,          // other key
            _ => {
                let r = slot.compare_exchange(
                    EMPTY, key, Ordering::AcqRel, Ordering::Acquire,
                );
                return r.is_ok();                     // loser may warn too: benign
            }
        }
    }
    false
}

// Atlas.zig:46-51 / State.zig:40-45: `.raw = 0` -> `AtomicUsize::new(0)`.
struct Atlas { modified: AtomicUsize, resized: AtomicUsize }
impl Default for Atlas {
    fn default() -> Self { Self { modified: AtomicUsize::new(0), resized: AtomicUsize::new(0) } }
}
```

Ordering map: `.unordered -> Relaxed`, `.acquire -> Acquire`, `.release -> Release`,
`.acq_rel -> AcqRel`, `.seq_cst -> SeqCst`. For `std.atomic.Value(T)` with a non-integer payload
(e.g. `renderer/generic.zig:242` `Health`), use an integer `AtomicU8` plus conversion, or an
`AtomicPtr`/enum-discriminant atom, and document the mapping in the porting card.

---

## 5. libxev callbacks -> tokio tasks and channels

Upstream examples:

- `upstream/src/termio/Thread.zig:96-112`: `xev.Loop.init`, `xev.Async.init` for stop,
  timers for scroll/coalesce/sync-reset.
- `upstream/src/termio/Thread.zig:259-279`: `CallbackData { self, io, data }` is kept at a stable
  stack address, registered with `mailbox.wakeup.wait(...)` and `stop.wait(...)`, then
  `loop.run(.until_done)`.
- `upstream/src/termio/Thread.zig:453-482`: `wakeupCallback` drains the mailbox and returns
  `.rearm`; `stopCallback` calls `loop.stop()` and returns `.disarm`.
- `upstream/src/termio/Thread.zig:484-504`: timer `.run(...)`/state `.active`/`.dead` mapping.
- `upstream/src/termio/mailbox.zig:11-45`: `BlockingQueue(termio.Message, 64)` with an
  `xev.Async` wakeup, `errdefer`s on both, `send()` at `:63-90` (fast push, wake on full).
- `upstream/src/termio/Exec.zig:107-136, 298-322`: `xev.Process` for child wait, `xev.Stream` for
  pty fd, `xev.Timer` for termios.

Rust recipe (keeps the D1 IO-trait seam so a mio backend remains possible):

```rust
use tokio::sync::{mpsc, Notify};
use std::sync::Arc;

// termio/mailbox.zig:15,31-45 -> bounded queue + wakeup.
let (tx, mut rx) = mpsc::channel::<Message>(64); // BlockingQueue(Message, 64)
let stop = Arc::new(Notify::new());             // xev.Async stop

let handle = tokio::spawn(async move {           // io thread (Thread.zig:275-278)
    loop {                                       // CallbackAction::rearm
        tokio::select! {
            maybe = rx.recv() => match maybe {
                Some(msg) => handle_message(msg), // drainMailbox: Thread.zig:288-299
                None => break,                    // disarm
            },
            _ = stop.notified() => break,         // stopCallback: Thread.zig:473-482
            _ = tokio::time::sleep(COALESCE_DELAY) => flush(), // xev.Timer
        }
    }
});
// producers: tx.try_send(msg) (instant path), on Full => tx.send(msg).await
//            plus stop.notify_one() to wake the io task.
handle.abort(); // loop.stop() / thread shutdown
```

Mapping table:

| xev | tokio |
|---|---|
| `xev.Loop.run(.until_done)` | `#[tokio::main]` runtime / `tokio::spawn` + `JoinHandle` |
| `xev.Async.wait` / `notify` | `Notify::notified()` / `notify_one()`, or a `mpsc` channel |
| `xev.Timer.run` | `tokio::time::sleep` / `interval` (cancel-and-restart semantics via a fresh `sleep`) |
| `xev.Process` | `tokio::process::Command` / `Child::wait` |
| `xev.Stream` (pty fd) | `tokio::io` async fd wrapper or `tokio::fs::File` + `AsyncReadExt` |
| `CallbackData` pointer | owned task state, or `Arc<Mutex<State>>`; **no raw pointers** |
| `.rearm` / `.disarm` | `loop continue` / `break` out of the `select!` loop |

Keep error logging at the callback boundary (`Thread.zig:459-468` logs and rearms on error) so a
transient error does not kill the IO task. Pin `tokio` 1.54.1 (queried 2026-11-28) with only the
features the area needs; D1 owns the final IO-trait seam.

---

## 6. Allocators and arenas

Upstream examples:

- `upstream/src/Surface.zig:361-385`: `ArenaAllocator.init(alloc_gpa)`, `errdefer arena.deinit()`,
  `const alloc = arena.allocator()`; all derived config lives in the arena.
- `upstream/src/termio/Termio.zig:116-126`: `prepareInput` allocates `inputs` on the arena and
  `errdefer`s each item's `deinit` until `toOwnedSlice` succeeds.
- `upstream/src/terminal/page.zig:426-434`: a short-lived arena for the page integrity check,
  freed with `defer` on all paths.
- `upstream/src/terminal/page.zig:61`: `error{OutOfMemory}![]align(std.heap.page_size_min) u8`
  - page-aligned allocation with an explicit error.
- `upstream/src/renderer/message.zig:3, 49-53`: arena allocators referenced by renderer messages.

Rust recipe (per D2: `bumpalo` + `typed-arena` where lifetime-safe, plain ownership otherwise):

```rust
// Short-lived arena: bumpalo's Drop frees everything, so no errdefer needed.
let bump = bumpalo::Bump::new();
let links: Vec<&Link> = config.links.iter()
    .map(|l| bump.alloc(compile_link(l)))   // allocations borrow from &bump
    .collect();
let derived = DerivedConfig { links, /* ... */ }; // bump drops at end of scope

// Homogeneous arena of one type (Termio.zig:120-126).
let mut arena = typed_arena::Arena::<Input>::new();
let inputs: Vec<&mut Input> = raw.iter().map(|r| arena.alloc(build_input(r))).collect();

// Fallible/aligned allocation (page.zig:61): use try_reserve or a checked Layout.
let mut grid: Vec<Cell> = Vec::new();
grid.try_reserve_exact(rows * cols)?;  // returns TryReserveError instead of aborting
```

Rules: do not use `std::alloc::Allocator` (unstable on stable Rust); do not smuggle a Zig-style
explicit allocator through every signature when plain `Vec`/ownership suffices; keep arena borrows
lexically scoped (Rust lifetimes enforce what Zig `errdefer` enforced manually). For page-aligned
buffers, wrap the `std::alloc::alloc_zeroed` call in a struct with `Drop`, and verify alignment in a
unit test.

---

## 7. Error sets -> `enum Error` + `Result`

Upstream examples:

- `upstream/src/simd/base64_scalar.zig:22-26`: `Error = error{InvalidCharacter, InvalidPadding,
  NoSpaceLeft}`; `calcSizeUpperBound(...) Error!usize` at `:60`.
- `upstream/src/termio/Termio.zig:117-126`: `(Allocator.Error || error{InputNotFound})![]const Input`.
- `upstream/src/terminal/page.zig:341-355`: `IntegrityError` with 14 named cases;
  `:711-723` defines `StyleSetError`, `HyperlinkError`, `GraphemeError`;
  `:1552-1558` shows `error{HyperlinkMapOutOfMemory}` caught and asserted.
- `upstream/src/terminal/stream.zig:678`: `(std.Io.Writer.Error || error{...})!void` - an error-set
  union spanning two modules.

Rust recipe:

```rust
// base64_scalar.zig:22-26
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base64Error { InvalidCharacter, InvalidPadding, NoSpaceLeft }
pub type Result<T> = std::result::Result<T, Base64Error>;

// Composed sets (Termio.zig:119): one enum variant per upstream error,
// with From impls for the foreign error instead of a type union.
#[derive(Debug)]
pub enum PrepareError { InputNotFound, Alloc(std::collections::TryReserveError) }
impl From<std::collections::TryReserveError> for PrepareError {
    fn from(e: std::collections::TryReserveError) -> Self { Self::Alloc(e) }
}
```

Rules: one error enum per upstream error set, same variant names in `PascalCase`; use `?` + `From`
instead of Zig's error-set union/coercion; if `thiserror` is chosen, pin it (2.0.21 queried
2026-11-28) and record in BASELINE.md. Preserve `error.SkipZigTest` gates as `#[ignore]` or
`#[cfg(feature = "...")]`, not as a silently passing test.

---

## 8. Test blocks 1:1

- `test "decode invalid UTF-8" { ... }` (`src/simd/vt.zig:349-367`) becomes
  `#[test] fn decode_invalid_utf8() { ... }` inside `#[cfg(test)] mod tests`, with a comment
  `// upstream test: "decode invalid UTF-8" (@ sha)` and the **same cases and expected values**.
- `try testing.expectEqual(a, b)` -> `assert_eq!(a, b)`; `expectEqualSlices` -> `assert_eq!`;
  `try testing.expect(cond)` -> `assert!(cond)`.
- `if (comptime !options.simd) return error.SkipZigTest;` (`vt.zig:175`) ->
  `#[cfg_attr(not(feature = "simd"), ignore = "requires simd feature")]`.
- `std.testing.refAllDecls(@This())` (`src/simd/main.zig:24-26`) has no Rust equivalent; rely on
  compilation plus a tests module that names the public items.
- Area cards report `ported / total upstream blocks` and list waivers with one-line reasons
  (TESTS 1:1 rule). Upstream block counts done in D8/D9/D10 notes are a starting reference, not a
  substitute for the area card's own `rg -c '^test '` count.

---

## 9. Provenance reminder for ported files

Every ported Rust file gets, at the top:

```rust
// SPDX-License-Identifier: MIT
// Upstream: src/<path> @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
```

New files get `// SPDX-License-Identifier: MIT` plus the project copyright line. Never strip an
upstream copyright line from copied assets (GLSL, scripts, tables). No clean-room attestations: the
headers are the audit trail.
