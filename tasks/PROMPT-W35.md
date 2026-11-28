<!-- Paste-ready orchestrator prompt for libphantom phase W3.5 (parity closure), decided 2026-11-28 after REPORT-W3 acceptance. -->

Phase W3.5 (parity closure): make the W3-1 full-core differential fuzz GREEN by
closing the six precise blockers from notes/parity/full-core-fuzz.md. REPORT-W3
is ACCEPTED as executed; the B3 structural-deviation ledger (18 items,
notes/coverage/shortfall.md) is APPROVED in full - see section 5. Branch
feat/libphantom-port continues; local commits fine; NO push without explicit
user approval.

1. SEAM CARDS (close blockers; the comparator may never be weakened):
- T-0186 (fuzz B1): DECTCEM default mode. Upstream default terminal modes set
  cursor_visible (mode 25); Rust ModePacked::default() is all-zero
  (terminal.rs:1047-1062, stream/modes.rs:107-112). Set the upstream default
  mode bits at the Terminal::Options/ModeState seam. Port the upstream
  default-modes test blocks 1:1.
- T-0187 (fuzz B2): saved cursor + charset state. Implement
  Terminal::saveCursor/restoreCursor/configureCharset/invokeCharset
  (terminal.rs:1332/:1335/:1404/:1413) by adding the upstream `saved:
  ?SavedCursor` field to the terminal cursor and charset state to
  Screen::Cursor (upstream terminal.zig SavedCursor + Screen.Cursor at the
  pin). Closes waiver S1/P1 (notes/coverage/T-0173.md:91-99). Port the
  DECSC/DECRC/SCS/SI/SO test blocks. Expected: the 1,262 rust-todo-panics go
  to 0.
- T-0188 (fuzz B3): row-granular scrollback. Replace the whole-page-snapshot
  history insert (terminal/function_cluster.rs:643-659) with upstream's
  row-granular history model per the PageList seam (T-0174), and fix
  pending-wrap handling. Port upstream scrollback test blocks. FORBIDDEN:
  relaxing the v1 dump contract or the byte-for-byte comparator to hide this.
- T-0189 (fuzz B4): cursor pen state. Add style_id/protected/hyperlink_id
  (+ semantic pen) to screen::Cursor (screen.rs:113-120) and replace the
  intern_pending_style approximation (screen.rs:323-354). Closes waiver T1
  (T-0173.md:100-105, T-0174.md:117). Port upstream pending-style test blocks.
- T-0190 (fuzz B5): UTF-8 decoder + grapheme/width seam. Match upstream
  invalid-sequence handling (U+FFFD placement) and VS15/VS16 width attachment
  in fc_print (function_cluster.rs:215-270). If a design decision is needed
  (Rust crate default vs upstream behavior), record it in
  notes/decisions/W35-B5.md and choose the upstream behavior.
- T-0191 (fuzz B6): Kitty graphics state on Screen. Wire
  screen::Screen.kitty_images: ImageStorage per the T-0175 seam types
  (T-0175.md:77,96), and extend the dump contract v1 -> v2 with a Kitty record
  emitted by BOTH cores (tools/oracle-dump/src/dump.zig +
  tools/full-dump/src/main.rs) so Kitty state becomes comparable. Adding
  observability of upstream-visible state is legitimate; omitting it or
  adding leniency is not.

2. RE-GATE:
- T-0310: re-run the full-core differential fuzz exactly as T-0305 (same
  corpus: 4,002 upstream + 32 synthetic, 24x80, scrollback 100). ACCEPTANCE:
  identical = all 4,034; rust-todo-panic = 0; harness-error = 0; diff = 0.
  Any residual diff or panic must be itemized with a precise blocker and a NEW
  B2 decision or B3 escalation proposal - never a silent waiver. Evidence as
  before: results.json, sha-keyed dump pairs, reason histogram, panic-site
  histogram.

3. NO-NET-REGRESSION GUARD (after every seam card, not just at the end):
- T-0300 stays 251/251 byte-identical; T-0302 stays 35/35 byte-identical; the
  three upstream examples (c-vt-hello, c-vt-cmake, c-vt-allocator) stay exit 0
  unmodified; cargo test --workspace green (2,393 passed at HEAD 5ca7c09 is
  the floor).

4. B1 WAIVER AUDIT (T-0311, parallel with the seam cards):
- shortfall.md currently calls 2,252 B1 blocks "precisely waived". RULING:
  B1 blocks cannot be waived - B1 means "portable with modest seam work".
  Reclassify every B1 waiver into either (a) a queued work card in dependency
  order, or (b) a B3 escalation proposal with a one-line justification (needs
  user approval, nacre precedent). Produce shortfall.md v2 with a clean
  queued/escalated split. The 90% gate remains 4,346 of the approved
  denominator 4,828 - do not shrink the denominator by reclassification.

5. B3 LEDGER RULING (record it, do not re-argue it):
- All 18 items APPROVED 2026-11-28 as the structural-deviation ledger (nacre
  precedent): Zig comptime/reflection constructs (refAllDecls, comptime tests,
  @hasDecl) with no Rust analog; the oniguruma-gated test (recorded D6
  decision); inspector and crash reporter (v1 scope exclusions per PLAN
  section 2). Mark all 18 APPROVED in shortfall.md. CONDITION: items 2
  (c/result.zig C ABI reification) and 4 (kitty comptime resolution) assert
  real C-ABI/key-code values - their compensating Rust tests (ABI layout
  tests, kitty encoder tests) must stay green in every phase gate; if such a
  compensating test is ever removed, that item's approval lapses and the
  block returns to the queue.

RULES: all standing rules - pinned upstream oracle (never rebased), SPDX
provenance on every new file, tools/snapshot.sh before authoritative runs,
memory gate (>=3 GB available for workspace/test builds, >=2 GB single-crate
incremental, below that no compiling - wait in slices, keep writing code),
flock tasks/build.lock + nice -n 19 ionice -c 3 on all heavy work, never touch
/mnt/bad-computer or probe the mount, never kill foreign processes, no
swap/session/display operations, timeouts everywhere, no push.

REPORT: tasks/REPORT-W35.md - per-card status, T-0310 results table compared
against the T-0305 histogram (CURSOR 2,669, GRID_CELLS 1,065, STYLE_RUNS 640,
SCROLLBACK_LEN 168, WIDTH_RECORDS 22, panics 1,262), regression-guard results,
shortfall v2 summary, updated coverage on the 4,828 denominator. On a green
T-0310 plus green guards, request the W3-full final verdict; W4 (bulk B1
porting toward 90%) will be planned separately after it.
