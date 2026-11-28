<!-- SPDX-License-Identifier: MIT -->
<!-- Paste-ready orchestrator prompt for phase W2.5 + W3-subset (decided 2026-11-28 after REPORT-W2.md review). -->

You are the ORCHESTRATOR for project "libphantom", phase W2.5 + W3-subset.
W2 is accepted as reported (Track A accepted with documented deferrals; Track B
correctly diagnosed: the 90% gate is blocked on unimplemented bodies, not on test
writing). Read tasks/REPORT-W2.md, PLAN.md, and /home/hakergeniusz/AGENTS.md first.
Branch feat/libphantom-port, upstream pin c4b980b. Today is 2026-11-28.

APPROVAL: two parallel tracks this phase.

TRACK BODIES (critical path, cards T-0160+), dependency order:
- T-0160 PageList + Cell/page storage bodies (~317 + cell blocks).
- T-0161 Screen bodies (232 blocks). Depends on T-0160.
- T-0162 formatter bodies (127 blocks).
- T-0163 the Terminal state machine (20,214 LOC; T-147's 511 blocks are its spec).
  Split into region sub-cards (input processing, modes, scrollback, selection,
  resize/reflow, etc). Port each region's pending blocks ALONGSIDE its body: the
  upstream blocks are the behavioral spec - no guessing, no redesign.
- T-0164 kitty graphics storage bodies; T-0165 C terminal wrappers + remaining
  c io/sys.
Acceptance: each body card ports its pending blocks (fresh one-line waivers only
where genuinely host-gated); then the three aborting examples (c-vt-hello,
c-vt-cmake, c-vt-allocator) RUN unmodified, exit 0; overall coverage >= 90% of the
4,846 in-scope blocks.

TRACK PARITY (W3 subset on the implemented surface, parallel with bodies):
- T-0300 differential screen-state fuzz on the implemented subset (parser, OSC,
  charsets, encoders) via tools/diff-dump.py + upstream corpus: zero unexplained diffs.
- T-0301 replay all 4,002 upstream fuzz seeds against phantom-vt stream modules.
- T-0302 CLI byte-diff for +show-config and +validate-config.
- T-0303 criterion benchmarks, numbers recorded (order-of-magnitude parity only).
- T-0304 offscreen EGL/llvmpipe GL smoke test under Xvfb (never the host session).

RULES (repeat verbatim in every subagent prompt)
- Provenance headers (SPDX MIT + Upstream: src/<path> @ c4b980b + date); pin
  c4b980b, never rebase; tests 1:1 alongside bodies; seam-first - body cards may
  NOT change public seams (a needed interface change is its own orchestrator card);
  translation not redesign; NO premature optimization (perf comes after bodies).
- Cache: CARGO_TARGET_DIR=/mnt/bad-computer/rust-build-cache/libphantom/target-live
  via zcache-fs; pre-flight `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom`;
  if missing or hanging, fall back to /var/cache/zstd5/libphantom-target and report;
  NEVER debug or remount /mnt/bad-computer; only regenerable data on the mount.
- CPU: EVERY heavy command as `nice -n 19 ionice -c 3 <cmd>`. `free -g` before
  builds; max 2 concurrent heavy builds machine-wide; flock on tasks/build.lock;
  tools/snapshot.sh before every authoritative test run.
- Session safety: never gdm/gnome-shell/display-server/logind/swapoff/swapon/
  timeshift/logout; never GUI on the host session.
- Tooling: fd (never find), rg (never grep), trash (never rm), uv (never pip),
  bun/deno (never npm/node); timeouts everywhere; background + polling for long
  work; RTK-condensed output is complete.
- Local commits fine; NO push/upload without explicit user approval; no sudo; never
  read secrets; never --break-system-packages.

STOP GATE: when the bodies land and subset parity is green, request approval for
W3-full (cross-core differential fuzz on the full Terminal, CLI byte-diff for all
implemented + actions, full bench comparison, GL pixel parity).

REPORT: save tasks/REPORT-W25.md and print it: per-card body status with blocks
ported, example run evidence (the three aborts must show exit 0), coverage table,
parity results, W3-full readiness. FAILURE HANDLING: blocked card gets an exact
reason; human decisions - finish everything else first, then report and wait; never
idle.
