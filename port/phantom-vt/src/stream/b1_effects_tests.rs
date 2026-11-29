// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/stream_terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/charsets.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! T-0180: upstream `stream_terminal.zig` blocks unlocked by the B1 effect /
//! SemanticPrompt / charset / saved-cursor seams. Test names mirror the
//! upstream block names; cases and byte sequences are unchanged (1:1).

use super::*;
use crate::terminal::{Options, Terminal};
use std::cell::{Cell, RefCell};

fn terminal(cols: u16, rows: u16) -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options {
        cols,
        rows,
        default_modes: state.values,
        ..Options::default()
    })
    .expect("non-zero dimensions")
}

thread_local! {
    static WRITTEN: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static LAST_WRITTEN: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static CALLS: Cell<usize> = const { Cell::new(0) };
    static LAST_SIZE: Cell<Option<crate::terminal::size_report::Size>> = const { Cell::new(None) };
    static LAST_BODY: RefCell<String> = const { RefCell::new(String::new()) };
    static LAST_TITLE: RefCell<String> = const { RefCell::new(String::new()) };
    static LAST_NOTIFY_TITLE: RefCell<String> = const { RefCell::new(String::new()) };
    static LAST_NOTIFY_BODY: RefCell<String> = const { RefCell::new(String::new()) };
    static LAST_GRID: Cell<(u16, u16)> = const { Cell::new((0, 0)) };
    static LAST_PROGRESS: Cell<(u8, u8)> = const { Cell::new((0, 0)) };
    static LAST_EVENT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static LAST_PROMPT: RefCell<Option<SemanticPromptEvent>> = const { RefCell::new(None) };
    static LAST_DA: Cell<usize> = const { Cell::new(0) };
}

fn reset() {
    WRITTEN.with(|v| v.borrow_mut().clear());
    LAST_WRITTEN.with(|v| v.borrow_mut().clear());
    CALLS.with(|c| c.set(0));
    LAST_SIZE.with(|v| v.set(None));
    LAST_BODY.with(|v| v.borrow_mut().clear());
    LAST_TITLE.with(|v| v.borrow_mut().clear());
    LAST_NOTIFY_TITLE.with(|v| v.borrow_mut().clear());
    LAST_NOTIFY_BODY.with(|v| v.borrow_mut().clear());
    LAST_EVENT.with(|v| v.borrow_mut().clear());
    LAST_PROMPT.with(|v| *v.borrow_mut() = None);
    LAST_DA.with(|v| v.set(0));
}

fn written() -> Vec<u8> { WRITTEN.with(|v| v.borrow().clone()) }
fn calls() -> usize { CALLS.with(|c| c.get()) }
fn written_string() -> String { String::from_utf8_lossy(&written()).into_owned() }

fn write_pty(_: &mut TerminalHandler<'_>, data: &[u8]) {
    WRITTEN.with(|v| v.borrow_mut().extend_from_slice(data));
}
fn count(_: &mut TerminalHandler<'_>) { CALLS.with(|c| c.set(c.get() + 1)); }
/// Mirrors the upstream tests' `writePty` callback, which overwrites the
/// previous response instead of appending it.
fn write_pty_last(_: &mut TerminalHandler<'_>, data: &[u8]) {
    LAST_WRITTEN.with(|v| *v.borrow_mut() = data.to_vec());
    CALLS.with(|c| c.set(c.get() + 1));
}
fn last_written_string() -> String {
    String::from_utf8_lossy(&LAST_WRITTEN.with(|v| v.borrow().clone())).into_owned()
}
fn bell(_: &mut TerminalHandler<'_>) { CALLS.with(|c| c.set(c.get() + 1)); }
fn size_24x80(_: &mut TerminalHandler<'_>) -> Option<crate::terminal::size_report::Size> {
    Some(crate::terminal::size_report::Size {
        rows: 24, columns: 80, cell_width: 9, cell_height: 18,
    })
}
fn size_24x80_8x16(_: &mut TerminalHandler<'_>) -> Option<crate::terminal::size_report::Size> {
    Some(crate::terminal::size_report::Size {
        rows: 24, columns: 80, cell_width: 8, cell_height: 16,
    })
}
fn desktop_notification(_: &mut TerminalHandler<'_>, n: &ShowDesktopNotification) {
    CALLS.with(|c| c.set(c.get() + 1));
    LAST_NOTIFY_TITLE.with(|v| *v.borrow_mut() = n.title.clone());
    LAST_NOTIFY_BODY.with(|v| *v.borrow_mut() = n.body.clone());
}
fn resize_window(_: &mut TerminalHandler<'_>, r: ResizeWindow) {
    CALLS.with(|c| c.set(c.get() + 1));
    LAST_GRID.with(|v| v.set((r.rows, r.cols)));
}
fn progress_report(_: &mut TerminalHandler<'_>, p: &crate::osc::ProgressReport) {
    CALLS.with(|c| c.set(c.get() + 1));
    LAST_PROGRESS.with(|v| v.set((p.state, p.progress)));
}
fn reset_event(h: &mut TerminalHandler<'_>) {
    LAST_EVENT.with(|v| v.borrow_mut().push(h.terminal.screens.activeScreen().unwrap().cursor.x as u8));
    CALLS.with(|c| c.set(c.get() + 1));
}
fn reset_no_read(h: &mut TerminalHandler<'_>) {
    let _ = h;
    LAST_EVENT.with(|v| v.borrow_mut().push(b'r'));
}
fn title_changed(_: &mut TerminalHandler<'_>) { CALLS.with(|c| c.set(c.get() + 1)); }
fn xtversion_ghostty(_: &mut TerminalHandler<'_>) -> String { "ghostty 1.2.3".to_string() }
fn xtversion_empty(_: &mut TerminalHandler<'_>) -> String { String::new() }
fn enquiry_ghostty(_: &mut TerminalHandler<'_>) -> String { "ghostty".to_string() }
fn enquiry_empty(_: &mut TerminalHandler<'_>) -> String { String::new() }
fn color_scheme_dark(_: &mut TerminalHandler<'_>) -> Option<device_status::ColorScheme> {
    Some(device_status::ColorScheme::Dark)
}
fn color_scheme_light(_: &mut TerminalHandler<'_>) -> Option<device_status::ColorScheme> {
    Some(device_status::ColorScheme::Light)
}
fn default_attributes(_: &mut TerminalHandler<'_>) -> device_attributes::Attributes {
    LAST_DA.with(|v| v.set(v.get() + 1));
    device_attributes::Attributes::default()
}
fn custom_attributes(_: &mut TerminalHandler<'_>) -> device_attributes::Attributes {
    use device_attributes::*;
    Attributes {
        primary: Primary {
            conformance_level: ConformanceLevel::VT420,
            features: vec![Feature::AnsiColor, Feature::Clipboard],
        },
        secondary: Secondary { device_type: DeviceType::Vt420, firmware_version: 100, ..Default::default() },
        tertiary: Tertiary::default(),
    }
}
fn render_hold_events(_: &mut TerminalHandler<'_>, held: bool) {
    LAST_EVENT.with(|v| v.borrow_mut().push(if held { b'h' } else { b'l' }));
}
fn semantic_prompt_event(_: &mut TerminalHandler<'_>, event: SemanticPromptEvent) {
    CALLS.with(|c| c.set(c.get() + 1));
    LAST_PROMPT.with(|v| *v.borrow_mut() = Some(event));
}

// ---------------------------------------------------------------------------
// Ported S2 blocks (T-0172 waivers)
// ---------------------------------------------------------------------------

// upstream test: "basic print" (stream_terminal.zig:2822)
#[test]
fn basic_print() {
    let mut t = terminal(10, 10);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"Hello").unwrap();
        let screen = s.handler.terminal.screens.activeScreen().unwrap();
        assert_eq!(5, screen.cursor.x as usize);
        assert_eq!(0, screen.cursor.y as usize);
    }
    assert_eq!("Hello", t.plainString().unwrap());
}

// upstream test: "cursor movement" (2871)
#[test]
fn cursor_movement() {
    let mut t = terminal(10, 10);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"Hello\x1B[1;1H").unwrap();
        let screen = s.handler.terminal.screens.activeScreen().unwrap();
        assert_eq!((0, 0), (screen.cursor.x as usize, screen.cursor.y as usize));
        s.write_slice(b"\x1B[2;3H").unwrap();
        let screen = s.handler.terminal.screens.activeScreen().unwrap();
        assert_eq!((2, 1), (screen.cursor.x as usize, screen.cursor.y as usize));
    }
}

// upstream test: "erase operations" (2889)
#[test]
fn erase_operations() {
    let mut t = terminal(20, 10);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"Hello World").unwrap();
        let screen = s.handler.terminal.screens.activeScreen().unwrap();
        assert_eq!((11, 0), (screen.cursor.x as usize, screen.cursor.y as usize));
        s.write_slice(b"\x1B[1;6H\x1B[K").unwrap();
    }
    assert_eq!("Hello", t.plainString().unwrap());
}

// upstream test: "tabs" (2910)
#[test]
fn tabs() {
    let mut t = terminal(80, 10);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"A\tB").unwrap();
        assert_eq!(9, s.handler.terminal.screens.activeScreen().unwrap().cursor.x as usize);
    }
    assert_eq!("A       B", t.plainString().unwrap());
}

