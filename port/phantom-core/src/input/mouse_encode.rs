// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/mouse_encode.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Mouse protocol encoding (upstream/src/input/mouse_encode.zig).

use super::key_mods::Mods;
use super::mouse::{Action, Button};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MouseEvent {
    #[default]
    None,
    X10,
    Normal,
    Button,
    Any,
}

impl MouseEvent {
    /// True if this event mode sends motion events (upstream `eventSendsMotion`).
    pub fn sends_motion(self) -> bool {
        matches!(self, MouseEvent::Button | MouseEvent::Any)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MouseFormat {
    #[default]
    X10,
    Utf8,
    Sgr,
    Urxvt,
    SgrPixels,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CellSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScreenSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Padding {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

/// Renderer size (upstream `renderer_size.Size`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Size {
    pub screen: ScreenSize,
    pub cell: CellSize,
    pub padding: Padding,
}

impl Size {
    fn grid(&self) -> ScreenSize {
        let width = self.screen.width.saturating_sub(self.padding.left + self.padding.right);
        let height = self.screen.height.saturating_sub(self.padding.top + self.padding.bottom);
        ScreenSize {
            width: if self.cell.width > 0 { width / self.cell.width } else { 0 },
            height: if self.cell.height > 0 { height / self.cell.height } else { 0 },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cell {
    pub x: u32,
    pub y: u32,
}

/// A normalized mouse event (upstream `Event`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Event {
    pub action: Action,
    pub button: Option<Button>,
    pub mods: Mods,
    pub pos: Pos,
}

impl Default for Event {
    fn default() -> Self {
        Self { action: Action::Press, button: None, mods: Mods::default(), pos: Pos::default() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pos {
    pub x: f32,
    pub y: f32,
}

/// Options for mouse encoding (upstream `Options`).
#[derive(Debug)]
pub struct Options<'a> {
    pub event: MouseEvent,
    pub format: MouseFormat,
    pub size: Size,
    pub any_button_pressed: bool,
    pub last_cell: Option<&'a mut Option<Cell>>,
}

impl<'a> Options<'a> {
    pub fn new(event: MouseEvent, format: MouseFormat, size: Size) -> Self {
        Self { event, format, size, any_button_pressed: false, last_cell: None }
    }
}

/// Encode the mouse event into `out` (upstream `encode`).
pub fn encode(out: &mut Vec<u8>, event: Event, opts: &mut Options<'_>) {
    if !should_report(event, opts) {
        return;
    }
    if event.action != Action::Release && pos_out_of_viewport(event.pos, opts.size) {
        if !opts.event.sends_motion() {
            return;
        }
        if !opts.any_button_pressed {
            return;
        }
    }

    let cell = pos_to_cell(event.pos, opts.size);

    if event.action == Action::Motion && opts.format != MouseFormat::SgrPixels {
        if let Some(last) = opts.last_cell.as_ref() {
            if let Some(last_cell) = last.as_ref() {
                if *last_cell == cell {
                    return;
                }
            }
        }
    }

    if let Some(last) = opts.last_cell.as_mut() {
        **last = Some(cell);
    }

    let button_code = match button_code(event, opts) {
        Some(code) => code,
        None => return,
    };

    match opts.format {
        MouseFormat::X10 => {
            if cell.x > 222 || cell.y > 222 {
                return;
            }
            out.extend_from_slice(b"\x1B[M");
            out.push(32 + button_code);
            out.push(32 + cell.x as u8 + 1);
            out.push(32 + cell.y as u8 + 1);
        }
        MouseFormat::Utf8 => {
            out.extend_from_slice(b"\x1B[M");
            push_utf8(out, 32 + button_code as u32);
            push_utf8(out, cell.x + 33);
            push_utf8(out, cell.y + 33);
        }
        MouseFormat::Sgr => {
            let final_byte = if event.action == Action::Release { b'm' } else { b'M' };
            out.extend_from_slice(
                format!("\x1B[<{};{};{}{}", button_code, cell.x + 1, cell.y + 1, final_byte as char).as_bytes(),
            );
        }
        MouseFormat::Urxvt => {
            out.extend_from_slice(
                format!("\x1B[{};{};{}M", 32 + button_code, cell.x + 1, cell.y + 1).as_bytes(),
            );
        }
        MouseFormat::SgrPixels => {
            let pixels = pos_to_pixels(event.pos, opts.size);
            let final_byte = if event.action == Action::Release { b'm' } else { b'M' };
            out.extend_from_slice(
                format!("\x1B[<{};{};{}{}", button_code, pixels.x, pixels.y, final_byte as char).as_bytes(),
            );
        }
    }
}

fn push_utf8(out: &mut Vec<u8>, cp: u32) {
    if let Some(ch) = char::from_u32(cp) {
        let mut buf = [0u8; 4];
        out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
    }
}

/// Whether this event should be reported (upstream `shouldReport`).
pub fn should_report(event: Event, opts: &Options<'_>) -> bool {
    match opts.event {
        MouseEvent::None => false,
        MouseEvent::X10 => {
            event.action == Action::Press
                && event.button.is_some()
                && matches!(event.button, Some(Button::Left | Button::Middle | Button::Right))
        }
        MouseEvent::Normal => event.action != Action::Motion,
        MouseEvent::Button => event.button.is_some(),
        MouseEvent::Any => true,
    }
}

fn button_code(event: Event, opts: &Options<'_>) -> Option<u8> {
    let mut acc = match event.button {
        None => 3,
        Some(button) => {
            if event.action == Action::Release
                && opts.format != MouseFormat::Sgr
                && opts.format != MouseFormat::SgrPixels
            {
                3
            } else {
                match button {
                    Button::Left => 0,
                    Button::Middle => 1,
                    Button::Right => 2,
                    Button::Four => 64,
                    Button::Five => 65,
                    Button::Six => 66,
                    Button::Seven => 67,
                    Button::Eight => 128,
                    Button::Nine => 129,
                    _ => return None,
                }
            }
        }
    };
    if opts.event != MouseEvent::X10 {
        if event.mods.shift() { acc += 4; }
        if event.mods.alt() { acc += 8; }
        if event.mods.ctrl() { acc += 16; }
    }
    if event.action == Action::Motion { acc += 32; }
    Some(acc)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PixelPoint { x: i32, y: i32 }

fn pos_out_of_viewport(pos: Pos, size: Size) -> bool {
    let max_x = size.screen.width as f32;
    let max_y = size.screen.height as f32;
    pos.x < 0.0 || pos.y < 0.0 || pos.x > max_x || pos.y > max_y
}

fn pos_to_cell(pos: Pos, size: Size) -> Cell {
    let term_x = pos.x as f64 - size.padding.left as f64;
    let term_y = pos.y as f64 - size.padding.top as f64;
    let grid = size.grid();
    let col = ((term_x.max(0.0) / size.cell.width.max(1) as f64) as u32).min(grid.width.saturating_sub(1));
    let row = ((term_y.max(0.0) / size.cell.height.max(1) as f64) as u32).min(grid.height.saturating_sub(1));
    Cell { x: col, y: row }
}

fn pos_to_pixels(pos: Pos, size: Size) -> PixelPoint {
    PixelPoint {
        x: (pos.x as f64 - size.padding.left as f64).round() as i32,
        y: (pos.y as f64 - size.padding.top as f64).round() as i32,
    }
}

fn test_size() -> Size {
    Size {
        screen: ScreenSize { width: 1_000, height: 1_000 },
        cell: CellSize { width: 1, height: 1 },
        padding: Padding::default(),
    }
}

fn run(event: Event, opts: &mut Options<'_>) -> String {
    let mut out = Vec::new();
    encode(&mut out, event, opts);
    String::from_utf8(out).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ev(action: Action, button: Option<Button>) -> Event {
        Event { action, button, ..Event::default() }
    }

    // upstream test "shouldReport: none mode never reports"
    #[test]
    fn should_report_none_mode_never_reports() {
        let size = test_size();
        for action in [Action::Press, Action::Release, Action::Motion] {
            let mut opts = Options::new(MouseEvent::None, MouseFormat::X10, size);
            assert!(!should_report(ev(action, Some(Button::Left)), &opts));
        }
    }

    // upstream test "shouldReport: x10 reports only left/middle/right press"
    #[test]
    fn should_report_x10_reports_only_left_middle_right_press() {
        let size = test_size();
        for button in [Button::Left, Button::Middle, Button::Right] {
            let opts = Options::new(MouseEvent::X10, MouseFormat::X10, size);
            assert!(should_report(ev(Action::Press, Some(button)), &opts));
        }
        let opts = Options::new(MouseEvent::X10, MouseFormat::X10, size);
        assert!(!should_report(ev(Action::Release, Some(Button::Left)), &opts));
        assert!(!should_report(ev(Action::Motion, Some(Button::Left)), &opts));
        assert!(!should_report(ev(Action::Press, Some(Button::Four)), &opts));
        assert!(!should_report(ev(Action::Press, None), &opts));
    }

    // upstream test "shouldReport: normal reports press and release but not motion"
    #[test]
    fn should_report_normal_reports_press_and_release_but_not_motion() {
        let size = test_size();
        let opts = Options::new(MouseEvent::Normal, MouseFormat::Sgr, size);
        assert!(should_report(ev(Action::Press, Some(Button::Left)), &opts));
        assert!(should_report(ev(Action::Release, Some(Button::Left)), &opts));
        assert!(!should_report(ev(Action::Motion, Some(Button::Left)), &opts));
    }

    // upstream test "shouldReport: button mode requires a button"
    #[test]
    fn should_report_button_mode_requires_a_button() {
        let size = test_size();
        let opts = Options::new(MouseEvent::Button, MouseFormat::Sgr, size);
        for action in [Action::Press, Action::Release, Action::Motion] {
            assert!(should_report(ev(action, Some(Button::Left)), &opts));
            assert!(!should_report(ev(action, None), &opts));
        }
    }

    // upstream test "shouldReport: any mode reports everything"
    #[test]
    fn should_report_any_mode_reports_everything() {
        let size = test_size();
        let opts = Options::new(MouseEvent::Any, MouseFormat::Sgr, size);
        for action in [Action::Press, Action::Release, Action::Motion] {
            assert!(should_report(ev(action, Some(Button::Left)), &opts));
        }
        assert!(should_report(ev(Action::Motion, None), &opts));
    }

    // upstream test "x10 press left"
    #[test]
    fn x10_press_left() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::X10, MouseFormat::X10, test_size());
        opts.last_cell = Some(&mut last);
        let event = Event {
            mods: Mods::default().with_shift(true).with_alt(true).with_ctrl(true),
            pos: Pos { x: 0.0, y: 0.0 },
            ..ev(Action::Press, Some(Button::Left))
        };
        let out = run(event, &mut opts);
        assert_eq!(vec![0x1B, b'[', b'M', 32, 33, 33], out.as_bytes().to_vec());
    }

    // upstream test "x10 ignores release"
    #[test]
    fn x10_ignores_release() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::X10, MouseFormat::X10, test_size());
        opts.last_cell = Some(&mut last);
        assert_eq!("", run(ev(Action::Release, Some(Button::Left)), &mut opts));
    }

    // upstream test "normal ignores motion"
    #[test]
    fn normal_ignores_motion() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Normal, MouseFormat::Sgr, test_size());
        opts.last_cell = Some(&mut last);
        assert_eq!("", run(ev(Action::Motion, Some(Button::Left)), &mut opts));
    }

    // upstream test "button mode requires button"
    #[test]
    fn button_mode_requires_button() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Button, MouseFormat::Sgr, test_size());
        opts.last_cell = Some(&mut last);
        assert_eq!("", run(ev(Action::Motion, None), &mut opts));
    }

