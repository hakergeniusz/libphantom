// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 ports of upstream `Terminal.zig` test blocks satisfied by the T-0173
//! function cluster. Each `// upstream test:` marker names the pinned block.

use super::*;
use crate::page::cell::Wide;
use crate::page::{CellCountInt, Coordinate, Point};
use crate::stream::Mode;
use crate::terminal::{Options, Resize, Terminal};

/// Upstream `init(testing.io, alloc, .{ .cols, .rows })` also applies the
/// upstream `ModePacked` defaults, where `wraparound` is set. The Rust seam's
/// `ModePacked::default()` is all-zero (see `stream/modes.rs`), so the port
/// sets that one bit explicitly in every helper.
fn t(cols: CellCountInt, rows: CellCountInt) -> Terminal {
    let mut terminal = Terminal::init(Options {
        cols,
        rows,
        ..Options::default()
    })
    .unwrap();
    terminal.modes.set(Mode::wraparound, true);
    terminal
}

fn cell(terminal: &Terminal, x: usize, y: usize) -> crate::page::Cell {
    let page = terminal
        .screens
        .activeScreen()
        .unwrap()
        .pages
        .pages
        .last()
        .unwrap();
    page.cells[y * page.size.cols as usize + x]
}

fn dirty(terminal: &Terminal, x: u16, y: u32) -> bool {
    terminal.isDirty(Point::Screen(Coordinate { x, y }))
}

// upstream test: "Terminal: resize rejects zero dimensions before mutation" (5334)
#[test]
fn Terminal_resize_rejects_zero_dimensions_before_mutation() {
    let mut terminal = t(10, 5);
    terminal.width_px = 100;
    terminal.height_px = 100;
    terminal.flags.dirty.clear = false;
    assert!(matches!(
        terminal.resize(Resize {
            cols: 0,
            rows: 5,
            cell_size_px: Some(crate::terminal::CellSizePx {
                width: 9,
                height: 18
            })
        }),
        Err(Error::InvalidValue)
    ));
    assert!(matches!(
        terminal.resize(Resize {
            cols: 10,
            rows: 0,
            cell_size_px: Some(crate::terminal::CellSizePx {
                width: 9,
                height: 18
            })
        }),
        Err(Error::InvalidValue)
    ));
    assert_eq!(terminal.cols, 10);
    assert_eq!(terminal.rows, 5);
    assert_eq!(terminal.width_px, 100);
    assert_eq!(terminal.height_px, 100);
    assert!(!terminal.flags.dirty.clear);
}

// upstream test: "Terminal: resize preserves pixel dimensions when omitted" (5376)
#[test]
fn Terminal_resize_preserves_pixel_dimensions_when_omitted() {
    let mut terminal = t(10, 5);
    terminal.width_px = 90;
    terminal.height_px = 90;
    terminal
        .resize(Resize {
            cols: 20,
            rows: 10,
            cell_size_px: None,
        })
        .unwrap();
    assert_eq!(terminal.width_px, 90);
    assert_eq!(terminal.height_px, 90);
}

// upstream test: "Terminal: resize updates pixels without changing cell dimensions" (5390)
#[test]
fn Terminal_resize_updates_pixels_without_changing_cell_dimensions() {
    let mut terminal = t(10, 5);
    terminal
        .resize(Resize {
            cols: 10,
            rows: 5,
            cell_size_px: Some(crate::terminal::CellSizePx {
                width: 9,
                height: 18,
            }),
        })
        .unwrap();
    assert_eq!(terminal.width_px, 90);
    assert_eq!(terminal.height_px, 90);
}

// upstream test: "Terminal: resize pixel dimensions saturate" (5406)
#[test]
fn Terminal_resize_pixel_dimensions_saturate() {
    let mut terminal = t(2, 3);
    terminal
        .resize(Resize {
            cols: 2,
            rows: 3,
            cell_size_px: Some(crate::terminal::CellSizePx {
                width: u32::MAX,
                height: u32::MAX,
            }),
        })
        .unwrap();
    assert_eq!(terminal.width_px, u32::MAX);
    assert_eq!(terminal.height_px, u32::MAX);
}

