<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT) -->
<!-- Report, not ported source. Upstream pin: c4b980bff796ec248a395241593779c5bfa08a29 -->

# Pinned native libraries for A9 font parity (W2 housekeeping #2)

Date: 2026-11-28. All artifacts live in the local prefix
`/var/cache/zstd5/libphantom-libs/` (`lib/`, `lib/pkgconfig/`, `include/`,
`bin/`, `share/`, `src/`, `build/`). No system library was modified, no sudo was
used, and nothing was pushed or committed. The Ghostty pin `c4b980b` (short)
was not rebased; these are build inputs, not ported source.

## Build environment and protocol evidence

- Pre-flight: `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom`
  exited 1 (MISSING). Per the rules the zcache-fs mount was neither debugged
  nor remounted; no cargo target dir was used by this card. Track A keeps
  `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`.
- Every build held the global lock with
  `flock -x /home/hakergeniusz/Projects/libphantom/tasks/build.lock -c ...`.
- `free -g` was checked immediately before each build: available 3 GB
  (freetype, gperf, fontconfig) and 4 GB (harfbuzz), satisfying the 3 GB floor.
- Every compile/install command ran as `nice -n 19 ionice -c 3 <cmd>`.
- Builds ran via `nohup` with PID files and 5 second poll slices
  (`/tmp/ai-agent/pinned-libs-*.{log,pid,status}`); no blind long sleeps.

## Exact versions, URLs and checksum evidence

| Library | Pinned version | Download URL | sha256 |
|---|---|---|---|
| FreeType | 2.13.2 | https://download.savannah.gnu.org/releases/freetype/freetype-2.13.2.tar.xz | `12991c4e55c506dd7f9b765933e62fd2be2e06d421505d7950a132e4f1bb484d` |
| fontconfig | 2.18.3 | https://gitlab.freedesktop.org/api/v4/projects/890/packages/generic/fontconfig/2.18.3/fontconfig-2.18.3.tar.xz | `4f7b554a38cdf78c033f666c8871f3749e14a094f65a07f630c91ed0b43d35e3` |
| HarfBuzz | 11.0.0 | https://github.com/harfbuzz/harfbuzz/releases/download/11.0.0/harfbuzz-11.0.0.tar.xz | `f16351bafe214725fe2c1d5b59f0d93e49905a4b247899fb90d70cff953a2b9b` |
| gperf (build tool only) | 3.3 | https://ftp.gnu.org/gnu/gperf/gperf-3.3.tar.gz | `fd87e0aba7e43ae054837afd6cd4db03a3f2693deb3619085e6ed9d8d9604ad8` |

Published checksum sources and verification details:

- **FreeType 2.13.2.** The upstream host publishes an OpenPGP signature, not
  a SHA256 file. The SHA256 is published in Homebrew core's formula at
  https://raw.githubusercontent.com/Homebrew/homebrew-core/a763ff65a86bdbac15920d32e88b2e9387fef263/Formula/f/freetype.rb
  (line 6, `sha256 "12991c4e55c506dd7f9b765933e62fd2be2e06d421505d7950a132e4f1bb484d"`).
  That formula lists the identical bytes at SourceForge
  (`https://downloads.sourceforge.net/project/freetype/freetype2/2.13.2/freetype-2.13.2.tar.xz`)
  with Savannah as mirror. Local `sha256sum` matched exactly.
- **fontconfig 2.18.3.** The official GitLab release provides a SHA256 asset
  at
  https://gitlab.freedesktop.org/api/v4/projects/890/packages/generic/fontconfig/2.18.3/fontconfig-2.18.3.tar.xz.sha256sum
  containing `4f7b554a38cdf78c033f666c8871f3749e14a094f65a07f630c91ed0b43d35e3 *fontconfig-2.18.3.tar.xz`.
  Local `sha256sum` matched exactly.