    // upstream test "sgr release keeps button identity"
    #[test]
    fn sgr_release_keeps_button_identity() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Any, MouseFormat::Sgr, test_size());
        opts.last_cell = Some(&mut last);
        let event = Event { pos: Pos { x: 4.0, y: 5.0 }, ..ev(Action::Release, Some(Button::Right)) };
        assert_eq!("\x1B[<2;5;6m", run(event, &mut opts));
    }

    // upstream test "sgr motion with no button"
    #[test]
    fn sgr_motion_with_no_button() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Any, MouseFormat::Sgr, test_size());
        opts.last_cell = Some(&mut last);
        let event = Event { pos: Pos { x: 1.0, y: 2.0 }, ..ev(Action::Motion, None) };
        assert_eq!("\x1B[<35;2;3M", run(event, &mut opts));
    }

    // upstream test "urxvt with modifiers"
    #[test]
    fn urxvt_with_modifiers() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Any, MouseFormat::Urxvt, test_size());
        opts.last_cell = Some(&mut last);
        let event = Event {
            mods: Mods::default().with_shift(true).with_alt(true).with_ctrl(true),
            pos: Pos { x: 2.0, y: 3.0 },
            ..ev(Action::Press, Some(Button::Left))
        };
        assert_eq!("\x1B[60;3;4M", run(event, &mut opts));
    }

    // upstream test "utf8 encodes large coordinates"
    #[test]
    fn utf8_encodes_large_coordinates() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Any, MouseFormat::Utf8, test_size());
        opts.last_cell = Some(&mut last);
        let event = Event { pos: Pos { x: 300.0, y: 400.0 }, ..ev(Action::Press, Some(Button::Left)) };
        let out = run(event, &mut opts);
        assert_eq!(&[0x1B, b'[', b'M', 32], &out.as_bytes()[..4]);
        let rest: Vec<char> = out[4..].chars().collect();
        assert_eq!(vec!['\u{14d}', '\u{1b1}'], rest);
    }

    // upstream test "utf8 encodes extended mouse buttons"
    #[test]
    fn utf8_encodes_extended_mouse_buttons() {
        let mut opts = Options::new(MouseEvent::Any, MouseFormat::Utf8, test_size());
        let event = Event { pos: Pos { x: 2.0, y: 3.0 }, ..ev(Action::Press, Some(Button::Eight)) };
        assert_eq!("\x1B[M\u{A0}#$", run(event, &mut opts));
    }

    // upstream test "x10 coordinate limit"
    #[test]
    fn x10_coordinate_limit() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::X10, MouseFormat::X10, test_size());
        opts.last_cell = Some(&mut last);
        let event = Event { pos: Pos { x: 223.0, y: 0.0 }, ..ev(Action::Press, Some(Button::Left)) };
        assert_eq!("", run(event, &mut opts));
    }

    // upstream test "sgr wheel button mappings"
    #[test]
    fn sgr_wheel_button_mappings() {
        for (button, code) in [(Button::Four, 64), (Button::Five, 65), (Button::Six, 66), (Button::Seven, 67)] {
            let mut last = None;
            let mut opts = Options::new(MouseEvent::Any, MouseFormat::Sgr, test_size());
            opts.last_cell = Some(&mut last);
            let event = Event { pos: Pos { x: 0.0, y: 0.0 }, ..ev(Action::Press, Some(button)) };
            assert_eq!(format!("\x1B[<{};1;1M", code), run(event, &mut opts));
        }
    }

    // upstream test "urxvt release uses legacy button 3 encoding"
    #[test]
    fn urxvt_release_uses_legacy_button_3_encoding() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Any, MouseFormat::Urxvt, test_size());
        opts.last_cell = Some(&mut last);
        let event = Event { pos: Pos { x: 2.0, y: 3.0 }, ..ev(Action::Release, Some(Button::Right)) };
        assert_eq!("\x1B[35;3;4M", run(event, &mut opts));
    }

    // upstream test "unsupported button is ignored"
    #[test]
    fn unsupported_button_is_ignored() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Any, MouseFormat::Sgr, test_size());
        opts.last_cell = Some(&mut last);
        let event = Event { pos: Pos { x: 1.0, y: 1.0 }, ..ev(Action::Press, Some(Button::Ten)) };
        assert_eq!("", run(event, &mut opts));
    }

    // upstream test "sgr pixels uses terminal-space cursor coordinates"
    #[test]
    fn sgr_pixels_uses_terminal_space_cursor_coordinates() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Any, MouseFormat::SgrPixels, test_size());
        opts.last_cell = Some(&mut last);
        let event = Event { pos: Pos { x: 10.0, y: 20.0 }, ..ev(Action::Press, Some(Button::Left)) };
        assert_eq!("\x1B[<0;10;20M", run(event, &mut opts));
    }

    // upstream test "sgr pixels release keeps button identity"
    #[test]
    fn sgr_pixels_release_keeps_button_identity() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Any, MouseFormat::SgrPixels, test_size());
        opts.last_cell = Some(&mut last);
        let event = Event { pos: Pos { x: 10.0, y: 20.0 }, ..ev(Action::Release, Some(Button::Right)) };
        assert_eq!("\x1B[<2;10;20m", run(event, &mut opts));
    }

    // upstream test "position exactly at viewport boundary is encoded in final cell"
    #[test]
    fn position_exactly_at_viewport_boundary_is_encoded_in_final_cell() {
        let size = Size {
            screen: ScreenSize { width: 10, height: 10 },
            cell: CellSize { width: 2, height: 2 },
            padding: Padding::default(),
        };
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Any, MouseFormat::Sgr, size);
        opts.last_cell = Some(&mut last);
        let event = Event { pos: Pos { x: 10.0, y: 10.0 }, ..ev(Action::Press, Some(Button::Left)) };
        assert_eq!("\x1B[<0;5;5M", run(event, &mut opts));
    }

    // upstream test "outside viewport motion with no pressed button is ignored"
    #[test]
    fn outside_viewport_motion_with_no_pressed_button_is_ignored() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Any, MouseFormat::Sgr, test_size());
        opts.last_cell = Some(&mut last);
        opts.any_button_pressed = false;
        let event = Event { pos: Pos { x: -1.0, y: -1.0 }, ..ev(Action::Motion, Some(Button::Left)) };
        assert_eq!("", run(event, &mut opts));
    }

    // upstream test "outside viewport motion with pressed button is reported"
    #[test]
    fn outside_viewport_motion_with_pressed_button_is_reported() {
        let mut last = None;
        let mut opts = Options::new(MouseEvent::Any, MouseFormat::Sgr, test_size());
        opts.last_cell = Some(&mut last);
        opts.any_button_pressed = true;
        let event = Event { pos: Pos { x: -1.0, y: -1.0 }, ..ev(Action::Motion, Some(Button::Left)) };
        assert_eq!("\x1B[<32;1;1M", run(event, &mut opts));
    }

    // upstream test "motion is deduped by last cell except sgr pixels"
    #[test]
    fn motion_is_deduped_by_last_cell_except_sgr_pixels() {
        let mut last = None;
        let event = Event { pos: Pos { x: 5.0, y: 6.0 }, ..ev(Action::Motion, Some(Button::Left)) };
        {
            let mut opts = Options::new(MouseEvent::Any, MouseFormat::Sgr, test_size());
            opts.last_cell = Some(&mut last);
            assert!(!run(event, &mut opts).is_empty());
        }
        {
            let mut opts = Options::new(MouseEvent::Any, MouseFormat::Sgr, test_size());
            opts.last_cell = Some(&mut last);
            assert_eq!("", run(event, &mut opts));
        }
        {
            let mut opts = Options::new(MouseEvent::Any, MouseFormat::SgrPixels, test_size());
            opts.last_cell = Some(&mut last);
            assert!(!run(event, &mut opts).is_empty());
        }
    }
}
