<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT) -->
<!-- Analysis/report document, not ported source. Upstream pin: c4b980bff796ec248a395241593779c5bfa08a29 -->

# T-0200 - Upstream example embedder builds and headless runs

Date: 2026-11-28. Upstream pin `c4b980bff796ec248a395241593779c5bfa08a29`
(read-only `./upstream`, never modified). No upstream file was edited and no
GUI app was launched on the host session. All scratch data lives under
`/tmp/ai-agent/t0200/`; full raw logs are `build.log` and `run.log` there.

## 0. Non-negotiable rules applied

- Provenance headers (SPDX MIT + `Upstream: ... @ c4b980b` + 2026-11-28) on the
  new report files; upstream pin never rebased; examples copied verbatim;
  seam-first (no `port/` source was edited by this card); translation not
  redesign; no premature optimization.
- Cache pre-flight: `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom`
  returned **MISSING**. Fallback `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`
  used, as in T-0202/T-0203; the mount was never probed, debugged or remounted.
- CPU: every compile/link/configure command ran as
  `nice -n 19 ionice -c 3 flock -x tasks/build.lock -c '<cmd>'` with an explicit
  shell timeout. `free -g`/`free -m` checked first: 15.8 GB total, ~2.4 GB
  available, so per `tasks/BUILD-PROTOCOL.md` no *new heavy cargo build* was
  started (available < 3 GB). The library artifact was already fresh:
  `libphantom_capi.so` mtime 16:16:05 > newest source mtime 16:16:00, with 301
  defined `ghostty_*` symbols and sha256
  `7e9fcc059f69308a8fce223a59d05d348ee19eaca17ed1dd11e8b47866474f51`.
- Tooling: `fd`/`rg`/`trash` discipline, explicit timeouts, no sudo, no secrets,
  no push/upload.

## 1. Staging tree (outside upstream)

```
/tmp/ai-agent/t0200/
  c-vt-hello/ c-vt-cmake/ c-vt-build-info/ c-vt-allocator/ c-vt-encode-focus/
  stage/
    include/ghostty/{vt.h,vt/**}          # verbatim from port/phantom-capi/include
    lib/libphantom_capi.so,.a             # from fallback target dir
    lib/pkgconfig/libghostty-vt.pc
    lib/pkgconfig/libghostty-vt-static.pc
    lib/cmake/ghostty-vt/ghostty-vt-config.cmake   # generated from the port's
                                                   # dist/cmake/...in template
  fake-ghostty/CMakeLists.txt             # harness-only FetchContent stand-in
  cmake-inject.cmake                      # harness-only find_package injection
```

Verbatim checks (`diff -rq`, excluding only build outputs added by this card):

```
upstream/example/<ex>  vs  /tmp/ai-agent/t0200/<ex>   -> source files identical
                                                          for all five examples
port/phantom-capi/include/ghostty  vs  stage/include/ghostty -> identical
git status --short upstream -> empty
```

CMake config generation (template itself unchanged):

```
$ nice -n 19 ionice -c 3 cmake -P /tmp/ai-agent/t0200/configure-config.cmake
# configure_package_config_file(port/phantom-capi/dist/cmake/ghostty-vt-config.cmake.in
#   -> stage/lib/cmake/ghostty-vt/ghostty-vt-config.cmake
#   INSTALL_DESTINATION lib/cmake/ghostty-vt)
# @PACKAGE_INIT@ expanded; @CMAKE_INSTALL_{LIB,BIN,INCLUDE}DIR@ and
# @GHOSTTY_VT_{,STATIC_}REALNAME@ substituted; no unresolved placeholders.
```

The pinned `c-vt-cmake/CMakeLists.txt` uses `FetchContent(ghostty ... GIT_TAG main)`
(network, and it would build upstream Zig). To build *this example unmodified*
against libphantom, the harness only sets CMake variables:

- `FETCHCONTENT_SOURCE_DIR_GHOSTTY=/tmp/ai-agent/t0200/fake-ghostty` (local empty
  CMakeLists, so no network and no upstream build), and
- `CMAKE_PROJECT_INCLUDE=/tmp/ai-agent/t0200/cmake-inject.cmake`, which calls
  `find_package(ghostty-vt CONFIG REQUIRED)` and promotes/aliases the imported
  target to the plain `ghostty-vt` name the example links.

