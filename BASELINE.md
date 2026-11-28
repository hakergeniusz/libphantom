# BASELINE - pinned upstream and decisions

## Upstream pin (T-0001)

- Repository: https://github.com/ghostty-org/ghostty (default branch `main`)
- Pin date: 2026-11-28
- Full sha: `c4b980bff796ec248a395241593779c5bfa08a29`
- Short sha: `c4b980b`
- Commit subject: `Update VOUCHED list (#15378)`
- Version (build.zig.zon): `1.4.1-dev`
- Minimum Zig version: `0.17.0`
- License: MIT (confirmed via upstream LICENSE and GitHub API), copyright
  (c) 2024 Mitchell Hashimoto, Ghostty contributors
- Upstream source size: 45 MB (`du -sh upstream/src`)
- Upstream test blocks (`rg -c 'test "' upstream/src`, summed): 4778
- Clone: shallow (`git clone --depth 1`), kept READ-ONLY. Rebasing or updating the
  pin requires explicit user approval.

## Toolchain and infra

- Rust: cargo 1.100.0 / rustc 1.100.0 (Arch Linux).
- Zig: none installed system-wide; T-0002 fetches a pinned 0.17.x tarball to
  `/var/cache/zstd5/zig-0.17/`.
- zcache-fs pre-flight: `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom`
  returned MISSING on 2026-11-28. Per PLAN.md section 9 and the run rules, ALL
  cargo artifacts use the fallback
  `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`. The mount is never
  debugged or remounted. Report this in the end-of-run report.
- Memory at baseline: 15 GB total, 4 GB available, 31 GB swap (12 GB used).
  Machine-wide cap of 2 concurrent heavy builds is in force.

## Pinned dependency versions (filled by T-0004 where decided)

- Zig oracle: 0.17.x (exact version + sha recorded in `notes/oracle.md`)
- harfbuzz: TBD (D3)
- freetype / fontconfig: TBD (D4)
- uucode / unicode strategy: TBD (D5)
- zigimg -> image crate: TBD (D7)
- tokio vs mio+rustix: TBD (D1)
- glow for GL: TBD (D9)
- imgui-rs: TBD (D10, deferred behind feature)

## Area map summary

Filled by T-0003 into `notes/area-map.md` (per-area file inventory, LOC, test
blocks, dependency graph, libghostty-vt boundary). W1 card contents are copied
from that document.

## Exclusions (v1, per PLAN.md section 2)

`macos/`, `src/apprt/`, Metal renderer, `src/inspector` (feature-gated),
`src/wasm`, `src/crash` (minimal), `src/benchmark` (criterion).
