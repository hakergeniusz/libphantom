<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT) -->
<!-- Upstream: src/stb/ @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Port date: 2026-11-28 -->

# Vendored stb assets (verbatim)

Copied byte-for-byte from upstream `src/stb/` at the pinned sha. Upstream
copyright/license headers inside the copied C and Zig files are preserved;
`stb_image.h` and `stb_image_resize.h` carry their original public-domain
notices. No Rust code links these files from `phantom-corpus`; A10 copies or
binds them if the renderer needs image loading.
