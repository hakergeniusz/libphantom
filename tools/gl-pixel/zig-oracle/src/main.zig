// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
//! T-0308 Zig oracle pixel core. Imports the pinned upstream shader module
//! (verbatim copy in ../upstream/src) and drives the same shared input states
//! as the Rust harness, offscreen under Xvfb with Mesa llvmpipe.

const std = @import("std");
const shaders = @import("shaders");
const gl = @import("opengl");
const c = gl.c;
const egl = gl.egl;

const W: c.GLsizei = 64;
const H: c.GLsizei = 32;
const MAGIC = "GLPIX1\x00\x00";

const State = struct {
    id: u32,
    uniforms: []const u8,
    cells: []const u8,
    texts: []const u8,
    images: []const u8,
    bginfos: []const u8,
};

const Input = struct {
    raw: []u8,
    textures: [3][]const u8,
    states: []State,
    echo: []u8,
};

fn take(bytes: []const u8, at: *usize, n: usize) ![]const u8 {
    const end = at.* + n;
    if (end > bytes.len) return error.TruncatedInput;
    const out = bytes[at.*..end];
    at.* = end;
    return out;
}

fn readU32(bytes: []const u8, at: *usize) !u32 {
    const b = try take(bytes, at, 4);
    return std.mem.readInt(u32, b[0..4], .little);
}

fn readBlob(bytes: []const u8, at: *usize, item_size: usize) ![]const u8 {
    const n = try readU32(bytes, at);
    return take(bytes, at, @as(usize, @intCast(n)) * item_size);
}

fn readFileAlloc(alloc: std.mem.Allocator, path: []const u8) ![]u8 {
    const fd = try std.posix.openat(std.posix.AT.FDCWD, path, .{ .ACCMODE = .RDONLY }, 0);
    var list: std.ArrayList(u8) = .empty;
    errdefer list.deinit(alloc);
    var buf: [4096]u8 = undefined;
    while (true) {
        const n = try std.posix.read(fd, &buf);
        if (n == 0) break;
        try list.appendSlice(alloc, buf[0..n]);
    }
    return list.toOwnedSlice(alloc);
}

fn readInput(alloc: std.mem.Allocator, path: []const u8) !Input {
    const raw = try readFileAlloc(alloc, path);
    std.debug.print("ZIG read path={s} len={d}\n", .{ path, raw.len });
    var at: usize = 0;
    if (!std.mem.eql(u8, try take(raw, &at, 8), MAGIC)) return error.BadMagic;
    const width = try readU32(raw, &at);
    const height = try readU32(raw, &at);
    const count = try readU32(raw, &at);
    if (width != W or height != H) return error.UnexpectedSize;
    var textures: [3][]const u8 = undefined;
    for (&textures) |*tex| tex.* = try readBlob(raw, &at, 1);
    const states = try alloc.alloc(State, count);
    for (states) |*s| {
        std.debug.print("ZIG state start at={d}\n", .{at});
        s.* = .{
            .id = try readU32(raw, &at),
            .uniforms = try take(raw, &at, 144),
            .cells = try readBlob(raw, &at, 4),
            .texts = try readBlob(raw, &at, 32),
            .images = try readBlob(raw, &at, 48),
            .bginfos = try readBlob(raw, &at, 8),
        };
    }
    std.debug.print("ZIG parse raw_len={d} at={d} states={d}\n", .{ raw.len, at, count });
    if (at != raw.len) return error.TrailingInput;
    var echo: std.ArrayList(u8) = .empty;
    errdefer echo.deinit(alloc);
    for (textures) |tex| try echo.appendSlice(alloc, tex);
    for (states) |s| {
        try echo.appendSlice(alloc, s.uniforms);
        try echo.appendSlice(alloc, s.cells);
        try echo.appendSlice(alloc, s.texts);
        try echo.appendSlice(alloc, s.images);
        try echo.appendSlice(alloc, s.bginfos);
    }
    return .{ .raw = raw, .textures = textures, .states = states, .echo = try echo.toOwnedSlice(alloc) };
}

fn envValue(key: [*:0]const u8, fallback: []const u8) []const u8 {
    if (std.c.getenv(key)) |value| return std.mem.span(value);
    return fallback;
}

