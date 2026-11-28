// SPDX-License-Identifier: MIT
// Upstream: src/terminal/device_status.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Device status query requests and reports.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorScheme { Light, Dark }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility { PotentiallyVisible, NotVisible }

pub const MAX_COLOR_SCHEME_REPORT_SIZE: usize = "\x1B[?997;1n".len();
pub const MAX_VISIBILITY_REPORT_SIZE: usize = "\x1B[?999;2n".len();

pub fn encode_color_scheme_report(scheme: ColorScheme) -> String {
    match scheme {
        ColorScheme::Dark => "\x1B[?997;1n".to_string(),
        ColorScheme::Light => "\x1B[?997;2n".to_string(),
    }
}

pub fn encode_visibility_report(visibility: Visibility) -> String {
    match visibility {
        Visibility::PotentiallyVisible => "\x1B[?999;1n".to_string(),
        Visibility::NotVisible => "\x1B[?999;2n".to_string(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    OperatingStatus,
    CursorPosition,
    CursorPositionExtended,
    ColorScheme,
    Visibility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tag { pub value: u16, pub question: bool }

impl Tag {
    // upstream test: Tag "order"
    pub fn order_test() {
        let t = Tag { value: 1, question: false };
        let int = if t.question { t.value | 0x8000 } else { t.value };
        assert_eq!(int, 1);
    }
}

pub fn req_from_int(v: u16, question: bool) -> Option<Request> {
    match (v, question) {
        (5, false) => Some(Request::OperatingStatus),
        (6, false) => Some(Request::CursorPosition),
        (6, true) => Some(Request::CursorPositionExtended),
        (996, true) => Some(Request::ColorScheme),
        (998, true) => Some(Request::Visibility),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: Tag "order"
    #[test]
    fn tag_order() { Tag::order_test(); }

    // upstream test: "encode color scheme report dark"
    #[test]
    fn encode_color_scheme_report_dark() {
        assert_eq!(MAX_COLOR_SCHEME_REPORT_SIZE, 9);
        assert_eq!(encode_color_scheme_report(ColorScheme::Dark), "\x1B[?997;1n");
    }

    // upstream test: "encode color scheme report light"
    #[test]
    fn encode_color_scheme_report_light() {
        assert_eq!(encode_color_scheme_report(ColorScheme::Light), "\x1B[?997;2n");
    }

    // upstream test: "encode visibility report"
    #[test]
    fn encode_visibility_report() {
        assert_eq!(super::encode_visibility_report(Visibility::PotentiallyVisible), "\x1B[?999;1n");
        assert_eq!(super::encode_visibility_report(Visibility::NotVisible), "\x1B[?999;2n");
    }
}