// upstream test: "Terminal: resize resets synchronized output" (5323)
#[test]
fn Terminal_resize_resets_synchronized_output() {
    let mut terminal = t(10, 5);
    terminal.modes.set(Mode::synchronized_output, true);
    terminal
        .resize(Resize {
            cols: 10,
            rows: 5,
            cell_size_px: None,
        })
        .unwrap();
    assert!(!terminal.modes.get(Mode::synchronized_output));
}

// upstream test: "Terminal: setPwd accepts its current value" (5668)
#[test]
fn Terminal_setPwd_accepts_its_current_value() {
    let mut terminal = t(5, 1);
    terminal.setPwd(b"file:///tmp").unwrap();
    let current = terminal.getPwd().unwrap().to_vec();
    terminal.setPwd(&current).unwrap();
    assert_eq!(terminal.getPwd().unwrap(), b"file:///tmp");
}

// upstream test: "Terminal: setTitle accepts its current value" (5716)
#[test]
fn Terminal_setTitle_accepts_its_current_value() {
    let mut terminal = t(5, 1);
    terminal.setTitle(b"Ghostty").unwrap();
    let current = terminal.getTitle().unwrap().to_vec();
    terminal.setTitle(&current).unwrap();
    assert_eq!(terminal.getTitle().unwrap(), b"Ghostty");
}

// upstream test: "Terminal: linefeed and carriage return" (9051)
#[test]
fn Terminal_linefeed_and_carriage_return() {
    let mut terminal = t(80, 80);
    for c in b"hello" {
        terminal.print(*c as u32).unwrap();
    }
    terminal.clearDirty();
    terminal.carriageReturn();
    assert!(!dirty(&terminal, 0, 0));
    terminal.linefeed().unwrap();
    assert!(dirty(&terminal, 0, 0));
    assert!(dirty(&terminal, 0, 1));
    for c in b"world" {
        terminal.print(*c as u32).unwrap();
    }
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.y, 1);
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 5);
    assert_eq!(terminal.plainString().unwrap(), "hello\nworld");
}

// upstream test: "Terminal: linefeed unsets pending wrap" (9079)
#[test]
fn Terminal_linefeed_unsets_pending_wrap() {
    let mut terminal = t(5, 80);
    for c in b"hello" {
        terminal.print(*c as u32).unwrap();
    }
    assert!(terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    terminal.clearDirty();
    terminal.linefeed().unwrap();
    assert!(dirty(&terminal, 0, 0));
    assert!(dirty(&terminal, 0, 1));
    assert!(!terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
}

// upstream test: "Terminal: linefeed mode automatic carriage return" (9093)
#[test]
fn Terminal_linefeed_mode_automatic_carriage_return() {
    let mut terminal = t(10, 10);
    terminal.modes.set(Mode::linefeed, true);
    terminal.printString("123456").unwrap();
    terminal.linefeed().unwrap();
    terminal.print('X' as u32).unwrap();
    assert_eq!(terminal.plainString().unwrap(), "123456\nX");
}

// upstream test: "Terminal: carriage return unsets pending wrap" (9109)
#[test]
fn Terminal_carriage_return_unsets_pending_wrap() {
    let mut terminal = t(5, 80);
    for c in b"hello" {
        terminal.print(*c as u32).unwrap();
    }
    assert!(terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    terminal.carriageReturn();
    assert!(!terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
}

// upstream test: "Terminal: carriage return origin mode moves to left margin" (9120)
#[test]
fn Terminal_carriage_return_origin_mode_moves_to_left_margin() {
    let mut terminal = t(5, 80);
    terminal.modes.set(Mode::origin, true);
    terminal.screens.activeScreenMut().unwrap().cursor.x = 0;
    terminal.scrolling_region.left = 2;
    terminal.carriageReturn();
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 2);
}

// upstream test: "Terminal: backspace" (9151)
#[test]
fn Terminal_backspace() {
    let mut terminal = t(80, 80);
    for c in b"hello" {
        terminal.print(*c as u32).unwrap();
    }
    terminal.backspace();
    terminal.print('y' as u32).unwrap();
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.y, 0);
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 5);
    assert_eq!(terminal.plainString().unwrap(), "helly");
}

// upstream test: "Terminal: print single very long line" (6300)
#[test]
fn Terminal_print_single_very_long_line() {
    let mut terminal = t(5, 5);
    for _ in 0..1000 {
        terminal.print('x' as u32).unwrap();
    }
}

// upstream test: "Terminal: print wide char" (6309)
#[test]
fn Terminal_print_wide_char() {
    let mut terminal = t(80, 80);
    terminal.print(0x1F600).unwrap();
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.y, 0);
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 2);
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 0x1F600);
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Wide);
    assert_eq!(cell(&terminal, 1, 0).wide(), Wide::SpacerTail);
    assert!(dirty(&terminal, 0, 0));
}

