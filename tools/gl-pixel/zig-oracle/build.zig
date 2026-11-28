// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
//! T-0308 Zig oracle harness. Imports the pinned upstream GLSL pipeline
//! definitions from a byte-identical copy inside this harness (upstream/ is
//! READ-ONLY: relative imports there escape a standalone module root), then
//! renders the same shared input states as the Rust harness offscreen.

const std = @import("std");

pub fn build(b: *std.Build) !void {
    const target = b.resolveTargetQuery(.{});
    const optimize = b.standardOptimizeOption(.{});

    const ghostty = b.lazyDependency("ghostty", .{ .simd = false }) orelse return;
    const opengl = b.lazyDependency("opengl", .{}) orelse return;
    const gl_mod = opengl.module("opengl");

    // Rooted one directory above opengl/ so upstream's relative imports
    // (`../../quirks.zig`, `../../math.zig`) resolve inside the module.
    const upstream_shaders = b.createModule(.{
        .root_source_file = b.path("upstream/src/shaders_entry.zig"),
        .target = target,
        .optimize = optimize,
        .link_libc = true,
    });
    upstream_shaders.addImport("opengl", gl_mod);

    const root = b.createModule(.{
        .root_source_file = b.path("src/main.zig"),
        .target = target,
        .optimize = optimize,
        .link_libc = true,
    });
    root.addImport("shaders", upstream_shaders);
    root.addImport("opengl", gl_mod);
    // Upstream links glad statically. Use the pinned C sources verbatim and
    // link libEGL so eglGetDisplay / gladLoadEGL resolve.
    root.addIncludePath(ghostty.path("vendor/glad/include"));
    root.addCSourceFile(.{ .file = ghostty.path("vendor/glad/src/gl.c"), .flags = &.{} });
    root.addCSourceFile(.{ .file = ghostty.path("vendor/glad/src/glad_egl.c"), .flags = &.{} });
    root.linkSystemLibrary("egl", .{});

    const exe = b.addExecutable(.{ .name = "zig-gl-pixel", .root_module = root });
    b.installArtifact(exe);
}