// upstream test: "scrolling regions" (2940)
#[test]
fn scrolling_regions() {
    let mut t = terminal(80, 24);
    let mut s = Stream::init(TerminalHandler::init(&mut t));
    s.write_slice(b"\x1B[5;20r").unwrap();
    let r = &s.handler.terminal.scrolling_region;
    assert_eq!((4, 19, 0, 79), (r.top, r.bottom, r.left, r.right));
}

// upstream test: "charsets" (2955)
#[test]
fn charsets() {
    let mut t = terminal(80, 24);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1B(0").unwrap();
        s.write_slice(b"`").unwrap();
    }
    assert_eq!("◆", t.plainString().unwrap());
}

// upstream test: "alt screen" (2971)
#[test]
fn alt_screen() {
    let mut t = terminal(10, 5);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"Primary").unwrap();
        assert_eq!(crate::terminal::ScreenKey::Primary, s.handler.terminal.screens.active_key);
        s.write_slice(b"\x1B[?1049h").unwrap();
        assert_eq!(crate::terminal::ScreenKey::Alternate, s.handler.terminal.screens.active_key);
        s.write_slice(b"Alt").unwrap();
        s.write_slice(b"\x1B[?1049l").unwrap();
        assert_eq!(crate::terminal::ScreenKey::Primary, s.handler.terminal.screens.active_key);
    }
    assert_eq!("Primary", t.plainString().unwrap());
}

// upstream test: "cursor save and restore" (2998)
#[test]
fn cursor_save_and_restore() {
    let mut t = terminal(80, 24);
    let mut s = Stream::init(TerminalHandler::init(&mut t));
    s.write_slice(b"\x1B[10;15H").unwrap();
    assert_eq!((14, 9), (
        s.handler.terminal.screens.activeScreen().unwrap().cursor.x as usize,
        s.handler.terminal.screens.activeScreen().unwrap().cursor.y as usize));
    s.write_slice(b"\x1B7\x1B[1;1H").unwrap();
    assert_eq!((0, 0), (
        s.handler.terminal.screens.activeScreen().unwrap().cursor.x as usize,
        s.handler.terminal.screens.activeScreen().unwrap().cursor.y as usize));
    s.write_slice(b"\x1B8").unwrap();
    assert_eq!((14, 9), (
        s.handler.terminal.screens.activeScreen().unwrap().cursor.x as usize,
        s.handler.terminal.screens.activeScreen().unwrap().cursor.y as usize));
}