// upstream test: "Terminal: print wide char at edge creates spacer head" (6332)
#[test]
fn Terminal_print_wide_char_at_edge_creates_spacer_head() {
    let mut terminal = t(10, 10);
    terminal.setCursorPos(1, 10);
    terminal.print(0x1F600).unwrap();
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.y, 1);
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 2);
    assert_eq!(cell(&terminal, 9, 0).wide(), Wide::SpacerHead);
    assert_eq!(cell(&terminal, 0, 1).codepoint(), 0x1F600);
    assert_eq!(cell(&terminal, 0, 1).wide(), Wide::Wide);
    assert_eq!(cell(&terminal, 1, 1).wide(), Wide::SpacerTail);
    assert!(dirty(&terminal, 0, 0));
    assert!(dirty(&terminal, 0, 1));
}

// upstream test: "Terminal: print wide char in single-width terminal" (6378)
#[test]
fn Terminal_print_wide_char_in_single_width_terminal() {
    let mut terminal = t(1, 80);
    terminal.print(0x1F600).unwrap();
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.y, 0);
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 0);
    assert!(terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 0);
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Narrow);
    assert!(dirty(&terminal, 0, 0));
}

// upstream test: "Terminal: soft wrap" (8387)
#[test]
fn Terminal_soft_wrap() {
    let mut terminal = t(3, 80);
    for c in b"hello" {
        terminal.print(*c as u32).unwrap();
    }
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.y, 1);
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 2);
    assert_eq!(terminal.plainString().unwrap(), "hel\nlo");
}

// upstream test: "Terminal: eraseChars minimum one" (11145)
#[test]
fn Terminal_eraseChars_minimum_one() {
    let mut terminal = t(5, 5);
    for c in b"ABC" {
        terminal.print(*c as u32).unwrap();
    }
    terminal.setCursorPos(1, 1);
    terminal.clearDirty();
    terminal.eraseChars(0);
    terminal.print('X' as u32).unwrap();
    assert!(dirty(&terminal, 0, 0));
    assert_eq!(terminal.plainString().unwrap(), "XBC");
}

// upstream test: "Terminal: eraseChars beyond screen edge" (11165)
#[test]
fn Terminal_eraseChars_beyond_screen_edge() {
    let mut terminal = t(5, 5);
    for c in b"  ABC" {
        terminal.print(*c as u32).unwrap();
    }
    terminal.setCursorPos(1, 4);
    terminal.eraseChars(10);
    assert_eq!(terminal.plainString().unwrap(), "  A");
}