- **HarfBuzz 11.0.0.** The GitHub release API reports `digest: null` and
  publishes no `.sha256` asset (release page checked 2026-11-28), so the exact
  SHA256 is taken from Void Linux's published package template at
  https://raw.githubusercontent.com/void-linux/void-packages/80e031b166ac88d491d8ec059014c58b00d1ded8/srcpkgs/harfbuzz/template
  (line 24: `checksum=f16351bafe214725fe2c1d5b59f0d93e49905a4b247899fb90d70cff953a2b9b`
  for the same release-asset URL). Local `sha256sum` matched exactly. As a
  second, independent proof, Gentoo's published manifest at
  https://raw.githubusercontent.com/gentoo/gentoo/476630153267e5967ea87125314f68febc830f36/media-libs/harfbuzz/Manifest
  lists `BLAKE2B 0775321ea24a257d6609f59e9f0fa7129416575938ff11e16f9df2a33bd9391e0dc20bf4be75131f1b8e15961dc04e3fef1d6ff88de71c556a9aab7889f0a185`
  and
  `SHA512 1184b9b56c4b9f28cac03a6746d699d522c4194818e2b3fe4c286400c249bad209260137dc5c2aacc640ddd0a44db8999006e137dcabf8493b890a9fcf359170`;
  local `b2sum` and `sha512sum` matched both (size 18152228 bytes also
  matches).
- **gperf 3.3.** Needed because fontconfig 2.18.3's `meson.build` requires
  `gperf` to generate `fcobjshash.gperf` and `fcgenericfamily.gperf`, and no
  gperf exists on this host. Published SHA256 from
  https://raw.githubusercontent.com/Homebrew/homebrew-core/master/Formula/g/gperf.rb
  (`fd87e0aba7e43ae054837afd6cd4db03a3f2693deb3619085e6ed9d8d9604ad8`);
  local `sha256sum` matched. gperf is GPLv3 and is a build-time generator
  only: it is not linked into any of the three MIT/FTL libraries.

## Configure flags and build exit codes

All commands were logged with their exit codes in
`/tmp/ai-agent/pinned-libs-<lib>.log`.

| Step | Exact command (all wrapped in `nice -n 19 ionice -c 3`) | Exit |
|---|---|---:|
| freetype configure | `./configure --prefix=/var/cache/zstd5/libphantom-libs --enable-static --enable-shared --with-zlib=yes --with-png=no --with-bzip2=no --with-brotli=no --with-harfbuzz=no --enable-freetype-config` | 0 |
| freetype build/install | `make -j2`, `make install` | 0, 0 |
| gperf configure | `./configure --prefix=/var/cache/zstd5/libphantom-libs` | 0 |
| gperf build/install | `make -j2`, `make install`, `bin/gperf --version` | 0, 0, 0 |
| fontconfig setup | `meson setup build-pinned --prefix=/var/cache/zstd5/libphantom-libs --buildtype=release --default-library=both -Ddoc=disabled -Dtests=disabled -Dtests-external-fonts=disabled -Dtools=disabled -Dcache-build=disabled -Dnls=disabled` | 0 |
| fontconfig build/install | `meson compile -C build-pinned -j2`, `meson install -C build-pinned` | 0, 0 |
| harfbuzz setup | `meson setup build-pinned --prefix=/var/cache/zstd5/libphantom-libs --buildtype=release --default-library=both -Dfreetype=enabled -Dglib=disabled -Dgobject=disabled -Dcairo=disabled -Dchafa=disabled -Dicu=disabled -Dintrospection=disabled -Ddocs=disabled -Dtests=disabled -Dutilities=disabled` | 0 |
| harfbuzz build/install | `meson compile -C build-pinned -j2`, `meson install -C build-pinned` | 0, 0 |

Build order was freetype -> gperf (prerequisite) -> fontconfig -> harfbuzz,
with `PKG_CONFIG_PATH=/var/cache/zstd5/libphantom-libs/lib/pkgconfig` exported
for freetype, fontconfig and harfbuzz. Harfbuzz resolved the pinned FreeType
through `Requires.private: freetype2 >= 12.0.6` in `harfbuzz.pc`.

## Installed artifacts and smoke test

- Static and shared: `libfreetype.a/.so`, `libfontconfig.a/.so`,
  `libharfbuzz.a/.so`, `libharfbuzz-subset.a/.so`.
- Headers include `include/freetype2`, `include/fontconfig`, and
  `include/harfbuzz/hb-ft.h` (the hb-ft interop header D3 needs).
- pkg-config modules: `freetype2.pc`, `fontconfig.pc`, `harfbuzz.pc`,
  `harfbuzz-subset.pc`.
