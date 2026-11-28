// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors
// Upstream: src/terminal/Parser.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/charsets.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/unicode/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: test/fuzz-libghostty/src/fuzz_parser.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//
// Oracle half of the T-0300 *surface* differential. It dumps only the
// implemented subset (byte parser, charset tables, codepoint widths, focus
// and paste encoders) from the pinned upstream vt module. It never constructs
// a Terminal or Screen, so it is the exact counterpart of the Rust dumper in
// tools/rust-dump/ while those bodies are still unported.

const std = @import("std");
const vt = @import("ghostty-vt");

const Writer = std.Io.Writer;
const SepList = vt.Parser.Action.CSI.SepList;

fn hexByte(w: *Writer, b: u8) !void {
    const hex = "0123456789abcdef";
    try w.writeByte(hex[b >> 4]);
    try w.writeByte(hex[b & 0xf]);
}

fn hexBytes(w: *Writer, bytes: []const u8) !void {
    if (bytes.len == 0) {
        try w.writeByte('-');
        return;
    }
    for (bytes) |b| try hexByte(w, b);
}

fn writeParams(w: *Writer, params: []const u16) !void {
    if (params.len == 0) {
        try w.writeByte('-');
        return;
    }
    for (params, 0..) |p, i| {
        if (i != 0) try w.writeByte(',');
        try w.print("{d}", .{p});
    }
}

fn writeSep(w: *Writer, sep: SepList) !void {
    var any = false;
    for (0..24) |i| {
        if (!sep.isSet(i)) continue;
        if (any) try w.writeByte(',');
        try w.print("{d}", .{i});
        any = true;
    }
    if (!any) try w.writeByte('-');
}

fn writeAction(w: *Writer, action: vt.Parser.Action) !void {
    switch (action) {
        .print => |cp| try w.print("print/d:{d}", .{cp}),
        .execute => |b| try w.print("execute/d:{d}", .{b}),
        .csi_dispatch => |csi| {
            try w.print("csi_dispatch/f:{d};i:", .{csi.final});
            try hexBytes(w, csi.intermediates);
            try w.writeAll(";p:");
            try writeParams(w, csi.params);
            try w.writeAll(";s:");
            try writeSep(w, csi.params_sep);
        },
        .esc_dispatch => |esc| {
            try w.print("esc_dispatch/f:{d};i:", .{esc.final});
            try hexBytes(w, esc.intermediates);
        },
        .osc_dispatch => try w.writeAll("osc_dispatch"),
        .dcs_hook => |dcs| {
            try w.print("dcs_hook/f:{d};i:", .{dcs.final});
            try hexBytes(w, dcs.intermediates);
            try w.writeAll(";p:");
            try writeParams(w, dcs.params);
        },
        .dcs_put => |b| try w.print("dcs_put/d:{d}", .{b}),
        .dcs_unhook => try w.writeAll("dcs_unhook"),
        .apc_start => try w.writeAll("apc_start"),
        .apc_put => |b| try w.print("apc_put/d:{d}", .{b}),
        .apc_end => try w.writeAll("apc_end"),
    }
}

const width_probes = [_]u21{
    0x00, 0x07, 0x1b, 0x20, 0x7f, 0x80, 0x301, 0x200b, 0x200d, 0xfe0f,
    0xd800, 0x4e00, 0xff21, 0xac00, 0x1f600, 0x1f1e6, 0x2e3b, 0x10ffff,
};

const paste_probes = [_][]const u8{ "hello", "a\tb", "a\nb", "" };

pub fn main(init: std.process.Init.Minimal) !void {
    const alloc = std.heap.page_allocator;
    var arg_it = std.process.Args.Iterator.init(init.args);
    _ = arg_it.next();
    const input_path = arg_it.next() orelse {
        std.debug.print("usage: surface-dump <input> <output|->\n", .{});
        std.process.exit(2);
    };
    const output_path = arg_it.next() orelse {
        std.debug.print("missing output argument\n", .{});
        std.process.exit(2);
    };

    var threaded: std.Io.Threaded = .init(alloc, .{});
    defer threaded.deinit();
    const io = threaded.io();
    const input = try std.Io.Dir.cwd().readFileAlloc(io, input_path, alloc, .unlimited);

    var dump: Writer.Allocating = .init(alloc);
    defer dump.deinit();
    const w = &dump.writer;

    try w.writeAll("libphantom-parser-dump v1\n");
    try w.print("size {d}\n", .{input.len});

    var parser: vt.Parser = .init();
    defer parser.deinit();
    for (input, 0..) |byte, i| {
        const actions = parser.next(byte);
        try w.print("P {d} {s} ", .{ i, @tagName(parser.state) });
        var any = false;
        for (actions) |maybe| {
            if (maybe) |action| {
                if (any) try w.writeByte('|');
                try writeAction(w, action);
                any = true;
            }
        }
        if (!any) try w.writeByte('-');
        try w.writeByte('\n');
    }

    // Charset tables are not re-exported by the pinned vt public API;
    // charset *selection* is exercised through ESC dispatch records above.

    for (width_probes) |cp| {
        try w.print("W {d} {d}\n", .{ cp, vt.unicode.codepointWidth(cp) });
    }

    var fbuf: [vt.input.max_focus_encode_size]u8 = undefined;
    var fw: Writer = .fixed(&fbuf);
    try vt.input.encodeFocus(&fw, .gained);
    try w.writeAll("F gained ");
    try hexBytes(w, fw.buffered());
    try w.writeByte('\n');
    var fw2: Writer = .fixed(&fbuf);
    try vt.input.encodeFocus(&fw2, .lost);
    try w.writeAll("F lost ");
    try hexBytes(w, fw2.buffered());
    try w.writeByte('\n');

    for (paste_probes, 0..) |data, i| {
        try w.print("O {d} ", .{i});
        if (vt.input.encodePaste(data, .{ .bracketed = false })) |slices| {
            var total: usize = 0;
            for (slices) |s| total += s.len;
            if (total == 0) try w.writeByte('-');
            for (slices) |s| {
                for (s) |b| try hexByte(w, b);
            }
        } else |_| {
            try w.writeAll("err");
        }
        try w.writeByte('\n');
    }

    try w.writeAll("END\n");
    if (std.mem.eql(u8, output_path, "-")) {
        try std.Io.File.stdout().writeStreamingAll(io, dump.written());
    } else {
        try std.Io.Dir.cwd().writeFile(io, .{ .sub_path = output_path, .data = dump.written() });
    }
}
