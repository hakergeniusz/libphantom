// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/formatter.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Formatter bodies (T-0162): plain text, VT/SGR and HTML output.
//!
//! Faithful translation of the formatters in upstream
//! `src/terminal/formatter.zig`. The file lives in its own module so it can be
//! ported 1:1 without widening the frozen `screen::Screen`, `page::Page` or
//! `terminal::Terminal` seams (those remain owned by T-0161/T-0167/T-0168).
//! `model` below is the in-module stand-in for the unported page/terminal
//! state: it carries the exact cell, style, hyperlink, wrap and page-list
//! semantics the formatters read, and is built by feeding the same byte
//! strings the upstream tests feed through `vtStream`.

use super::color::{Palette, Rgb};
use super::style::{Attribute, Color, Style, Underline};
use crate::page::{CellCountInt, Coordinate};

// ---- Format / Options (upstream formatter.zig:24-118) ----

/// Upstream `Format` (`lib.Enum` over plain/vt/html).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Plain,
    Vt,
    Html,
}

/// Upstream `formatStyled` (:59-64).
pub fn format_styled(fmt: Format) -> bool {
    match fmt {
        Format::Plain => false,
        Format::Html | Format::Vt => true,
    }
}

/// Upstream `CodepointMap.Replacement` (:74-81).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Replacement {
    Codepoint(u32),
    String(String),
}

/// Upstream `CodepointMap` (:66-82).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodepointMap {
    pub range: [u32; 2],
    pub replacement: Replacement,
}

/// Upstream `Options` (:85-118). `codepoint_map` is a `Vec` (upstream
/// `MultiArrayList`) with the same last-match-wins lookup.
#[derive(Debug, Clone)]
pub struct Options {
    pub emit: Format,
    pub unwrap: bool,
    pub trim: bool,
    pub codepoint_map: Vec<CodepointMap>,
    pub background: Option<Rgb>,
    pub foreground: Option<Rgb>,
    pub palette: Option<Palette>,
}

impl Options {
    pub fn plain() -> Options {
        Options {
            emit: Format::Plain,
            unwrap: false,
            trim: true,
            codepoint_map: Vec::new(),
            background: None,
            foreground: None,
            palette: None,
        }
    }
    pub fn vt() -> Options {
        Options { emit: Format::Vt, ..Options::plain() }
    }
    pub fn html() -> Options {
        Options { emit: Format::Html, ..Options::plain() }
    }
}

/// The invalid interned style id sentinel (upstream `invalid_style_id`,
/// formatter.zig:1239).
const INVALID_STYLE_ID: u32 = u32::MAX;

// ---- PointMap / PinMap (upstream formatter.zig:120-235, 1080-1089) ----

/// Upstream `PageFormatter.PointMap` (:1080-1089). `base` is the index at
/// which this formatter's contribution begins in the shared point list.
#[derive(Debug)]
pub struct PointMap<'a> {
    pub map: &'a mut Vec<Coordinate>,
    pub base: usize,
}

impl<'a> PointMap<'a> {
    fn append(&mut self, coord: Coordinate, n: usize) {
        for _ in 0..n {
            self.map.push(coord);
        }
    }
    fn append_blank_points(&mut self, count: usize, x: CellCountInt, y: CellCountInt, cols: CellCountInt) {
        let mut remaining = count;
        let mut blank_x = x as u32;
        let mut blank_y = y as u32;
        while remaining > 0 {
            remaining -= 1;
            if blank_x > 0 {
                blank_x -= 1;
            } else if blank_y > 0 {
                blank_y -= 1;
                blank_x = cols.saturating_sub(1) as u32;
            } else {
                blank_x = 0;
                blank_y = 0;
            }
            self.map.push(Coordinate {
                x: blank_x as CellCountInt,
                y: blank_y,
            });
        }
    }
}

/// Upstream `PinMap.NodeRun` (:140-143). `node` is the page index in the
/// owning `TerminalModel` (the Zig `PageList.Node` pointer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeRun {
    pub offset: usize,
    pub node: usize,
}

/// Upstream `Pin` reconstructed from a byte offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pin {
    pub node: usize,
    pub x: CellCountInt,
    pub y: CellCountInt,
}

/// Upstream `PinMap.Map` (:145-220).
#[derive(Debug, Default)]
pub struct PinMap {
    pub points: Vec<Coordinate>,
    pub nodes: Vec<NodeRun>,
}

impl PinMap {
    pub fn new() -> PinMap {
        PinMap::default()
    }
    pub fn count(&self) -> usize {
        self.points.len()
    }
    pub fn clear_retaining_capacity(&mut self) {
        self.points.clear();
        self.nodes.clear();
    }
    pub fn set_node(&mut self, node: usize) {
        if let Some(last) = self.nodes.last() {
            if last.node == node {
                return;
            }
        }
        self.nodes.push(NodeRun { offset: self.points.len(), node });
    }
    pub fn append(&mut self, pin: Pin, n: usize) {
        if n == 0 {
            return;
        }
        self.set_node(pin.node);
        for _ in 0..n {
            self.points.push(Coordinate { x: pin.x, y: pin.y as u32 });
        }
    }
    fn find_node(&self, offset: usize) -> Option<usize> {
        if self.nodes.is_empty() || offset < self.nodes[0].offset {
            return None;
        }
        let mut lo = 0usize;
        let mut hi = self.nodes.len();
        while lo + 1 < hi {
            let mid = lo + (hi - lo) / 2;
            if self.nodes[mid].offset <= offset {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some(self.nodes[lo].node)
    }
    pub fn get(&self, offset: usize) -> Option<Pin> {
        let coord = self.points.get(offset)?;
        Some(Pin {
            node: self.find_node(offset)?,
            x: coord.x,
            y: coord.y as CellCountInt,
        })
    }
    pub fn get_last_or_null(&self) -> Option<Pin> {
        let len = self.points.len();
        if len == 0 {
            None
        } else {
            self.get(len - 1)
        }
    }
}

// ---- Self-contained page/terminal model (unported seams stand-in) ----

pub mod model;
pub use model::{
    Cell, ContentTag, LinkId, PageEntry, PageModel, PinModel, Row, Selection, TerminalModel, Wide,
};

// ---- PageFormatter (upstream formatter.zig:1035-2403) ----

/// Upstream `PageFormatter.TrailingState` (:1094-1099).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrailingState {
    pub rows: usize,
    pub cells: usize,
}

impl TrailingState {
    pub const empty: TrailingState = TrailingState { rows: 0, cells: 0 };
}

/// Upstream `PageFormatter` (:1035-1115).
pub struct PageFormatter<'p, 'm> {
    pub page: &'p PageModel,
    pub opts: Options,
    pub start_x: CellCountInt,
    pub start_y: CellCountInt,
    pub end_x: Option<CellCountInt>,
    pub end_y: Option<CellCountInt>,
    pub rectangle: bool,
    pub point_map: Option<PointMap<'m>>,
    pub trailing_state: Option<TrailingState>,
}

impl<'p, 'm> PageFormatter<'p, 'm> {
    pub fn init(page: &'p PageModel, opts: Options) -> PageFormatter<'p, 'm> {
        PageFormatter {
            page,
            opts,
            start_x: 0,
            start_y: 0,
            end_x: None,
            end_y: None,
            rectangle: false,
            point_map: None,
            trailing_state: None,
        }
    }