- C smoke test linked with `pkg-config --cflags --libs freetype2 fontconfig
  harfbuzz` and run with the pinned prefix in `LD_LIBRARY_PATH` printed
  `freetype=2.13.2`, `fontconfig=21803` (2.18.3), `harfbuzz=11.0.0`, and a
  valid `hb_ft_font_create` address. `ldd` confirms all three `.so` files
  resolve to `/var/cache/zstd5/libphantom-libs/lib/` when that path is set.

## pkg-config invocation example (Track A / font tests)

```bash
export PKG_CONFIG_PATH=/var/cache/zstd5/libphantom-libs/lib/pkgconfig
pkg-config --modversion freetype2 fontconfig harfbuzz
# 26.1.20 (FreeType 2.13.2 pkg-config scheme)
# 2.18.3
# 11.0.0
pkg-config --cflags --libs freetype2 fontconfig harfbuzz
# -I/var/cache/zstd5/libphantom-libs/include -I/var/cache/zstd5/libphantom-libs/include/harfbuzz -I/var/cache/zstd5/libphantom-libs/include/freetype2 -L/var/cache/zstd5/libphantom-libs/lib -lfontconfig -lharfbuzz -lfreetype
```

For a full build/test environment (compiler flags, library search path and
runtime path), source the helper instead of exporting by hand:

```bash
. tools/use-pinned-libs.sh
```

### Host-lib fallback instruction

The helper is opt-in and limited to the shell that sources it. To fall back to
host libraries (FreeType 2.15.0, fontconfig 2.18.4, HarfBuzz 15.2.0), simply do
not source it, or in an already-sourced shell start a fresh shell / unset the
exported variables:

```bash
unset PKG_CONFIG_PATH LIBRARY_PATH LD_LIBRARY_PATH PINNED_LIBS_PREFIX
# optional: remove the injected -I/-L/-Wl,-rpath entries from CFLAGS/LDFLAGS,
# or use a fresh shell where they were never set.
```

Never mix the two sets in one link line: keep the pinned prefix first in
`PKG_CONFIG_PATH`, or use no prefix at all. Host fallback is for control runs
that intentionally measure drift; parity runs must use the pins.

## A9 waiver impact (analysis only; no A9 code or waiver was edited)

The version-drift rationale in `notes/coverage/T-0110.md` is now removed for
39 of the 128 waived blocks, but **none becomes automatically resolvable**:
each still needs Rust binding work in a separate card.

- HarfBuzz 11.0.0 pin removes the host-15.2.0 blocker for 27
  `shaper/harfbuzz.zig` blocks. Still required: `harfbuzz-sys 0.8.0` bindings
  plus local `hb-ft` externs and the shaper body (D3). This card supplies the
  native library and header only.
- FreeType 2.13.2 pin removes the version blocker for 9 `face/freetype.zig`
  blocks. Still required: `freetype-sys 0.20.1` bindings, `FT_Library`/`FT_Face`
  glue and rasterization paths (D4).
- fontconfig 2.18.3 pin removes the version blocker for the 2 `discovery.zig`
  fontconfig blocks and 1 `DeferredFace.zig` fontconfig block. Still required:
  `yeslogic-fontconfig-sys 6.0.1` bindings and the `FcPattern` pipeline (D4).
- Unaffected waivers (still need their own cards): 38 macOS/CoreText blocks,
  5 CoreText/Windows discovery and DeferredFace blocks, 29 live
  Collection/grid/resolver blocks (cross-crate seams owned by the
  orchestrator), and 17 rasterizer/generated table/PNG fixture blocks.

A9 coverage therefore remains 62/190 until the binding cards land. Updating
`notes/coverage/T-0110.md`, `port/phantom-font/` or any A9 waiver is explicitly
out of scope for this card.

## Blockers and notes

- No library was unavailable and no build failed; all three parity-critical
  pins plus the gperf prerequisite installed with exit 0.
- HarfBuzz's upstream release host publishes no digest in the GitHub API, so
  its published SHA256 was sourced from Void Linux and cross-checked with
  Gentoo's BLAKE2B/SHA512 (see above). All four tarballs have published-value
  verification evidence.
- zcache-fs is missing, so nothing was placed on `/mnt/bad-computer`; all
  artifacts are in `/var/cache/zstd5/`.
- No commit was made; the orchestrator owns the commit.
