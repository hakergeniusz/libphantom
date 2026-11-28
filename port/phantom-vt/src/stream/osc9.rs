// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/osc/parsers/osc9.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OSC 9 (iTerm2 notification / ConEmu extensions) (T-140 backfill).
//! Scalar-first 1:1 translation. The local `parse` takes the captured payload
//! after `9;`; upstream's explicit NUL sentinel is implicit here, so slices
//! `data[a .. data.len - 1]` map to `data[a..]`.

use super::osc_semantic_prompt::Action as PromptAction;

/// Mirrors upstream `osc.Command` variants produced by OSC 9.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    ConemuSleep {
        duration_ms: u16,
    },
    ConemuXtermEmulation {
        keyboard: Option<bool>,
        output: Option<bool>,
    },
    ConemuComment(String),
    SemanticPrompt(PromptAction),
    ShowDesktopNotification {
        title: String,
        body: String,
    },
    ConemuShowMessageBox(String),
    ConemuChangeTabTitle(ChangeTabTitle),
    ConemuProgressReport {
        state: ProgressState,
        progress: Option<u8>,
    },
    ConemuWaitInput,
    ConemuGuiMacro(String),
    ConemuRunProcess(String),
    ConemuOutputEnvironmentVariable(String),
    ReportPwd {
        value: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeTabTitle {
    Reset,
    Value(String),
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressState {
    Remove,
    Set,
    #[allow(non_camel_case_types)]
    Error,
    Indeterminate,
    Pause,
}

/// Mirrors `lib.parseInt` (src/lib/parse_int.zig): ASCII digits only, no
/// Zig-style `_` separators, no sign for unsigned types.
fn parse_u16(bytes: &[u8]) -> Option<u16> {
    if bytes.is_empty() {
        return None;
    }
    let mut value: u32 = 0;
    for &b in bytes {
        if !b.is_ascii_digit() {
            return None;
        }
        value = value.checked_mul(10)?.checked_add((b - b'0') as u32)?;
        if value > u16::MAX as u32 {
            return None;
        }
    }
    Some(value as u16)
}

fn s(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Parse an OSC 9 payload (everything after `9;`, terminator excluded).
/// Mirrors upstream `parse(parser, _)` including its `conemu:` fallthrough.
pub fn parse(data: &[u8]) -> Command {
    if !data.is_empty() {
        match data[0] {
            b'1' if data.len() >= 2 => match data[1] {
                b';' => {
                    // OSC 9;1 sleep. Invalid values default to 100 ms.
                    let duration_ms = parse_u16(&data[2..]).map(|n| n.min(10_000)).unwrap_or(100);
                    return Command::ConemuSleep { duration_ms };
                }
                b'0' => {
                    // OSC 9;10 xterm keyboard and output emulation.
                    if data.len() == 2 {
                        return Command::ConemuXtermEmulation {
                            keyboard: Some(true),
                            output: Some(true),
                        };
                    }
                    if data.len() >= 4 && data[2] == b';' {
                        let emulation = match data[3] {
                            b'0' => Command::ConemuXtermEmulation {
                                keyboard: Some(false),
                                output: Some(false),
                            },
                            b'1' => Command::ConemuXtermEmulation {
                                keyboard: Some(true),
                                output: Some(true),
                            },
                            b'2' => Command::ConemuXtermEmulation {
                                keyboard: None,
                                output: Some(false),
                            },
                            b'3' => Command::ConemuXtermEmulation {
                                keyboard: None,
                                output: Some(true),
                            },
                            _ => return notification(data),
                        };
                        return emulation;
                    }
                }
                b'1' => {
                    // OSC 9;11 comment.
                    if data.len() >= 3 && data[2] == b';' {
                        return Command::ConemuComment(s(&data[3..]));
                    }
                }
                b'2' => {
                    // OSC 9;12 mark prompt start.
                    return Command::SemanticPrompt(PromptAction::FreshLineNewPrompt);
                }
                _ => {}
            },
            b'2' if data.len() >= 2 && data[1] == b';' => {
                // OSC 9;2 show message box.
                return Command::ConemuShowMessageBox(s(&data[2..]));
            }
            b'3' if data.len() >= 2 && data[1] == b';' => {
                // OSC 9;3 change tab title.
                return if data.len() == 2 {
                    Command::ConemuChangeTabTitle(ChangeTabTitle::Reset)
                } else {
                    Command::ConemuChangeTabTitle(ChangeTabTitle::Value(s(&data[2..])))
                };
            }
            b'4' if data.len() >= 3 && data[1] == b';' => {
                // OSC 9;4 progress report.
                let state = match data[2] {
                    b'0' => ProgressState::Remove,
                    b'1' => ProgressState::Set,
                    b'2' => ProgressState::Error,
                    b'3' => ProgressState::Indeterminate,
                    b'4' => ProgressState::Pause,
                    _ => return notification(data),
                };
                let mut progress = None;
                match state {
                    ProgressState::Set | ProgressState::Error | ProgressState::Pause => {
                        if data.len() >= 4 && data[3] == b';' {
                            if let Some(n) = parse_u16(&data[4..]) {
                                progress = Some(n.min(100) as u8);
                            }
                        }
                    }
                    ProgressState::Remove | ProgressState::Indeterminate => {}
                }
                return Command::ConemuProgressReport { state, progress };
            }
            b'5' => {
                // OSC 9;5 wait for input: trailing characters are ignored.
                return Command::ConemuWaitInput;
            }
            b'6' if data.len() >= 2 && data[1] == b';' => {
                return Command::ConemuGuiMacro(s(&data[2..]));
            }
            b'7' if data.len() >= 2 && data[1] == b';' => {
                return Command::ConemuRunProcess(s(&data[2..]));
            }
            b'8' if data.len() >= 2 && data[1] == b';' => {
                return Command::ConemuOutputEnvironmentVariable(s(&data[2..]));
            }
            b'9' if data.len() >= 2 && data[1] == b';' => {
                return Command::ReportPwd {
                    value: s(&data[2..]),
                };
            }
            _ => {}
        }
    }
    notification(data)
}

fn notification(data: &[u8]) -> Command {
    Command::ShowDesktopNotification {
        title: String::new(),
        body: s(data),
    }
}

/// Local equivalent of feeding `9;...` to `osc.Parser` then `end('\x1b')`.
fn p(input: &str) -> Command {
    parse(input.strip_prefix("9;").expect("OSC 9 prefix").as_bytes())
}

// upstream test: "OSC 9: numeric fields reject digit separators"
#[test]
fn osc_9_numeric_fields_reject_digit_separators() {
    assert_eq!(
        p("9;1;4_2"),
        Command::ConemuSleep { duration_ms: 100 }
    );
    assert_eq!(
        p("9;4;1;4_2"),
        Command::ConemuProgressReport {
            state: ProgressState::Set,
            progress: None,
        }
    );
}

// upstream test: "OSC 9: show desktop notification"
#[test]
fn osc_9_show_desktop_notification() {
    assert_eq!(
        p("9;Hello world"),
        Command::ShowDesktopNotification {
            title: String::new(),
            body: "Hello world".to_string(),
        }
    );
}

// upstream test: "OSC 9: show single character desktop notification"
#[test]
fn osc_9_show_single_character_desktop_notification() {
    assert_eq!(
        p("9;H"),
        Command::ShowDesktopNotification {
            title: String::new(),
            body: "H".to_string(),
        }
    );
}

// upstream test: "OSC 9;1: ConEmu sleep"
#[test]
fn osc_9_1_conemu_sleep() {
    assert_eq!(p("9;1;420"), Command::ConemuSleep { duration_ms: 420 });
}

// upstream test: "OSC 9;1: ConEmu sleep with no value default to 100ms"
#[test]
fn osc_9_1_conemu_sleep_with_no_value_default_to_100ms() {
    assert_eq!(p("9;1;"), Command::ConemuSleep { duration_ms: 100 });
}

// upstream test: "OSC 9;1: conemu sleep cannot exceed 10000ms"
#[test]
fn osc_9_1_conemu_sleep_cannot_exceed_10000ms() {
    assert_eq!(p("9;1;12345"), Command::ConemuSleep { duration_ms: 10000 });
}

// upstream test: "OSC 9;1: conemu sleep invalid input"
#[test]
fn osc_9_1_conemu_sleep_invalid_input() {
    assert_eq!(p("9;1;foo"), Command::ConemuSleep { duration_ms: 100 });
}

// upstream test: "OSC 9;1: conemu sleep -> desktop notification 1"
#[test]
fn osc_9_1_conemu_sleep_to_desktop_notification_1() {
    assert_eq!(
        p("9;1"),
        Command::ShowDesktopNotification {
            title: String::new(),
            body: "1".to_string(),
        }
    );
}

// upstream test: "OSC 9;1: conemu sleep -> desktop notification 2"
#[test]
fn osc_9_1_conemu_sleep_to_desktop_notification_2() {
    assert_eq!(
        p("9;1a"),
        Command::ShowDesktopNotification {
            title: String::new(),
            body: "1a".to_string(),
        }
    );
}

// upstream test: "OSC 9;2: ConEmu message box"
#[test]
fn osc_9_2_conemu_message_box() {
    assert_eq!(
        p("9;2;hello world"),
        Command::ConemuShowMessageBox("hello world".to_string())
    );
}

// upstream test: "OSC 9;2: ConEmu message box invalid input"
#[test]
fn osc_9_2_conemu_message_box_invalid_input() {
    assert_eq!(
        p("9;2"),
        Command::ShowDesktopNotification {
            title: String::new(),
            body: "2".to_string(),
        }
    );
}

// upstream test: "OSC 9;2: ConEmu message box empty message"
#[test]
fn osc_9_2_conemu_message_box_empty_message() {
    assert_eq!(p("9;2;"), Command::ConemuShowMessageBox(String::new()));
}

// upstream test: "OSC 9;2: ConEmu message box spaces only message"
#[test]
fn osc_9_2_conemu_message_box_spaces_only_message() {
    assert_eq!(
        p("9;2;   "),
        Command::ConemuShowMessageBox("   ".to_string())
    );
}

// upstream test: "OSC 9;2: message box -> desktop notification 1"
#[test]
fn osc_9_2_message_box_to_desktop_notification_1() {
    assert_eq!(
        p("9;2"),
        Command::ShowDesktopNotification {
            title: String::new(),
            body: "2".to_string(),
        }
    );
}

// upstream test: "OSC 9;2: message box -> desktop notification 2"
#[test]
fn osc_9_2_message_box_to_desktop_notification_2() {
    assert_eq!(
        p("9;2a"),
        Command::ShowDesktopNotification {
            title: String::new(),
            body: "2a".to_string(),
        }
    );
}

// upstream test: "OSC 9;3: ConEmu change tab title"
#[test]
fn osc_9_3_conemu_change_tab_title() {
    assert_eq!(
        p("9;3;foo bar"),
        Command::ConemuChangeTabTitle(ChangeTabTitle::Value("foo bar".to_string()))
    );
}

// upstream test: "OSC 9;3: ConEmu change tab title reset"
#[test]
fn osc_9_3_conemu_change_tab_title_reset() {
    assert_eq!(
        p("9;3;"),
        Command::ConemuChangeTabTitle(ChangeTabTitle::Reset)
    );
}

// upstream test: "OSC 9;3: ConEmu change tab title spaces only"
#[test]
fn osc_9_3_conemu_change_tab_title_spaces_only() {
    assert_eq!(
        p("9;3;   "),
        Command::ConemuChangeTabTitle(ChangeTabTitle::Value("   ".to_string()))
    );
}

// upstream test: "OSC 9;3: change tab title -> desktop notification 1"
#[test]
fn osc_9_3_change_tab_title_to_desktop_notification_1() {
    assert_eq!(
        p("9;3"),
        Command::ShowDesktopNotification {
            title: String::new(),
            body: "3".to_string(),
        }
    );
}

// upstream test: "OSC 9;3: message box -> desktop notification 2"
#[test]
fn osc_9_3_message_box_to_desktop_notification_2() {
    assert_eq!(
        p("9;3a"),
        Command::ShowDesktopNotification {
            title: String::new(),
            body: "3a".to_string(),
        }
    );
}

fn progress(state: ProgressState, value: Option<u8>) -> Command {
    Command::ConemuProgressReport { state, progress: value }
}

fn notification_for(body: &str) -> Command {
    Command::ShowDesktopNotification {
        title: String::new(),
        body: body.to_string(),
    }
}

// upstream test: "OSC 9;4: ConEmu progress set"
#[test]
fn osc_9_4_conemu_progress_set() {
    assert_eq!(p("9;4;1;100"), progress(ProgressState::Set, Some(100)));
}

// upstream test: "OSC 9;4: ConEmu progress set overflow"
#[test]
fn osc_9_4_conemu_progress_set_overflow() {
    assert_eq!(p("9;4;1;900"), progress(ProgressState::Set, Some(100)));
}

// upstream test: "OSC 9;4: ConEmu progress set single digit"
#[test]
fn osc_9_4_conemu_progress_set_single_digit() {
    assert_eq!(p("9;4;1;9"), progress(ProgressState::Set, Some(9)));
}

// upstream test: "OSC 9;4: ConEmu progress set double digit"
#[test]
fn osc_9_4_conemu_progress_set_double_digit() {
    assert_eq!(p("9;4;1;94"), progress(ProgressState::Set, Some(94)));
}

// upstream test: "OSC 9;4: ConEmu progress set extra semicolon ignored"
#[test]
fn osc_9_4_conemu_progress_set_extra_semicolon_ignored() {
    assert_eq!(p("9;4;1;100"), progress(ProgressState::Set, Some(100)));
}

// upstream test: "OSC 9;4: ConEmu progress remove with no progress"
#[test]
fn osc_9_4_conemu_progress_remove_with_no_progress() {
    assert_eq!(p("9;4;0;"), progress(ProgressState::Remove, None));
}

// upstream test: "OSC 9;4: ConEmu progress remove with double semicolon"
#[test]
fn osc_9_4_conemu_progress_remove_with_double_semicolon() {
    assert_eq!(p("9;4;0;;"), progress(ProgressState::Remove, None));
}

// upstream test: "OSC 9;4: ConEmu progress remove ignores progress"
#[test]
fn osc_9_4_conemu_progress_remove_ignores_progress() {
    assert_eq!(p("9;4;0;100"), progress(ProgressState::Remove, None));
}

// upstream test: "OSC 9;4: ConEmu progress remove extra semicolon"
#[test]
fn osc_9_4_conemu_progress_remove_extra_semicolon() {
    assert_eq!(p("9;4;0;100;"), progress(ProgressState::Remove, None));
}

// upstream test: "OSC 9;4: ConEmu progress error"
#[test]
fn osc_9_4_conemu_progress_error() {
    assert_eq!(p("9;4;2"), progress(ProgressState::Error, None));
}

// upstream test: "OSC 9;4: ConEmu progress error with progress"
#[test]
fn osc_9_4_conemu_progress_error_with_progress() {
    assert_eq!(p("9;4;2;100"), progress(ProgressState::Error, Some(100)));
}

// upstream test: "OSC 9;4: progress pause"
#[test]
fn osc_9_4_progress_pause() {
    assert_eq!(p("9;4;4"), progress(ProgressState::Pause, None));
}

// upstream test: "OSC 9;4: ConEmu progress pause with progress"
#[test]
fn osc_9_4_conemu_progress_pause_with_progress() {
    assert_eq!(p("9;4;4;100"), progress(ProgressState::Pause, Some(100)));
}

// upstream test: "OSC 9;4: progress -> desktop notification 1"
#[test]
fn osc_9_4_progress_to_desktop_notification_1() {
    assert_eq!(p("9;4"), notification_for("4"));
}

// upstream test: "OSC 9;4: progress -> desktop notification 2"
#[test]
fn osc_9_4_progress_to_desktop_notification_2() {
    assert_eq!(p("9;4;"), notification_for("4;"));
}

// upstream test: "OSC 9;4: progress -> desktop notification 3"
#[test]
fn osc_9_4_progress_to_desktop_notification_3() {
    assert_eq!(p("9;4;5"), notification_for("4;5"));
}

// upstream test: "OSC 9;4: progress -> desktop notification 4"
#[test]
fn osc_9_4_progress_to_desktop_notification_4() {
    assert_eq!(p("9;4;5a"), notification_for("4;5a"));
}

// upstream test: "OSC 9;5: ConEmu wait input"
#[test]
fn osc_9_5_conemu_wait_input() {
    assert_eq!(p("9;5"), Command::ConemuWaitInput);
}

// upstream test: "OSC 9;5: ConEmu wait ignores trailing characters"
#[test]
fn osc_9_5_conemu_wait_ignores_trailing_characters() {
    assert_eq!(p("9;5;foo"), Command::ConemuWaitInput);
}

// upstream test: "OSC: 9;6: ConEmu guimacro 1"
#[test]
fn osc_9_6_conemu_guimacro_1() {
    assert_eq!(p("9;6;a"), Command::ConemuGuiMacro("a".to_string()));
}

// upstream test: "OSC: 9;6: ConEmu guimacro 2"
#[test]
fn osc_9_6_conemu_guimacro_2() {
    assert_eq!(p("9;6;ab"), Command::ConemuGuiMacro("ab".to_string()));
}

// upstream test: "OSC: 9;6: ConEmu guimacro 3 incomplete -> desktop notification"
#[test]
fn osc_9_6_conemu_guimacro_3_incomplete_to_desktop_notification() {
    assert_eq!(p("9;6"), notification_for("6"));
}

// upstream test: "OSC: 9;7: ConEmu run process 1"
#[test]
fn osc_9_7_conemu_run_process_1() {
    assert_eq!(p("9;7;ab"), Command::ConemuRunProcess("ab".to_string()));
}

// upstream test: "OSC: 9;7: ConEmu run process 2"
#[test]
fn osc_9_7_conemu_run_process_2() {
    assert_eq!(p("9;7;"), Command::ConemuRunProcess(String::new()));
}

// upstream test: "OSC: 9;7: ConEmu run process incomplete -> desktop notification"
#[test]
fn osc_9_7_conemu_run_process_incomplete_to_desktop_notification() {
    assert_eq!(p("9;7"), notification_for("7"));
}

// upstream test: "OSC: 9;8: ConEmu output environment variable 1"
#[test]
fn osc_9_8_conemu_output_environment_variable_1() {
    assert_eq!(
        p("9;8;ab"),
        Command::ConemuOutputEnvironmentVariable("ab".to_string())
    );
}

// upstream test: "OSC: 9;8: ConEmu output environment variable 2"
#[test]
fn osc_9_8_conemu_output_environment_variable_2() {
    assert_eq!(
        p("9;8;"),
        Command::ConemuOutputEnvironmentVariable(String::new())
    );
}

// upstream test: "OSC: 9;8: ConEmu output environment variable incomplete -> desktop notification"
#[test]
fn osc_9_8_conemu_output_environment_variable_incomplete_to_desktop_notification() {
    assert_eq!(p("9;8"), notification_for("8"));
}

// upstream test: "OSC: 9;9: ConEmu set current working directory"
#[test]
fn osc_9_9_conemu_set_current_working_directory() {
    assert_eq!(
        p("9;9;ab"),
        Command::ReportPwd {
            value: "ab".to_string(),
        }
    );
}

// upstream test: "OSC: 9;9: ConEmu set current working directory incomplete -> desktop notification"
#[test]
fn osc_9_9_conemu_set_current_working_directory_incomplete_to_desktop_notification() {
    assert_eq!(p("9;9"), notification_for("9"));
}

// upstream test: "OSC: 9;10: ConEmu xterm keyboard and output emulation 1"
#[test]
fn osc_9_10_conemu_xterm_keyboard_and_output_emulation_1() {
    assert_eq!(
        p("9;10"),
        Command::ConemuXtermEmulation {
            keyboard: Some(true),
            output: Some(true),
        }
    );
}

// upstream test: "OSC: 9;10: ConEmu xterm keyboard and output emulation 2"
#[test]
fn osc_9_10_conemu_xterm_keyboard_and_output_emulation_2() {
    assert_eq!(
        p("9;10;0"),
        Command::ConemuXtermEmulation {
            keyboard: Some(false),
            output: Some(false),
        }
    );
}

// upstream test: "OSC: 9;10: ConEmu xterm keyboard and output emulation 3"
#[test]
fn osc_9_10_conemu_xterm_keyboard_and_output_emulation_3() {
    assert_eq!(
        p("9;10;1"),
        Command::ConemuXtermEmulation {
            keyboard: Some(true),
            output: Some(true),
        }
    );
}

// upstream test: "OSC: 9;10: ConEmu xterm keyboard and output emulation 4"
#[test]
fn osc_9_10_conemu_xterm_keyboard_and_output_emulation_4() {
    assert_eq!(
        p("9;10;2"),
        Command::ConemuXtermEmulation {
            keyboard: None,
            output: Some(false),
        }
    );
}

// upstream test: "OSC: 9;10: ConEmu xterm keyboard and output emulation 5"
#[test]
fn osc_9_10_conemu_xterm_keyboard_and_output_emulation_5() {
    assert_eq!(
        p("9;10;3"),
        Command::ConemuXtermEmulation {
            keyboard: None,
            output: Some(true),
        }
    );
}

// upstream test: "OSC: 9;10: ConEmu xterm keyboard and output emulation 6"
#[test]
fn osc_9_10_conemu_xterm_keyboard_and_output_emulation_6() {
    assert_eq!(p("9;10;4"), notification_for("10;4"));
}

// upstream test: "OSC: 9;10: ConEmu xterm keyboard and output emulation 7"
#[test]
fn osc_9_10_conemu_xterm_keyboard_and_output_emulation_7() {
    assert_eq!(p("9;10;"), notification_for("10;"));
}

// upstream test: "OSC: 9;10: ConEmu xterm keyboard and output emulation 8"
#[test]
fn osc_9_10_conemu_xterm_keyboard_and_output_emulation_8() {
    assert_eq!(p("9;10;abc"), notification_for("10;abc"));
}

// upstream test: "OSC: 9;11: ConEmu comment"
#[test]
fn osc_9_11_conemu_comment() {
    assert_eq!(p("9;11;ab"), Command::ConemuComment("ab".to_string()));
}

// upstream test: "OSC: 9;11: ConEmu comment incomplete -> desktop notification"
#[test]
fn osc_9_11_conemu_comment_incomplete_to_desktop_notification() {
    assert_eq!(p("9;11"), notification_for("11"));
}

// upstream test: "OSC: 9;12: ConEmu mark prompt start 1"
#[test]
fn osc_9_12_conemu_mark_prompt_start_1() {
    assert_eq!(
        p("9;12"),
        Command::SemanticPrompt(PromptAction::FreshLineNewPrompt)
    );
}

// upstream test: "OSC: 9;12: ConEmu mark prompt start 2"
#[test]
fn osc_9_12_conemu_mark_prompt_start_2() {
    assert_eq!(
        p("9;12;abc"),
        Command::SemanticPrompt(PromptAction::FreshLineNewPrompt)
    );
}