    /// Upstream `PageFormatter.format` (:1117-1122).
    pub fn format(&mut self, out: &mut String) {
        let _ = self.format_with_state(out);
    }

    /// Upstream `PageFormatter.formatWithState` (:1124-1734). The upstream
    /// per-format specialization and the `writeCellRun` batching fast path are
    /// omitted here: they are mechanical optimizations (upstream :1128-1133,
    /// :1385-1433, :1765-1927) and the slow path below produces byte-identical
    /// output. Perf work belongs to a later card.
    pub fn format_with_state(&mut self, out: &mut String) -> TrailingState {
        let mut blank_rows: usize = 0;
        let mut blank_cells: usize = 0;

        if let Some(state) = self.trailing_state {
            if self.start_y == 0 && self.start_x == 0 {
                blank_rows = state.rows;
                blank_cells = state.cells;
            }
        }

        let cols = self.page.cols;
        let rows = self.page.rows;
        if self.start_x >= cols {
            return TrailingState { rows: blank_rows, cells: blank_cells };
        }
        let end_x = self.end_x.unwrap_or(cols - 1).min(cols - 1);
        if self.start_y >= rows {
            return TrailingState { rows: blank_rows, cells: blank_cells };
        }
        let end_y_unclamped = self.end_y.unwrap_or(rows - 1);
        if self.start_y > end_y_unclamped {
            return TrailingState { rows: blank_rows, cells: blank_cells };
        }
        let end_y = end_y_unclamped.min(rows - 1);
        if self.start_y == end_y && self.start_x > end_x {
            return TrailingState { rows: blank_rows, cells: blank_cells };
        }

        let emit = self.opts.emit;

        // Header (upstream :1172-1231).
        match emit {
            Format::Plain => {}
            Format::Html => {
                let mut header = String::from("<div style=\"font-family: monospace; white-space: pre;");
                if let Some(bg) = self.opts.background {
                    header.push_str(&format!(
                        "background-color: #{:02x}{:02x}{:02x};",
                        bg.r, bg.g, bg.b
                    ));
                }
                if let Some(fg) = self.opts.foreground {
                    header.push_str(&format!("color: #{:02x}{:02x}{:02x};", fg.r, fg.g, fg.b));
                }
                header.push_str("\">");
                out.push_str(&header);
                if let Some(pm) = self.point_map.as_mut() {
                    pm.append(Coordinate { x: 0, y: 0 }, header.len());
                }
            }
            Format::Vt => {
                let mut header = String::new();
                if let Some(fg) = self.opts.foreground {
                    header.push_str(&format!(
                        "\x1b]10;rgb:{:02x}/{:02x}/{:02x}\x1b\\",
                        fg.r, fg.g, fg.b
                    ));
                }
                if let Some(bg) = self.opts.background {
                    header.push_str(&format!(
                        "\x1b]11;rgb:{:02x}/{:02x}/{:02x}\x1b\\",
                        bg.r, bg.g, bg.b
                    ));
                }
                out.push_str(&header);
                if let Some(pm) = self.point_map.as_mut() {
                    pm.append(Coordinate { x: 0, y: 0 }, header.len());
                }
            }
        }

        let mut style = Style::empty();
        let mut style_id: u32 = 0;
        let cp_map_empty = self.opts.codepoint_map.is_empty();
        let mut current_hyperlink_id: Option<u16> = None;
        let page_hyperlinks = self.page.hyperlink_count() > 0;

        for y in self.start_y..=end_y {
            let row = self.page.row(y);
            let cells = &row.cells;

            let row_end_x: CellCountInt = if self.rectangle || y == end_y {
                end_x + 1
            } else {
                cols
            };

            let row_start_x: CellCountInt = if self.start_x > 0 && (self.rectangle || y == self.start_y) {
                match cells[self.start_x as usize].wide {
                    Wide::SpacerTail => self.start_x - 1,
                    Wide::SpacerHead => continue,
                    Wide::Narrow | Wide::Wide => self.start_x,
                }
            } else {
                0
            };

            let subset = &cells[row_start_x as usize..row_end_x as usize];

            if !has_text_any(subset) && !(emit == Format::Vt && has_background_any(subset)) {
                blank_rows += 1;
                continue;
            }

            if blank_rows > 0 {
                if !style.is_default() {
                    self.format_style_close(emit, out);
                    style = Style::empty();
                    style_id = 0;
                }
                let sequence = match emit {
                    Format::Plain | Format::Html => "\n",
                    Format::Vt => "\r\n",
                };
                for _ in 0..blank_rows {
                    out.push_str(sequence);
                }
                if let Some(pm) = self.point_map.as_mut() {
                    let start = if pm.map.len() > pm.base {
                        pm.map[pm.map.len() - 1]
                    } else {
                        Coordinate { x: 0, y: 0 }
                    };
                    pm.append(
                        Coordinate { x: start.x, y: start.y },
                        sequence.len(),
                    );
                    for y_offset in 1..blank_rows {
                        pm.append(
                            Coordinate { x: 0, y: start.y + y_offset as u32 },
                            sequence.len(),
                        );
                    }
                }
                blank_rows = 0;
            }

            if !row.wrap || !self.opts.unwrap {
                blank_rows += 1;
            }
            if !row.wrap_continuation || !self.opts.unwrap {
                blank_cells = 0;
            }

            let mut skip_cells: usize = 0;
            for (cell_i, cell) in subset.iter().enumerate() {
                if skip_cells > 0 {
                    skip_cells -= 1;
                    continue;
                }
                let x = row_start_x + cell_i as CellCountInt;

                // Spacers are skipped (upstream :1435-1440).
                if matches!(cell.wide, Wide::SpacerHead | Wide::SpacerTail) {
                    continue;
                }

                // Blank accounting (upstream :1445-1466).
                let mut is_blank = false;
                'blank: {
                    if format_styled(emit) {
                        if !cell.is_empty() || cell.has_styling() {
                            break 'blank;
                        }
                    }
                    if !cell.has_text() {
                        is_blank = true;
                        break 'blank;
                    }
                    if cell.cp == ' ' as u32 && self.opts.trim {
                        is_blank = true;
                    }
                }
                if is_blank {
                    blank_cells += 1;
                    continue;
                }

                // Materialize blanks (upstream :1470-1509).
                if emit == Format::Vt && blank_cells > 0 {
                    if blank_cells <= cell_i {
                        self.write_blank_step(out, blank_cells, x, y);
                        blank_cells = 0;
                    } else if !style.is_default() {
                        self.format_style_close(emit, out);
                        style = Style::empty();
                        style_id = 0;
                    }
                }
                if blank_cells > 0 {
                    if emit == Format::Vt && current_hyperlink_id.is_some() {
                        self.format_hyperlink_close(emit, out);
                        current_hyperlink_id = None;
                    }
                    for _ in 0..blank_cells {
                        out.push(' ');
                    }
                    if let Some(pm) = self.point_map.as_mut() {
                        pm.append_blank_points(blank_cells, x, y, cols);
                    }
                    blank_cells = 0;
                }

                // Style (upstream :1511-1590).
                if format_styled(emit) {
                    let cell_style_id: u32 = match cell.tag {
                        ContentTag::Codepoint | ContentTag::CodepointGrapheme => {
                            cell.style_id as u32
                        }
                        ContentTag::BgPalette | ContentTag::BgRgb => INVALID_STYLE_ID,
                    };
                    if cell_style_id != style_id || cell_style_id == INVALID_STYLE_ID {
                        let cell_style = self.page.cell_style(cell);
                        if cell_style_id == INVALID_STYLE_ID || style_id == INVALID_STYLE_ID {
                            if cell_style.eql(style) {
                                style_id = cell_style_id;
                            } else {
                                self.switch_style(emit, out, &mut style, &mut style_id, cell_style, cell_style_id, x, y);
                            }
                        } else {
                            self.switch_style(emit, out, &mut style, &mut style_id, cell_style, cell_style_id, x, y);
                        }
                    }
                }

                // Hyperlink (upstream :1592-1642).
                if format_styled(emit) && page_hyperlinks {
                    let link_id = if cell.hyperlink.is_some() {
                        self.page.lookup_hyperlink(cell)
                    } else {
                        None
                    };
                    if current_hyperlink_id != link_id {
                        if current_hyperlink_id.is_some()
                            && (emit == Format::Html || link_id.is_none())
                        {
                            self.format_hyperlink_close(emit, out);
                        }
                        current_hyperlink_id = None;
                        if let Some(id) = link_id {
                            current_hyperlink_id = Some(id);
                            let link = &self.page.hyperlinks[id as usize];
                            self.format_hyperlink_open(emit, out, link);
                            let n = self.hyperlink_open_len(emit, link);
                            if let Some(pm) = self.point_map.as_mut() {
                                pm.append(Coordinate { x, y: y as u32 }, n);
                            }
                        }
                    }
                }

                // Content (upstream :1644-1704).
                match cell.tag {
                    ContentTag::Codepoint | ContentTag::CodepointGrapheme => {
                        self.write_cell(cell, emit, out);
                        let mut probe = String::new();
                        self.write_cell(cell, emit, &mut probe);
                        if let Some(pm) = self.point_map.as_mut() {
                            pm.append(Coordinate { x, y: y as u32 }, probe.len());
                        }
                    }
                    ContentTag::BgPalette | ContentTag::BgRgb => {
                        if emit == Format::Vt {
                            let mut run = 1usize;
                            while cell_i + run < subset.len()
                                && same_background(cell, &subset[cell_i + run])
                            {
                                run += 1;
                            }
                            let seq = format!("\x1b[{run}X\x1b[{run}C");
                            out.push_str(&seq);
                            if let Some(pm) = self.point_map.as_mut() {
                                pm.append(Coordinate { x, y: y as u32 }, seq.len());
                            }
                            skip_cells = run - 1;
                        } else {
                            out.push(' ');
                            if let Some(pm) = self.point_map.as_mut() {
                                pm.append(Coordinate { x, y: y as u32 }, 1);
                            }
                        }
                    }
                }
            }
        }