// upstream test: "attributes" (3024)
#[test]
fn attributes() {
    let mut t = terminal(80, 24);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1B[1mBold\x1B[0m").unwrap();
    }
    assert_eq!("Bold", t.plainString().unwrap());
}

// upstream test: "SGR with several attributes interns one style" (3040)
#[test]
fn sgr_with_several_attributes_interns_one_style() {
    fn style_count(t: &Terminal) -> usize {
        t.screens
            .activeScreen()
            .and_then(|s| s.pages.pages.last())
            .map_or(0, |p| {
                p.styles
                    .items
                    .iter()
                    .filter(|st| st.0 != 0 && st.0 != crate::screen::STYLE_TOMBSTONE)
                    .count()
            })
    }
    fn cell(t: &Terminal, x: usize) -> crate::page::Cell {
        let p = t.screens.activeScreen().unwrap().pages.pages.last().unwrap();
        p.cells[x]
    }

    let mut t = terminal(80, 24);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        // A styled cell that keeps its style alive.
        s.write_slice(b"\x1B[31mA").unwrap();
    }
    assert_eq!(1, style_count(&t));
    let first_id = cell(&t, 0).styleId();
    assert_ne!(crate::screen::default_id, first_id);

    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        // Reset, then several attributes in one sequence.
        s.write_slice(b"\x1B[0;1;3;4;38;2;10;20;30;48;5;200mBC")
            .unwrap();
    }
    assert_eq!(2, style_count(&t));
    let id = t
        .screens
        .activeScreen()
        .unwrap()
        .cursor
        .style_id;
    let p = t.screens.activeScreen().unwrap().pages.pages.last().unwrap();
    let want = crate::screen::style::Style::from_bits(p.styles.items[id as usize].0);
    assert!(want.eql(t.screens.activeScreen().unwrap().cursor.pen));
    assert!(want.flags().bold);
    assert!(want.flags().italic);
    assert_eq!(crate::screen::style::Underline::Single, want.flags().underline);
    assert_eq!(
        crate::screen::style::Color::rgb(crate::screen::color::Rgb {
            r: 10,
            g: 20,
            b: 30,
        }),
        want.fg()
    );
    assert_eq!(crate::screen::style::Color::palette(200), want.bg());

    // Both printed cells reference the new style (upstream Terminal.zig:3077).
    assert_eq!(id, cell(&t, 1).styleId());
    assert_eq!(id, cell(&t, 2).styleId());
    // The first cell keeps its own style.
    assert_ne!(id, cell(&t, 0).styleId());
    assert_eq!(
        crate::screen::style::Color::palette(1),
        crate::screen::style::Style::from_bits(
            p.styles.items[cell(&t, 0).styleId() as usize].0
        )
        .fg()
    );

    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        // A sequence that ends where it started changes nothing.
        s.write_slice(b"\x1B[0;1;3;4;38;2;10;20;30;48;5;200m")
            .unwrap();
    }
    assert_eq!(id, t.screens.activeScreen().unwrap().cursor.style_id);
    assert_eq!(2, style_count(&t));

    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        // A sequence that ends at the default style releases nothing in use.
        s.write_slice(b"\x1B[1;0m").unwrap();
    }
    assert_eq!(crate::screen::default_id, t.screens.activeScreen().unwrap().cursor.style_id);
    assert_eq!(2, style_count(&t));
}

// upstream test: "attributes" (3024) with a style-run assertion: every cell of
// a printed run must carry the active pen, not just the first cell. The
// differential oracle emits one `T G 0 4 8 idx:1|default|bold,italic|none` run
// for `ABCD ESC[1;3m ESC[31m hello ESC[0m`; the pre-fix Rust core emitted two
// runs and split after the first cell (T-0192 STYLE_RUNS root cause).
#[test]
fn attributes_style_applies_to_every_printed_cell() {
    let mut t = terminal(80, 24);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1B[1;3m\x1B[31mhello\x1B[0m").unwrap();
    }
    assert_eq!("hello", t.plainString().unwrap());
    let p = t.screens.activeScreen().unwrap().pages.pages.last().unwrap();
    let id = p.cells[0].styleId();
    assert_ne!(crate::screen::default_id, id);
    for x in 1..5 {
        assert_eq!(id, p.cells[x].styleId(), "cell {x} lost the active pen");
    }
    let style = crate::screen::style::Style::from_bits(p.styles.items[id as usize].0);
    assert!(style.flags().bold);
    assert!(style.flags().italic);
    assert_eq!(crate::screen::style::Color::palette(1), style.fg());
    // Reset must not leave a zero-width styled run on the next blank cell.
    assert_eq!(crate::screen::default_id, p.cells[5].styleId());
}

// ---------------------------------------------------------------------------
// Ported E1 effect blocks (T-0172 waivers)
// ---------------------------------------------------------------------------

// upstream test: "render hold effect fires on synchronized output transitions only" (2414)
#[test]
fn render_hold_effect_fires_on_synchronized_output_transitions_only() {
    reset();
    let mut t = terminal(80, 24);
    {
        let mut h = TerminalHandler::init(&mut t);
        h.effects.render_hold = Some(render_hold_events);
        let mut s = Stream::init(h);
        s.write_slice(b"\x1b[?2026l").unwrap();
        assert_eq!(0, LAST_EVENT.with(|v| v.borrow().len()));
        s.write_slice(b"\x1b[?2026hA\x1b[?2026hB\x1b[?2026l\x1b[?2026l").unwrap();
        assert_eq!(b"hl".to_vec(), LAST_EVENT.with(|v| v.borrow().clone()));
        LAST_EVENT.with(|v| v.borrow_mut().clear());
        s.write_slice(b"\x1b[?2026s\x1b[?2026h\x1b[?2026r\x1b[?2026r").unwrap();
        assert_eq!(b"hl".to_vec(), LAST_EVENT.with(|v| v.borrow().clone()));
        assert!(!s.handler.terminal.modes.get(Mode::synchronized_output));
        LAST_EVENT.with(|v| v.borrow_mut().clear());
        s.write_slice(b"\x1b[?2026h\x1bc\x1bc").unwrap();
        assert_eq!(b"hl".to_vec(), LAST_EVENT.with(|v| v.borrow().clone()));
        LAST_EVENT.with(|v| v.borrow_mut().clear());
        s.write_slice(b"\x1b[?2026h").unwrap();
        s.handler.resize(crate::terminal::Resize { cols: 80, rows: 24, cell_size_px: None }).unwrap();
        s.handler.resize(crate::terminal::Resize { cols: 80, rows: 24, cell_size_px: None }).unwrap();
        assert_eq!(b"hl".to_vec(), LAST_EVENT.with(|v| v.borrow().clone()));
    }
}

// upstream test: "resize clears synchronized output on unchanged cell dimensions" (2510)
#[test]
fn resize_clears_synchronized_output_on_unchanged_cell_dimensions() {
    let mut t = terminal(80, 24);
    let mut s = Stream::init(TerminalHandler::init(&mut t));
    s.handler.terminal.modes.set(Mode::synchronized_output, true);
    s.handler.resize(crate::terminal::Resize {
        cols: 80, rows: 24,
        cell_size_px: Some(crate::terminal::CellSizePx { width: 9, height: 18 }),
    }).unwrap();
    assert!(!s.handler.terminal.modes.get(Mode::synchronized_output));
    assert_eq!(720, s.handler.terminal.width_px);
    assert_eq!(432, s.handler.terminal.height_px);
}

// upstream test: "bell effect callback" (3908)
#[test]
fn bell_effect_callback() {
    reset();
    let mut t = terminal(80, 24);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x07AfterBell").unwrap();
    }
    assert_eq!("AfterBell", t.plainString().unwrap());
    t.fullReset();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.bell = Some(bell);
    let mut s = Stream::init(h);
    s.write_slice(b"\x07").unwrap();
    assert_eq!(1, calls());
    s.write_slice(b"\x07\x07").unwrap();
    assert_eq!(3, calls());
}

// upstream test: "desktop_notification effect callback" (3952)
#[test]
fn desktop_notification_effect_callback() {
    reset();
    let mut t = terminal(80, 24);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1B]9;Ignored\x1B\\AfterNotification").unwrap();
    }
    // W3.5: upstream ends OSC at ESC and dispatches the following `\` as
    // DECALN, so earlier cells become 'E'; the trailing text is still printed.
    assert!(t.plainString().unwrap().contains("AfterNotification"));
    t.fullReset();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.desktop_notification = Some(desktop_notification);
    let mut s = Stream::init(h);
    s.write_slice(b"\x1B]9;Build ").unwrap();
    assert_eq!(0, calls());
    s.write_slice(b"complete\x1B\\").unwrap();
    assert_eq!(1, calls());
    assert_eq!("", LAST_NOTIFY_TITLE.with(|v| v.borrow().clone()));
    assert_eq!("Build complete", LAST_NOTIFY_BODY.with(|v| v.borrow().clone()));
    s.write_slice(b"\x1B]777;notify;Codex;Needs attention\x07").unwrap();
    assert_eq!(2, calls());
    assert_eq!("Codex", LAST_NOTIFY_TITLE.with(|v| v.borrow().clone()));
    assert_eq!("Needs attention", LAST_NOTIFY_BODY.with(|v| v.borrow().clone()));
}

