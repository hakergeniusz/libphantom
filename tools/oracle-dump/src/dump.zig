// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors
// Upstream: test/fuzz-libghostty/src/fuzz_stream.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//
// Oracle screen-state dumper for libphantom differential testing. The terminal
// setup and stream drive mirror upstream's fuzz_stream.zig; the dump format is
// documented in tools/README.md (v2 contract, T-0191 extends the T-0005a v1
// records with one additive K record).

const std = @import("std");
const vt = @import("ghostty-vt");

const Sha256 = std.crypto.hash.sha2.Sha256;
const Writer = std.Io.Writer;

const AREA_S: u8 = 'S';
const AREA_G: u8 = 'G';

const WRec = struct {
    area: u8,
    line: usize,
    col: usize,
    width: u8,
};

const TRun = struct {
    area: u8,
    line: usize,
    start: usize,
    end: usize,
    style: []const u8,
};

fn areaLess(a: u8, b: u8) bool {
    // Scrollback first, then the grid, matching the line record order.
    return a == AREA_S and b == AREA_G;
}

fn lessW(_: void, a: WRec, b: WRec) bool {
    if (a.area != b.area) return areaLess(a.area, b.area);
    if (a.line != b.line) return a.line < b.line;
    return a.col < b.col;
}

fn lessT(_: void, a: TRun, b: TRun) bool {
    if (a.area != b.area) return areaLess(a.area, b.area);
    if (a.line != b.line) return a.line < b.line;
    return a.start < b.start;
}

fn hexByte(w: *Writer, b: u8) !void {
    const hex = "0123456789abcdef";
    try w.writeByte(hex[b >> 4]);
    try w.writeByte(hex[b & 0xf]);
}

fn writeColor(w: *Writer, color: vt.Style.Color) !void {
    switch (color.value()) {
        .none => try w.writeAll("default"),
        .palette => |idx| try w.print("idx:{d}", .{idx}),
        .rgb => |rgb| {
            try w.writeAll("rgb:");
            try hexByte(w, rgb.r);
            try hexByte(w, rgb.g);
            try hexByte(w, rgb.b);
        },
    }
}

fn writeEscapedCp(w: *Writer, cp: u21) !void {
    if (cp >= 0x20 and cp <= 0x7e) {
        switch (cp) {
            '\\' => try w.writeAll("\\x5c"),
            '[' => try w.writeAll("\\x5b"),
            ']' => try w.writeAll("\\x5d"),
            else => try w.writeByte(@intCast(cp)),
        }
    } else if (cp <= 0x1f or (cp >= 0x7f and cp <= 0x9f)) {
        try w.writeAll("\\x");
        try hexByte(w, @truncate(cp));
    } else if (cp <= 0xffff) {
        try w.print("\\u{x:0>4}", .{cp});
    } else {
        try w.print("\\U{x:0>8}", .{cp});
    }
}

fn styleString(alloc: std.mem.Allocator, pin: vt.PageList.Pin, cell: *const vt.Cell) ![]const u8 {
    var aw: Writer.Allocating = .init(alloc);
    defer aw.deinit();
    const w = &aw.writer;

    const style = pin.style(cell);
    try writeColor(w, style.fg_color);
    try w.writeByte('|');
    try writeColor(w, style.bg_color);
    try w.writeByte('|');

    const attrs = [_]struct { name: []const u8, on: bool }{
        .{ .name = "bold", .on = style.flags.bold },
        .{ .name = "blink", .on = style.flags.blink },
        .{ .name = "dim", .on = style.flags.faint },
        .{ .name = "hidden", .on = style.flags.invisible },
        .{ .name = "italic", .on = style.flags.italic },
        .{ .name = "reverse", .on = style.flags.inverse },
        .{ .name = "strikethrough", .on = style.flags.strikethrough },
        .{ .name = "underline", .on = style.flags.underline != .none },
    };
    var any = false;
    for (attrs) |attr| {
        if (!attr.on) continue;
        if (any) try w.writeByte(',');
        try w.writeAll(attr.name);
        any = true;
    }
    if (!any) try w.writeAll("none");
    try w.writeByte('|');

    if (cell.hyperlink) {
        const page = pin.node.page();
        if (page.lookupHyperlink(cell)) |id| {
            const uri = page.hyperlink_set.get(page.memory, id).uri.slice(page.memory);
            var digest: [32]u8 = undefined;
            Sha256.hash(uri, &digest, .{});
            try w.writeAll("id:");
            try w.writeAll(&std.fmt.bytesToHex(digest, .lower));
        } else {
            try w.writeAll("none");
        }
    } else {
        try w.writeAll("none");
    }

    return try alloc.dupe(u8, aw.written());
}

