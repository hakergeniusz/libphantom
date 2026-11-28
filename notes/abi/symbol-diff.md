<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT) -->
<!-- Analysis/report document, not ported source. Upstream pin: c4b980bff796ec248a395241593779c5bfa08a29 -->

# T-0200 - Symbol diff: libphantom_capi.so vs pinned upstream headers

Date: 2026-11-28. Upstream pin `c4b980bff796ec248a395241593779c5bfa08a29`
(`./upstream` read-only, never modified). No commit was made.

## 0. Non-negotiable rules applied

Provenance headers on report files; pin never rebased; upstream headers used
verbatim; no `port/` source edited by this card; low priority + build lock for
all work; `fd`/`rg` tooling; explicit timeouts. Cache: mount missing, fallback
`/var/cache/zstd5/libphantom-target` (see `notes/coverage/T-0200.md`).

## 1. Exact commands and raw counts

Library under test (fresh artifact, mtime 16:16:05, sha256
`7e9fcc059f69308a8fce223a59d05d348ee19eaca17ed1dd11e8b47866474f51`):

```
nice -n 19 ionice -c 3 nm -D --defined-only \
  /var/cache/zstd5/libphantom-target/debug/libphantom_capi.so
```

```
total defined ghostty_* symbols: 301   (all type T, i.e. text/code symbols)
  T-0202 vt inventory rows:      209
  T-0203 internal ABI rows:       92
  209 + 92 = 301
```

Header side (all files read directly from pinned `upstream/include`):

```
upstream/include/ghostty.h
upstream/include/ghostty/vt*.h
upstream/include/ghostty/vt/**/*.h        (includes key/ and mouse/ subdirs)
```

Comment-stripped scan for `\b(ghostty_[A-Za-z0-9_]+)\s*\(` found
**310 distinct names**. Diff script and full raw output are at
`/tmp/ai-agent/t0200/symbol_diff.py` and `symbol-diff-raw.txt`.

## 2. Raw diff results

```
RAW MISSING (name appears in a header, no host export): 9
CLASSIFIED MISSING:
  REAL_MISSING:  0
  WASM_ONLY:     5
  STATIC_INLINE: 3
  TYPE_USAGE:    1
EXTRA (exported, no header declaration found): 0
```

Inventory cross-check:

```
documented deferred rows (T-0202 + T-0203): 183   (148 vt + 35 internal)
documented implemented rows:                118   (61 vt + 57 internal)
inventory names not exported:                 0
exported names not in inventory:              0
```

## 3. Every raw "missing" name, classified

| Name | Class | Why no host export | Documented deferral |
|---|---|---|---|
| `ghostty_clipboard_read_result_e` | TYPE_USAGE | Not a function: it is the return *type* of the `ghostty_runtime_read_clipboard_cb` function-pointer typedef at `upstream/include/ghostty.h:1097`. The regex matched `ghostty_clipboard_read_result_e (`. | n/a (not a symbol) |
| `ghostty_mode_new` | STATIC_INLINE | `static inline` body in `upstream/include/ghostty/vt/modes.h:115`; compiled into the consumer from the verbatim header. Also appears inside `GHOSTTY_MODE_*` macros. | n/a (no export expected) |
| `ghostty_mode_value` | STATIC_INLINE | `static inline` body at `modes.h:127`. | n/a (no export expected) |
| `ghostty_mode_ansi` | STATIC_INLINE | `static inline` body at `modes.h:139`. | n/a (no export expected) |
| `ghostty_wasm_alloc` | WASM_ONLY | `GHOSTTY_API` declaration at `wasm.h:123`, inside `#ifdef __wasm__`. Upstream's own host symbol manifest `src/terminal/c/abi/symbols.txt` (209 lines) contains no `wasm` entries. | PLAN.md section 2: `src/wasm` / `zig_js` targets deferred from v1. Not a T-0202/T-0203 row. |
| `ghostty_wasm_free` | WASM_ONLY | `wasm.h:132`, same guard. | same |
| `ghostty_wasm_alloc_opaque` | WASM_ONLY | `wasm.h:142`, same guard. | same |
| `ghostty_wasm_free_opaque` | WASM_ONLY | `wasm.h:150`, same guard. | same |
| `ghostty_wasm_take_opaque` | WASM_ONLY | `wasm.h:164`, same guard. | same |

No actual host-target function declaration from the pinned headers is missing
from the library: **REAL_MISSING = 0**. All 301 exported names are declared in
the pinned headers (**EXTRA = 0**) and all 301 are accounted for by the two
inventory tables.

## 4. Deferral mapping for the example failures

The examples that compile but abort (`c-vt-hello`, `c-vt-cmake`,
`c-vt-allocator`) fail on `ghostty_terminal_new`, which **is exported**. Its
body is a documented deferral, not a missing symbol:

- `notes/abi/vt-symbols.md` row 182, status `deferred`: "Terminal::init /
  vtStream / resize are W0 todo!() seams; lifecycle cannot be faked".
- Same family: rows 172-201 (terminal lifecycle/state), 18-24 (formatter),
  156-167 (snapshot), 145-153 (SGR), 87-94 (OSC), all deferred with one-line
  reasons.
- `notes/abi/internal-symbols.md` has 35 deferred rows (apprt/macOS/Metal/
  inspector owned); all are exported with neutral values or `todo!()`.

So the C ABI surface is complete; the behavioral gaps are tracked by the W1
area cards and are not symbol-table gaps.

## 5. Verdict

- **Host-target symbol diff: CLEAN.** 0 real missing, 0 extra, 301/301 exports
  mapped to T-0202/T-0203 inventory rows, 183/183 deferred symbols still
  exported as required.
- **Strict literal caveat:** the card says every missing name must point to a
  T-0202/T-0203 deferral. Four of the nine raw names are not functions at all
  (one type usage, three header `static inline` helpers). The remaining five
  are wasm-only `GHOSTTY_API` declarations guarded by `#ifdef __wasm__`,
  deferred by PLAN.md section 2 but **not** listed in T-0202/T-0203. They are
  absent from upstream's own host symbol manifest, so they are not a host-ABI
  regression. If the orchestrator requires a T-0202/T-0203 row for every header
  name, mark the strict reading **NOT clean** for those five and add inventory
  rows in a follow-up card; this card does not own those inventories.
- Runtime parity is still partial: 3 of the compiled examples abort on the
  documented `ghostty_terminal_new` deferral (see `notes/abi/example-builds.md`).