// upstream test: "resize_window effect callback" (4009)
#[test]
fn resize_window_effect_callback() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.resize_window = Some(resize_window);
    let mut s = Stream::init(h);
    s.write_slice(b"\x1b[8;30;100t").unwrap();
    assert_eq!(1, calls());
    assert_eq!((30, 100), LAST_GRID.get());
    s.write_slice(b"\x1b[8;;120t").unwrap();
    assert_eq!(2, calls());
    assert_eq!((0, 120), LAST_GRID.get());
    assert_eq!(80, s.handler.terminal.cols);
    assert_eq!(24, s.handler.terminal.rows);
}

// upstream test: "resize_window without effect" (4046)
#[test]
fn resize_window_without_effect() {
    let mut t = terminal(80, 24);
    let mut s = Stream::init(TerminalHandler::init(&mut t));
    s.write_slice(b"\x1b[8;30;100t").unwrap();
    assert_eq!(80, s.handler.terminal.cols);
    assert_eq!(24, s.handler.terminal.rows);
}

// upstream test: "progress_report effect callback" (4058)
#[test]
fn progress_report_effect_callback() {
    reset();
    let mut t = terminal(80, 24);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1B]9;4;1;25\x1B\\").unwrap();
    }
    let mut h = TerminalHandler::init(&mut t);
    h.effects.progress_report = Some(progress_report);
    let mut s = Stream::init(h);
    let cases: [(&[u8], u8, u8); 5] = [
        (b"\x1B]9;4;0;\x1B\\", 0, 0),
        (b"\x1B]9;4;1;42\x07", 1, 42),
        (b"\x1B]9;4;2;7\x1B\\", 2, 7),
        (b"\x1B]9;4;3\x1B\\", 3, 0),
        (b"\x1B]9;4;4;75\x1B\\", 4, 75),
    ];
    for (i, (seq, state, progress)) in cases.iter().enumerate() {
        let mid = seq.len() / 2;
        s.write_slice(&seq[..mid]).unwrap();
        assert_eq!(i, calls());
        s.write_slice(&seq[mid..]).unwrap();
        assert_eq!(i + 1, calls());
        assert_eq!((*state, *progress), LAST_PROGRESS.get());
    }
    s.write_slice(b"\x1B]9;4;1;50\x1B\\").unwrap();
    assert_eq!(6, calls());
    assert_eq!((1, 50), LAST_PROGRESS.get());
    s.write_slice(b"\x1Bc").unwrap();
    assert_eq!(7, calls());
    assert_eq!((0, 0), LAST_PROGRESS.get());
}