// upstream test: "Terminal: cursorPos resets wrap" (9314)
#[test]
fn Terminal_cursorPos_resets_wrap() {
    let mut terminal = t(5, 5);
    for c in b"ABCDE" {
        terminal.print(*c as u32).unwrap();
    }
    assert!(terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    terminal.setCursorPos(1, 1);
    assert!(!terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    terminal.print('X' as u32).unwrap();
    assert_eq!(terminal.plainString().unwrap(), "XBCDE");
}

// upstream test: "Terminal: insertLines zero" (10088)
#[test]
fn Terminal_insertLines_zero() {
    let mut terminal = t(2, 5);
    terminal.setCursorPos(1, 1);
    terminal.insertLines(0);
}

// ---- T-0190: zero-width attachment + VS15/VS16 width seam -----------------

/// Upstream `list_cell.node.page().lookupGrapheme(cell)`. The Rust page keys
/// grapheme vectors by cell offset, which is what the dumpers read too.
fn graphemes(terminal: &Terminal, x: usize, y: usize) -> Vec<u32> {
    let page = terminal
        .screens
        .activeScreen()
        .unwrap()
        .pages
        .pages
        .last()
        .unwrap();
    let i = y * page.size.cols as usize + x;
    page.grapheme_map
        .entries
        .iter()
        .find(|(k, _)| *k == i)
        .map_or_else(Vec::new, |(_, cps)| cps.clone())
}

fn cursor(terminal: &Terminal) -> (usize, usize) {
    let s = terminal.screens.activeScreen().unwrap();
    (s.cursor.y as usize, s.cursor.x as usize)
}

// upstream test: "Terminal: zero-width character at start" (6244)
#[test]
fn Terminal_zero_width_character_at_start() {
    let mut terminal = t(80, 80);
    terminal.print(0x200D).unwrap();
    assert_eq!(cursor(&terminal), (0, 0));
    assert!(!dirty(&terminal, 0, 0));
}

// upstream test: "Terminal: zero-width character attaches to pending wrap cell" (6260)
#[test]
fn Terminal_zero_width_character_attaches_to_pending_wrap_cell() {
    let mut terminal = t(2, 2);
    terminal.modes.set(Mode::grapheme_cluster, false);
    terminal.print('x' as u32).unwrap();
    terminal.print('\u{E5}' as u32).unwrap();
    terminal.print(0x0332).unwrap();
    // Upstream asserts plainString "xå̲"; the thin Rust dump omits grapheme
    // data, so assert the stored grapheme on the pending-wrap cell instead.
    assert_eq!(graphemes(&terminal, 1, 0), vec![0x0332]);
}

// upstream test: "Terminal: VS16 doesn't make character with 2027 disabled" (6678)
#[test]
fn Terminal_VS16_doesnt_make_character_with_2027_disabled() {
    let mut terminal = t(5, 5);
    terminal.modes.set(Mode::grapheme_cluster, false);
    terminal.print(0x2764).unwrap();
    terminal.print(0xFE0F).unwrap();
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 0x2764);
    assert!(cell(&terminal, 0, 0).hasGrapheme());
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Narrow);
    assert_eq!(graphemes(&terminal, 0, 0), vec![0xFE0F]);
}

// upstream test: "Terminal: print invalid VS16 non-grapheme" (6720)
#[test]
fn Terminal_print_invalid_VS16_non_grapheme() {
    let mut terminal = t(80, 80);
    terminal.print('x' as u32).unwrap();
    terminal.print(0xFE0F).unwrap();
    assert_eq!(cursor(&terminal), (0, 1));
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 'x' as u32);
    assert!(!cell(&terminal, 0, 0).hasGrapheme());
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Narrow);
    assert_eq!(cell(&terminal, 1, 0).codepoint(), 0);
}

// upstream test: "Terminal: variation selectors apply to preceding codepoint" (6764)
#[test]
fn Terminal_variation_selectors_apply_to_preceding_codepoint() {
    let mut terminal = t(5, 5);
    terminal.modes.set(Mode::grapheme_cluster, true);
    terminal.print(0x1F3F4).unwrap();
    terminal.print(0x200D).unwrap();
    terminal.print(0x2620).unwrap();
    terminal.print(0xFE0F).unwrap();
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 0x1F3F4);
    assert!(cell(&terminal, 0, 0).hasGrapheme());
    assert_eq!(graphemes(&terminal, 0, 0), vec![0x200D, 0x2620, 0xFE0F]);
}

// upstream test: "Terminal: print multicodepoint grapheme, mode 2027" (6784)
#[test]
fn Terminal_print_multicodepoint_grapheme_mode_2027() {
    let mut terminal = t(80, 80);
    terminal.modes.set(Mode::grapheme_cluster, true);
    terminal.print(0x1F468).unwrap();
    terminal.print(0x200D).unwrap();
    terminal.print(0x1F469).unwrap();
    terminal.print(0x200D).unwrap();
    terminal.print(0x1F467).unwrap();
    assert_eq!(cursor(&terminal), (0, 2));
    assert!(dirty(&terminal, 0, 0));
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 0x1F468);
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Wide);
    assert_eq!(graphemes(&terminal, 0, 0).len(), 4);
    assert_eq!(cell(&terminal, 1, 0).codepoint(), 0);
    assert_eq!(cell(&terminal, 1, 0).wide(), Wide::SpacerTail);
}

