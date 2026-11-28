<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT) -->
<!-- Upstream: include/ghostty/vt.h @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Port date: 2026-11-28 -->

# phantom-capi - libghostty-vt C ABI

`phantom-capi` builds the libghostty-vt C ABI from the Rust port. It produces
`libphantom_capi.so`, `libphantom_capi.a` and an rlib, and ships the pinned
upstream headers byte-for-byte in `include/ghostty/`.

## Using the headers

Point your compiler at the included header tree:

```sh
cc -Iport/phantom-capi/include -c my_embedder.c
```

The headers are not modified: see `include/PROVENANCE.md` for the 36-file
`cmp` audit against upstream pin `c4b980bff796ec248a395241593779c5bfa08a29`.

## pkg-config

An install tree looks like this:

```text
<prefix>/include/ghostty/vt.h
<prefix>/include/ghostty/vt/*.h
<prefix>/lib/libphantom_capi.so
<prefix>/lib/libphantom_capi.a
<prefix>/lib/pkgconfig/libghostty-vt.pc
<prefix>/lib/pkgconfig/libghostty-vt-static.pc
```

Point `PKG_CONFIG_PATH` at the `pkgconfig` directory and compile an upstream
embedder unchanged:

```sh
export PKG_CONFIG_PATH=<prefix>/lib/pkgconfig:$PKG_CONFIG_PATH
pkg-config --cflags --libs libghostty-vt
cc $(pkg-config --cflags libghostty-vt) my_embedder.c \
   $(pkg-config --libs libghostty-vt) -o my_embedder

# static link:
cc $(pkg-config --cflags --libs libghostty-vt-static) my_embedder.c -o my_embedder
```

To let a build that hardcodes `-lghostty-vt` link against the Rust artifact,
install symlinks `libghostty-vt.so -> libphantom_capi.so` and
`libghostty-vt.a -> libphantom_capi.a` in `<prefix>/lib`.

## CMake

`dist/cmake/ghostty-vt-config.cmake.in` is the upstream config template with
the artifact names changed to libphantom's. It still provides
`ghostty-vt::ghostty-vt` and `ghostty-vt::ghostty-vt-static`, so consumers
that call `find_package(ghostty-vt CONFIG REQUIRED)` need no source edits.

## Symbols and deferrals

All 209 symbols from upstream `src/terminal/c/abi/symbols.txt` are exported.
See `../../notes/abi/vt-symbols.md` for per-symbol status and
`../../notes/coverage/T-0202.md` for the `nm` diff evidence. Symbols without a
backing Rust body keep a `todo!()` with a one-line reason; calling one is not
supported until the owning W1 area card lands.