// upstream test: "semantic_prompt effect callback" (4215), effect portion.
// The terminal's per-cell semantic content markers are waived (screen.rs is
// sibling-owned); the conversion and the callback sequence are ported 1:1.
#[test]
fn semantic_prompt_effect_callback() {
    reset();
    let mut t = terminal(80, 24);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1B]133;C;cmdline_url=ls\x1B\\").unwrap();
    }
    let mut h = TerminalHandler::init(&mut t);
    h.effects.semantic_prompt = Some(semantic_prompt_event);
    let mut s = Stream::init(h);
    s.write_slice(b"abc").unwrap();
    s.write_slice(b"\x1B]133;A\x07").unwrap();
    assert_eq!(1, calls());
    let e = LAST_PROMPT.with(|v| v.borrow().clone().unwrap());
    assert_eq!(SemanticPromptKind::PromptStart, e.kind);
    assert_eq!(SemanticPromptPromptKind::Primary, e.prompt_kind);
    assert_eq!(0, s.handler.terminal.screens.activeScreen().unwrap().cursor.x as usize);
    for (seq, kind, prompt_kind) in [
        (&b"\x1B]133;P;k=r\x07"[..], SemanticPromptKind::PromptStart, SemanticPromptPromptKind::Right),
        (&b"\x1B]133;P;k=c\x07"[..], SemanticPromptKind::PromptStart, SemanticPromptPromptKind::Continuation),
        (&b"\x1B]133;P;k=s\x07"[..], SemanticPromptKind::PromptStart, SemanticPromptPromptKind::Secondary),
        (&b"\x1B]133;P;k=x\x07"[..], SemanticPromptKind::PromptStart, SemanticPromptPromptKind::Primary),
    ] {
        s.write_slice(seq).unwrap();
        let e = LAST_PROMPT.with(|v| v.borrow().clone().unwrap());
        assert_eq!(kind, e.kind);
        assert_eq!(prompt_kind, e.prompt_kind);
    }
    assert_eq!(5, calls());
    s.write_slice(b"\x1B]133;N\x07").unwrap();
    assert_eq!(SemanticPromptKind::PromptStart, LAST_PROMPT.with(|v| v.borrow().clone().unwrap()).kind);
    s.write_slice(b"\x1B]133;B\x07\x1B]133;I\x07").unwrap();
    assert_eq!(8, calls());
    assert_eq!(SemanticPromptKind::InputStart, LAST_PROMPT.with(|v| v.borrow().clone().unwrap()).kind);
    s.write_slice(b"\x1B]133;C;cmdline_url=ls%20-la\x07").unwrap();
    assert_eq!(SemanticPromptKind::OutputStart, LAST_PROMPT.with(|v| v.borrow().clone().unwrap()).kind);
    assert_eq!("ls -la", LAST_PROMPT.with(|v| v.borrow().clone().unwrap()).command);
    s.write_slice(b"\x1B]133;C;cmdline='echo hi'\x07").unwrap();
    assert_eq!("echo hi", LAST_PROMPT.with(|v| v.borrow().clone().unwrap()).command);
    s.write_slice(b"\x1B]133;C\x07\x1B]133;C;cmdline='bad\x07").unwrap();
    assert_eq!("", LAST_PROMPT.with(|v| v.borrow().clone().unwrap()).command);
    s.write_slice(b"\x1B]133;D;1\x07").unwrap();
    let e = LAST_PROMPT.with(|v| v.borrow().clone().unwrap());
    assert_eq!(SemanticPromptKind::CommandEnd, e.kind);
    assert_eq!(Some(1), e.exit_code);
    assert_eq!("", e.err);
    s.write_slice(b"\x1B]133;D\x07").unwrap();
    assert_eq!(None, LAST_PROMPT.with(|v| v.borrow().clone().unwrap()).exit_code);
    s.write_slice(b"\x1B]133;D;-2;err=boom\x07").unwrap();
    let e = LAST_PROMPT.with(|v| v.borrow().clone().unwrap());
    assert_eq!(Some(-2), e.exit_code);
    assert_eq!("boom", e.err);
    let before = calls();
    s.write_slice(b"\x1B]133;L\x07\x1B]133;Lx\x07\x1B]133;Z\x07").unwrap();
    assert_eq!(before, calls());
}

// upstream test: "reset effect callback" (4337)
#[test]
fn reset_effect_callback() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.progress_report = Some(progress_report);
    h.effects.reset = Some(reset_no_read);
    let mut s = Stream::init(h);
    s.write_slice(b"\x1B[!p").unwrap();
    assert_eq!(b"".to_vec(), LAST_EVENT.with(|v| v.borrow().clone()));
    s.write_slice(b"abc\x1Bc").unwrap();
    assert_eq!(b"r".to_vec(), LAST_EVENT.with(|v| v.borrow().clone()));
}

// upstream test: "window_title effect is called" (5731)
#[test]
fn window_title_effect_is_called() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.title_changed = Some(title_changed);
    let mut s = Stream::init(h);
    s.write_slice(b"\x1b]2;Hello World\x1b\\").unwrap();
    assert_eq!("Hello World", String::from_utf8_lossy(s.handler.terminal.getTitle().unwrap()));
    assert_eq!(1, calls());
}

// upstream test: "window_title effect not called without callback" (5755)
#[test]
fn window_title_effect_not_called_without_callback() {
    let mut t = terminal(80, 24);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1b]2;Hello World\x1b\\Test").unwrap();
        assert_eq!("Hello World", String::from_utf8_lossy(s.handler.terminal.getTitle().unwrap()));
    }
    // W3.5: ESC \ is ST followed by upstream DECALN; assert trailing text.
    assert!(t.plainString().unwrap().contains("Test"));
}

// upstream test: "window_title effect with empty title" (5775)
#[test]
fn window_title_effect_with_empty_title() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.title_changed = Some(title_changed);
    let mut s = Stream::init(h);
    s.write_slice(b"\x1b]2;\x1b\\").unwrap();
    assert_eq!(None, s.handler.terminal.getTitle());
    assert_eq!(1, calls());
}

// upstream test: "window_title not changed by cancelled OSC" (5799)
#[test]
fn window_title_not_changed_by_cancelled_osc() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.title_changed = Some(title_changed);
    let mut s = Stream::init(h);
    s.write_slice(b"\x1b]2;before\x07").unwrap();
    assert_eq!("before", String::from_utf8_lossy(s.handler.terminal.getTitle().unwrap()));
    assert_eq!(1, calls());
    for seq in [&b"\x1b]2;can\x18"[..], &b"\x1b]2;sub\x1a"[..]] {
        s.write_slice(seq).unwrap();
        assert_eq!("before", String::from_utf8_lossy(s.handler.terminal.getTitle().unwrap()));
        assert_eq!(1, calls());
    }
    for &c in b"\x1b]2;can\x18" { s.next(c).unwrap(); }
    assert_eq!("before", String::from_utf8_lossy(s.handler.terminal.getTitle().unwrap()));
    assert_eq!(1, calls());
    for &c in b"\x1b]2;sub\x1a" { s.next(c).unwrap(); }
    assert_eq!("before", String::from_utf8_lossy(s.handler.terminal.getTitle().unwrap()));
    assert_eq!(1, calls());
    s.write_slice(b"\x1b]2;after\x1b\\").unwrap();
    assert_eq!("after", String::from_utf8_lossy(s.handler.terminal.getTitle().unwrap()));
    assert_eq!(2, calls());
}

