// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/PageList.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W8-S2a lane A: 1:1 ports of the PageList highlightSemanticContent blocks.
//! Setup mirrors the Zig fixtures: one 10x20 page, prompt rows marked via
//! Row::setSemanticPrompt(1), cells built from codepoint + semantic content.

use super::*;
use crate::page::cell::{ContentTag, SemanticContent as SC};

const PROMPT: u8 = 1;

fn screen() -> PageList {
    PageList::init(PageListOptions {
        cols: 10, rows: 20, max_size: Some(0), ..Default::default()
    }).expect("page list")
}
fn pin_at(x: u32, y: u32) -> Pin {
    Pin { node: 0, y: y as CellCountInt, x: x as CellCountInt, serial: 0, garbage: false }
}
fn coord(s: &PageList, p: Pin) -> (u32, u32) {
    match s.pointFromPin(PointTag::Screen, p) {
        Some(Point::Screen(c)) => (c.x.into(), c.y),
        other => panic!("expected screen point, got {:?}", other),
    }
}
fn set_row(s: &mut PageList, y: usize, prompt: u8) {
    s.pages[0].rows[y].setSemanticPrompt(prompt);
}
fn set_cells(s: &mut PageList, y: usize, xs: std::ops::Range<usize>, cp: u32, sc: SC) {
    for x in xs {
        s.pages[0].cells[y * 10 + x] =
            Cell(cell::Cell::init(cp).withContentTag(ContentTag::Codepoint).withSemanticContent(sc).bits());
    }
}
fn spec(s: &PageList, y: u32, x: u32, content: SC) -> Option<((u32, u32), (u32, u32))> {
    s.highlight_semantic_content(pin_at(x, y), content).map(|(a, b)| (coord(s, a), coord(s, b)))
}
// upstream test: "PageList highlightSemanticContent prompt" (14156)
#[test]
fn PageList_highlightSemanticContent_prompt() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..5, b'A' as u32, SC::Prompt);
    set_cells(&mut s, 5, 5..8, b'B' as u32, SC::Input);
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 2, SC::Prompt), Some(((0, 5), (7, 5))));
}

// upstream test: "PageList highlightSemanticContent prompt with output" (14210)
#[test]
fn PageList_highlightSemanticContent_prompt_with_output() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..3, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 5, 3..7, b'l' as u32, SC::Input);
    set_cells(&mut s, 5, 7..10, b'o' as u32, SC::Output);
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 0, SC::Prompt), Some(((0, 5), (6, 5))));
}

// upstream test: "PageList highlightSemanticContent prompt multiline" (14275)
#[test]
fn PageList_highlightSemanticContent_prompt_multiline() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..10, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 6, 0..5, b'c' as u32, SC::Input);
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 2, SC::Prompt), Some(((0, 5), (4, 6))));
}

// upstream test: "PageList highlightSemanticContent prompt only" (14331)
#[test]
fn PageList_highlightSemanticContent_prompt_only() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..5, b'$' as u32, SC::Prompt);
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 0, SC::Prompt), Some(((0, 5), (4, 5))));
}

// upstream test: "PageList highlightSemanticContent prompt to end of screen" (14375)
#[test]
fn PageList_highlightSemanticContent_prompt_to_end_of_screen() {
    let mut s = screen();
    set_row(&mut s, 15, PROMPT);
    set_cells(&mut s, 15, 0..3, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 15, 3..8, b'c' as u32, SC::Input);
    assert_eq!(spec(&s, 15, 0, SC::Prompt), Some(((0, 15), (7, 15))));
}

// upstream test: "PageList highlightSemanticContent input basic" (14423)
#[test]
fn PageList_highlightSemanticContent_input_basic() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..3, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 5, 3..8, b'l' as u32, SC::Input);
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 0, SC::Input), Some(((3, 5), (7, 5))));
}

// upstream test: "PageList highlightSemanticContent input with output" (14478)
#[test]
fn PageList_highlightSemanticContent_input_with_output() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..2, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 5, 2..5, b'c' as u32, SC::Input);
    set_cells(&mut s, 5, 5..10, b'o' as u32, SC::Output);
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 0, SC::Input), Some(((2, 5), (4, 5))));
}

// upstream test: "PageList highlightSemanticContent input multiline with continuation" (14543)
#[test]
fn PageList_highlightSemanticContent_input_multiline_with_continuation() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..2, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 5, 2..10, b'c' as u32, SC::Input);
    set_cells(&mut s, 6, 0..2, b'>' as u32, SC::Prompt);
    set_cells(&mut s, 6, 2..6, b'd' as u32, SC::Input);
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 0, SC::Input), Some(((2, 5), (5, 6))));
}

