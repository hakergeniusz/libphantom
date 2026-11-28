// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors
// Upstream: tools/oracle-dump/src/dump.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: test/fuzz-libghostty/src/fuzz_stream.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//
// Rust half of the T-0305 full-core differential. It mirrors the pinned
// oracle-dump screen-state contract byte for byte: real Terminal lifecycle,
// vtStream replay, grid/scrollback cells, styles, cursor and kitty/hyperlink
// state. T-0191 bumps the contract to v2 (additive K record). This is a W3
// harness file; no core body is invented here.

use std::io::{self, Write};

use phantom_vt::page::cell::Wide;
use phantom_vt::screen::style::{ColorValue, Style};
use phantom_vt::stream::Mode;
use phantom_vt::terminal::{Options, Terminal};
use sha2::{Digest, Sha256};

fn hex_byte(out: &mut impl Write, b: u8) -> io::Result<()> {
    write!(out, "{:02x}", b)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let digest = h.finalize();
    let mut s = String::with_capacity(64);
    for b in digest {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn write_color(out: &mut impl Write, color: phantom_vt::screen::style::Color) -> io::Result<()> {
    match color.value() {
        ColorValue::None => out.write_all(b"default"),
        ColorValue::Palette(idx) => write!(out, "idx:{}", idx),
        ColorValue::Rgb(rgb) => {
            out.write_all(b"rgb:")?;
            hex_byte(out, rgb.r)?;
            hex_byte(out, rgb.g)?;
            hex_byte(out, rgb.b)
        }
    }
}

fn write_escaped_cp(out: &mut impl Write, cp: u32) -> io::Result<()> {
    if (0x20..=0x7e).contains(&cp) {
        match cp {
            0x5c => out.write_all(b"\\x5c"),
            0x5b => out.write_all(b"\\x5b"),
            0x5d => out.write_all(b"\\x5d"),
            _ => out.write_all(&[cp as u8]),
        }
    } else if cp <= 0x1f || (0x7f..=0x9f).contains(&cp) {
        out.write_all(b"\\x")?;
        hex_byte(out, cp as u8)
    } else if cp <= 0xffff {
        write!(out, "\\u{:04x}", cp)
    } else {
        write!(out, "\\U{:08x}", cp)
    }
}

#[derive(Clone)]
struct WRec {
    area: u8,
    line: usize,
    col: usize,
    width: u8,
}

#[derive(Clone)]
struct TRun {
    area: u8,
    line: usize,
    start: usize,
    end: usize,
    style: String,
}

fn area_rank(area: u8) -> u8 {
    if area == b'S' { 0 } else { 1 }
}

fn style_string(page: &phantom_vt::page::Page, cell: phantom_vt::page::Cell) -> String {
    let mut out = Vec::new();
    let style = page
        .styles
        .items
        .get(cell.styleId() as usize)
        .map(|s| Style::from_bits(s.0))
        .unwrap_or_else(Style::empty);
    write_color(&mut out, style.fg()).expect("Vec write");
    out.write_all(b"|").expect("Vec write");
    write_color(&mut out, style.bg()).expect("Vec write");
    out.write_all(b"|").expect("Vec write");

    let f = style.flags();
    let attrs = [
        ("bold", f.bold),
        ("blink", f.blink),
        ("dim", f.faint),
        ("hidden", f.invisible),
        ("italic", f.italic),
        ("reverse", f.inverse),
        ("strikethrough", f.strikethrough),
        ("underline", f.underline != phantom_vt::screen::style::Underline::None),
    ];
    let mut any = false;
    for (name, on) in attrs {
        if !on {
            continue;
        }
        if any {
            out.write_all(b",").expect("Vec write");
        }
        out.write_all(name.as_bytes()).expect("Vec write");
        any = true;
    }
    if !any {
        out.write_all(b"none").expect("Vec write");
    }
    out.write_all(b"|").expect("Vec write");

    if cell.hasHyperlink() {
        let id = cell.hyperlinkId() as usize;
        if let Some(link) = page.hyperlink_set.items.get(id.saturating_sub(1)) {
            out.write_all(b"id:").expect("Vec write");
            out.write_all(sha256_hex(&link.uri).as_bytes()).expect("Vec write");
        } else {
            out.write_all(b"none").expect("Vec write");
        }
    } else {
        out.write_all(b"none").expect("Vec write");
    }
    String::from_utf8(out).expect("ASCII style string")
}

fn emit_line(
    out: &mut impl Write,
    page: &phantom_vt::page::Page,
    area: u8,
    line: usize,
    cols: usize,
    wrecs: &mut Vec<WRec>,
    truns: &mut Vec<TRun>,
) -> io::Result<()> {
    write!(out, "{} {} [", area as char, line)?;
    let mut previous_style: Option<String> = None;
    let mut run_start = 0usize;

    for x in 0..cols {
        let cell_index = line * page.size.cols as usize + x;
        let cell = page.cells.get(cell_index).copied().unwrap_or_default();
        let gps: Vec<u32> = if cell.hasGrapheme() {
            page.grapheme_map
                .entries
                .iter()
                .find(|(k, _)| *k == cell_index)
                .map(|(_, cps)| cps.clone())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let cp = cell.codepoint();
        let empty = cp == 0 && gps.is_empty();
        if !empty {
            write_escaped_cp(out, cp)?;
            for &cp2 in &gps {
                write_escaped_cp(out, cp2)?;
            }
        }
        out.write_all(b"]")?;
        if x + 1 < cols {
            out.write_all(b"[")?;
        }

        match cell.wide() {
            Wide::Wide => wrecs.push(WRec { area, line, col: x, width: 2 }),
            Wide::SpacerTail => wrecs.push(WRec { area, line, col: x, width: 0 }),
            Wide::Narrow | Wide::SpacerHead => {}
        }

        let style = style_string(page, cell);
        if let Some(prev) = &previous_style {
            if prev == &style {
                // identical: drop the new string, keep the open run
            } else {
                truns.push(TRun {
                    area,
                    line,
                    start: run_start,
                    end: x - 1,
                    style: prev.clone(),
                });
                previous_style = Some(style);
                run_start = x;
            }
        } else {
            previous_style = Some(style);
            run_start = x;
        }
    }
    if let Some(prev) = previous_style {
        truns.push(TRun {
            area,
            line,
            start: run_start,
            end: cols.saturating_sub(1),
            style: prev,
        });
    }
    out.write_all(b"\n")
}

fn emit(input: &[u8], out: &mut impl Write, rows: usize, cols: usize, scrollback: usize, mode: &str) -> io::Result<()> {
    let auto = mode == "auto";
    let use_slice = if auto {
        input.first().is_some_and(|b| b & 1 == 0)
    } else {
        mode == "slice"
    };
    let replay: &[u8] = if auto && !input.is_empty() { &input[1..] } else { input };

    let opts = Options {
        cols: cols as phantom_vt::page::CellCountInt,
        rows: rows as phantom_vt::page::CellCountInt,
        max_scrollback_bytes: Some(scrollback),
        ..Options::default()
    };
    let mut terminal = Terminal::init(opts).expect("Terminal::init failed");
    {
        let mut stream = terminal.vtStream();
        if use_slice {
            let _ = stream.write_slice(replay);
        } else {
            for &b in replay {
                let _ = stream.next(b);
            }
        }
        stream.deinit();
    }

    let screen = terminal.screens.activeScreen().expect("no active screen");
    let cursor = screen.cursor;
    let pages = &screen.pages.pages;
    let active = pages.last().expect("no active page");

    let mut history_lines: Vec<&phantom_vt::page::Page> = Vec::new();
    for page in &pages[..pages.len() - 1] {
        for _ in 0..page.size.rows {
            history_lines.push(page);
        }
    }

    out.write_all(b"libphantom-screen-dump v2\n")?;
    writeln!(out, "input_sha256 {}", sha256_hex(replay))?;
    writeln!(out, "size {} {}", rows, cols)?;
    writeln!(
        out,
        "cursor {} {} {}",
        cursor.y,
        cursor.x,
        u8::from(terminal.modes.get(Mode::cursor_visible))
    )?;
    writeln!(out, "scrollback_len {}", history_lines.len())?;

    // v2 contract (T-0191): the same additive K record the Zig oracle emits,
    // read from the Screen's now-wired Kitty image storage. All v1 records
    // above keep their exact bytes.
    let kitty = &screen.kitty_images;
    let temp_enabled = matches!(
        kitty.image_limits.temporary_file,
        phantom_vt::kitty::graphics_image::TemporaryFileLimit::Enabled { .. }
    );
    writeln!(
        out,
        "K {} {} {} {} {} {} {} {} {} {} {} {} {}",
        u8::from(kitty.enabled()),
        kitty.total_bytes,
        kitty.total_limit,
        kitty.images.len(),
        kitty.placements.len(),
        u8::from(kitty.loading.is_some()),
        kitty.dirty,
        kitty.generation,
        kitty.next_image_id,
        kitty.next_internal_placement_id,
        u8::from(kitty.image_limits.file),
        u8::from(kitty.image_limits.shared_memory),
        u8::from(temp_enabled),
    )?;

    let mut wrecs = Vec::new();
    let mut truns = Vec::new();
    for (line, page) in history_lines.iter().enumerate() {
        emit_line(out, page, b'S', line, cols, &mut wrecs, &mut truns)?;
    }
    for y in 0..rows {
        emit_line(out, active, b'G', y, cols, &mut wrecs, &mut truns)?;
    }

    wrecs.sort_by(|a, b| {
        (area_rank(a.area), a.line, a.col).cmp(&(area_rank(b.area), b.line, b.col))
    });
    for r in wrecs {
        writeln!(out, "W {} {} {} {}", r.area as char, r.line, r.col, r.width)?;
    }
    truns.sort_by(|a, b| {
        (area_rank(a.area), a.line, a.start).cmp(&(area_rank(b.area), b.line, b.start))
    });
    for t in truns {
        writeln!(
            out,
            "T {} {} {} {} {}",
            t.area as char, t.line, t.start, t.end, t.style
        )?;
    }
    out.write_all(b"END\n")
}

fn main() {
    let mut args = std::env::args().skip(1);
    let input_path = match args.next() {
        Some(p) => p,
        None => {
            eprintln!("usage: phantom-full-dump <input> <output|-> <rows> <cols> [scrollback] [slice|scalar|auto]");
            std::process::exit(2);
        }
    };
    let output_path = match args.next() {
        Some(p) => p,
        None => { eprintln!("missing output argument"); std::process::exit(2); }
    };
    let rows: usize = match args.next().and_then(|s| s.parse().ok()) {
        Some(v) if v > 0 => v,
        _ => { eprintln!("invalid rows"); std::process::exit(2); }
    };
    let cols: usize = match args.next().and_then(|s| s.parse().ok()) {
        Some(v) if v > 0 => v,
        _ => { eprintln!("invalid cols"); std::process::exit(2); }
    };
    let scrollback: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(100);
    let mode = args.next().unwrap_or_else(|| "auto".to_string());
    let input = match std::fs::read(&input_path) {
        Ok(b) => b,
        Err(e) => { eprintln!("cannot read {}: {}", input_path, e); std::process::exit(2); }
    };

    if output_path == "-" {
        let stdout = io::stdout();
        let mut lock = stdout.lock();
        if let Err(e) = emit(&input, &mut lock, rows, cols, scrollback, &mode) {
            eprintln!("emit failed: {}", e);
            std::process::exit(1);
        }
    } else {
        let file = match std::fs::File::create(&output_path) {
            Ok(f) => f,
            Err(e) => { eprintln!("cannot create {}: {}", output_path, e); std::process::exit(2); }
        };
        let mut writer = io::BufWriter::new(file);
        if let Err(e) = emit(&input, &mut writer, rows, cols, scrollback, &mode) {
            eprintln!("emit failed: {}", e);
            std::process::exit(1);
        }
        if let Err(e) = writer.flush() {
            eprintln!("flush failed: {}", e);
            std::process::exit(1);
        }
    }
}