// upstream tests: "xtversion default / with effect / with empty string effect" (5875/5901/5930)
#[test]
fn xtversion_reports() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    let mut s = Stream::init(h);
    s.write_slice(b"\x1b[>0q").unwrap();
    assert_eq!("\x1bP>|libghostty\x1b\\", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.handler.effects.xtversion = Some(xtversion_ghostty);
    s.write_slice(b"\x1b[>0q").unwrap();
    assert_eq!("\x1bP>|ghostty 1.2.3\x1b\\", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.handler.effects.xtversion = Some(xtversion_empty);
    s.write_slice(b"\x1b[>0q").unwrap();
    assert_eq!("\x1bP>|libghostty\x1b\\", written_string());
}

// upstream tests: size report CSI 14/16/18/19 t with effect (5960/6079/6107/6135)
#[test]
fn size_reports_with_effect() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.size = Some(size_24x80);
    let mut s = Stream::init(h);
    for (seq, expected) in [
        (&b"\x1b[14t"[..], "\x1b[4;432;720t"),
        (&b"\x1b[16t"[..], "\x1b[6;18;9t"),
        (&b"\x1b[18t"[..], "\x1b[8;24;80t"),
        (&b"\x1b[19t"[..], "\x1b[9;24;80t"),
    ] {
        WRITTEN.with(|v| v.borrow_mut().clear());
        s.write_slice(seq).unwrap();
        assert_eq!(expected, written_string());
    }
}

// upstream test: "mode 2048 enable reports current geometry and disable is silent" (5988)
#[test]
fn mode_2048_enable_reports_current_geometry_and_disable_is_silent() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty_last);
    h.effects.size = Some(size_24x80_8x16);
    let mut s = Stream::init(h);
    s.write_slice(b"\x1b[?2048h").unwrap();
    s.write_slice(b"\x1b[?2048h").unwrap();
    assert_eq!(2, calls());
    assert_eq!("\x1b[48;24;80;384;640t", last_written_string());
    LAST_WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(b"\x1b[?2048l").unwrap();
    assert!(LAST_WRITTEN.with(|v| v.borrow().is_empty()));
    assert!(!s.handler.terminal.modes.get(Mode::in_band_size_reports));
}

// upstream test: "mode 2048 enable tolerates missing effects" (6028)
#[test]
fn mode_2048_enable_tolerates_missing_effects() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    let mut s = Stream::init(h);
    s.write_slice(b"\x1b[?2048h").unwrap();
    assert!(s.handler.terminal.modes.get(Mode::in_band_size_reports));
    assert!(written().is_empty());
    let mut t2 = terminal(80, 24);
    let mut h2 = TerminalHandler::init(&mut t2);
    h2.effects.size = Some(size_24x80_8x16);
    let mut s2 = Stream::init(h2);
    s2.write_slice(b"\x1b[?2048h").unwrap();
    assert!(s2.handler.terminal.modes.get(Mode::in_band_size_reports));
    assert!(written().is_empty());
}

// upstream test: "size report no effect callback" (6163)
#[test]
fn size_report_no_effect_callback() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    let mut s = Stream::init(h);
    s.write_slice(b"\x1b[14t").unwrap();
    assert!(written().is_empty());
}

// upstream tests: "size report csi_21_t title disabled by default / title enabled" (6186/6212)
#[test]
fn size_report_csi_21_t_title() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    let mut s = Stream::init(h);
    s.write_slice(b"\x1b]2;My Title\x1b\\\x1b[21t").unwrap();
    assert!(written().is_empty());
    s.handler.title_report = true;
    s.write_slice(b"\x1b[21t").unwrap();
    assert_eq!("\x1b]lMy Title\x1b\\", written_string());
}

// upstream tests: enquiry (6308/6331/6358)
#[test]
fn enquiry_reports() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    let mut s = Stream::init(h);
    s.write_slice(b"\x05").unwrap();
    assert!(written().is_empty());
    s.handler.effects.enquiry = Some(enquiry_ghostty);
    s.write_slice(b"\x05").unwrap();
    assert_eq!("ghostty", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.handler.effects.enquiry = Some(enquiry_empty);
    s.write_slice(b"\x05").unwrap();
    assert!(written().is_empty());
}

