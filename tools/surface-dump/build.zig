// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors
const std = @import("std");

pub fn build(b: *std.Build) void {
    const target = b.resolveTargetQuery(.{});
    const optimize = b.standardOptimizeOption(.{});
    const ghostty_dep = b.lazyDependency("ghostty", .{ .simd = false });

    const root = b.createModule(.{
        .root_source_file = b.path("src/main.zig"),
        .target = target,
        .optimize = optimize,
        .link_libc = true,
    });
    if (ghostty_dep) |dep| {
        root.addImport("ghostty-vt", dep.module("ghostty-vt"));
    }

    const exe = b.addExecutable(.{
        .name = "surface-dump",
        .root_module = root,
    });
    b.installArtifact(exe);
}
