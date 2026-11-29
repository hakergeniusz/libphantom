// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/PageList.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W8-S2a lane A: 1:1 ports of the PageList prompt-jump blocks.

use super::*;

fn list(cols: u16, rows: u16, max: usize) -> PageList {
    PageList::init(PageListOptions {
        cols, rows, max_size: Some(max), ..Default::default()
    }).expect("page list")
}
fn screen_y(s: &PageList) -> Option<u32> {
    match s.pointFromPin(PointTag::Screen, s.topLeft(PointTag::Viewport)) {
        Some(Point::Screen(c)) => Some(c.y),
        _ => None,
    }
}

// upstream test: "PageList: jump zero prompts" (11761)
#[test]
fn PageList_jump_zero_prompts() {
    let mut s = list(5, 3, 4096);
    s.growRows(3);
    s.pages[0].rows[1].setSemanticPrompt(1);
    s.pages[0].rows[5].setSemanticPrompt(1);
    s.scroll(Scroll::DeltaPrompt(0));
    assert_eq!(s.viewport, Viewport::Active);
    assert_eq!(s.scrollbar(), Scrollbar { total: s.total_rows, offset: s.total_rows - s.opts.rows as usize, size: s.opts.rows as usize });
}

// upstream test: "PageList: jump minimum prompt delta" (11789)
#[test]
fn PageList_jump_minimum_prompt_delta() {
    let mut s = list(10, 3, 0);
    s.scroll(Scroll::DeltaPrompt(isize::MIN));
    assert_eq!(s.viewport, Viewport::Active);
}

// upstream test: "Screen: jump back one prompt" (11799)
#[test]
fn Screen_jump_back_one_prompt() {
    let mut s = list(5, 3, 4096);
    s.growRows(3);
    s.pages[0].rows[1].setSemanticPrompt(1);
    s.pages[0].rows[5].setSemanticPrompt(1);
    s.scroll(Scroll::DeltaPrompt(-1));
    assert_eq!(s.viewport, Viewport::Pin);
    assert_eq!(screen_y(&s), Some(1));
    assert_eq!(s.scrollbar(), Scrollbar { total: s.total_rows, offset: 1, size: s.opts.rows as usize });
    s.scroll(Scroll::DeltaPrompt(-1));
    assert_eq!(screen_y(&s), Some(1));
    s.scroll(Scroll::DeltaPrompt(1));
    assert_eq!(s.viewport, Viewport::Active);
    assert_eq!(s.scrollbar(), Scrollbar { total: s.total_rows, offset: s.total_rows - s.opts.rows as usize, size: s.opts.rows as usize });
    s.scroll(Scroll::DeltaPrompt(1));
    assert_eq!(s.viewport, Viewport::Active);
}

// upstream test: "Screen: jump forward prompt skips multiline continuation" (11868)
#[test]
fn Screen_jump_forward_prompt_skips_multiline_continuation() {
    let mut s = list(5, 3, 4096);
    s.growRows(7);
    s.pages[0].rows[1].setSemanticPrompt(1);
    s.pages[0].rows[2].setSemanticPrompt(2);
    s.pages[0].rows[3].setSemanticPrompt(2);
    s.pages[0].rows[6].setSemanticPrompt(1);
    s.scroll(Scroll::ToRow(1));
    s.scroll(Scroll::DeltaPrompt(1));
    assert_eq!(s.viewport, Viewport::Pin);
    assert_eq!(screen_y(&s), Some(6));
    s.scroll(Scroll::ToRow(2));
    s.scroll(Scroll::DeltaPrompt(1));
    assert_eq!(s.viewport, Viewport::Pin);
    assert_eq!(screen_y(&s), Some(6));
}