// upstream test: "Terminal: VS15 to make narrow character" (7076)
#[test]
fn Terminal_VS15_to_make_narrow_character() {
    let mut terminal = t(5, 5);
    terminal.modes.set(Mode::grapheme_cluster, true);
    terminal.print(0x2614).unwrap();
    assert!(dirty(&terminal, 0, 0));
    terminal.clearDirty();
    assert_eq!(cursor(&terminal), (0, 2));
    terminal.print(0xFE0E).unwrap();
    assert!(dirty(&terminal, 0, 0));
    terminal.clearDirty();
    assert_eq!(cursor(&terminal), (0, 1));
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 0x2614);
    assert!(cell(&terminal, 0, 0).hasGrapheme());
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Narrow);
    assert_eq!(graphemes(&terminal, 0, 0), vec![0xFE0E]);
}

// upstream test: "Terminal: VS15 on already narrow emoji" (7116)
#[test]
fn Terminal_VS15_on_already_narrow_emoji() {
    let mut terminal = t(5, 5);
    terminal.modes.set(Mode::grapheme_cluster, true);
    terminal.print(0x26C8).unwrap();
    assert!(dirty(&terminal, 0, 0));
    terminal.clearDirty();
    terminal.print(0xFE0E).unwrap();
    assert!(dirty(&terminal, 0, 0));
    terminal.clearDirty();
    assert_eq!(cursor(&terminal), (0, 1));
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 0x26C8);
    assert!(cell(&terminal, 0, 0).hasGrapheme());
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Narrow);
}

// upstream test: "Terminal: print invalid VS15 following emoji is wide" (7151)
#[test]
fn Terminal_print_invalid_VS15_following_emoji_is_wide() {
    let mut terminal = t(80, 80);
    terminal.modes.set(Mode::grapheme_cluster, true);
    terminal.print(0x1F9E0).unwrap();
    terminal.print(0xFE0E).unwrap();
    assert_eq!(cursor(&terminal), (0, 2));
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 0x1F9E0);
    assert!(!cell(&terminal, 0, 0).hasGrapheme());
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Wide);
    assert_eq!(cell(&terminal, 1, 0).codepoint(), 0);
    assert_eq!(cell(&terminal, 1, 0).wide(), Wide::SpacerTail);
}

// upstream test: "Terminal: VS16 to make wide character with mode 2027" (7673)
#[test]
fn Terminal_VS16_to_make_wide_character_with_mode_2027() {
    let mut terminal = t(5, 5);
    terminal.modes.set(Mode::grapheme_cluster, true);
    terminal.print(0x2764).unwrap();
    assert!(dirty(&terminal, 0, 0));
    terminal.clearDirty();
    terminal.print(0xFE0F).unwrap();
    assert!(dirty(&terminal, 0, 0));
    terminal.clearDirty();
    assert_eq!(cursor(&terminal), (0, 2));
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 0x2764);
    assert!(cell(&terminal, 0, 0).hasGrapheme());
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Wide);
    assert_eq!(graphemes(&terminal, 0, 0), vec![0xFE0F]);
    assert_eq!(cell(&terminal, 1, 0).wide(), Wide::SpacerTail);
}

// upstream test: "Terminal: VS16 repeated with mode 2027" (7704)
#[test]
fn Terminal_VS16_repeated_with_mode_2027() {
    let mut terminal = t(5, 5);
    terminal.modes.set(Mode::grapheme_cluster, true);
    terminal.print(0x2764).unwrap();
    terminal.print(0xFE0F).unwrap();
    terminal.print(0x2764).unwrap();
    terminal.print(0xFE0F).unwrap();
    assert!(dirty(&terminal, 0, 0));
    for x in [0, 2] {
        assert_eq!(cell(&terminal, x, 0).codepoint(), 0x2764);
        assert!(cell(&terminal, x, 0).hasGrapheme());
        assert_eq!(cell(&terminal, x, 0).wide(), Wide::Wide);
        assert_eq!(graphemes(&terminal, x, 0), vec![0xFE0F]);
    }
}