No line of any upstream example file or of `port/` was changed.

## 2. Compile commands, exit codes, output

`PKG_CONFIG_PATH=/tmp/ai-agent/t0200/stage/lib/pkgconfig`. Resolved flags:

```
pkg-config --cflags libghostty-vt
  -I/tmp/ai-agent/t0200/stage/lib/pkgconfig/../../include
pkg-config --libs libghostty-vt
  -L/tmp/ai-agent/t0200/stage/lib/pkgconfig/../../lib -lphantom_capi
```

All commands below were run under `nice -n 19 ionice -c 3` + `flock -x tasks/build.lock`.

| # | Command | Exit | Notes |
|---:|---|---:|---|
| 1 | `cd /tmp/ai-agent/t0200/c-vt-hello && cc -I.../include src/main.c -L.../lib -lphantom_capi -o c_vt_hello` | 0 | no warnings |
| 2 | `cd /tmp/ai-agent/t0200/c-vt-build-info && cc -I.../include src/main.c -L.../lib -lphantom_capi -o c_vt_build_info` | 0 | no warnings |
| 3 | `cd /tmp/ai-agent/t0200/c-vt-allocator && cc -I.../include src/main.c -L.../lib -lphantom_capi -o c_vt_allocator` | 0 | no warnings |
| 4 | `cd /tmp/ai-agent/t0200/c-vt-encode-focus && cc -I.../include src/main.c -L.../lib -lphantom_capi -o c_vt_encode_focus` | 0 | no warnings |
| 5 | `cmake -S .../c-vt-cmake -B .../build -DCMAKE_PROJECT_INCLUDE=... -DFETCHCONTENT_SOURCE_DIR_GHOSTTY=... -Dghostty-vt_DIR=.../ghostty-vt` | 0 | `-- [t0200] ghostty-vt_DIR=...`, `Configuring done`, `Generating done` |
| 6 | `cmake --build .../c-vt-cmake/build` (first attempt) | **2** | see below |
| 7 | `cmake --build .../c-vt-cmake/build` (after harness alias fix) | 0 | `[100%] Built target c_vt_cmake` |

Exact first CMake configure/build output (exit 0 / exit 2):

```
-- The C compiler identification is GNU 16.2.1
-- Detecting C compiler ABI info
-- Detecting C compiler ABI info - done
-- Check for working C compiler: /usr/bin/cc - skipped
-- Detecting C compile features
-- Detecting C compile features - done
-- [t0200] ghostty-vt_DIR=/tmp/ai-agent/t0200/stage/lib/cmake/ghostty-vt
-- Configuring done (0.1s)
-- Generating done (0.0s)
-- Build files have been written to: /tmp/ai-agent/t0200/c-vt-cmake/build
EXIT_CODE=0
$ cmake --build /tmp/ai-agent/t0200/c-vt-cmake/build
[ 50%] Building C object CMakeFiles/c_vt_cmake.dir/src/main.c.o
/tmp/ai-agent/t0200/c-vt-cmake/src/main.c:5:10: fatal error: ghostty/vt.h: No such file or directory
    5 | #include <ghostty/vt.h>
      |          ^~~~~~~~~~~~~~
compilation terminated.
make[2]: *** [CMakeFiles/c_vt_cmake.dir/build.make:79: CMakeFiles/c_vt_cmake.dir/src/main.c.o] Error 1
make[1]: *** [CMakeFiles/Makefile2/109: CMakeFiles/c_vt_cmake.dir/all] Error 2
make: *** [Makefile:91: all] Error 2
EXIT_CODE=2
```

Cause: the unmodified example links the plain name `ghostty-vt`, while the port
config exports `ghostty-vt::ghostty-vt`; CMake emitted bare `-lghostty-vt` with no
include directories. Fix applied **in the harness only**, by promoting the
imported target to `IMPORTED_GLOBAL` and adding `add_library(ghostty-vt ALIAS
ghostty-vt::ghostty-vt)` in `cmake-inject.cmake`. Clean reconfigure/rebuild:

```
-- [t0200] ghostty-vt_DIR=/tmp/ai-agent/t0200/stage/lib/cmake/ghostty-vt
-- Configuring done (0.0s)
-- Generating done (0.0s)
-- Build files have been written to: /tmp/ai-agent/t0200/c-vt-cmake/build
EXIT_CODE=0
$ cmake --build /tmp/ai-agent/t0200/c-vt-cmake/build
[100%] Built target c_vt_cmake
EXIT_CODE=0
```

Resulting link line (proves the port artifact, not upstream Zig, is linked):

```
/usr/bin/cc ... src/main.c.o -o c_vt_cmake \
  -Wl,-rpath,/tmp/ai-agent/t0200/stage/lib \
  /tmp/ai-agent/t0200/stage/lib/libphantom_capi.so
```

Built binaries: `c_vt_hello`, `c_vt_build_info`, `c_vt_allocator`,
`c_vt_encode_focus`, `c_vt_cmake` (all present, sizes 16-17 KB).

## 3. Headless runs

Each binary ran with `LD_LIBRARY_PATH=/tmp/ai-agent/t0200/stage/lib`,
`nice -n 19 ionice -c 3 timeout 15s`, stdout/stderr captured separately.
Text-only vt embedders; no GUI, no display connection.

### c_vt_build_info - PASS (exit 0)

stdout (verbatim):

```
SIMD: enabled
Kitty graphics: enabled
Tmux control mode: disabled
Version: 1.0.3-dev
Version major: 1
Version minor: 0
Version patch: 3
Version pre  : dev
Version build: (none)
Header version: 1.0.3
Library version: 1.0.3-dev
Library version numbers: 1.0.3
```

stderr empty, `EXIT_CODE=0`. This is an unmodified upstream example that both
compiles and runs against libphantom.

### c_vt_encode_focus - PASS (exit 0)

stdout (verbatim; ESC rendered as `<ESC>` here for readability, raw file is
`\x1b[I`):

```
Encoded 3 bytes: <ESC>[I
```

stderr empty, `EXIT_CODE=0`. Exercises `ghostty_focus_encode` and
`ghostty_alloc`/`ghostty_free` from T-0202.

### c_vt_hello - compile PASS, run BLOCKED (exit 134)

stdout empty. stderr (relevant lines, full backtrace in `run.log`):

```
thread '<unnamed>' panicked at phantom-capi/src/lib.rs:1868:5:
not yet implemented: DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md
...
  12:     0x... - ghostty_terminal_new
  13:     0x... - main
thread caused non-unwinding panic. aborting.
EXIT_CODE=134
```

Exact reason: first call is `ghostty_terminal_new(NULL, &terminal, 80, 24)`
(`main.c:9`). That symbol is row 182 of `notes/abi/vt-symbols.md`, status
**deferred**: "Terminal::init / vtStream / resize are W0 todo!() seams;
lifecycle cannot be faked". The Rust body is `todo!()`, so the process aborts
inside the `extern "C"` boundary (SIGABRT, 134). No `port/` source was patched.

### c_vt_cmake - compile PASS, run BLOCKED (exit 134)

Same root cause and same first call (`src/main.c:10`, `ghostty_terminal_new`),
same panic text and `EXIT_CODE=134`. Its later `ghostty_formatter_*` calls
(rows 18-24 of `notes/abi/vt-symbols.md`, also deferred) are never reached.

### c_vt_allocator - compile PASS, run BLOCKED (exit 134)

Same root cause: `ghostty_terminal_new(&allocator, ...)` at `main.c:92`,
`EXIT_CODE=134`, empty stdout. Per the card, this was the extra simple example
tried after the two terminal-state examples failed to run.

## 4. Conclusion

- 5/5 copied examples compile unmodified against libphantom (4 via pkg-config,
  1 via the port's CMake config).
- 2/5 run to completion unmodified: `c-vt-build-info` and `c-vt-encode-focus`.
- 3/5 abort at first call to a documented `todo!()` deferral
  (`ghostty_terminal_new`, T-0202 row 182). This is an expected ABI-surface
  deferral, not an ABI mismatch: the symbol is exported and the C signature
  links correctly. Full unmodified-example runtime parity waits on the W1
  terminal-state area cards.
- No upstream file modified; no GUI app launched; no commit made.