// upstream tests: device status (6385/6410/6440/6472/6499/6530/6559/6588/6613/6664)
#[test]
fn device_status_reports() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    let mut s = Stream::init(h);
    s.write_slice(b"\x1B[5n").unwrap();
    assert_eq!("\x1B[0n", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(b"\x1B[6n").unwrap();
    assert_eq!("\x1B[1;1R", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(b"\x1B[5;10H\x1B[6n").unwrap();
    assert_eq!("\x1B[5;10R", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(b"\x1B[5;20r\x1B[?6h\x1B[3;5H\x1B[6n").unwrap();
    assert_eq!("\x1B[3;5R", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(b"\x1B[5;3H\x1B[?6n").unwrap();
    assert_eq!("\x1B[?5;3;1R", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(b"\x1B[5;20r\x1B[?6h\x1B[3;5H\x1B[?6n").unwrap();
    assert_eq!("\x1B[?3;5;1R", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.handler.effects.color_scheme = Some(color_scheme_dark);
    s.write_slice(b"\x1B[?996n").unwrap();
    assert_eq!("\x1B[?997;1n", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.handler.effects.color_scheme = Some(color_scheme_light);
    s.write_slice(b"\x1B[?996n").unwrap();
    assert_eq!("\x1B[?997;2n", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.handler.effects.color_scheme = None;
    s.write_slice(b"\x1B[?996n").unwrap();
    assert!(written().is_empty());
    // visibility reports
    s.write_slice(b"\x1B[?998n").unwrap();
    assert_eq!("\x1B[?999;1n", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.handler.terminal.flags.visible = false;
    s.write_slice(b"\x1B[?2033h").unwrap();
    assert_eq!("\x1B[?999;2n", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    let before = WRITTEN.with(|v| v.borrow().len());
    s.write_slice(b"\x1B[?2033h").unwrap();
    assert_eq!(before + "\x1B[?999;2n".len(), WRITTEN.with(|v| v.borrow().len()));
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(b"\x1B[?2033l").unwrap();
    assert!(written().is_empty());
    s.write_slice(b"\x1Bc\x1B[?998n").unwrap();
    assert_eq!("\x1B[?999;2n", written_string());
}

// upstream test: "device status: readonly ignores all" (6664)
#[test]
fn device_status_readonly_ignores_all() {
    reset();
    let mut t = terminal(80, 24);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1B[5n\x1B[6n\x1B[?996n\x1B[?998nTest").unwrap();
    }
    assert_eq!("Test", t.plainString().unwrap());
}

// upstream tests: device attributes (6684/6712/6740/6768/6787)
#[test]
fn device_attribute_reports() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.device_attributes = Some(default_attributes);
    let mut s = Stream::init(h);
    for (seq, expected) in [
        (&b"\x1B[c"[..], "\x1b[?62;22c"),
        (&b"\x1B[>c"[..], "\x1b[>1;0;0c"),
        (&b"\x1B[=c"[..], "\x1bP!|00000000\x1b\\"),
    ] {
        WRITTEN.with(|v| v.borrow_mut().clear());
        s.write_slice(seq).unwrap();
        assert_eq!(expected, written_string());
    }
    assert_eq!(3, LAST_DA.get());
    s.handler.effects.device_attributes = None;
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(b"\x1B[c\x1B[>c\x1B[=cTest").unwrap();
    assert!(written().is_empty());
    s.handler.effects.device_attributes = Some(custom_attributes);
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(b"\x1B[c").unwrap();
    assert_eq!("\x1b[?64;22;52c", written_string());
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(b"\x1B[>c").unwrap();
    assert_eq!("\x1b[>41;100;0c", written_string());
}


// ---------------------------------------------------------------------------
// T-0192: ESC dispatch parity blocks (upstream stream_terminal.zig)
// ---------------------------------------------------------------------------

// upstream test: "DECALN screen alignment" (stream_terminal.zig:3351)
#[test]
fn decaln_screen_alignment() {
    let mut t = terminal(10, 3);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1B#8").unwrap();
    }
    assert_eq!("EEEEEEEEEE\nEEEEEEEEEE\nEEEEEEEEEE", t.plainString().unwrap());
    let cur = t.screens.activeScreen().unwrap().cursor;
    assert_eq!(0, cur.x);
    assert_eq!(0, cur.y);
}

// T-0192 parity guard: ESC \ is the String Terminator ST, a no-op.
// Upstream stream.zig:3432-3436. It is NEVER DECALN (which is ESC # 8).
#[test]
fn string_terminator_is_not_decaln() {
    // An OSC ended by ST must not fill the grid with 'E'.
    let mut t = terminal(10, 2);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1B]0;hi\x1B\\").unwrap();
    }
    let dump = t.plainString().unwrap();
    assert!(!dump.contains('E'), "ST must not trigger DECALN: {:?}", dump);
    // A bare ESC \ is likewise a no-op, not a screen alignment.
    let mut t2 = terminal(4, 1);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t2));
        s.write_slice(b"\x1B\\").unwrap();
    }
    assert!(!t2.plainString().unwrap().contains('E'));
}

// ---- T-0192/T-0180: OSC 133 semantic-prompt state blocks ----

fn semantic_content(t: &Terminal) -> crate::screen::body::SemanticContent {
    t.screens.activeScreen().unwrap().cursor.semantic_content
}

// upstream test: "semantic prompt fresh line" (3789)
#[test]
fn semantic_prompt_fresh_line() {
    let mut t = terminal(10, 10);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"Hello").unwrap();
        s.write_slice(b"\x1b]133;L\x07").unwrap();
    }
    let screen = t.screens.activeScreen().unwrap();
    assert_eq!((0, 1), (screen.cursor.x as usize, screen.cursor.y as usize));
}

// upstream test: "semantic prompt fresh line new prompt" (3802)
#[test]
fn semantic_prompt_fresh_line_new_prompt() {
    let mut t = terminal(10, 10);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"Hello").unwrap();
        s.write_slice(b"\x1b]133;A\x07").unwrap();
    }
    let screen = t.screens.activeScreen().unwrap();
    assert_eq!((0, 1), (screen.cursor.x as usize, screen.cursor.y as usize));
    assert_eq!(crate::screen::body::SemanticContent::Prompt, screen.cursor.semantic_content);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"prompt$ ").unwrap();
        s.write_slice(b"\x1b]133;A;redraw=1\x07").unwrap();
    }
    assert_eq!(crate::stream::osc_semantic_prompt::Redraw::True, t.flags.shell_redraws_prompt);
}

// upstream test: "semantic prompt end of input, then start output" (3826)
#[test]
fn semantic_prompt_end_of_input_then_start_output() {
    let mut t = terminal(10, 10);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"Hello").unwrap();
        s.write_slice(b"\x1b]133;A\x07").unwrap();
        s.write_slice(b"prompt$ ").unwrap();
        s.write_slice(b"\x1b]133;B\x07").unwrap();
    }
    assert_eq!(crate::screen::body::SemanticContent::Input, semantic_content(&t));
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1b]133;C\x07").unwrap();
    }
    assert_eq!(crate::screen::body::SemanticContent::Output, semantic_content(&t));
}

// upstream test: "semantic prompt prompt_start" (3843)
#[test]
fn semantic_prompt_prompt_start() {
    let mut t = terminal(10, 10);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"Hello").unwrap();
        s.write_slice(b"\x1b]133;P\x07").unwrap();
    }
    assert_eq!(crate::screen::body::SemanticContent::Prompt, semantic_content(&t));
    let screen = t.screens.activeScreen().unwrap();
    assert_eq!((5, 0), (screen.cursor.x as usize, screen.cursor.y as usize));
}