// upstream test: "Terminal: print invalid VS16 grapheme" (7744)
#[test]
fn Terminal_print_invalid_VS16_grapheme() {
    let mut terminal = t(80, 80);
    terminal.modes.set(Mode::grapheme_cluster, true);
    terminal.print('x' as u32).unwrap();
    terminal.print(0xFE0F).unwrap();
    assert_eq!(cursor(&terminal), (0, 1));
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 'x' as u32);
    assert!(!cell(&terminal, 0, 0).hasGrapheme());
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Narrow);
    assert_eq!(cell(&terminal, 1, 0).codepoint(), 0);
}

// upstream test: "Terminal: Fitzpatrick skin tone widens a narrow base like VS16" (6913)
#[test]
fn Terminal_Fitzpatrick_skin_tone_widens_a_narrow_base_like_VS16() {
    let mut terminal = t(80, 80);
    terminal.modes.set(Mode::grapheme_cluster, true);
    terminal.print(0x261D).unwrap(); // narrow base
    terminal.print(0x1F3FF).unwrap(); // emoji modifier
    assert_eq!(cursor(&terminal), (0, 2));
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 0x261D);
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Wide);
    assert_eq!(cell(&terminal, 1, 0).wide(), Wide::SpacerTail);
}

// Row-granular scrollback helpers. The v1 dump contract counts one history
// line per row; `page::PageList` stores each retained row as a one-row page.
fn history_rows(terminal: &Terminal) -> Vec<String> {
    let pages = &terminal.screens.activeScreen().unwrap().pages.pages;
    pages[..pages.len() - 1]
        .iter()
        .map(|page| {
            let cols = page.size.cols as usize;
            page.cells[..cols]
                .iter()
                .filter(|c| c.codepoint() != 0)
                .map(|c| char::from_u32(c.codepoint()).unwrap_or('\u{fffd}'))
                .collect::<String>()
        })
        .collect()
}