fn emitLine(
    alloc: std.mem.Allocator,
    w: *Writer,
    pin: vt.PageList.Pin,
    area: u8,
    line: usize,
    wrecs: *std.ArrayList(WRec),
    truns: *std.ArrayList(TRun),
) !void {
    const cells = pin.cells(.all);
    try w.print("{c} {d} ", .{ area, line });
    try w.writeByte('[');
    var previous_style: ?[]const u8 = null;
    var run_start: usize = 0;

    for (cells, 0..) |*cell, x| {
        const cp_pin: vt.PageList.Pin = .{ .node = pin.node, .x = @intCast(x), .y = pin.y };
        const extra = if (cell.hasGrapheme()) cp_pin.grapheme(cell) else null;
        const empty = cell.codepoint() == 0 and (extra == null or extra.?.len == 0);

        if (!empty) {
            try writeEscapedCp(w, cell.codepoint());
            if (extra) |cps| for (cps) |cp| try writeEscapedCp(w, cp);
        }
        try w.writeByte(']');
        if (x + 1 < cells.len) try w.writeByte('[');

        switch (cell.wide) {
            .wide => try wrecs.append(alloc, .{ .area = area, .line = line, .col = x, .width = 2 }),
            .spacer_tail => try wrecs.append(alloc, .{ .area = area, .line = line, .col = x, .width = 0 }),
            .narrow, .spacer_head => {},
        }

        const style = try styleString(alloc, cp_pin, cell);
        if (previous_style) |prev| {
            if (std.mem.eql(u8, prev, style)) {
                alloc.free(style);
            } else {
                // Ownership of prev transfers to truns; do not free it.
                try truns.append(alloc, .{ .area = area, .line = line, .start = run_start, .end = x - 1, .style = prev });
                previous_style = style;
                run_start = x;
            }
        } else {
            previous_style = style;
            run_start = x;
        }
    }

    if (previous_style) |prev| {
        try truns.append(alloc, .{ .area = area, .line = line, .start = run_start, .end = cells.len - 1, .style = prev });
    }
    try w.writeByte('\n');
}