        // Close style, hyperlink and HTML wrapper (upstream :1708-1731).
        if !style.is_default() {
            self.format_style_close(emit, out);
        }
        if current_hyperlink_id.is_some() {
            self.format_hyperlink_close(emit, out);
        }
        if emit == Format::Html {
            let closing = "</div>";
            out.push_str(closing);
            if let Some(pm) = self.point_map.as_mut() {
                let last = pm.map.last().copied().unwrap_or(Coordinate { x: 0, y: 0 });
                pm.append(last, closing.len());
            }
            if blank_rows >= 1 {
                blank_rows -= 1;
            }
        }

        TrailingState { rows: blank_rows, cells: blank_cells }
    }

    fn switch_style(
        &mut self,
        emit: Format,
        out: &mut String,
        style: &mut Style,
        style_id: &mut u32,
        cell_style: Style,
        cell_style_id: u32,
        x: CellCountInt,
        y: CellCountInt,
    ) {
        if !style.is_default() {
            match emit {
                Format::Html => self.format_style_close(emit, out),
                Format::Vt => {
                    if cell_style.is_default() {
                        self.format_style_close(emit, out);
                    }
                }
                Format::Plain => {}
            }
        }
        *style = cell_style;
        *style_id = cell_style_id;
        if cell_style.is_default() {
            return;
        }
        self.format_style_open(emit, out, style);
        let mut probe = String::new();
        self.format_style_open(emit, &mut probe, style);
        if let Some(pm) = self.point_map.as_mut() {
            pm.append(Coordinate { x, y: y as u32 }, probe.len());
        }
    }