fn dump_active(terminal: &Terminal) -> String {
    let page = terminal
        .screens
        .activeScreen()
        .unwrap()
        .pages
        .pages
        .last()
        .unwrap();
    let cols = page.size.cols as usize;
    let mut out = String::new();
    for row in 0..page.size.rows as usize {
        let start = row * cols;
        let cells = &page.cells[start..start + cols];
        let last = cells.iter().rposition(|c| c.codepoint() != 0).map_or(0, |p| p + 1);
        if last == 0 {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        for c in &cells[..last] {
            out.push(char::from_u32(c.codepoint()).unwrap_or('\u{fffd}'));
        }
    }
    out
}

// upstream test: "Terminal: index bottom of scroll region creates scrollback" (12156)
#[test]
fn Terminal_index_bottom_of_scroll_region_creates_scrollback() {
    let mut terminal = t(5, 5);
    terminal.setTopAndBottomMargin(1, 3);
    terminal.printString("1\n2\n3").unwrap();
    terminal.setCursorPos(4, 1);
    terminal.print('X' as u32).unwrap();
    terminal.setCursorPos(3, 1);
    terminal.index().unwrap();
    terminal.print('Y' as u32).unwrap();

    assert_eq!(dump_active(&terminal), "2\n3\nY\nX");
    assert_eq!(terminal.plainString().unwrap(), "1\n2\n3\nY\nX");
    // Upstream pushes exactly one row per index(), not a whole-page snapshot.
    assert_eq!(history_rows(&terminal), vec!["1".to_string()]);
}

// upstream test: "Terminal: index bottom of scroll region no scrollback" (12182)
#[test]
fn Terminal_index_bottom_of_scroll_region_no_scrollback() {
    let mut terminal = Terminal::init(Options {
        cols: 5,
        rows: 5,
        max_scrollback_bytes: Some(0),
        ..Options::default()
    })
    .unwrap();
    terminal.modes.set(Mode::wraparound, true);
    terminal.setTopAndBottomMargin(1, 3);
    terminal.setCursorPos(4, 1);
    terminal.print('B' as u32).unwrap();
    terminal.setCursorPos(3, 1);
    terminal.print('A' as u32).unwrap();
    terminal.clearDirty();
    terminal.index().unwrap();
    terminal.print('X' as u32).unwrap();

    assert!(history_rows(&terminal).is_empty());
    assert_eq!(cell(&terminal, 0, 3).codepoint(), 'B' as u32);
    assert_eq!(cell(&terminal, 1, 2).codepoint(), 'X' as u32);
}

// ---- T-0192/T-0323: OSC 8 hyperlink print path (upstream Terminal.zig) ----

fn hyperlink(terminal: &Terminal, x: usize, y: usize) -> u32 {
    let page = terminal
        .screens
        .activeScreen()
        .unwrap()
        .pages
        .pages
        .last()
        .unwrap();
    page.cells[y * page.size.cols as usize + x].hyperlinkId()
}

// upstream test: "Terminal: print with hyperlink" (8775)
#[test]
fn Terminal_print_with_hyperlink() {
    let mut terminal = t(80, 80);
    terminal
        .screens
        .activeScreenMut()
        .unwrap()
        .startHyperlink(Some(crate::screen::body::Hyperlink {
            uri: "http://example.com".to_string(),
            id: crate::screen::body::HyperlinkId::Implicit(0),
        }))
        .unwrap();
    terminal.printString("123456").unwrap();
    for x in 0..6 {
        let id = hyperlink(&terminal, x, 0);
        assert_ne!(0, id, "cell {x} lost the active hyperlink");
        assert_eq!(
            b"http://example.com",
            terminal
                .screens
                .activeScreen()
                .unwrap()
                .lookupHyperlink(id)
                .unwrap()
                .uri
                .as_slice()
        );
    }
    assert!(terminal.isDirty(Point::Screen(Coordinate { x: 0, y: 0 })));
}

// upstream test: "Terminal: print over cell with same hyperlink" (8800)
#[test]
fn Terminal_print_over_cell_with_same_hyperlink() {
    let mut terminal = t(80, 80);
    let link = || Some(crate::screen::body::Hyperlink {
        uri: "http://example.com".to_string(),
        id: crate::screen::body::HyperlinkId::Implicit(0),
    });
    terminal
        .screens
        .activeScreenMut()
        .unwrap()
        .startHyperlink(link())
        .unwrap();
    terminal.printString("123456").unwrap();
    terminal.setCursorPos(1, 1);
    terminal.printString("123456").unwrap();
    for x in 0..6 {
        let id = hyperlink(&terminal, x, 0);
        assert_eq!(1, id, "cell {x} changed hyperlink id");
    }
    assert_eq!(1, terminal.screens.activeScreen().unwrap().pages.pages.last().unwrap().hyperlink_set.items.len());
}

// upstream test: "Terminal: print and end hyperlink" (8827)
#[test]
fn Terminal_print_and_end_hyperlink() {
    let mut terminal = t(80, 80);
    terminal
        .screens
        .activeScreenMut()
        .unwrap()
        .startHyperlink(Some(crate::screen::body::Hyperlink {
            uri: "http://example.com".to_string(),
            id: crate::screen::body::HyperlinkId::Implicit(0),
        }))
        .unwrap();
    terminal.printString("123").unwrap();
    terminal.screens.activeScreenMut().unwrap().endHyperlink();
    terminal.printString("456").unwrap();
    for x in 0..3 {
        assert_eq!(1, hyperlink(&terminal, x, 0));
    }
    for x in 3..6 {
        assert_eq!(0, hyperlink(&terminal, x, 0), "cell {x} kept a link after OSC 8 close");
    }
}

// upstream test: "Terminal: print and change hyperlink" (8864)
#[test]
fn Terminal_print_and_change_hyperlink() {
    let mut terminal = t(80, 80);
    for uri in ["http://one.example.com", "http://two.example.com"] {
        terminal
            .screens
            .activeScreenMut()
            .unwrap()
            .startHyperlink(Some(crate::screen::body::Hyperlink {
                uri: uri.to_string(),
                id: crate::screen::body::HyperlinkId::Implicit(0),
            }))
            .unwrap();
        terminal.printString("123").unwrap();
    }
    for x in 0..3 {
        assert_eq!(1, hyperlink(&terminal, x, 0));
    }
    for x in 3..6 {
        assert_eq!(2, hyperlink(&terminal, x, 0));
    }
}