pub fn main(init: std.process.Init.Minimal) !void {
    const alloc = std.heap.page_allocator;
    var arg_it = std.process.Args.Iterator.init(init.args);
    _ = arg_it.next(); // argv0

    const input_path = arg_it.next() orelse {
        std.debug.print(
            "usage: oracle-dump <input> <output|-> <rows> <cols> [max_scrollback_bytes] [slice|scalar|auto]\n",
            .{},
        );
        std.process.exit(2);
    };
    const output_path = arg_it.next() orelse {
        std.debug.print("missing output argument\n", .{});
        std.process.exit(2);
    };
    const rows_arg = arg_it.next() orelse {
        std.debug.print("missing rows argument\n", .{});
        std.process.exit(2);
    };
    const cols_arg = arg_it.next() orelse {
        std.debug.print("missing cols argument\n", .{});
        std.process.exit(2);
    };

    const rows = std.fmt.parseInt(u16, rows_arg, 10) catch {
        std.debug.print("invalid rows: {s}\n", .{rows_arg});
        std.process.exit(2);
    };
    const cols = std.fmt.parseInt(u16, cols_arg, 10) catch {
        std.debug.print("invalid cols: {s}\n", .{cols_arg});
        std.process.exit(2);
    };
    if (rows == 0 or cols == 0) {
        std.debug.print("rows and cols must be positive\n", .{});
        std.process.exit(2);
    }
    const scrollback: usize = if (arg_it.next()) |raw|
        std.fmt.parseInt(usize, raw, 10) catch {
            std.debug.print("invalid scrollback: {s}\n", .{raw});
            std.process.exit(2);
        }
    else
        100;
    const mode = arg_it.next() orelse "auto";

    // Same Io choice as upstream fuzz_stream.zig; Threaded supports both
    // reading the seed and creating the dump file (TinyIo cannot create).
    var threaded: std.Io.Threaded = .init(alloc, .{});
    defer threaded.deinit();
    const io = threaded.io();
    const input = try std.Io.Dir.cwd().readFileAlloc(io, input_path, alloc, .unlimited);

    // Upstream fuzz_stream.zig: the first byte picks slice (even) or scalar
    // (odd) and the rest is the replayed byte stream. "slice"/"scalar" replay
    // the whole file and match the same code paths.
    const auto = std.mem.eql(u8, mode, "auto");
    const use_slice = if (auto)
        (input.len != 0 and input[0] & 1 == 0)
    else
        std.mem.eql(u8, mode, "slice");
    const replay = if (auto and input.len != 0) input[1..] else input;

    var terminal = try vt.Terminal.init(io, alloc, .{
        .cols = cols,
        .rows = rows,
        .max_scrollback_bytes = scrollback,
    });
    defer terminal.deinit(alloc);

    var stream = terminal.vtStream();
    defer stream.deinit();
    if (use_slice) {
        stream.nextSlice(replay);
    } else {
        for (replay) |byte| stream.next(byte);
    }

    var digest: [32]u8 = undefined;
    Sha256.hash(replay, &digest, .{});

    const pages = &terminal.screens.active.pages;
    const active_top = pages.getTopLeft(.active);

    var history_roots: std.ArrayList(vt.PageList.Pin) = .empty;
    var it = pages.rowIterator(.right_down, .{ .history = .{} }, null);
    while (it.next()) |row_pin| {
        if (row_pin.node == active_top.node and row_pin.y == active_top.y) break;
        try history_roots.append(alloc, row_pin);
    }

    var wrecs: std.ArrayList(WRec) = .empty;
    var truns: std.ArrayList(TRun) = .empty;
    var dump: Writer.Allocating = .init(alloc);
    defer dump.deinit();
    const w = &dump.writer;

    try w.writeAll("libphantom-screen-dump v2\n");
    try w.print("input_sha256 {s}\n", .{&std.fmt.bytesToHex(digest, .lower)});
    try w.print("size {d} {d}\n", .{ rows, cols });
    try w.print("cursor {d} {d} {d}\n", .{
        terminal.screens.active.cursor.y,
        terminal.screens.active.cursor.x,
        @intFromBool(terminal.modes.get(.cursor_visible)),
    });
    try w.print("scrollback_len {d}\n", .{history_roots.items.len});

    // v2 contract (T-0191): one additive K record exposing the upstream
    // `Screen.kitty_images` state. All v1 records keep their exact bytes.
    const kitty = &terminal.screens.active.kitty_images;
    const temp_enabled: bool = switch (kitty.image_limits.temporary_file) {
        .enabled => true,
        .disabled => false,
    };
    try w.print(
        "K {d} {d} {d} {d} {d} {d} {d} {d} {d} {d} {d} {d} {d}\n",
        .{
            @intFromBool(kitty.enabled()),
            kitty.total_bytes,
            kitty.total_limit,
            kitty.images.count(),
            kitty.placements.count(),
            @intFromBool(kitty.loading != null),
            kitty.dirty,
            kitty.generation,
            kitty.next_image_id,
            kitty.next_internal_placement_id,
            @intFromBool(kitty.image_limits.file),
            @intFromBool(kitty.image_limits.shared_memory),
            @intFromBool(temp_enabled),
        },
    );

    for (history_roots.items, 0..) |row_pin, line| {
        try emitLine(alloc, w, row_pin, AREA_S, line, &wrecs, &truns);
    }
    for (0..rows) |y| {
        const active_pin = pages.pin(.{ .active = .{ .x = 0, .y = @intCast(y) } }) orelse
            return error.MissingActiveRow;
        try emitLine(alloc, w, active_pin, AREA_G, y, &wrecs, &truns);
    }

    std.mem.sort(WRec, wrecs.items, {}, lessW);
    for (wrecs.items) |rec| {
        try w.print("W {c} {d} {d} {d}\n", .{ rec.area, rec.line, rec.col, rec.width });
    }

    std.mem.sort(TRun, truns.items, {}, lessT);
    for (truns.items) |run| {
        try w.print("T {c} {d} {d} {d} {s}\n", .{
            run.area, run.line, run.start, run.end, run.style,
        });
    }
    try w.writeAll("END\n");

    if (std.mem.eql(u8, output_path, "-")) {
        try std.Io.File.stdout().writeStreamingAll(io, dump.written());
    } else {
        try std.Io.Dir.cwd().writeFile(io, .{ .sub_path = output_path, .data = dump.written() });
    }
}
