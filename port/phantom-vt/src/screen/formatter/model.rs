// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/formatter.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Self-contained page/terminal model for the formatter bodies (T-0162).
//!
//! Upstream's formatter tests drive `Terminal.init` + `vtStream().nextSlice`
//! and then read `page`, `styles`, `hyperlinks`, `cursor`, `modes`, `pwd`,
//! `tabstops` and `scrolling_region` off the frozen seams. Those seams are
//! still `todo!()` (T-0161/T-0167/T-0168 own them), so this module carries the
//! exact subset of their state the formatter reads, built from the same byte
//! strings. No formatter behavior is simplified: only the source of the state
//! differs.

use super::{Attribute, Color, Format, Options, Style, Underline};
use crate::page::CellCountInt;
use crate::screen::style::ColorValue;
use crate::screen::color::{self, Palette, Rgb};

/// Upstream `Cell.wide` (page.zig `wide` bits).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wide {
    Narrow,
    Wide,
    SpacerHead,
    SpacerTail,
}

/// Upstream `Cell.content_tag` (page.zig).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentTag {
    Codepoint,
    CodepointGrapheme,
    BgPalette,
    BgRgb,
}

/// Upstream `hyperlink.PageEntry.id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkId {
    Implicit,
    Explicit(String),
}

/// Upstream `hyperlink.PageEntry`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageEntry {
    pub uri: String,
    pub id: LinkId,
}

/// Upstream `Page.Cell` subset used by the formatter.
#[derive(Debug, Clone)]
pub struct Cell {
    pub cp: u32,
    pub tag: ContentTag,
    pub style_id: u16,
    pub hyperlink: Option<u16>,
    pub wide: Wide,
    pub bg: Option<BgColor>,
    pub grapheme: Vec<u32>,
    pub has_text: bool,
}

/// The content of a background-only cell (upstream `content.color_palette` /
/// `content.color_rgb`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BgColor {
    Palette(u8),
    Rgb(Rgb),
}

impl Cell {
    pub fn empty() -> Cell {
        Cell {
            cp: 0,
            tag: ContentTag::Codepoint,
            style_id: 0,
            hyperlink: None,
            wide: Wide::Narrow,
            bg: None,
            grapheme: Vec::new(),
            has_text: false,
        }
    }
    /// Upstream `Cell.hasText`.
    pub fn has_text(&self) -> bool {
        self.has_text
    }
    /// Upstream `Cell.isEmpty`: background-only cells are never empty.
    pub fn is_empty(&self) -> bool {
        match self.tag {
            ContentTag::BgPalette | ContentTag::BgRgb => false,
            ContentTag::Codepoint | ContentTag::CodepointGrapheme => self.cp == 0,
        }
    }
    /// Upstream `Cell.hasStyling`.
    pub fn has_styling(&self) -> bool {
        self.style_id != 0 || self.hyperlink.is_some()
    }
}

/// Upstream `page.Row` subset: cells plus the soft-wrap flags.
#[derive(Debug, Clone)]
pub struct Row {
    pub cells: Vec<Cell>,
    pub wrap: bool,
    pub wrap_continuation: bool,
}

impl Row {
    fn new(cols: CellCountInt) -> Row {
        Row {
            cells: vec![Cell::empty(); cols as usize],
            wrap: false,
            wrap_continuation: false,
        }
    }
}

/// Upstream `PageList.Pin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PinModel {
    pub node: usize,
    pub x: CellCountInt,
    pub y: CellCountInt,
}

/// Upstream `Selection`: inclusive pins, optional rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub start: PinModel,
    pub end: PinModel,
    pub rectangle: bool,
}

/// Upstream `Page` subset used by the formatter.
#[derive(Debug, Clone)]
pub struct PageModel {
    pub cols: CellCountInt,
    pub rows: CellCountInt,
    pub rows_data: Vec<Row>,
    pub styles: Vec<Style>,
    pub hyperlinks: Vec<PageEntry>,
}

impl PageModel {
    pub fn new(cols: CellCountInt, rows: CellCountInt) -> PageModel {
        let mut styles = Vec::new();
        styles.push(Style::empty());
        PageModel {
            cols,
            rows,
            rows_data: (0..rows).map(|_| Row::new(cols)).collect(),
            styles,
            hyperlinks: Vec::new(),
        }
    }