// upstream test: "PageList highlightSemanticContent input no input returns null" (14620)
#[test]
fn PageList_highlightSemanticContent_input_no_input_returns_null() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..3, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 5, 3..10, b'o' as u32, SC::Output);
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 0, SC::Input), None);
}

// upstream test: "PageList highlightSemanticContent input to end of screen" (14668)
#[test]
fn PageList_highlightSemanticContent_input_to_end_of_screen() {
    let mut s = screen();
    set_row(&mut s, 15, PROMPT);
    set_cells(&mut s, 15, 0..2, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 15, 2..7, b'c' as u32, SC::Input);
    assert_eq!(spec(&s, 15, 0, SC::Input), Some(((2, 15), (6, 15))));
}

// upstream test: "PageList highlightSemanticContent input prompt only returns null" (14716)
#[test]
fn PageList_highlightSemanticContent_input_prompt_only_returns_null() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..10, b'$' as u32, SC::Prompt);
    for y in 6..10 { set_cells(&mut s, y, 0..10, 0, SC::Prompt); }
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 0, SC::Input), None);
}

// upstream test: "PageList highlightSemanticContent output basic" (14763)
#[test]
fn PageList_highlightSemanticContent_output_basic() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..2, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 5, 2..5, b'l' as u32, SC::Input);
    set_cells(&mut s, 5, 5..8, b'o' as u32, SC::Output);
    set_cells(&mut s, 5, 8..10, 0, SC::Prompt);
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 0, SC::Output), Some(((5, 5), (7, 5))));
}

// upstream test: "PageList highlightSemanticContent output multiline" (14834)
#[test]
fn PageList_highlightSemanticContent_output_multiline() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..2, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 5, 2..4, b'l' as u32, SC::Input);
    set_cells(&mut s, 5, 4..10, b'o' as u32, SC::Output);
    set_cells(&mut s, 6, 0..10, b'o' as u32, SC::Output);
    set_cells(&mut s, 7, 0..5, b'o' as u32, SC::Output);
    set_cells(&mut s, 7, 5..10, 0, SC::Input);
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 0, SC::Output), Some(((4, 5), (4, 7))));
}

// upstream test: "PageList highlightSemanticContent output stops at next prompt" (14925)
#[test]
fn PageList_highlightSemanticContent_output_stops_at_next_prompt() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..2, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 5, 2..4, b'l' as u32, SC::Input);
    set_cells(&mut s, 5, 4..10, b'o' as u32, SC::Output);
    set_cells(&mut s, 6, 0..3, b'o' as u32, SC::Output);
    set_cells(&mut s, 6, 3..6, b'$' as u32, SC::Prompt);
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 0, SC::Output), Some(((4, 5), (2, 6))));
}

// upstream test: "PageList highlightSemanticContent output to end of screen" (15010)
#[test]
fn PageList_highlightSemanticContent_output_to_end_of_screen() {
    let mut s = screen();
    set_row(&mut s, 15, PROMPT);
    set_cells(&mut s, 15, 0..2, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 15, 2..4, b'c' as u32, SC::Input);
    set_cells(&mut s, 15, 4..10, b'o' as u32, SC::Output);
    set_cells(&mut s, 16, 0..8, b'o' as u32, SC::Output);
    set_cells(&mut s, 16, 8..10, 0, SC::Prompt);
    assert_eq!(spec(&s, 15, 0, SC::Output), Some(((4, 15), (7, 16))));
}

// upstream test: "PageList highlightSemanticContent output no output returns null" (15082)
#[test]
fn PageList_highlightSemanticContent_output_no_output_returns_null() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..3, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 5, 3..10, b'c' as u32, SC::Input);
    for y in 6..10 { set_cells(&mut s, y, 0..10, 0, SC::Input); }
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 0, SC::Output), None);
}

// upstream test: "PageList highlightSemanticContent output skips empty cells" (15139)
#[test]
fn PageList_highlightSemanticContent_output_skips_empty_cells() {
    let mut s = screen();
    set_row(&mut s, 5, PROMPT);
    set_cells(&mut s, 5, 0..3, b'$' as u32, SC::Prompt);
    set_cells(&mut s, 6, 0..4, b'l' as u32, SC::Input);
    for y in 7..9 { set_cells(&mut s, y, 0..5, b'o' as u32, SC::Output); }
    set_row(&mut s, 10, PROMPT);
    assert_eq!(spec(&s, 5, 0, SC::Output), Some(((0, 7), (4, 8))));
}