    /// Upstream `encodeCodepoint` (:1956-2008) and `writeCodepoint`
    /// (:2158-2194) combined.
    fn write_codepoint(&self, emit: Format, out: &mut String, cp: u32) {
        match emit {
            Format::Plain | Format::Vt => {
                if let Some(c) = char::from_u32(cp) {
                    out.push(c);
                } else {
                    out.push('\u{FFFD}');
                }
            }
            Format::Html => {
                let s = match cp {
                    0x3c => "&lt;",
                    0x3e => "&gt;",
                    0x26 => "&amp;",
                    0x22 => "&quot;",
                    0x27 => "&#39;",
                    _ => "",
                };
                if !s.is_empty() {
                    out.push_str(s);
                } else if cp < 0x80 {
                    out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                } else {
                    out.push_str(&format!("&#{cp};"));
                }
            }
        }
    }

    /// Upstream `writeCodepointWithReplacement` (:2110-2156).
    fn write_codepoint_replaced(&self, emit: Format, out: &mut String, cp: u32) {
        let mut replacement: Option<&Replacement> = None;
        for entry in self.opts.codepoint_map.iter().rev() {
            if entry.range[0] <= cp && cp <= entry.range[1] {
                replacement = Some(&entry.replacement);
                break;
            }
        }
        match replacement {
            None => self.write_codepoint(emit, out, cp),
            Some(Replacement::Codepoint(v)) => self.write_codepoint(emit, out, *v),
            Some(Replacement::String(s)) => {
                for c in s.chars() {
                    self.write_codepoint(emit, out, c as u32);
                }
            }
        }
    }

    /// Upstream `writeCell` (:2087-2108).
    fn write_cell(&self, cell: &Cell, emit: Format, out: &mut String) {
        if !cell.has_text() {
            out.push(' ');
            return;
        }
        self.write_codepoint_replaced(emit, out, cell.cp);
        if cell.tag == ContentTag::CodepointGrapheme {
            for cp in self.page.lookup_grapheme(cell) {
                self.write_codepoint_replaced(emit, out, *cp);
            }
        }
    }

    /// Upstream `writeBlankStep` (:2013-2028).
    fn write_blank_step(&mut self, out: &mut String, count: usize, x: CellCountInt, y: CellCountInt) {
        let seq = format!("\x1b[{count}C");
        out.push_str(&seq);
        if let Some(pm) = self.point_map.as_mut() {
            let sx = (x as usize).saturating_sub(count) as CellCountInt;
            pm.append(Coordinate { x: sx, y: y as u32 }, seq.len());
        }
    }

    /// Upstream `formatStyleOpen` (:2227-2252).
    fn format_style_open(&self, emit: Format, out: &mut String, style: &Style) {
        match emit {
            Format::Plain => {}
            Format::Vt => out.push_str(&style.formatter_vt(self.opts.palette.as_ref())),
            Format::Html => {
                out.push_str("<div style=\"display: inline;");
                out.push_str(&style.formatter_html(self.opts.palette.as_ref()));
                out.push_str("\">");
            }
        }
    }

    /// Upstream `formatStyleClose` (:2254-2277).
    fn format_style_close(&mut self, emit: Format, out: &mut String) {
        let s = match emit {
            Format::Plain => return,
            Format::Vt => "\x1b[0m",
            Format::Html => "</div>",
        };
        out.push_str(s);
        if let Some(pm) = self.point_map.as_mut() {
            let last = pm.map.last().copied().unwrap_or(Coordinate { x: 0, y: 0 });
            pm.append(last, s.len());
        }
    }

    /// Upstream `formatHyperlinkOpen` (:2288-2328).
    fn format_hyperlink_open(&self, emit: Format, out: &mut String, link: &PageEntry) {
        match emit {
            Format::Plain => {}
            Format::Vt => match &link.id {
                LinkId::Explicit(id) => {
                    out.push_str(&format!("\x1b]8;id={};{}\x1b\\", id, link.uri));
                }
                LinkId::Implicit => {
                    out.push_str(&format!("\x1b]8;;{}\x1b\\", link.uri));
                }
            },
            Format::Html => {
                if !html_href_allowed(&link.uri) {
                    out.push_str("<a href=\"#\">");
                    return;
                }
                out.push_str("<a href=\"");
                for byte in link.uri.bytes() {
                    if byte <= 0x20 || byte >= 0x7f {
                        out.push_str(&format!("%{byte:02X}"));
                    } else {
                        self.write_codepoint(Format::Html, out, byte as u32);
                    }
                }
                out.push_str("\">");
            }
        }
    }

    /// Upstream `hyperlinkOpenLen` (:2352-2377).
    fn hyperlink_open_len(&self, emit: Format, link: &PageEntry) -> usize {
        match emit {
            Format::Plain => 0,
            Format::Vt => {
                link.uri.len()
                    + match &link.id {
                        LinkId::Explicit(id) => id.len() + 10,
                        LinkId::Implicit => 7,
                    }
            }
            Format::Html => {
                let mut probe = String::new();
                self.format_hyperlink_open(emit, &mut probe, link);
                probe.len()
            }
        }
    }

