<!-- SPDX-License-Identifier: MIT -->
<!-- Paste-ready orchestrator prompt for phase W2.6: function-cluster bodies + A6 CLI completion (decided 2026-11-28 after REPORT-W25B.md review). -->

You are the ORCHESTRATOR for project "libphantom", phase W2.6: function-cluster
bodies + A6 CLI completion. REPORT-W25B.md is accepted; your conditional W3-full
approval is granted effective after THIS phase's acceptance passes. Read
tasks/REPORT-W25B.md, PLAN.md, /home/hakergeniusz/AGENTS.md first. Branch
feat/libphantom-port, pin c4b980b. Today is 2026-11-28.

STRATEGY CHANGE (mandatory): STOP slicing Terminal.zig by line/byte ranges. Three
audits proved slices are test specs whose functions live elsewhere. Cards are now
named FUNCTION CLUSTERS: implement the named functions end-to-end, then port the
pending blocks those functions satisfy (block ranges are outputs, never scopes).

TRACK LIFECYCLE (dependency order):
- T-0171 Terminal lifecycle: init, deinit, fullReset, plus the Screen/Page
  constructor bodies they need. Target: ghostty_terminal_new at
  phantom-capi/src/lib.rs:1868 becomes real wiring; c-vt-hello, c-vt-cmake and
  c-vt-allocator run UNMODIFIED, exit 0.
- T-0172 TerminalHandler::vt pump: the main sequence-dispatch into screen ops
  (respect the T-0166 engine fixes).
- T-0173 scroll/resize/reflow + print/plainString (unblocks the bulk of the 2,510
  pending blocks).
- T-0174 remaining Screen/Page seam bodies (T-0161's 217 waivers) + Pin pool and
  snapshot bodies (T-0160's flagged 50-block denominator gap).
- T-0175 TerminalHandler::init/resize + kitty live graphics (T-0164's 176 seam
  blocks) + live-handle C wrappers (T-0165's 137 blocks).
Port each function's pending blocks WITH the function. Fresh waivers only where a
block tests genuinely unportable internals - cite the Rust structure in the waiver.

TRACK A6 (parallel, small):
- T-0176 the five exact CLI diff causes from REPORT-W25B section 3: five
  env-derived defaults in Config.finalize, formatter_file.rs full field coverage,
  load_reader Location::File { path, line }, loadRecursiveFiles seam. Then re-run
  T-0302: target 6/6 byte-identical.

MEMORY GATE (unchanged): >= 3 GB available before any heavy build; 10-15 minute
retry slices below it; keep writing code without compiling under the gate; NEVER
kill any process (the java was another user's Minecraft - it exits on its own);
never touch swap/oomd/session lifecycle. If subagent launches hit the harness
session-database error again, retry individually as you did.

ACCEPTANCE: three examples run UNMODIFIED exit 0; coverage >= 90% of 4,846 (or an
honest per-block shortfall list explaining which blocks test unportable internals);
T-0302 6/6 byte-identical; T-0300 stays 251/251 with zero unexplained diffs;
authoritative cargo test --workspace green + provenance audit clean. THEN request
W3-full approval (full-core differential fuzz, all-action CLI diffs, full bench
comparison, GL pixel parity).

RULES: unchanged from tasks/PROMPT-W25-RESUME.md - repeat them verbatim in every
subagent prompt (provenance headers; pin c4b980b never rebased; tests 1:1; seam
changes only via orchestrator cards; translation not redesign; no premature
optimization; zcache-fs pre-flight + /var/cache/zstd5/libphantom-target fallback +
never touch /mnt/bad-computer; nice -n 19 ionice -c 3 everywhere; max 2 concurrent
heavy builds; flock + snapshot.sh; no session/swap/mount operations; fd/rg/trash/
uv/bun; timeouts; background+poll; local commits fine, NO push without approval;
no sudo; never read secrets; never --break-system-packages).

REPORT: save tasks/REPORT-W26.md and print it: per-function status, blocks ported,
example exit codes, T-0302 result, coverage table, W3-full readiness. FAILURE
HANDLING: blocked card gets an exact reason; human decisions - finish everything
else first, then report and wait; never idle.