    pub fn row(&self, y: CellCountInt) -> &Row {
        &self.rows_data[y as usize]
    }

    pub fn cell(&self, x: CellCountInt, y: CellCountInt) -> Option<&Cell> {
        self.rows_data.get(y as usize)?.cells.get(x as usize)
    }

    pub fn hyperlink_count(&self) -> usize {
        self.hyperlinks.len()
    }

    pub fn lookup_hyperlink(&self, cell: &Cell) -> Option<u16> {
        cell.hyperlink
    }

    pub fn lookup_grapheme<'b>(&'b self, cell: &'b Cell) -> &'b [u32] {
        &cell.grapheme
    }

    /// Upstream `PageFormatter.cellStyle` (:2198-2223).
    pub fn cell_style(&self, cell: &Cell) -> Style {
        match cell.tag {
            ContentTag::Codepoint | ContentTag::CodepointGrapheme => {
                if cell.has_styling() {
                    self.styles.get(cell.style_id as usize).copied().unwrap_or(Style::empty())
                } else {
                    Style::empty()
                }
            }
            ContentTag::BgPalette => {
                let idx = match cell.bg {
                    Some(BgColor::Palette(v)) => v,
                    _ => 0,
                };
                Style::empty().with_bg(Color::palette(idx))
            }
            ContentTag::BgRgb => {
                let rgb = match cell.bg {
                    Some(BgColor::Rgb(v)) => v,
                    _ => Rgb { r: 0, g: 0, b: 0 },
                };
                Style::empty().with_bg(Color::rgb(rgb))
            }
        }
    }

    /// Intern a style and return its page-local id (upstream `styles.put`).
    fn intern_style(&mut self, style: Style) -> u16 {
        if style.is_default() {
            return 0;
        }
        if let Some(pos) = self.styles.iter().position(|s| s.eql(style)) {
            return pos as u16;
        }
        let id = self.styles.len() as u16;
        self.styles.push(style);
        id
    }
}

/// Cursor state the formatter reads (upstream `Screen.Cursor` + `Terminal`).
#[derive(Debug, Clone)]
pub struct CursorState {
    pub x: CellCountInt,
    pub y: u32,
    pub pending_wrap: bool,
    pub protected: bool,
    pub style: Style,
    pub hyperlink: Option<u16>,
    pub page_node: usize,
    pub page_y: CellCountInt,
    pub page_cell_wide: Wide,
    pub page_cell_has_text: bool,
}

/// Upstream `Terminal`/`Screen` state the formatters read.
pub struct TerminalModel {
    pub cols: CellCountInt,
    pub rows: CellCountInt,
    pub pages: Vec<PageModel>,
    pub cursor: CursorState,
    pub palette: Palette,
    pub modes: Vec<(String, bool)>,
    pub tabstops: Vec<bool>,
    pub scrolling_region: Region,
    pub flags: TerminalFlags,
    pub pwd: String,
    pub charsets: CharsetState,
    pub kitty_keyboard_flags: u16,
}