fn makeTexture(target: c.GLenum, internal: c.GLint, format: c.GLenum, data: []const u8) !c.GLuint {
    var id: c.GLuint = 0;
    gl.glad.context.GenTextures.?(1, &id);
    gl.glad.context.BindTexture.?(target, id);
    gl.glad.context.TexParameteri.?(target, c.GL_TEXTURE_MIN_FILTER, c.GL_NEAREST);
    gl.glad.context.TexParameteri.?(target, c.GL_TEXTURE_MAG_FILTER, c.GL_NEAREST);
    gl.glad.context.TexParameteri.?(target, c.GL_TEXTURE_WRAP_S, c.GL_CLAMP_TO_EDGE);
    gl.glad.context.TexParameteri.?(target, c.GL_TEXTURE_WRAP_T, c.GL_CLAMP_TO_EDGE);
    gl.glad.context.TexImage2D.?(target, 0, internal, 16, 16, 0, format, c.GL_UNSIGNED_BYTE, data.ptr);
    gl.glad.context.BindTexture.?(target, 0);
    return id;
}

fn makeBuffer(target: c.GLenum, data: []const u8) !c.GLuint {
    var id: c.GLuint = 0;
    gl.glad.context.GenBuffers.?(1, &id);
    gl.glad.context.BindBuffer.?(target, id);
    gl.glad.context.BufferData.?(target, @intCast(data.len), data.ptr, c.GL_DYNAMIC_DRAW);
    gl.glad.context.BindBuffer.?(target, 0);
    return id;
}

fn writeFile(path: []const u8, bytes: []const u8) !void {
    const fd = try std.posix.openat(std.posix.AT.FDCWD, path, .{
        .ACCMODE = .WRONLY,
        .CREAT = true,
        .TRUNC = true,
    }, 0o644);
    var at: usize = 0;
    while (at < bytes.len) {
        const n = std.c.write(fd, bytes[at..].ptr, bytes.len - at);
        if (n <= 0) return error.WriteFailed;
        at += @intCast(n);
    }
}

