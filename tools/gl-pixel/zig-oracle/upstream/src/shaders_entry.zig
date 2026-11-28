// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Module-root shim for the T-0308 oracle harness. All it does is re-export
// the pinned, byte-identical upstream shader module; the upstream file is
// imported through this root so its relative imports (`../../quirks.zig`,
// `../../math.zig`) stay inside the module path.
pub const shaders = @import("renderer/opengl/shaders.zig");
