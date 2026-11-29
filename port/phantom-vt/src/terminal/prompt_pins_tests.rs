// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W8-S2a lane A: 1:1 ports of the Terminal.zig cursorIsAtPrompt blocks,
//! unlocked by the screen/page semantic-prompt seams.

use crate::terminal::{Options, Terminal};
use crate::stream::{Mode, ModeState};
use crate::stream::SemanticPromptEvent;
use crate::stream::SemanticPromptKind;

fn terminal(cols: u16, rows: u16) -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options { cols, rows, default_modes: state.values,
                             ..Options::default() }).expect("non-zero dimensions")
}
fn prompt(kind: SemanticPromptKind) -> SemanticPromptEvent {
    SemanticPromptEvent { kind, prompt_kind: crate::stream::SemanticPromptPromptKind::Primary,
        exit_code: None, command: String::new(), err: String::new() }
}

// upstream test: "Terminal: cursorIsAtPrompt" (18330)
#[test]
fn Terminal_cursorIsAtPrompt() {
    let mut t = terminal(10, 3);
    assert!(!t.cursorIsAtPrompt());
    t.semanticPrompt(&prompt(SemanticPromptKind::PromptStart)).expect("prompt start");
    assert!(t.cursorIsAtPrompt());
    for c in "$ ".bytes() { t.print(c as u32).expect("print"); }
    t.semanticPrompt(&prompt(SemanticPromptKind::InputStart)).expect("input start");
    assert!(t.cursorIsAtPrompt());
    for c in "ls".bytes() { t.print(c as u32).expect("print"); }
    t.semanticPrompt(&prompt(SemanticPromptKind::OutputStart)).expect("output start");
    assert!(t.cursorIsAtPrompt());
    t.linefeed().expect("linefeed");
    assert!(!t.cursorIsAtPrompt());
    t.linefeed().expect("linefeed");
    t.semanticPrompt(&prompt(SemanticPromptKind::PromptStart)).expect("prompt start");
    assert!(t.cursorIsAtPrompt());
}

// upstream test: "Terminal: cursorIsAtPrompt alternate screen" (18360)
#[test]
fn Terminal_cursorIsAtPrompt_alternate_screen() {
    let mut t = terminal(3, 2);
    assert!(!t.cursorIsAtPrompt());
    t.semanticPrompt(&prompt(SemanticPromptKind::PromptStart)).expect("prompt start");
    assert!(t.cursorIsAtPrompt());
    t.switchScreenMode(crate::terminal::SwitchScreenMode::Mode47, true).expect("switch screen");
    assert!(!t.cursorIsAtPrompt());
    t.semanticPrompt(&prompt(SemanticPromptKind::PromptStart)).expect("prompt start");
    assert!(!t.cursorIsAtPrompt());
}