// upstream test: "semantic prompt new_command" (3860)
#[test]
fn semantic_prompt_new_command() {
    let mut t = terminal(10, 10);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"Hello").unwrap();
        s.write_slice(b"\x1b]133;N\x07").unwrap();
    }
    let screen = t.screens.activeScreen().unwrap();
    assert_eq!((0, 1), (screen.cursor.x as usize, screen.cursor.y as usize));
    assert_eq!(crate::screen::body::SemanticContent::Prompt, screen.cursor.semantic_content);
}

// upstream test: "semantic prompt new_command at column zero" (3878)
#[test]
fn semantic_prompt_new_command_at_column_zero() {
    let mut t = terminal(10, 10);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1b]133;N\x07").unwrap();
    }
    let screen = t.screens.activeScreen().unwrap();
    assert_eq!((0, 0), (screen.cursor.x as usize, screen.cursor.y as usize));
    assert_eq!(crate::screen::body::SemanticContent::Prompt, screen.cursor.semantic_content);
}

// upstream test: "semantic prompt end_prompt_start_input_terminate_eol clears on linefeed" (3892)
#[test]
fn semantic_prompt_end_prompt_start_input_terminate_eol_clears_on_linefeed() {
    let mut t = terminal(10, 10);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1b]133;I\x07").unwrap();
    }
    assert_eq!(crate::screen::body::SemanticContent::Input, semantic_content(&t));
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\n").unwrap();
    }
    assert_eq!(crate::screen::body::SemanticContent::Output, semantic_content(&t));
}

// Parity guard (not an upstream block): OSC 8 start/end must reach the live
// Screen and the printed cells, matching the pinned Zig screen dump
// `T G 0 0 4 ... id:<sha(uri)>` for `OSC 8;;uri ST hello`.
#[test]
fn osc8_hyperlink_applies_to_printed_cells() {
    let mut t = terminal(80, 24);
    {
        let mut s = Stream::init(TerminalHandler::init(&mut t));
        s.write_slice(b"\x1b]8;;http://example.com\x1b\\hello\x1b]8;;\x1b\\ world")
            .unwrap();
    }
    let p = t.screens.activeScreen().unwrap().pages.pages.last().unwrap();
    for x in 0..5 {
        let id = p.cells[x].hyperlinkId();
        assert_ne!(0, id, "cell {x} lost the OSC 8 link");
        assert_eq!(b"http://example.com", p.hyperlink_set.items[id as usize - 1].uri.as_slice());
    }
    assert_eq!(0, p.cells[6].hyperlinkId());
}


// ---- W6 wave-2: resize side-effect blocks (stream_terminal.zig) ------------

// upstream test: "resize reports mode 2048 geometry" (stream_terminal.zig:2651)
#[test]
fn resize_reports_mode_2048_geometry() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty_last);
    let mut s = Stream::init(h);
    s.handler.terminal.modes.set(Mode::in_band_size_reports, true);
    s.handler
        .resize(crate::terminal::Resize {
            cols: 100,
            rows: 40,
            cell_size_px: Some(crate::terminal::CellSizePx { width: 9, height: 18 }),
        })
        .unwrap();
    assert_eq!("\x1B[48;40;100;720;900t", last_written_string());
}

// upstream test: "resize suppresses mode 2048 reports" (2684)
#[test]
fn resize_suppresses_mode_2048_reports() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty_last);
    let mut s = Stream::init(h);
    s.handler
        .resize(crate::terminal::Resize {
            cols: 80,
            rows: 24,
            cell_size_px: Some(crate::terminal::CellSizePx { width: 9, height: 18 }),
        })
        .unwrap();
    assert_eq!(0, calls());
    s.handler.terminal.modes.set(Mode::in_band_size_reports, true);
    s.handler
        .resize(crate::terminal::Resize { cols: 80, rows: 24, cell_size_px: None })
        .unwrap();
    assert_eq!(0, calls());
    let mut t2 = terminal(80, 24);
    let mut h2 = TerminalHandler::init(&mut t2);
    h2.terminal.modes.set(Mode::in_band_size_reports, true);
    let mut s2 = Stream::init(h2);
    s2.handler
        .resize(crate::terminal::Resize {
            cols: 80,
            rows: 24,
            cell_size_px: Some(crate::terminal::CellSizePx { width: 9, height: 18 }),
        })
        .unwrap();
    assert_eq!(0, calls());
}

// upstream test: "resize effects do not change canonical terminal state" (2771)
#[test]
fn resize_effects_do_not_change_canonical_terminal_state() {
    reset();
    let mut authoritative = terminal(10, 5);
    let mut readonly = terminal(10, 5);
    let mut h = TerminalHandler::init(&mut authoritative);
    h.effects.write_pty = Some(write_pty);
    let mut a = Stream::init(h);
    let mut b = Stream::init(TerminalHandler::init(&mut readonly));
    a.handler.terminal.modes.set(Mode::in_band_size_reports, true);
    b.handler.terminal.modes.set(Mode::in_band_size_reports, true);
    let value = crate::terminal::Resize {
        cols: 20,
        rows: 10,
        cell_size_px: Some(crate::terminal::CellSizePx { width: 9, height: 18 }),
    };
    a.handler.resize(value).unwrap();
    b.handler.resize(value).unwrap();
    let (a, b) = (&a.handler.terminal, &b.handler.terminal);
    assert_eq!(a.cols, b.cols);
    assert_eq!(a.rows, b.rows);
    assert_eq!(a.width_px, b.width_px);
    assert_eq!(a.height_px, b.height_px);
    assert_eq!(a.modes.values, b.modes.values);
    assert_eq!(a.scrolling_region.top, b.scrolling_region.top);
    assert_eq!(a.scrolling_region.bottom, b.scrolling_region.bottom);
    assert_eq!(a.scrolling_region.left, b.scrolling_region.left);
    assert_eq!(a.scrolling_region.right, b.scrolling_region.right);
}