pub fn main() !void {
    const alloc = std.heap.page_allocator;

    const input_path = envValue("GL_PIXEL_INPUT", "/var/cache/zstd5/libphantom-gl-pixel/states.bin");
    const out_dir = envValue("GL_PIXEL_OUT", "/var/cache/zstd5/libphantom-gl-pixel/zig");
    const input = try readInput(alloc, input_path);
    std.debug.print("ZIG input states={d} echo_bytes={d} uniforms_size={d} celltext_size={d}\n", .{
        input.states.len, input.echo.len, @sizeOf(shaders.shaders.Uniforms), @sizeOf(shaders.shaders.CellText),
    });
    if (@sizeOf(shaders.shaders.Uniforms) != 144 or @sizeOf(shaders.shaders.CellText) != 32) return error.LayoutMismatch;

    inline for (.{ "DISPLAY", "LIBGL_ALWAYS_SOFTWARE", "GALLIUM_DRIVER", "EGL_PLATFORM" }) |key| {
        std.debug.print("ENV {s}={s}\n", .{ key, envValue(key, "<unset>") });
    }

    try egl.load();
    var major: c.EGLint = 0;
    var minor: c.EGLint = 0;
    const raw_display = c.eglGetDisplay(c.EGL_DEFAULT_DISPLAY) orelse return error.NoEglDisplay;
    if (c.eglInitialize(raw_display, &major, &minor) != c.EGL_TRUE) return error.EglInitFailed;
    const display: *egl.Display = @ptrCast(raw_display);
    try egl.bindApi(c.EGL_OPENGL_API);
    const config = try egl.Config.choose(display, &.{
        c.EGL_SURFACE_TYPE, 0,
        c.EGL_RENDERABLE_TYPE, c.EGL_OPENGL_BIT,
        c.EGL_RED_SIZE, 8,
        c.EGL_GREEN_SIZE, 8,
        c.EGL_BLUE_SIZE, 8,
        c.EGL_ALPHA_SIZE, 8,
    });
    const context = try egl.Context.create(display, config, null, &.{
        c.EGL_CONTEXT_MAJOR_VERSION, 4,
        c.EGL_CONTEXT_MINOR_VERSION, 3,
        c.EGL_CONTEXT_OPENGL_PROFILE_MASK, c.EGL_CONTEXT_OPENGL_CORE_PROFILE_BIT,
    });
    try display.makeCurrent(null, null, context);
    const version = try gl.glad.load(&egl.getProcAddress);
    std.debug.print("ZIG device=ok egl={d}.{d} gl={d}.{d}\n", .{
        major, minor, gl.glad.versionMajor(@intCast(version)), gl.glad.versionMinor(@intCast(version)),
    });
    const renderer = std.mem.span(@as([*:0]const u8, @ptrCast(gl.glad.context.GetString.?(c.GL_RENDERER))));
    const gl_version = std.mem.span(@as([*:0]const u8, @ptrCast(gl.glad.context.GetString.?(c.GL_VERSION))));
    std.debug.print("GL_RENDERER={s}\nGL_VERSION={s}\n", .{ renderer, gl_version });
    if (std.mem.indexOf(u8, renderer, "llvmpipe") == null) return error.NotLlvmPipe;

    const echo_path = try std.fmt.allocPrint(alloc, "{s}/input_echo.bin", .{out_dir});
    try writeFile(echo_path, input.echo);

    const gray_tex = try makeTexture(c.GL_TEXTURE_RECTANGLE, c.GL_R8, c.GL_RED, input.textures[0]);
    const color_tex = try makeTexture(c.GL_TEXTURE_RECTANGLE, c.GL_RGBA8, c.GL_RGBA, input.textures[1]);
    const image_tex = try makeTexture(c.GL_TEXTURE_2D, c.GL_RGBA8, c.GL_RGBA, input.textures[2]);

    var color_rt: c.GLuint = 0;
    gl.glad.context.GenTextures.?(1, &color_rt);
    gl.glad.context.BindTexture.?(c.GL_TEXTURE_2D, color_rt);
    gl.glad.context.TexImage2D.?(c.GL_TEXTURE_2D, 0, c.GL_RGBA8, W, H, 0, c.GL_RGBA, c.GL_UNSIGNED_BYTE, null);
    gl.glad.context.BindTexture.?(c.GL_TEXTURE_2D, 0);

    var ubo: c.GLuint = 0;
    gl.glad.context.GenBuffers.?(1, &ubo);
    gl.glad.context.BindBuffer.?(c.GL_UNIFORM_BUFFER, ubo);
    gl.glad.context.BufferData.?(c.GL_UNIFORM_BUFFER, 144, null, c.GL_DYNAMIC_DRAW);
    gl.glad.context.BindBufferBase.?(c.GL_UNIFORM_BUFFER, 1, ubo);
    gl.glad.context.BindBuffer.?(c.GL_UNIFORM_BUFFER, 0);

    // Upstream's own Shaders.init compiles and links all five pipelines from
    // the pinned GLSL assets through upstream Pipeline.init.
    var set = try shaders.shaders.Shaders.init(alloc, &.{});
    defer set.deinit(alloc);
    const PipelineT = @TypeOf(set.pipelines.bg_color);
    const names = [_][]const u8{ "bg_color", "cell_bg", "cell_text", "image", "bg_image" };
    const pipes = [_]*PipelineT{
        &set.pipelines.bg_color,
        &set.pipelines.cell_bg,
        &set.pipelines.cell_text,
        &set.pipelines.image,
        &set.pipelines.bg_image,
    };
    for (names, pipes) |name, p| {
        std.debug.print("ZIG pipeline {s} program={d} stride={d} blend={}\n", .{ name, p.program.id, p.stride, p.blending_enabled });
    }

    var pixels: [W * H * 4]u8 = undefined;
    var dump: [8 + W * H * 4]u8 = undefined;
    @memcpy(dump[0..8], "GLPIXEL1");
    var frames: usize = 0;
    for (input.states) |state| {
        gl.glad.context.BindBuffer.?(c.GL_UNIFORM_BUFFER, ubo);
        gl.glad.context.BufferSubData.?(c.GL_UNIFORM_BUFFER, 0, 144, state.uniforms.ptr);
        gl.glad.context.BindBuffer.?(c.GL_UNIFORM_BUFFER, 0);
        const ssbo = try makeBuffer(c.GL_SHADER_STORAGE_BUFFER, state.cells);
        const vb_text = try makeBuffer(c.GL_ARRAY_BUFFER, state.texts);
        const vb_image = try makeBuffer(c.GL_ARRAY_BUFFER, state.images);
        const vb_bg = try makeBuffer(c.GL_ARRAY_BUFFER, state.bginfos);
        defer gl.glad.context.DeleteBuffers.?(1, &ssbo);
        defer gl.glad.context.DeleteBuffers.?(1, &vb_text);
        defer gl.glad.context.DeleteBuffers.?(1, &vb_image);
        defer gl.glad.context.DeleteBuffers.?(1, &vb_bg);

        for (names, pipes, 0..) |name, p, index| {
            gl.glad.context.BindFramebuffer.?(c.GL_FRAMEBUFFER, p.fbo.id);
            gl.glad.context.FramebufferTexture2D.?(c.GL_FRAMEBUFFER, c.GL_COLOR_ATTACHMENT0, c.GL_TEXTURE_2D, color_rt, 0);
            if (gl.glad.context.CheckFramebufferStatus.?(c.GL_FRAMEBUFFER) != c.GL_FRAMEBUFFER_COMPLETE) return error.FramebufferIncomplete;
            gl.glad.context.Viewport.?(0, 0, W, H);
            gl.glad.context.ClearColor.?(0, 0, 0, 0);
            gl.glad.context.Clear.?(c.GL_COLOR_BUFFER_BIT);
            gl.glad.context.UseProgram.?(p.program.id);
            gl.glad.context.BindVertexArray.?(p.vao.id);
            gl.glad.context.BindBufferBase.?(c.GL_UNIFORM_BUFFER, 1, ubo);
            gl.glad.context.BindBufferBase.?(c.GL_SHADER_STORAGE_BUFFER, 1, ssbo);
            if (index == 0 or index == 1) {
                gl.glad.context.ActiveTexture.?(c.GL_TEXTURE0);
                gl.glad.context.BindTexture.?(c.GL_TEXTURE_RECTANGLE, gray_tex);
            } else if (index == 2) {
                gl.glad.context.ActiveTexture.?(c.GL_TEXTURE0);
                gl.glad.context.BindTexture.?(c.GL_TEXTURE_RECTANGLE, gray_tex);
                gl.glad.context.ActiveTexture.?(c.GL_TEXTURE1);
                gl.glad.context.BindTexture.?(c.GL_TEXTURE_RECTANGLE, color_tex);
            } else {
                gl.glad.context.ActiveTexture.?(c.GL_TEXTURE0);
                gl.glad.context.BindTexture.?(c.GL_TEXTURE_2D, image_tex);
            }
            switch (index) {
                2 => gl.glad.context.BindVertexBuffer.?(0, vb_text, 0, @intCast(p.stride)),
                3 => gl.glad.context.BindVertexBuffer.?(0, vb_image, 0, @intCast(p.stride)),
                4 => gl.glad.context.BindVertexBuffer.?(0, vb_bg, 0, @intCast(p.stride)),
                else => {},
            }
            if (p.blending_enabled) {
                gl.glad.context.Enable.?(c.GL_BLEND);
                gl.glad.context.BlendFunc.?(c.GL_ONE, c.GL_ONE_MINUS_SRC_ALPHA);
            } else {
                gl.glad.context.Disable.?(c.GL_BLEND);
            }
            switch (index) {
                0, 1 => gl.glad.context.DrawArrays.?(c.GL_TRIANGLES, 0, 3),
                2 => gl.glad.context.DrawArraysInstanced.?(c.GL_TRIANGLE_STRIP, 0, 4, @intCast(state.texts.len / 32)),
                3 => gl.glad.context.DrawArraysInstanced.?(c.GL_TRIANGLE_STRIP, 0, 4, @intCast(state.images.len / 48)),
                4 => gl.glad.context.DrawArraysInstanced.?(c.GL_TRIANGLES, 0, 3, @intCast(state.bginfos.len / 8)),
                else => unreachable,
            }
            gl.glad.context.ReadPixels.?(0, 0, W, H, c.GL_RGBA, c.GL_UNSIGNED_BYTE, &pixels);
            if (gl.glad.context.GetError.?() != c.GL_NO_ERROR) return error.GlError;
            @memcpy(dump[8..], &pixels);
            const path = try std.fmt.allocPrint(alloc, "{s}/s{d}_{s}.rgba", .{ out_dir, state.id, name });
            try writeFile(path, &dump);
            frames += 1;
            std.debug.print("ZIG frame state={d} pipeline={s} bytes={d}\n", .{ state.id, name, pixels.len });
        }
    }
    gl.glad.context.DeleteBuffers.?(1, &ubo);
    gl.glad.context.DeleteTextures.?(1, &gray_tex);
    gl.glad.context.DeleteTextures.?(1, &color_tex);
    gl.glad.context.DeleteTextures.?(1, &image_tex);
    gl.glad.context.DeleteTextures.?(1, &color_rt);
    std.debug.print("ZIG frames={d} result=PASS\n", .{frames});
    display.releaseCurrent();
}