    /// Upstream `formatHyperlinkClose` (:2379-2402).
    fn format_hyperlink_close(&mut self, emit: Format, out: &mut String) {
        let s = match emit {
            Format::Html => "</a>",
            Format::Vt => "\x1b]8;;\x1b\\",
            Format::Plain => return,
        };
        out.push_str(s);
        if let Some(pm) = self.point_map.as_mut() {
            let last = pm.map.last().copied().unwrap_or(Coordinate { x: 0, y: 0 });
            pm.append(last, s.len());
        }
    }
}

/// Upstream `PageList.getTopLeft(.screen)` for the modeled page list.
fn default_top_left(pages: &[PageModel]) -> PinModel {
    for (node, page) in pages.iter().enumerate() {
        for (y, row) in page.rows_data.iter().enumerate() {
            for (x, cell) in row.cells.iter().enumerate() {
                if cell.has_text()
                    || matches!(cell.tag, ContentTag::BgPalette | ContentTag::BgRgb)
                {
                    return PinModel { node, x: x as CellCountInt, y: y as CellCountInt };
                }
            }
        }
    }
    PinModel { node: 0, x: 0, y: 0 }
}

/// Upstream `PageList.getBottomRight(.screen)` for the modeled page list.
fn default_bottom_right(pages: &[PageModel]) -> PinModel {
    for (node, page) in pages.iter().enumerate().rev() {
        for (y, row) in page.rows_data.iter().enumerate().rev() {
            for (x, cell) in row.cells.iter().enumerate().rev() {
                if cell.has_text()
                    || matches!(cell.tag, ContentTag::BgPalette | ContentTag::BgRgb)
                {
                    return PinModel { node, x: x as CellCountInt, y: y as CellCountInt };
                }
            }
        }
    }
    PinModel { node: 0, x: 0, y: 0 }
}

/// Upstream `hasBackgroundAny` (:2030-2037).
fn has_background_any(cells: &[Cell]) -> bool {
    cells.iter().any(|c| matches!(c.tag, ContentTag::BgPalette | ContentTag::BgRgb))
}

/// Upstream `sameBackground` (:2039-2048).
fn same_background(a: &Cell, b: &Cell) -> bool {
    match (a.tag, b.tag) {
        (ContentTag::BgPalette, ContentTag::BgPalette) => a.bg == b.bg,
        (ContentTag::BgRgb, ContentTag::BgRgb) => a.bg == b.bg,
        _ => false,
    }
}

/// Upstream `htmlHrefAllowed` (:2344-2350).
fn html_href_allowed(uri: &str) -> bool {
    ["http://", "https://", "mailto:", "file://"]
        .iter()
        .any(|prefix| uri.len() >= prefix.len() && uri[..prefix.len()].eq_ignore_ascii_case(prefix))
}

fn has_text_any(cells: &[Cell]) -> bool {
    cells.iter().any(|c| c.has_text())
}

// ---- PageListFormatter (upstream formatter.zig:909-1027) ----

/// Upstream `PageListFormatter` (:909-1027).
pub struct PageListFormatter<'a> {
    pub pages: &'a [PageModel],
    pub opts: Options,
    pub top_left: Option<PinModel>,
    pub bottom_right: Option<PinModel>,
    pub rectangle: bool,
    pub point_map: Option<PinMap>,
}

impl<'a> PageListFormatter<'a> {
    pub fn init(pages: &'a [PageModel], opts: Options) -> PageListFormatter<'a> {
        PageListFormatter {
            pages,
            opts,
            top_left: None,
            bottom_right: None,
            rectangle: false,
            point_map: None,
        }
    }

    /// Upstream `PageListFormatter.format` (:946-1026).
    pub fn format(&mut self, out: &mut String) {
        // Upstream `getTopLeft(.screen)` / `getBottomRight(.screen)`. For
        // trimmed formats the visible bounds are the first/last non-blank
        // pins; VT without trimming keeps the physical page corners so the
        // trailing blank rows remain part of the layout (:998-1025).
        let keep_blanks = self.opts.emit == Format::Vt && !self.opts.trim;
        let tl = self.top_left.unwrap_or_else(|| {
            if keep_blanks {
                PinModel { node: 0, x: 0, y: 0 }
            } else {
                default_top_left(self.pages)
            }
        });
        let mut br = self.bottom_right.unwrap_or_else(|| {
            if keep_blanks {
                let node = self.pages.len().saturating_sub(1);
                PinModel {
                    node,
                    x: self.pages.last().map_or(0, |p| p.cols - 1),
                    y: self.pages.last().map_or(0, |p| p.rows - 1),
                }
            } else {
                default_bottom_right(self.pages)
            }
        });

        // End on a spacer head: move onto the wrapped wide char (:953-959).
        if self.opts.unwrap && !self.rectangle {
            if let Some(page) = self.pages.get(br.node) {
                if let Some(cell) = page.cell(br.x, br.y) {
                    if cell.wide == Wide::SpacerHead && br.x + 1 >= page.cols {
                        // The wide character is at the start of the next row,
                        // possibly on the next page.
                        let (node, y) = if br.y + 1 >= page.rows {
                            (br.node + 1, 0)
                        } else {
                            (br.node, br.y + 1)
                        };
                        if self.pages.get(node).is_some() {
                            br = PinModel { node, x: 0, y };
                        }
                    }
                }
            }
        }

        let mut page_state: Option<TrailingState> = None;
        let mut node = tl.node;
        loop {
            let page = match self.pages.get(node) {
                Some(p) => p,
                None => break,
            };
            let (start_y, end_y) = if node == tl.node && node == br.node {
                (tl.y, br.y)
            } else if node == tl.node {
                (tl.y, page.rows - 1)
            } else if node == br.node {
                (0, br.y)
            } else {
                (0, page.rows - 1)
            };
            if start_y > end_y {
                break;
            }

            let mut formatter = PageFormatter::init(page, self.opts.clone());
            formatter.start_y = start_y;
            formatter.end_y = Some(end_y);
            formatter.trailing_state = page_state;
            formatter.rectangle = self.rectangle;
            if self.rectangle {
                formatter.start_x = tl.x;
                formatter.end_x = Some(br.x);
            } else {
                if node == tl.node {
                    formatter.start_x = tl.x;
                }
                if node == br.node {
                    formatter.end_x = Some(br.x);
                }
            }

            // The page formatter writes page-local coordinates into a
            // per-page point list; PinMap records which page node owns each
            // byte range. Merge the two after the borrow ends.
            let track = self.point_map.is_some();
            let mut scratch = String::new();
            let state = if track {
                self.point_map.as_mut().unwrap().set_node(node);
                let mut points: Vec<Coordinate> = Vec::new();
                formatter.point_map = Some(PointMap { map: &mut points, base: 0 });
                let state = formatter.format_with_state(&mut scratch);
                formatter.point_map = None;
                self.point_map.as_mut().unwrap().points.extend(points);
                state
            } else {
                formatter.format_with_state(&mut scratch)
            };
            out.push_str(&scratch);
            page_state = Some(state);

            if node == br.node {
                break;
            }
            node += 1;
        }

        // VT without trim keeps trailing blank rows (:998-1025).
        if self.opts.emit == Format::Vt && !self.opts.trim {
            let state = match page_state {
                Some(s) => s,
                None => return,
            };
            if state.rows <= 1 {
                return;
            }
            let count = state.rows - 1;
            for _ in 0..count {
                out.push_str("\r\n");
            }
            if let Some(pm) = self.point_map.as_mut() {
                let fallback = Pin { node: br.node, x: br.x, y: br.y };
                for i in 0..count {
                    let pin = if i == 0 {
                        pm.get_last_or_null().unwrap_or(fallback)
                    } else {
                        fallback
                    };
                    pm.append(
                        Pin { node: pin.node, x: if i == 0 { pin.x } else { 0 }, y: pin.y },
                        2,
                    );
                }
            }
        }
    }
}

// ---- ScreenFormatter / TerminalFormatter (formatter.zig:251-906) ----

/// Upstream `ScreenFormatter.Content` (:621-629).
#[derive(Debug, Clone)]
pub enum ScreenContent {
    None,
    Selection(Option<Selection>),
}

/// Upstream `ScreenFormatter.CursorOrigin` (:631-634).
#[derive(Debug, Clone, Copy, Default)]
pub struct CursorOrigin {
    pub x: CellCountInt,
    pub y: CellCountInt,
}

/// Upstream `ScreenFormatter.Extra` (:636-695).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScreenExtra {
    pub cursor: bool,
    pub style: bool,
    pub hyperlink: bool,
    pub protection: bool,
    pub kitty_keyboard: bool,
    pub charsets: bool,
}