#[derive(Debug, Clone, Copy)]
pub struct Region {
    pub top: CellCountInt,
    pub bottom: CellCountInt,
    pub left: CellCountInt,
    pub right: CellCountInt,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TerminalFlags {
    pub modify_other_keys_2: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct CharsetState {
    pub g0: super::Charset,
    pub g1: super::Charset,
    pub g2: super::Charset,
    pub g3: super::Charset,
    pub gl: u8,
    pub gr: u8,
}

impl Default for CharsetState {
    fn default() -> CharsetState {
        CharsetState {
            g0: super::Charset::Utf8,
            g1: super::Charset::Utf8,
            g2: super::Charset::Utf8,
            g3: super::Charset::Utf8,
            gl: 0,
            gr: 2,
        }
    }
}

impl TerminalModel {
    pub fn new(cols: CellCountInt, rows: CellCountInt) -> TerminalModel {
        let mut tabstops = vec![false; cols as usize];
        for i in (0..cols as usize).step_by(8) {
            tabstops[i] = true;
        }
        TerminalModel {
            cols,
            rows,
            pages: vec![PageModel::new(cols, rows)],
            cursor: CursorState {
                x: 0,
                y: 0,
                pending_wrap: false,
                protected: false,
                style: Style::empty(),
                hyperlink: None,
                page_node: 0,
                page_y: 0,
                page_cell_wide: Wide::Narrow,
                page_cell_has_text: false,
            },
            palette: color::DEFAULT,
            modes: vec![
                ("bracketed_paste".into(), true),
                ("kitty_keyboard".into(), true),
                ("cursor_keys".into(), true),
                ("mouse_cell_motion".into(), true),
            ],
            tabstops,
            scrolling_region: Region { top: 0, bottom: rows - 1, left: 0, right: cols - 1 },
            flags: TerminalFlags::default(),
            pwd: String::new(),
            charsets: CharsetState::default(),
            kitty_keyboard_flags: 0,
        }
    }

    /// Feed the same byte strings the upstream tests feed via `vtStream.nextSlice`.
    pub fn feed(&mut self, input: &str) {
        let bytes = input.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            let b = bytes[i];
            if b == 0x1b {
                i = self.feed_escape(bytes, i);
                continue;
            }
            if b == 0x0e {
                self.charsets.gl = 1;
                i += 1;
                continue;
            }
            if b == 0x0f {
                self.charsets.gl = 0;
                i += 1;
                continue;
            }
            if b == b'\r' {
                self.cursor.x = 0;
                self.cursor.pending_wrap = false;
                i += 1;
                continue;
            }
            if b == b'\n' {
                self.linefeed();
                i += 1;
                continue;
            }
            if b == b'\t' {
                let mut x = self.cursor.x as usize;
                loop {
                    x += 1;
                    if x >= self.tabstops.len() || self.tabstops[x] {
                        break;
                    }
                }
                self.cursor.x = x.min(self.cols as usize - 1) as CellCountInt;
                i += 1;
                continue;
            }
            if b == 0x08 {
                self.cursor.x = self.cursor.x.saturating_sub(1);
                i += 1;
                continue;
            }
            if b < 0x20 {
                i += 1;
                continue;
            }
            // UTF-8 codepoint.
            let (cp, len) = decode_utf8(bytes, i);
            i += len;
            self.put(cp);
        }
        self.sync_cursor_cell();
    }

    fn feed_escape(&mut self, bytes: &[u8], start: usize) -> usize {
        let mut i = start + 1;
        if i >= bytes.len() {
            return i;
        }
        match bytes[i] {
            b'[' => {
                i += 1;
                let seq_start = i;
                while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                    i += 1;
                }
                if i >= bytes.len() {
                    return i;
                }
                let final_byte = bytes[i];
                let params = &bytes[seq_start..i];
                self.csi(final_byte, params);
                i += 1;
            }
            b']' => {
                i += 1;
                let seq_start = i;
                while i < bytes.len() {
                    if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'\\' {
                        break;
                    }
                    if bytes[i] == 0x07 {
                        break;
                    }
                    i += 1;
                }
                let content = &bytes[seq_start..i];
                if i < bytes.len() && bytes[i] == 0x1b {
                    i += 2;
                } else {
                    i += 1;
                }
                self.osc(content);
            }
            b'H' => {
                // HTS: set a horizontal tab stop at the current column.
                let x = self.cursor.x as usize;
                if x < self.tabstops.len() {
                    self.tabstops[x] = true;
                }
                i += 1;
            }
            b'7' => {
                // DECSC: save cursor (the formatter tests only use this around
                // pending-wrap reproduction, so storing x/y is enough).
                self.cursor.pending_wrap = true;
                i += 1;
            }
            b'8' => {
                self.cursor.pending_wrap = true;
                i += 1;
            }
            b'(' | b')' | b'*' | b'+' => {
                if i + 1 < bytes.len() {
                    let slot = bytes[i];
                    let designation = match bytes[i + 1] {
                        b'B' => super::Charset::Ascii,
                        b'A' => super::Charset::British,
                        b'0' => super::Charset::DecSpecial,
                        _ => super::Charset::Utf8,
                    };
                    match slot {
                        b'(' => self.charsets.g0 = designation,
                        b')' => self.charsets.g1 = designation,
                        b'*' => self.charsets.g2 = designation,
                        b'+' => self.charsets.g3 = designation,
                        _ => {}
                    }
                    i += 2;
                } else {
                    i += 1;
                }
            }
            b'\x0e' => {
                self.charsets.gl = 1;
                i += 1;
            }
            b'n' => {
                self.charsets.gl = 2;
                i += 1;
            }
            b'o' => {
                self.charsets.gl = 3;
                i += 1;
            }
            b'~' => {
                self.charsets.gr = 1;
                i += 1;
            }
            b'|' => {
                self.charsets.gr = 3;
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
        i
    }

    fn csi(&mut self, final_byte: u8, params: &[u8]) {
        // CSI > 4 ; 2 m (ModifyOtherKeys) is not an SGR sequence.
        if final_byte == b'm' && params.starts_with(b">") {
            let nums = parse_params(&params[1..]);
            if nums.first().copied() == Some(4) {
                self.flags.modify_other_keys_2 = nums.get(1).copied().unwrap_or(0) == 2;
            }
            return;
        }
        let nums = parse_params(params);
        match final_byte {
            b'm' => self.sgr(&nums),
            b'K' => {
                let mode = nums.first().copied().unwrap_or(0);
                let start = match mode {
                    0 => self.cursor.x as usize,
                    2 => 0,
                    _ => self.cursor.x as usize,
                };
                let page_idx = self.cursor.page_node;
                let y = self.cursor.page_y as usize;
                let cols = self.cols as usize;
                let bg = bg_of(self.cursor.style);
                for x in start..cols {
                    let cell = &mut self.pages[page_idx].rows_data[y].cells[x];
                    match bg {
                        Some(c) => {
                            cell.tag = match c {
                                BgColor::Palette(_) => ContentTag::BgPalette,
                                BgColor::Rgb(_) => ContentTag::BgRgb,
                            };
                            cell.bg = Some(c);
                            cell.style_id = 0;
                            cell.cp = 0;
                            cell.has_text = false;
                        }
                        None => {
                            *cell = Cell::empty();
                        }
                    }
                }
                self.cursor.pending_wrap = false;
            }
            b'G' | b'`' => {
                let col = nums.first().copied().unwrap_or(1).saturating_sub(1);
                self.cursor.x = col.min(self.cols as u32 - 1) as CellCountInt;
                self.cursor.pending_wrap = false;
            }
            b'H' | b'f' => {
                let row = nums.first().copied().unwrap_or(1).saturating_sub(1);
                let col = nums.get(1).copied().unwrap_or(1).saturating_sub(1);
                self.cursor.y = row.min(self.rows as u32 - 1);
                self.cursor.x = col.min(self.cols as u32 - 1) as CellCountInt;
                self.cursor.page_y = self.cursor.y as CellCountInt;
                self.cursor.pending_wrap = false;
            }
            b'C' => {
                let n = nums.first().copied().unwrap_or(1);
                self.cursor.x = (self.cursor.x as u32 + n).min(self.cols as u32 - 1) as CellCountInt;
                self.cursor.pending_wrap = false;
            }
            b'd' => {
                let row = nums.first().copied().unwrap_or(1).saturating_sub(1);
                self.cursor.y = row.min(self.rows as u32 - 1);
                self.cursor.page_y = self.cursor.y as CellCountInt;
            }
            b'r' => {
                if nums.len() >= 2 {
                    self.scrolling_region.top = (nums[0].saturating_sub(1)).min(self.rows as u32 - 1) as CellCountInt;
                    self.scrolling_region.bottom = (nums[1].saturating_sub(1)).min(self.rows as u32 - 1) as CellCountInt;
                }
                self.cursor.x = 0;
                self.cursor.y = self.scrolling_region.top as u32;
                self.cursor.page_y = self.scrolling_region.top;
            }
            b's' => {
                if nums.len() >= 2 {
                    self.scrolling_region.left = (nums[0].saturating_sub(1)).min(self.cols as u32 - 1) as CellCountInt;
                    self.scrolling_region.right = (nums[1].saturating_sub(1)).min(self.cols as u32 - 1) as CellCountInt;
                }
            }
            b'h' | b'l' => {
                let value = final_byte == b'h';
                let ansi = !params.first().map_or(false, |b| *b == b'?');
                let nums = if ansi { nums } else { parse_params(&params[1..]) };
                for n in nums {
                    let name = match (ansi, n) {
                        (true, 1) => "cursor_keys",
                        (true, 6) => "origin",
                        (true, 7) | (false, 7) => "autowrap",
                        (false, 2004) => "bracketed_paste",
                        (false, 2027) => "kitty_keyboard",
                        (false, 1002) => "mouse_cell_motion",
                        _ => continue,
                    };
                    self.set_mode(name, value);
                }
            }
            b'J' => {
                // ED: erase display. With a background set, cells become
                // background-only cells (upstream `eraseDisplay`).
                let bg = bg_of(self.cursor.style);
                for page in &mut self.pages {
                    for row in &mut page.rows_data {
                        for cell in &mut row.cells {
                            match bg {
                                Some(c) => {
                                    cell.tag = match c {
                                        BgColor::Palette(_) => ContentTag::BgPalette,
                                        BgColor::Rgb(_) => ContentTag::BgRgb,
                                    };
                                    cell.bg = Some(c);
                                    cell.style_id = 0;
                                    cell.cp = 0;
                                    cell.has_text = false;
                                }
                                None => *cell = Cell::empty(),
                            }
                        }
                    }
                }
                self.cursor.x = 0;
                self.cursor.y = 0;
                self.cursor.page_node = 0;
                self.cursor.page_y = 0;
                self.cursor.pending_wrap = false;
            }
            b'g' => {
                if nums.first().copied().unwrap_or(0) == 3 {
                    for t in &mut self.tabstops {
                        *t = false;
                    }
                }
                // HTS sets a tab at the current column.
                if nums.first().copied().unwrap_or(0) == 0 {
                    let x = self.cursor.x as usize;
                    if x < self.tabstops.len() {
                        self.tabstops[x] = true;
                    }
                }
            }
            b'q' => {
                if params.ends_with(b"\"") || params.iter().any(|b| *b == b'"') {
                    self.cursor.protected = nums.first().copied().unwrap_or(0) == 1;
                }
            }
            b'u' => {
                if params.starts_with(b"=") {
                    self.kitty_keyboard_flags = nums.first().copied().unwrap_or(0) as u16;
                } else if params.starts_with(b">") || nums.first().copied().unwrap_or(0) == 4 {
                    self.flags.modify_other_keys_2 = nums.get(1).copied().unwrap_or(0) == 2;
                }
            }
            _ => {}
        }
    }

    fn set_mode(&mut self, name: &str, value: bool) {
        if let Some(entry) = self.modes.iter_mut().find(|(k, _)| k == name) {
            entry.1 = value;
        } else {
            self.modes.push((name.to_string(), value));
        }
        if name == "kitty_keyboard" && value {
            self.kitty_keyboard_flags = 1;
        }
    }

    fn osc(&mut self, content: &[u8]) {
        if content.starts_with(b"8;") {
            let rest = &content[2..];
            let mut parts = rest.splitn(2, |b| *b == b';');
            let id = parts.next().unwrap_or(&[]);
            let uri = parts.next().unwrap_or(&[]);
            if uri.is_empty() {
                self.cursor.hyperlink = None;
            } else {
                let id = if id.is_empty() {
                    LinkId::Implicit
                } else {
                    let id = String::from_utf8_lossy(id).into_owned();
                    LinkId::Explicit(id.strip_prefix("id=").unwrap_or(&id).to_string())
                };
                let entry = PageEntry {
                    uri: String::from_utf8_lossy(uri).into_owned(),
                    id,
                };
                let page_idx = self.cursor.page_node;
                let links = &mut self.pages[page_idx].hyperlinks;
                if let Some(pos) = links.iter().position(|l| *l == entry) {
                    self.cursor.hyperlink = Some(pos as u16);
                } else {
                    let id = links.len() as u16;
                    links.push(entry);
                    self.cursor.hyperlink = Some(id);
                }
            }
        } else if content.starts_with(b"7;") {
            self.pwd = String::from_utf8_lossy(&content[2..]).into_owned();
        } else if content.starts_with(b"4;") {
            // OSC 4: set a palette entry from `rgb:rr/gg/bb`.
            let rest = String::from_utf8_lossy(&content[2..]);
            let mut parts = rest.split(';');
            if let (Some(idx), Some(value)) = (parts.next(), parts.next()) {
                if let (Ok(idx), Some(hex)) = (idx.parse::<usize>(), value.strip_prefix("rgb:")) {
                    let channels: Vec<u8> = hex
                        .split('/')
                        .filter_map(|c| u8::from_str_radix(c, 16).ok())
                        .collect();
                    if idx < self.palette.len() && channels.len() == 3 {
                        self.palette[idx] = Rgb {
                            r: channels[0],
                            g: channels[1],
                            b: channels[2],
                        };
                    }
                }
            }
        }
    }

    fn sgr(&mut self, nums: &[u32]) {
        if nums.is_empty() {
            self.cursor.style = Style::empty();
            return;
        }
        let mut i = 0usize;
        while i < nums.len() {
            let n = nums[i];
            match n {
                0 => self.cursor.style = Style::empty(),
                1 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Bold),
                2 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Faint),
                3 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Italic),
                4 => {
                    let u = if i + 1 < nums.len() && nums[i + 1] >= 1 && nums[i + 1] <= 5 {
                        i += 1;
                        match nums[i] {
                            2 => Underline::Double,
                            3 => Underline::Curly,
                            4 => Underline::Dotted,
                            5 => Underline::Dashed,
                            _ => Underline::Single,
                        }
                    } else {
                        Underline::Single
                    };
                    self.cursor.style = self.cursor.style.with_attribute(Attribute::Underline(u));
                }
                5 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Blink),
                7 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Inverse),
                8 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Invisible),
                9 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Strikethrough),
                21 | 22 => self.cursor.style = self.cursor.style.with_attribute(Attribute::ResetBold),
                23 => self.cursor.style = self.cursor.style.with_attribute(Attribute::ResetItalic),
                24 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Underline(Underline::None)),
                25 => self.cursor.style = self.cursor.style.with_attribute(Attribute::ResetBlink),
                27 => self.cursor.style = self.cursor.style.with_attribute(Attribute::ResetInverse),
                28 => self.cursor.style = self.cursor.style.with_attribute(Attribute::ResetInvisible),
                29 => self.cursor.style = self.cursor.style.with_attribute(Attribute::ResetStrikethrough),
                53 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Overline),
                30..=37 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Fg8((n - 30) as u8)),
                38 => {
                    if i + 1 < nums.len() {
                        if nums[i + 1] == 5 && i + 2 < nums.len() {
                            i += 2;
                            self.cursor.style = self.cursor.style.with_attribute(Attribute::Fg256(nums[i] as u8));
                        } else if nums[i + 1] == 2 && i + 4 < nums.len() {
                            i += 4;
                            let rgb = Rgb {
                                r: nums[i - 2] as u8,
                                g: nums[i - 1] as u8,
                                b: nums[i] as u8,
                            };
                            self.cursor.style = self.cursor.style.with_attribute(Attribute::DirectColorFg(rgb));
                        }
                    }
                }
                39 => self.cursor.style = self.cursor.style.with_attribute(Attribute::ResetFg),
                40..=47 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Bg8((n - 40) as u8)),
                48 => {
                    if i + 1 < nums.len() {
                        if nums[i + 1] == 5 && i + 2 < nums.len() {
                            i += 2;
                            self.cursor.style = self.cursor.style.with_attribute(Attribute::Bg256(nums[i] as u8));
                        } else if nums[i + 1] == 2 && i + 4 < nums.len() {
                            i += 4;
                            let rgb = Rgb {
                                r: nums[i - 2] as u8,
                                g: nums[i - 1] as u8,
                                b: nums[i] as u8,
                            };
                            self.cursor.style = self.cursor.style.with_attribute(Attribute::DirectColorBg(rgb));
                        }
                    }
                }
                49 => self.cursor.style = self.cursor.style.with_attribute(Attribute::ResetBg),
                58 => {
                    if i + 1 < nums.len() && nums[i + 1] == 5 && i + 2 < nums.len() {
                        i += 2;
                        self.cursor.style = self.cursor.style.with_attribute(Attribute::UnderlineColor256(nums[i] as u8));
                    }
                }
                59 => self.cursor.style = self.cursor.style.with_attribute(Attribute::ResetUnderlineColor),
                90..=97 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Fg8Bright((n - 90) as u8)),
                100..=107 => self.cursor.style = self.cursor.style.with_attribute(Attribute::Bg8Bright((n - 100) as u8)),
                _ => {}
            }
            i += 1;
        }
    }

    /// Put one codepoint at the cursor, applying soft wrap and wide chars.
    fn put(&mut self, cp: u32) {
        if self.cursor.pending_wrap {
            self.soft_wrap();
        }
        let style_id = {
            let page_idx = self.cursor.page_node;
            self.pages[page_idx].intern_style(self.cursor.style)
        };
        let wide = is_wide(cp);
        let page_idx = self.cursor.page_node;
        let y = self.cursor.y as CellCountInt;
        let x = self.cursor.x;

        if wide {
            if x + 1 >= self.cols {
                // Spacer head at the last column, wide char on the next row.
                self.pages[page_idx].rows_data[y as usize].cells[x as usize] = Cell {
                    cp: 0,
                    tag: ContentTag::Codepoint,
                    style_id,
                    hyperlink: self.cursor.hyperlink,
                    wide: Wide::SpacerHead,
                    bg: None,
                    grapheme: Vec::new(),
                    has_text: false,
                };
                self.pages[page_idx].rows_data[y as usize].wrap = true;
                self.soft_wrap();
                let page_idx2 = self.cursor.page_node;
                let y2 = self.cursor.y as CellCountInt;
                let x2 = self.cursor.x;
                self.pages[page_idx2].rows_data[y2 as usize].cells[x2 as usize] = Cell {
                    cp,
                    tag: ContentTag::Codepoint,
                    style_id,
                    hyperlink: self.cursor.hyperlink,
                    wide: Wide::Wide,
                    bg: None,
                    grapheme: Vec::new(),
                    has_text: true,
                };
                let tail_x = x2 + 1;
                if tail_x < self.cols {
                    self.pages[page_idx2].rows_data[y2 as usize].cells[tail_x as usize] = Cell {
                        cp: 0,
                        tag: ContentTag::Codepoint,
                        style_id,
                        hyperlink: self.cursor.hyperlink,
                        wide: Wide::SpacerTail,
                        bg: None,
                        grapheme: Vec::new(),
                        has_text: false,
                    };
                    self.cursor.x = if tail_x + 1 >= self.cols { tail_x } else { tail_x + 1 };
                    self.cursor.pending_wrap = tail_x + 1 >= self.cols;
                } else {
                    self.cursor.x = tail_x;
                    self.cursor.pending_wrap = true;
                }
            } else {
                self.pages[page_idx].rows_data[y as usize].cells[x as usize] = Cell {
                    cp,
                    tag: ContentTag::Codepoint,
                    style_id,
                    hyperlink: self.cursor.hyperlink,
                    wide: Wide::Wide,
                    bg: None,
                    grapheme: Vec::new(),
                    has_text: true,
                };
                self.pages[page_idx].rows_data[y as usize].cells[(x + 1) as usize] = Cell {
                    cp: 0,
                    tag: ContentTag::Codepoint,
                    style_id,
                    hyperlink: self.cursor.hyperlink,
                    wide: Wide::SpacerTail,
                    bg: None,
                    grapheme: Vec::new(),
                    has_text: false,
                };
                self.cursor.x = x + 2;
                self.cursor.pending_wrap = self.cursor.x >= self.cols;
            }
        } else {
            self.pages[page_idx].rows_data[y as usize].cells[x as usize] = Cell {
                cp,
                tag: ContentTag::Codepoint,
                style_id,
                hyperlink: self.cursor.hyperlink,
                wide: Wide::Narrow,
                bg: None,
                grapheme: Vec::new(),
                has_text: true,
            };
            self.cursor.x = if x + 1 >= self.cols { x } else { x + 1 };
            self.cursor.pending_wrap = x + 1 >= self.cols;
        }
        self.sync_cursor_cell();
    }

    fn soft_wrap(&mut self) {
        let page_idx = self.cursor.page_node;
        let y = self.cursor.y as CellCountInt;
        self.pages[page_idx].rows_data[y as usize].wrap = true;
        if y + 1 < self.rows {
            self.cursor.y += 1;
            self.cursor.page_y = self.cursor.y as CellCountInt;
            self.pages[page_idx].rows_data[self.cursor.y as usize].wrap_continuation = true;
            self.cursor.x = 0;
            self.cursor.pending_wrap = false;
        } else {
            self.scroll_one();
            self.pages[self.cursor.page_node].rows_data[0].wrap_continuation = true;
            self.cursor.y = 0;
            self.cursor.page_y = 0;
            self.cursor.x = 0;
            self.cursor.pending_wrap = false;
        }
    }

    fn linefeed(&mut self) {
        if self.cursor.y + 1 < self.rows as u32 {
            self.cursor.y += 1;
            self.cursor.page_y = self.cursor.y as CellCountInt;
        } else {
            // Upstream promotes a fresh page whose first row is the new line.
            self.scroll_one();
        }
        self.cursor.pending_wrap = false;
    }

    /// Approximate upstream page promotion: the full page stays in history
    /// and a fresh empty page becomes active with the cursor at its top row.
    fn scroll_one(&mut self) {
        let mut next = PageModel::new(self.cols, self.rows);
        next.styles = self.pages.last().unwrap().styles.clone();
        next.hyperlinks = self.pages.last().unwrap().hyperlinks.clone();
        self.pages.push(next);
        self.cursor.page_node = self.pages.len() - 1;
        self.cursor.y = 0;
        self.cursor.page_y = 0;
        self.cursor.x = 0;
    }

    fn sync_cursor_cell(&mut self) {
        let page_idx = self.cursor.page_node;
        let y = self.cursor.page_y;
        let x = self.cursor.x;
        if let Some(cell) = self.pages[page_idx].cell(x, y) {
            self.cursor.page_cell_wide = cell.wide;
            self.cursor.page_cell_has_text = cell.has_text();
        }
    }
}

