<!-- SPDX-License-Identifier: MIT -->
<!-- Standing autonomy grant: tasks/PROMPT-W8.md remains in force. -->

# PROMPT-W9 — porting waves toward 90% / full classification

Entry: W8 parity 2,858/1,176, 0 regressions, 0 unexplained, c0b1fab line,
W8 top-line 117 blocks, coverage 3,027/4,828 = 62.7%, gate 4,346,
shortfall 1,319. W8 report + QUEUE + ledgers committed locally; no push.

Priority: T-0193 > T-0195 > T-0192, then T-0194 and B2 remainders. Four lanes
per wave, exclusive ownership as in W8: A terminal/stream, B screen/page,
D core/font/render/termio/util/cli, C kitty/C. S2 leases may be used again if
a seam requires cross-lane work; lease in ordered waves.

New failing items go ONLY into the PENDING-SUPERVISOR section of the phase
report with evidence links, never counted. Host-gated rows are already staged
as a class REQUEST; never counted or closed. No waivers, no padding, no
comparator/tolerance changes, no self-approved deviations. Commits use
Conventional Commits + Assisted-by: ZCode.

Guards after every batch: cargo test --workspace, T-0300 251/251,
T-0302 35/35 WITHOUT pinned env, three examples exit 0. Authoritative gate:
full-core-fuzz-parallel.py --workers 4 --no-resume into fresh w9-final* dirs
plus self-consistency second run, W5/W6/W7/W8 audit format.

Stop condition per standing grant: 90% coverage (4,346/4,828) OR every
remaining row classified (closed / PENDING-SUPERVISOR / host-gated /
oracle-limited / seam-blocked-with-plan). Update tasks/QUEUE.md every phase.