impl ScreenExtra {
    pub const none: ScreenExtra = ScreenExtra {
        cursor: false,
        style: false,
        hyperlink: false,
        protection: false,
        kitty_keyboard: false,
        charsets: false,
    };
    pub const styles: ScreenExtra = ScreenExtra {
        cursor: false,
        style: true,
        hyperlink: true,
        protection: false,
        kitty_keyboard: false,
        charsets: false,
    };
    pub const all: ScreenExtra = ScreenExtra {
        cursor: true,
        style: true,
        hyperlink: true,
        protection: true,
        kitty_keyboard: true,
        charsets: true,
    };
    fn is_set(self) -> bool {
        self != ScreenExtra::none
    }
}

/// Upstream `ScreenFormatter` (:583-906).
pub struct ScreenFormatter<'a> {
    pub terminal: &'a TerminalModel,
    pub opts: Options,
    pub content: ScreenContent,
    pub extra: ScreenExtra,
    pub pin_map: Option<PinMap>,
    pub cursor_origin: CursorOrigin,
    pub wrap_column: Option<CellCountInt>,
}

impl<'a> ScreenFormatter<'a> {
    pub fn init(terminal: &'a TerminalModel, opts: Options) -> ScreenFormatter<'a> {
        ScreenFormatter {
            terminal,
            opts,
            content: ScreenContent::Selection(None),
            extra: ScreenExtra::none,
            pin_map: None,
            cursor_origin: CursorOrigin::default(),
            wrap_column: None,
        }
    }

    /// Upstream `ScreenFormatter.format` (:710-905).
    pub fn format(&mut self, out: &mut String) {
        match &self.content {
            ScreenContent::None => {}
            ScreenContent::Selection(sel) => {
                let pages = &self.terminal.pages;
                let mut list = PageListFormatter::init(pages, self.opts.clone());
                if let Some(s) = sel {
                    list.top_left = Some(s.start);
                    list.bottom_right = Some(s.end);
                    list.rectangle = s.rectangle;
                }
                list.point_map = self.pin_map.take();
                list.format(out);
                self.pin_map = list.point_map;
            }
        }

        match self.opts.emit {
            Format::Plain => return,
            Format::Vt => {
                if !self.extra.is_set() {
                    return;
                }
            }
            Format::Html => return,
        }

        // Cursor (upstream :746-795).
        if self.extra.cursor {
            let cursor = &self.terminal.cursor;
            let origin = self.cursor_origin;
            let wrap_column = self.wrap_column.unwrap_or(self.terminal.cols - 1);
            if !cursor.pending_wrap || cursor.x != wrap_column {
                out.push_str(&format!(
                    "\x1b[{};{}H",
                    (cursor.y.saturating_sub(origin.y as u32)) + 1,
                    (cursor.x.saturating_sub(origin.x)) + 1,
                ));
            } else {
                let start_x = match cursor.page_cell_wide {
                    Wide::SpacerTail => cursor.x - 1,
                    _ => cursor.x,
                };
                out.push_str(&format!(
                    "\x1b[{};{}H",
                    (cursor.y.saturating_sub(origin.y as u32)) + 1,
                    (start_x.saturating_sub(origin.x)) + 1,
                ));
                if cursor.page_cell_wide != Wide::SpacerTail && !cursor.page_cell_has_text {
                    out.push_str(" \x1b7\x1b[X\x1b8");
                } else {
                    let page = &self.terminal.pages[cursor.page_node];
                    let mut f = PageFormatter::init(page, self.opts.clone());
                    f.start_x = cursor.x;
                    f.end_x = Some(cursor.x);
                    f.start_y = cursor.page_y;
                    f.end_y = Some(cursor.page_y);
                    f.format(out);
                }
            }
        }

        // Style (upstream :797-801).
        if self.extra.style {
            out.push_str(&self.terminal.cursor.style.formatter_vt(self.opts.palette.as_ref()));
        }

        // Hyperlink (upstream :803-819).
        if self.extra.hyperlink {
            if let Some(link_id) = self.terminal.cursor.hyperlink {
                let link = &self.terminal.pages[self.terminal.cursor.page_node].hyperlinks[link_id as usize];
                match &link.id {
                    LinkId::Explicit(id) => {
                        out.push_str(&format!("\x1b]8;id={};{}\x1b\\", id, link.uri));
                    }
                    LinkId::Implicit => {
                        out.push_str(&format!("\x1b]8;;{}\x1b\\", link.uri));
                    }
                }
            }
        }

        // Protection (upstream :821-828).
        if self.extra.protection && self.terminal.cursor.protected {
            out.push_str("\x1b[1\"q");
        }

        // Kitty keyboard (upstream :830-837).
        if self.extra.kitty_keyboard && self.terminal.kitty_keyboard_flags != 0 {
            out.push_str(&format!("\x1b[={};1u", self.terminal.kitty_keyboard_flags));
        }

        // Charsets (upstream :839-884).
        if self.extra.charsets {
            let cs = &self.terminal.charsets;
            for (slot, designation) in [
                ('(', cs.g0),
                (')', cs.g1),
                ('*', cs.g2),
                ('+', cs.g3),
            ] {
                let final_byte = match designation {
                    Charset::Ascii => Some('B'),
                    Charset::British => Some('A'),
                    Charset::DecSpecial => Some('0'),
                    Charset::Utf8 => None,
                };
                if let Some(f) = final_byte {
                    out.push_str(&format!("\x1b{slot}{f}"));
                }
            }
            if cs.gl != 0 {
                let seq = match cs.gl {
                    1 => "\x0e",
                    2 => "\x1bn",
                    3 => "\x1bo",
                    _ => "",
                };
                out.push_str(seq);
            }
            if cs.gr != 2 {
                let seq = match cs.gr {
                    1 => "\x1b~",
                    3 => "\x1b|",
                    _ => "",
                };
                out.push_str(seq);
            }
        }

        // Pin map accounting for extras (upstream :886-904).
        if self.pin_map.is_some() {
            let saved_content = self.content.clone();
            let mut probe = String::new();
            self.content = ScreenContent::None;
            let mut probe_formatter = ScreenFormatter {
                terminal: self.terminal,
                opts: self.opts.clone(),
                content: ScreenContent::None,
                extra: self.extra,
                pin_map: None,
                cursor_origin: self.cursor_origin,
                wrap_column: self.wrap_column,
            };
            probe_formatter.format(&mut probe);
            self.content = saved_content;
            if let Some(pm) = self.pin_map.as_mut() {
                let pin = pm.get_last_or_null().unwrap_or(Pin { node: 0, x: 0, y: 0 });
                pm.append(pin, probe.len());
            }
        }
    }
}

/// Upstream `TerminalFormatter.Extra` (:277-341).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TerminalExtra {
    pub palette: bool,
    pub modes: bool,
    pub scrolling_region: bool,
    pub tabstops: bool,
    pub pwd: bool,
    pub keyboard: bool,
    pub screen: ScreenExtra,
}

