<!-- SPDX-License-Identifier: MIT -->
<!-- Upstream pin c4b980bff796ec248a395241593779c5bfa08a29 -->

# W5 authoritative-gate regression: OSC 8 hyperlink cell stamping

Found by the phase-end sequential gate: 11 rows that were identical in the W4
gate became STYLE_RUNS diffs, i.e. a violation of the zero-regression rule.

Root cause: the wave-2 OSC 8 body `Screen::startHyperlink` marked the cell
under the cursor immediately, while upstream `Screen.startHyperlinkOnce`
(Screen.zig:2794) only interns the link into the page and stores
`cursor.hyperlink_id`. Only `Terminal.writeCell` (Terminal.zig:2430-2448)
stamps the active link onto printed cells. `Screen::endHyperlink` likewise
must only drop the cursor state (Screen.zig:2820), not clear an existing cell.

Fix (1:1, no seam signature change):
- `port/phantom-vt/src/screen.rs`: intern into a detached cell and set
  `cursor.hyperlink_id`; `endHyperlink` now only clears that id.
- No comparator, dump record, reason bucket or tolerance change.

Verification: rebuilt `phantom-full-dump`;
`regressions fixed 11/11; closed sample still identical 100/100`;
minimal corpus input `\x00 ESC ] 8 ;; http://x ESC \\` now matches byte-for-byte.
`cargo test --workspace --offline`: 2,685 passed / 0 failed / 46 ignored.
The authoritative gate is rerun with the untouched sequential harness.
