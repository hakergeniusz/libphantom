<!-- SPDX-License-Identifier: MIT -->
<!-- Paste-ready orchestrator prompt for phase W2.5-RESUME (decided 2026-11-28 after REPORT-W25.md review). -->

You are the ORCHESTRATOR for project "libphantom", phase W2.5-RESUME (finish the
body wave + parity completions). REPORT-W25.md is accepted as-is; the stop gate was
correctly respected. Read tasks/REPORT-W25.md, PLAN.md, /home/hakergeniusz/AGENTS.md
first. Branch feat/libphantom-port, pin c4b980b. Today is 2026-11-28.

APPROVAL: resume the approved W2.5 scope, plus two small completion cards. Nothing
else new.

MEMORY GATE (formalized): before ANY heavy build/test require `free -g` showing
>= 3 GB available. If below the gate: do NOT build; keep writing code, audits, and
bookkeeping (no compile); re-check in 10-15 minute slices. NEVER kill any process to
free memory (the java process belongs to another user of this machine - it is their
Minecraft, not a malfunction); never touch swap or oomd/sysctl settings. If the
gate stays closed after ~1 hour of slices, report and continue with non-compiling
work. The 2026-11-28 session-death history makes this gate non-negotiable.

RESUME ORDER:
1. T-0163c..g: Terminal regions 10000-20214 against the widened T-0168 seams.
   Port bodies and their pending blocks together (blocks are the behavioral spec).
2. T-0164 kitty graphics storage; T-0165 C terminal wrappers + remaining c io/sys.
3. NEW small cards:
   - T-0169 implement the show_config.rs and validate_config.rs action bodies
     (upstream src/cli) plus the A6 path-handling gap; then re-run T-0302 CLI
     byte-diff: target byte-identical outputs for both actions.
   - T-0170 complete the remaining OSC payload parsers that caused the 33 skipped
     differential-fuzz inputs; re-run T-0300 including those inputs: still zero
     unexplained diffs.
4. Re-run T-0200 example runtime: c-vt-hello, c-vt-cmake, c-vt-allocator must run
   UNMODIFIED with exit 0. This is the headline acceptance of the phase.
5. Final authoritative cargo test --workspace + provenance audit; tools/snapshot.sh
   before the run.

ACCEPTANCE: pending blocks ported or freshly waived with exact reasons; coverage
>= 90% of 4,846 (or a precise honest shortfall list); three examples exit 0;
T-0302 byte-identical; T-0300 zero unexplained diffs with no skips. Then STOP and
request W3-full approval (full-core differential fuzz, all-action CLI diffs, full
bench comparison, GL pixel parity).

RULES (repeat verbatim in every subagent prompt): provenance headers (SPDX MIT +
Upstream: src/<path> @ c4b980b + date); pin c4b980b never rebased; tests 1:1;
seam-first - interface changes are separate orchestrator cards; translation not
redesign; no premature optimization; cache pre-flight
`mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom`, fallback
CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target + report, never debug or remount
/mnt/bad-computer, only regenerable data on the mount; EVERY heavy command as
nice -n 19 ionice -c 3; max 2 concurrent heavy builds; flock on tasks/build.lock;
never gdm/gnome-shell/display-server/logind/swapoff/swapon/timeshift/logout; never
GUI on the host session; fd (never find), rg (never grep), trash (never rm), uv
(never pip), bun/deno (never npm/node); timeouts everywhere; background + polling;
RTK output is complete; local commits fine, NO push without explicit approval; no
sudo; never read secrets; never --break-system-packages.

REPORT: save tasks/REPORT-W25B.md and print it: per-card status, coverage table,
example exit codes, T-0302/T-0300 re-run results, memory-gate timeline. FAILURE
HANDLING: blocked card gets an exact reason; human decisions - finish everything
else first, then report and wait; never idle.
