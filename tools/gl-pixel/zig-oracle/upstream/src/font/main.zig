// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Harness-only import stub. The pinned upstream `quirks.zig` has an unused
// top-level `const font = @import("font/main.zig")`; Zig resolves the file even
// when the symbol is unused. The shader module only needs `inlineAssert`, so
// no font code is required for the T-0308 pixel harness.