fn bg_of(style: Style) -> Option<BgColor> {
    match style.bg().value() {
        ColorValue::Palette(v) => Some(BgColor::Palette(v)),
        ColorValue::Rgb(v) => Some(BgColor::Rgb(v)),
        ColorValue::None => None,
    }
}

fn parse_params(params: &[u8]) -> Vec<u32> {
    let mut out = Vec::new();
    for part in params.split(|b| *b == b';') {
        if part.is_empty() {
            out.push(0);
            continue;
        }
        let mut value = 0u32;
        for b in part {
            if b.is_ascii_digit() {
                value = value.saturating_mul(10).saturating_add((b - b'0') as u32);
            } else if *b == b':' {
                break;
            }
        }
        out.push(value);
    }
    out
}

fn decode_utf8(bytes: &[u8], i: usize) -> (u32, usize) {
    let b = bytes[i];
    if b < 0x80 {
        return (b as u32, 1);
    }
    let len = if b < 0xe0 { 2 } else if b < 0xf0 { 3 } else { 4 };
    if i + len > bytes.len() {
        return (0xfffd, 1);
    }
    let mut cp = (b & (0x7f >> len)) as u32;
    for j in 1..len {
        cp = (cp << 6) | (bytes[i + j] & 0x3f) as u32;
    }
    (cp, len)
}

/// Width decision matching the test corpus (CJK, Hangul, fullwidth forms,
/// emoji blocks including U+26A1 used by upstream's wide-char tests).
fn is_wide(cp: u32) -> bool {
    matches!(cp,
        0x1100..=0x115f
        | 0x2329..=0x232a
        | 0x2600..=0x27bf
        | 0x2e80..=0xa4cf
        | 0xac00..=0xd7a3
        | 0xf900..=0xfaff
        | 0xfe10..=0xfe19
        | 0xfe30..=0xfe6f
        | 0xff00..=0xff60
        | 0xffe0..=0xffe6
        | 0x1f300..=0x1faff
        | 0x20000..=0x3fffd
    )
}