impl TerminalExtra {
    pub const none: TerminalExtra = TerminalExtra {
        palette: false,
        modes: false,
        scrolling_region: false,
        tabstops: false,
        pwd: false,
        keyboard: false,
        screen: ScreenExtra::none,
    };
    pub const styles: TerminalExtra = TerminalExtra {
        palette: true,
        modes: false,
        scrolling_region: false,
        tabstops: false,
        pwd: false,
        keyboard: false,
        screen: ScreenExtra::styles,
    };
    pub const all: TerminalExtra = TerminalExtra {
        palette: true,
        modes: true,
        scrolling_region: true,
        tabstops: true,
        pwd: true,
        keyboard: true,
        screen: ScreenExtra::all,
    };
}

/// Upstream `TerminalFormatter` (:251-580).
pub struct TerminalFormatter<'a> {
    pub terminal: &'a TerminalModel,
    pub opts: Options,
    pub content: ScreenContent,
    pub extra: TerminalExtra,
    pub pin_map: Option<PinMap>,
}

impl<'a> TerminalFormatter<'a> {
    pub fn init(terminal: &'a TerminalModel, opts: Options) -> TerminalFormatter<'a> {
        TerminalFormatter {
            terminal,
            opts,
            content: ScreenContent::Selection(None),
            extra: TerminalExtra::styles,
            pin_map: None,
        }
    }

    /// Upstream `TerminalFormatter.format` (:356-579).
    pub fn format(&mut self, out: &mut String) {
        // Palette (upstream :363-407).
        if self.extra.palette {
            match self.opts.emit {
                Format::Plain => {}
                Format::Vt => {
                    for (i, rgb) in self.terminal.palette.iter().enumerate() {
                        out.push_str(&format!(
                            "\x1b]4;{i};rgb:{:02x}/{:02x}/{:02x}\x1b\\",
                            rgb.r, rgb.g, rgb.b
                        ));
                    }
                }
                Format::Html => {
                    out.push_str("<style>:root{");
                    for (i, rgb) in self.terminal.palette.iter().enumerate() {
                        out.push_str(&format!(
                            "--vt-palette-{i}: #{:02x}{:02x}{:02x};",
                            rgb.r, rgb.g, rgb.b
                        ));
                    }
                    out.push_str("}</style>");
                }
            }
            if self.pin_map.is_some() {
                let mut probe = String::new();
                let mut f = TerminalFormatter {
                    terminal: self.terminal,
                    opts: self.opts.clone(),
                    content: ScreenContent::None,
                    extra: TerminalExtra {
                        palette: true,
                        ..TerminalExtra::none
                    },
                    pin_map: None,
                };
                f.format(&mut probe);
                if let Some(pm) = self.pin_map.as_mut() {
                    pm.append(Pin { node: 0, x: 0, y: 0 }, probe.len());
                }
            }
        }

        // Modes (upstream :413-445).
        if self.opts.emit == Format::Vt && self.extra.modes {
            for (name, value) in &self.terminal.modes {
                if *value != default_mode(name) {
                    let (tag, ansi) = mode_tag(name);
                    let suffix = if *value { 'h' } else { 'l' };
                    if ansi {
                        out.push_str(&format!("\x1b[{tag}{suffix}"));
                    } else {
                        out.push_str(&format!("\x1b[?{tag}{suffix}"));
                    }
                }
            }
            if self.pin_map.is_some() {
                let mut probe = String::new();
                let mut f = TerminalFormatter {
                    terminal: self.terminal,
                    opts: self.opts.clone(),
                    content: ScreenContent::None,
                    extra: TerminalExtra { modes: true, ..TerminalExtra::none },
                    pin_map: None,
                };
                f.format(&mut probe);
                if let Some(pm) = self.pin_map.as_mut() {
                    pm.append(Pin { node: 0, x: 0, y: 0 }, probe.len());
                }
            }
        }

        // Tabstops (upstream :450-485).
        if self.opts.emit == Format::Vt && self.extra.tabstops {
            out.push_str("\x1b[3g");
            for (col, set) in self.terminal.tabstops.iter().enumerate() {
                if *set {
                    out.push_str(&format!("\x1b[{}G", col + 1));
                    out.push_str("\x1bH");
                }
            }
            out.push_str("\x1b[H");
            if self.pin_map.is_some() {
                let mut probe = String::new();
                let mut f = TerminalFormatter {
                    terminal: self.terminal,
                    opts: self.opts.clone(),
                    content: ScreenContent::None,
                    extra: TerminalExtra { tabstops: true, ..TerminalExtra::none },
                    pin_map: None,
                };
                f.format(&mut probe);
                if let Some(pm) = self.pin_map.as_mut() {
                    pm.append(Pin { node: 0, x: 0, y: 0 }, probe.len());
                }
            }
        }

        // Screen content (upstream :487-490).
        let mut screen = ScreenFormatter::init(self.terminal, self.opts.clone());
        screen.content = self.content.clone();
        screen.pin_map = self.pin_map.take();
        screen.format(out);
        self.pin_map = screen.pin_map;

        // Terminal state after content (upstream :494-545).
        if self.opts.emit == Format::Vt {
            if self.extra.scrolling_region {
                let region = &self.terminal.scrolling_region;
                if region.top != 0 || region.bottom != self.terminal.rows - 1 {
                    out.push_str(&format!("\x1b[{};{}r", region.top + 1, region.bottom + 1));
                }
                if region.left != 0 || region.right != self.terminal.cols - 1 {
                    out.push_str(&format!("\x1b[{};{}s", region.left + 1, region.right + 1));
                }
            }
            if self.extra.keyboard && self.terminal.flags.modify_other_keys_2 {
                out.push_str("\x1b[>4;2m");
            }
            if self.extra.pwd && !self.terminal.pwd.is_empty() {
                out.push_str(&format!("\x1b]7;{}\x1b\\", self.terminal.pwd));
            }
            if self.pin_map.is_some() {
                let mut probe = String::new();
                let mut f = TerminalFormatter {
                    terminal: self.terminal,
                    opts: self.opts.clone(),
                    content: ScreenContent::None,
                    extra: TerminalExtra {
                        scrolling_region: self.extra.scrolling_region,
                        keyboard: self.extra.keyboard,
                        pwd: self.extra.pwd,
                        ..TerminalExtra::none
                    },
                    pin_map: None,
                };
                f.format(&mut probe);
                if let Some(pm) = self.pin_map.as_mut() {
                    let pin = pm.get_last_or_null().unwrap_or(Pin { node: 0, x: 0, y: 0 });
                    pm.append(pin, probe.len());
                }
            }
        }

        // Screen extras last (upstream :547-578).
        let mut screen_extra = ScreenFormatter {
            terminal: self.terminal,
            opts: self.opts.clone(),
            content: ScreenContent::None,
            extra: self.extra.screen,
            pin_map: self.pin_map.take(),
            cursor_origin: CursorOrigin::default(),
            wrap_column: None,
        };
        if self.opts.emit == Format::Vt
            && self.extra.modes
            && self.extra.scrolling_region
            && self.terminal.modes.iter().any(|(k, v)| k == "origin" && *v)
        {
            screen_extra.cursor_origin = CursorOrigin {
                x: self.terminal.scrolling_region.left,
                y: self.terminal.scrolling_region.top,
            };
        }
        if self.opts.emit == Format::Vt
            && self.extra.modes
            && self.extra.scrolling_region
            && self.terminal.cursor.x <= self.terminal.scrolling_region.right
        {
            screen_extra.wrap_column = Some(self.terminal.scrolling_region.right);
        }
        screen_extra.format(out);
        self.pin_map = screen_extra.pin_map;
    }
}

/// Upstream `modes.Mode` defaults (names mirror the Zig enum fields used by
/// the formatter tests).
fn default_mode(name: &str) -> bool {
    match name {
        "bracketed_paste" | "kitty_keyboard" | "cursor_keys" | "mouse_cell_motion" | "autowrap" => true,
        _ => false,
    }
}

/// `(numeric tag, is_ansi)` for a mode name.
fn mode_tag(name: &str) -> (u16, bool) {
    match name {
        "cursor_keys" => (1, false),
        "origin" => (6, false),
        "autowrap" => (7, false),
        "bracketed_paste" => (2004, false),
        "mouse_cell_motion" => (1002, false),
        "kitty_keyboard" => (2027, false),
        "reverse_index" => (1049, false),
        "alt_screen" => (1049, false),
        _ => (0, false),
    }
}

/// Upstream charsets `Slots` designation (only the three designatable sets
/// the formatter emits are modeled).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Charset {
    Utf8,
    Ascii,
    British,
    DecSpecial,
}

#[cfg(test)]
mod tests;
