// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc/parsers/semantic_prompt.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OSC 133 semantic prompts (T-130 backfill). Scalar-first 1:1 translation.
//! The upstream `Command.readOption` is comptime-typed; here the typed result
//! is the `OptionValue` enum and `Command` exposes typed accessors that
//! preserve every upstream case and expected value.

/// Mirrors upstream `semantic_prompt.Command.Action`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    FreshLine, // 'L'
    FreshLineNewPrompt, // 'A'
    NewCommand, // 'N'
    PromptStart, // 'P'
    EndPromptStartInput, // 'B'
    EndPromptStartInputTerminateEol, // 'I'
    EndInputStartOutput, // 'C'
    EndCommand, // 'D'
}

/// Mirrors upstream `semantic_prompt.Command`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub action: Action,
    pub options_unvalidated: String,
}

/// Recover the typed upstream `Command` from the OSC seam's action name and
/// raw option string. Shared by the effect-event conversion and by the live
/// terminal state path so OSC 133;A/N/P/B/I/C/D keep their distinct actions.
pub fn parse_command(prompt: &crate::osc::SemanticPrompt) -> Option<Command> {
    let action = match prompt.kind.as_str() {
        "FreshLine" => Action::FreshLine,
        "FreshLineNewPrompt" => Action::FreshLineNewPrompt,
        "NewCommand" => Action::NewCommand,
        "PromptStart" => Action::PromptStart,
        "EndPromptStartInput" => Action::EndPromptStartInput,
        "EndPromptStartInputTerminateEol" => Action::EndPromptStartInputTerminateEol,
        "EndInputStartOutput" => Action::EndInputStartOutput,
        "EndCommand" => Action::EndCommand,
        _ => return None,
    };
    Some(Command { action, options_unvalidated: prompt.value.clone() })
}

impl Command {
    pub fn init(action: Action) -> Command {
        Command { action, options_unvalidated: String::new() }
    }

    /// Mirrors upstream `readOption`: null if unset or invalid.
    pub fn read_option(&self, option: PromptOption) -> Option<OptionValue> {
        option.read(&self.options_unvalidated)
    }

    pub fn read_str(&self, option: PromptOption) -> Option<String> {
        match self.read_option(option) {
            Some(OptionValue::Str(s)) => Some(s),
            _ => None,
        }
    }

    pub fn read_click(&self) -> Option<Click> {
        match self.read_option(PromptOption::Cl) {
            Some(OptionValue::Click(v)) => Some(v),
            _ => None,
        }
    }

    pub fn read_prompt_kind(&self) -> Option<PromptKind> {
        match self.read_option(PromptOption::PromptKind) {
            Some(OptionValue::PromptKind(v)) => Some(v),
            _ => None,
        }
    }

    pub fn read_redraw(&self) -> Option<Redraw> {
        match self.read_option(PromptOption::Redraw) {
            Some(OptionValue::Redraw(v)) => Some(v),
            _ => None,
        }
    }

    pub fn read_special_key(&self) -> Option<bool> {
        match self.read_option(PromptOption::SpecialKey) {
            Some(OptionValue::SpecialKey(v)) => Some(v),
            _ => None,
        }
    }

    pub fn read_click_events(&self) -> Option<ClickEvents> {
        match self.read_option(PromptOption::ClickEvents) {
            Some(OptionValue::ClickEvents(v)) => Some(v),
            _ => None,
        }
    }

    pub fn read_exit_code(&self) -> Option<i32> {
        match self.read_option(PromptOption::ExitCode) {
            Some(OptionValue::ExitCode(v)) => Some(v),
            _ => None,
        }
    }

    /// Mirrors upstream `writeCommandLine`: decoded cmdline or cmdline_url.
    /// Garbage may have been written when an error is returned.
    pub fn write_command_line(&self) -> Result<String, DecodeError> {
        if let Some(v) = self.read_str(PromptOption::Cmdline) {
            return printf_q_decode(&v);
        }
        if let Some(v) = self.read_str(PromptOption::CmdlineUrl) {
            return url_percent_decode(&v);
        }
        Ok(String::new())
    }
}

/// Mirrors upstream `semantic_prompt.Click`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    Line,
    Multiple,
    ConservativeVertical,
    SmartVertical,
}

fn parse_click(value: &str) -> Option<Click> {
    match value {
        "line" => Some(Click::Line),
        "m" => Some(Click::Multiple),
        "v" => Some(Click::ConservativeVertical),
        "w" => Some(Click::SmartVertical),
        _ => None,
    }
}

/// Mirrors upstream `semantic_prompt.PromptKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    Initial,
    Right,
    Continuation,
    Secondary,
}

impl PromptKind {
    pub fn init(c: u8) -> Option<PromptKind> {
        match c {
            b'i' => Some(PromptKind::Initial),
            b'r' => Some(PromptKind::Right),
            b'c' => Some(PromptKind::Continuation),
            b's' => Some(PromptKind::Secondary),
            _ => None,
        }
    }
}

/// Mirrors upstream `semantic_prompt.Redraw` (the "last" Ghostty extension).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Redraw {
    True,
    False,
    Last,
}

/// Mirrors upstream `semantic_prompt.ClickEvents`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickEvents {
    Absolute,
    Relative,
}

/// Mirrors upstream `semantic_prompt.Option`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptOption {
    Aid,
    Cl,
    PromptKind,
    Err,
    Cmdline,
    CmdlineUrl,
    Redraw,
    SpecialKey,
    ClickEvents,
    ExitCode,
}

/// The comptime-typed upstream `Option.Type()` results, collapsed into one
/// sum type (D11: tagged unions -> enums with payloads).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionValue {
    Str(String),
    Click(Click),
    PromptKind(PromptKind),
    Redraw(Redraw),
    SpecialKey(bool),
    ClickEvents(ClickEvents),
    ExitCode(i32),
}

impl PromptOption {
    fn key(self) -> &'static str {
        match self {
            PromptOption::Aid => "aid",
            PromptOption::Cl => "cl",
            PromptOption::PromptKind => "k",
            PromptOption::Err => "err",
            PromptOption::Redraw => "redraw",
            PromptOption::SpecialKey => "special_key",
            PromptOption::ClickEvents => "click_events",
            PromptOption::Cmdline => "cmdline",
            PromptOption::CmdlineUrl => "cmdline_url",
            PromptOption::ExitCode => unreachable!(), // handled before key()
        }
    }

    /// Mirrors upstream `Option.read`. Malformed/unknown options return null.
    pub fn read(self, raw: &str) -> Option<OptionValue> {
        let mut remaining = raw;
        while !remaining.is_empty() {
            let len = remaining.find(';').unwrap_or(remaining.len());
            let full = &remaining[..len];

            // exit_code is special-cased as the first value.
            if self == PromptOption::ExitCode {
                return parse_i32(full).map(OptionValue::ExitCode);
            }

            let value = match full.find('=') {
                Some(eq) if &full[..eq] == self.key() => &full[eq + 1..],
                _ => {
                    if len < remaining.len() {
                        remaining = &remaining[len + 1..];
                        continue;
                    }
                    // Upstream's unlabelled `break` exits the `while` loop
                    // (not the labelled value block): no match means null.
                    return None;
                }
            };

            return match self {
                PromptOption::Aid => Some(OptionValue::Str(value.to_string())),
                PromptOption::Cl => parse_click(value).map(OptionValue::Click),
                PromptOption::PromptKind => {
                    if value.len() == 1 {
                        PromptKind::init(value.as_bytes()[0]).map(OptionValue::PromptKind)
                    } else {
                        None
                    }
                }
                PromptOption::Err => Some(OptionValue::Str(value.to_string())),
                PromptOption::Redraw => match value {
                    "0" => Some(OptionValue::Redraw(Redraw::False)),
                    "1" => Some(OptionValue::Redraw(Redraw::True)),
                    "last" => Some(OptionValue::Redraw(Redraw::Last)),
                    _ => None,
                },
                PromptOption::ClickEvents => {
                    if value.len() == 1 {
                        match value.as_bytes()[0] {
                            b'1' => Some(OptionValue::ClickEvents(ClickEvents::Absolute)),
                            b'2' => Some(OptionValue::ClickEvents(ClickEvents::Relative)),
                            _ => None,
                        }
                    } else {
                        None
                    }
                }
                PromptOption::SpecialKey => {
                    if value.len() == 1 {
                        match value.as_bytes()[0] {
                            b'0' => Some(OptionValue::SpecialKey(false)),
                            b'1' => Some(OptionValue::SpecialKey(true)),
                            _ => None,
                        }
                    } else {
                        None
                    }
                }
                PromptOption::Cmdline => Some(OptionValue::Str(value.to_string())),
                PromptOption::CmdlineUrl => Some(OptionValue::Str(value.to_string())),
                PromptOption::ExitCode => unreachable!(),
            };
        }
        None
    }
}

/// Mirrors upstream `lib.parseInt(i32, value, 10)`: optional sign, ASCII
/// digits only, no Zig digit separators.
fn parse_i32(value: &str) -> Option<i32> {
    if value.is_empty() {
        return None;
    }
    let (neg, digits) = match value.as_bytes()[0] {
        b'+' => (false, &value[1..]),
        b'-' => (true, &value[1..]),
        _ => (false, value),
    };
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let magnitude: i64 = digits.parse().ok()?;
    let signed = if neg { -magnitude } else { magnitude };
    i32::try_from(signed).ok()
}

/// Mirrors `os/string_encoding.printfQDecode` (called by writeCommandLine).
fn printf_q_decode(buf: &str) -> Result<String, DecodeError> {
    let data: &str = if let Some(rest) = buf.strip_prefix("$'") {
        rest.strip_suffix('\'').ok_or(DecodeError)?
    } else if let Some(rest) = buf.strip_prefix('\'') {
        rest.strip_suffix('\'').ok_or(DecodeError)?
    } else {
        buf
    };

    let bytes = data.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut src = 0;
    while src < bytes.len() {
        if bytes[src] != b'\\' {
            out.push(bytes[src]);
            src += 1;
            continue;
        }
        if src + 1 >= bytes.len() {
            return Err(DecodeError);
        }
        let c = match bytes[src + 1] {
            b' ' | b'\\' | b'"' | b'\'' | b'$' => bytes[src + 1],
            b'e' => 0x1b,
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'v' => 0x0b,
            _ => return Err(DecodeError),
        };
        out.push(c);
        src += 2;
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// Mirrors `os/string_encoding.urlPercentDecode`.
fn url_percent_decode(buf: &str) -> Result<String, DecodeError> {
    let bytes = buf.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut src = 0;
    while src < bytes.len() {
        if bytes[src] != b'%' {
            out.push(bytes[src]);
            src += 1;
            continue;
        }
        // Upstream: `if (src + 2 >= buf.len()) return error.DecodeError`.
        if src + 2 >= bytes.len() {
            return Err(DecodeError);
        }
        let hi = hex(bytes[src + 1]).ok_or(DecodeError)?;
        let lo = hex(bytes[src + 2]).ok_or(DecodeError)?;
        out.push((hi << 4) | lo);
        src += 3;
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
}

fn hex(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeError;

/// Parse the payload after `133;` (mirrors upstream `semantic_prompt.parse`).
pub fn parse(data: &[u8]) -> Option<Command> {
    if data.is_empty() {
        return None;
    }
    let with_options = |action: Action| -> Option<Command> {
        let mut cmd = Command::init(action);
        if data.len() == 1 {
            return Some(cmd);
        }
        if data[1] != b';' {
            return None;
        }
        cmd.options_unvalidated = String::from_utf8_lossy(&data[2..]).into_owned();
        Some(cmd)
    };
    match data[0] {
        b'A' => with_options(Action::FreshLineNewPrompt),
        b'B' => with_options(Action::EndPromptStartInput),
        b'I' => with_options(Action::EndPromptStartInputTerminateEol),
        b'C' => with_options(Action::EndInputStartOutput),
        b'D' => with_options(Action::EndCommand),
        b'L' => {
            if data.len() > 1 {
                None
            } else {
                Some(Command::init(Action::FreshLine))
            }
        }
        b'N' => with_options(Action::NewCommand),
        b'P' => with_options(Action::PromptStart),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Local mirror of upstream `osc.Parser` prefix/capture for the `133;`
    // sequences used by these tests. The seam owned by T-0118 is not edited.
    struct Parser {
        prefix: &'static [u8],
        data: Vec<u8>,
    }
    impl Parser {
        fn init(_: Option<()>) -> Parser {
            Parser { prefix: b"133;", data: Vec::new() }
        }
        fn next(&mut self, ch: u8) {
            if self.prefix.len() > 0 {
                self.prefix = &self.prefix[1..];
            } else {
                self.data.push(ch);
            }
        }
        fn end(&self, _: Option<u8>) -> Option<Command> {
            parse(&self.data)
        }
    }
    fn run(input: &str) -> Option<Command> {
        let mut p = Parser::init(None);
        for ch in input.bytes() {
            p.next(ch);
        }
        p.end(None)
    }

    // upstream test: "OSC 133: end_input_start_output"
    #[test]
    fn osc133_end_input_start_output() {
        let cmd = run("133;C").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.read_option(PromptOption::Aid), None);
        assert_eq!(cmd.read_click(), None);
    }

    // upstream test: "OSC 133: end_input_start_output extra contents"
    #[test]
    fn osc133_end_input_start_output_extra_contents() {
        assert_eq!(run("133;Cextra"), None);
    }

    // upstream test: "OSC 133: end_input_start_output with options"
    #[test]
    fn osc133_end_input_start_output_with_options() {
        let cmd = run("133;C;aid=foo").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.read_str(PromptOption::Aid).as_deref(), Some("foo"));
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline"
    #[test]
    fn osc133_end_input_start_output_with_cmdline() {
        let cmd = run("133;C;cmdline=echo bobr kurwa").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line().unwrap(), "echo bobr kurwa");
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline 3"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_3() {
        let cmd = run(r"133;C;cmdline=echo bobr\nkurwa").unwrap();
        assert_eq!(cmd.write_command_line().unwrap(), "echo bobr\nkurwa");
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline 4"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_4() {
        let cmd = run("133;C;cmdline=$'echo bobr kurwa'").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line().unwrap(), "echo bobr kurwa");
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline 5"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_5() {
        let cmd = run("133;C;cmdline='echo bobr kurwa'").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line().unwrap(), "echo bobr kurwa");
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline 6"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_6() {
        let cmd = run("133;C;cmdline='echo bobr kurwa").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line(), Err(DecodeError));
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline 7"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_7() {
        let cmd = run("133;C;cmdline=$'echo bobr kurwa").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line(), Err(DecodeError));
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline 8"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_8() {
        let cmd = run("133;C;cmdline=$'").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line(), Err(DecodeError));
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline 9"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_9() {
        let cmd = run("133;C;cmdline=").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line().unwrap(), "");
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline_url 1"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_url_1() {
        let cmd = run("133;C;cmdline_url=echo bobr kurwa").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line().unwrap(), "echo bobr kurwa");
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline_url 2"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_url_2() {
        let cmd = run("133;C;cmdline_url=echo bobr%20kurwa").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line().unwrap(), "echo bobr kurwa");
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline_url 3"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_url_3() {
        let cmd = run("133;C;cmdline_url=echo bobr%3bkurwa").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line().unwrap(), "echo bobr;kurwa");
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline_url 4"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_url_4() {
        let cmd = run("133;C;cmdline_url=echo bobr%3kurwa").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line(), Err(DecodeError));
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline_url 5"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_url_5() {
        let cmd = run("133;C;cmdline_url=echo bobr%kurwa").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line(), Err(DecodeError));
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline_url 6"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_url_6() {
        let cmd = run("133;C;cmdline_url=echo bobr kurwa%20").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line().unwrap(), "echo bobr kurwa ");
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline_url 7"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_url_7() {
        let cmd = run("133;C;cmdline_url=echo bobr kurwa%2").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line(), Err(DecodeError));
    }

    // upstream test: "OSC 133: end_input_start_output with cmdline_url 8"
    #[test]
    fn osc133_end_input_start_output_with_cmdline_url_8() {
        let cmd = run("133;C;cmdline_url=echo bobr kurwa%").unwrap();
        assert_eq!(cmd.action, Action::EndInputStartOutput);
        assert_eq!(cmd.write_command_line(), Err(DecodeError));
    }

    // upstream test: "OSC 133: fresh_line"
    #[test]
    fn osc133_fresh_line() {
        let cmd = run("133;L").unwrap();
        assert_eq!(cmd.action, Action::FreshLine);
    }

    // upstream test: "OSC 133: fresh_line extra contents"
    #[test]
    fn osc133_fresh_line_extra_contents() {
        assert_eq!(run("133;Lol"), None);
        assert_eq!(run("133;L;aid=foo"), None);
    }

    // upstream test: "OSC 133: fresh_line_new_prompt"
    #[test]
    fn osc133_fresh_line_new_prompt() {
        let cmd = run("133;A").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
        assert_eq!(cmd.read_option(PromptOption::Aid), None);
        assert_eq!(cmd.read_click(), None);
    }

    // upstream test: "OSC 133: fresh_line_new_prompt with aid"
    #[test]
    fn osc133_fresh_line_new_prompt_with_aid() {
        let cmd = run("133;A;aid=14").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
        assert_eq!(cmd.read_str(PromptOption::Aid).as_deref(), Some("14"));
    }

    // upstream test: "OSC 133: fresh_line_new_prompt with '=' in aid"
    #[test]
    fn osc133_fresh_line_new_prompt_with_eq_in_aid() {
        let cmd = run("133;A;aid=a=b").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
        assert_eq!(cmd.read_str(PromptOption::Aid).as_deref(), Some("a=b"));
    }

    // upstream test: "OSC 133: fresh_line_new_prompt with cl=line"
    #[test]
    fn osc133_fresh_line_new_prompt_with_cl_line() {
        let cmd = run("133;A;cl=line").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
        assert_eq!(cmd.read_click(), Some(Click::Line));
    }

    // upstream test: "OSC 133: fresh_line_new_prompt with cl=m"
    #[test]
    fn osc133_fresh_line_new_prompt_with_cl_m() {
        let cmd = run("133;A;cl=m").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
        assert_eq!(cmd.read_click(), Some(Click::Multiple));
    }

    // upstream test: "OSC 133: fresh_line_new_prompt with invalid cl"
    #[test]
    fn osc133_fresh_line_new_prompt_with_invalid_cl() {
        let cmd = run("133;A;cl=invalid").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
        assert_eq!(cmd.read_click(), None);
    }

    // upstream test: "OSC 133: fresh_line_new_prompt with trailing ;"
    #[test]
    fn osc133_fresh_line_new_prompt_with_trailing_semicolon() {
        let cmd = run("133;A;").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
    }

    // upstream test: "OSC 133: fresh_line_new_prompt with bare key"
    #[test]
    fn osc133_fresh_line_new_prompt_with_bare_key() {
        let cmd = run("133;A;barekey").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
        assert_eq!(cmd.read_str(PromptOption::Aid), None);
        assert_eq!(cmd.read_click(), None);
    }

    // upstream test: "OSC 133: fresh_line_new_prompt with multiple options"
    #[test]
    fn osc133_fresh_line_new_prompt_with_multiple_options() {
        let cmd = run("133;A;aid=foo;cl=line").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
        assert_eq!(cmd.read_str(PromptOption::Aid).as_deref(), Some("foo"));
        assert_eq!(cmd.read_click(), Some(Click::Line));
    }

    // upstream test: "OSC 133: fresh_line_new_prompt default redraw"
    #[test]
    fn osc133_fresh_line_new_prompt_default_redraw() {
        let cmd = run("133;A").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
        assert_eq!(cmd.read_redraw(), None);
    }

    // upstream test: "OSC 133: fresh_line_new_prompt with redraw=0"
    #[test]
    fn osc133_fresh_line_new_prompt_with_redraw_0() {
        let cmd = run("133;A;redraw=0").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
        assert_eq!(cmd.read_redraw(), Some(Redraw::False));
    }

    // upstream test: "OSC 133: fresh_line_new_prompt with redraw=1"
    #[test]
    fn osc133_fresh_line_new_prompt_with_redraw_1() {
        let cmd = run("133;A;redraw=1").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
        assert_eq!(cmd.read_redraw(), Some(Redraw::True));
    }

    // upstream test: "OSC 133: fresh_line_new_prompt with invalid redraw"
    #[test]
    fn osc133_fresh_line_new_prompt_with_invalid_redraw() {
        let cmd = run("133;A;redraw=x").unwrap();
        assert_eq!(cmd.action, Action::FreshLineNewPrompt);
        assert_eq!(cmd.read_redraw(), None);
    }

    // upstream test: "OSC 133: prompt_start"
    #[test]
    fn osc133_prompt_start() {
        let cmd = run("133;P").unwrap();
        assert_eq!(cmd.action, Action::PromptStart);
        assert_eq!(cmd.read_prompt_kind(), None);
    }

    // upstream test: "OSC 133: prompt_start with k=i"
    #[test]
    fn osc133_prompt_start_with_k_i() {
        let cmd = run("133;P;k=i").unwrap();
        assert_eq!(cmd.action, Action::PromptStart);
        assert_eq!(cmd.read_prompt_kind(), Some(PromptKind::Initial));
    }

    // upstream test: "OSC 133: prompt_start with k=r"
    #[test]
    fn osc133_prompt_start_with_k_r() {
        let cmd = run("133;P;k=r").unwrap();
        assert_eq!(cmd.action, Action::PromptStart);
        assert_eq!(cmd.read_prompt_kind(), Some(PromptKind::Right));
    }

    // upstream test: "OSC 133: prompt_start with k=c"
    #[test]
    fn osc133_prompt_start_with_k_c() {
        let cmd = run("133;P;k=c").unwrap();
        assert_eq!(cmd.action, Action::PromptStart);
        assert_eq!(cmd.read_prompt_kind(), Some(PromptKind::Continuation));
    }

    // upstream test: "OSC 133: prompt_start with k=s"
    #[test]
    fn osc133_prompt_start_with_k_s() {
        let cmd = run("133;P;k=s").unwrap();
        assert_eq!(cmd.action, Action::PromptStart);
        assert_eq!(cmd.read_prompt_kind(), Some(PromptKind::Secondary));
    }

    // upstream test: "OSC 133: prompt_start with invalid k"
    #[test]
    fn osc133_prompt_start_with_invalid_k() {
        let cmd = run("133;P;k=x").unwrap();
        assert_eq!(cmd.action, Action::PromptStart);
        assert_eq!(cmd.read_prompt_kind(), None);
    }

    // upstream test: "OSC 133: prompt_start extra contents"
    #[test]
    fn osc133_prompt_start_extra_contents() {
        assert_eq!(run("133;Pextra"), None);
    }

    // upstream test: "OSC 133: new_command"
    #[test]
    fn osc133_new_command() {
        let cmd = run("133;N").unwrap();
        assert_eq!(cmd.action, Action::NewCommand);
        assert_eq!(cmd.read_str(PromptOption::Aid), None);
        assert_eq!(cmd.read_click(), None);
    }

    // upstream test: "OSC 133: new_command with aid"
    #[test]
    fn osc133_new_command_with_aid() {
        let cmd = run("133;N;aid=foo").unwrap();
        assert_eq!(cmd.action, Action::NewCommand);
        assert_eq!(cmd.read_str(PromptOption::Aid).as_deref(), Some("foo"));
    }

    // upstream test: "OSC 133: new_command with cl=line"
    #[test]
    fn osc133_new_command_with_cl_line() {
        let cmd = run("133;N;cl=line").unwrap();
        assert_eq!(cmd.action, Action::NewCommand);
        assert_eq!(cmd.read_click(), Some(Click::Line));
    }

    // upstream test: "OSC 133: new_command with multiple options"
    #[test]
    fn osc133_new_command_with_multiple_options() {
        let cmd = run("133;N;aid=foo;cl=line").unwrap();
        assert_eq!(cmd.action, Action::NewCommand);
        assert_eq!(cmd.read_str(PromptOption::Aid).as_deref(), Some("foo"));
        assert_eq!(cmd.read_click(), Some(Click::Line));
    }

    // upstream test: "OSC 133: new_command extra contents"
    #[test]
    fn osc133_new_command_extra_contents() {
        assert_eq!(run("133;Nextra"), None);
    }

    // upstream test: "OSC 133: end_prompt_start_input"
    #[test]
    fn osc133_end_prompt_start_input() {
        let cmd = run("133;B").unwrap();
        assert_eq!(cmd.action, Action::EndPromptStartInput);
    }

    // upstream test: "OSC 133: end_prompt_start_input extra contents"
    #[test]
    fn osc133_end_prompt_start_input_extra_contents() {
        assert_eq!(run("133;Bextra"), None);
    }

    // upstream test: "OSC 133: end_prompt_start_input with options"
    #[test]
    fn osc133_end_prompt_start_input_with_options() {
        let cmd = run("133;B;aid=foo").unwrap();
        assert_eq!(cmd.action, Action::EndPromptStartInput);
        assert_eq!(cmd.read_str(PromptOption::Aid).as_deref(), Some("foo"));
    }

    // upstream test: "OSC 133: end_prompt_start_input_terminate_eol"
    #[test]
    fn osc133_end_prompt_start_input_terminate_eol() {
        let cmd = run("133;I").unwrap();
        assert_eq!(cmd.action, Action::EndPromptStartInputTerminateEol);
    }

    // upstream test: "OSC 133: end_prompt_start_input_terminate_eol extra contents"
    #[test]
    fn osc133_end_prompt_start_input_terminate_eol_extra_contents() {
        assert_eq!(run("133;Iextra"), None);
    }

    // upstream test: "OSC 133: end_prompt_start_input_terminate_eol with options"
    #[test]
    fn osc133_end_prompt_start_input_terminate_eol_with_options() {
        let cmd = run("133;I;aid=foo").unwrap();
        assert_eq!(cmd.action, Action::EndPromptStartInputTerminateEol);
        assert_eq!(cmd.read_str(PromptOption::Aid).as_deref(), Some("foo"));
    }

    // upstream test: "OSC 133: end_command"
    #[test]
    fn osc133_end_command() {
        let cmd = run("133;D").unwrap();
        assert_eq!(cmd.action, Action::EndCommand);
        assert_eq!(cmd.read_exit_code(), None);
        assert_eq!(cmd.read_str(PromptOption::Aid), None);
        assert_eq!(cmd.read_str(PromptOption::Err), None);
    }

    // upstream test: "OSC 133: end_command extra contents"
    #[test]
    fn osc133_end_command_extra_contents() {
        assert_eq!(run("133;Dextra"), None);
    }

    // upstream test: "OSC 133: end_command with exit code 0"
    #[test]
    fn osc133_end_command_with_exit_code_0() {
        let cmd = run("133;D;0").unwrap();
        assert_eq!(cmd.action, Action::EndCommand);
        assert_eq!(cmd.read_exit_code(), Some(0));
    }

    // upstream test: "OSC 133: end_command with exit code and aid"
    #[test]
    fn osc133_end_command_with_exit_code_and_aid() {
        let cmd = run("133;D;12;aid=foo").unwrap();
        assert_eq!(cmd.action, Action::EndCommand);
        assert_eq!(cmd.read_str(PromptOption::Aid).as_deref(), Some("foo"));
        assert_eq!(cmd.read_exit_code(), Some(12));
    }

    // upstream test: "Option.read aid"
    #[test]
    fn option_read_aid() {
        assert_eq!(PromptOption::Aid.read("aid=test123"), Some(OptionValue::Str("test123".into())));
        assert_eq!(PromptOption::Aid.read("cl=line;aid=myaid;k=i"), Some(OptionValue::Str("myaid".into())));
        assert_eq!(PromptOption::Aid.read("cl=line;k=i"), None);
        assert_eq!(PromptOption::Aid.read("aid="), Some(OptionValue::Str(String::new())));
        assert_eq!(PromptOption::Aid.read("k=i;aid=last"), Some(OptionValue::Str("last".into())));
        assert_eq!(PromptOption::Aid.read("aid=first;k=i"), Some(OptionValue::Str("first".into())));
        assert_eq!(PromptOption::Aid.read(""), None);
        assert_eq!(PromptOption::Aid.read("aid"), None);
        assert_eq!(PromptOption::Aid.read(";;aid=value;;"), Some(OptionValue::Str("value".into())));
    }

    // upstream test: "Option.read cl"
    #[test]
    fn option_read_cl() {
        assert_eq!(PromptOption::Cl.read("cl=line"), Some(OptionValue::Click(Click::Line)));
        assert_eq!(PromptOption::Cl.read("cl=m"), Some(OptionValue::Click(Click::Multiple)));
        assert_eq!(PromptOption::Cl.read("cl=v"), Some(OptionValue::Click(Click::ConservativeVertical)));
        assert_eq!(PromptOption::Cl.read("cl=w"), Some(OptionValue::Click(Click::SmartVertical)));
        assert_eq!(PromptOption::Cl.read("cl=invalid"), None);
        assert_eq!(PromptOption::Cl.read("aid=foo"), None);
    }

    // upstream test: "Option.read prompt_kind"
    #[test]
    fn option_read_prompt_kind() {
        assert_eq!(PromptOption::PromptKind.read("k=i"), Some(OptionValue::PromptKind(PromptKind::Initial)));
        assert_eq!(PromptOption::PromptKind.read("k=r"), Some(OptionValue::PromptKind(PromptKind::Right)));
        assert_eq!(PromptOption::PromptKind.read("k=c"), Some(OptionValue::PromptKind(PromptKind::Continuation)));
        assert_eq!(PromptOption::PromptKind.read("k=s"), Some(OptionValue::PromptKind(PromptKind::Secondary)));
        assert_eq!(PromptOption::PromptKind.read("k=x"), None);
        assert_eq!(PromptOption::PromptKind.read("k=ii"), None);
        assert_eq!(PromptOption::PromptKind.read("k="), None);
    }

    // upstream test: "Option.read err"
    #[test]
    fn option_read_err() {
        assert_eq!(PromptOption::Err.read("err=some_error"), Some(OptionValue::Str("some_error".into())));
        assert_eq!(PromptOption::Err.read("aid=foo"), None);
    }

    // upstream test: "Option.read redraw"
    #[test]
    fn option_read_redraw() {
        assert_eq!(PromptOption::Redraw.read("redraw=1"), Some(OptionValue::Redraw(Redraw::True)));
        assert_eq!(PromptOption::Redraw.read("redraw=0"), Some(OptionValue::Redraw(Redraw::False)));
        assert_eq!(PromptOption::Redraw.read("redraw=last"), Some(OptionValue::Redraw(Redraw::Last)));
        assert_eq!(PromptOption::Redraw.read("redraw=2"), None);
        assert_eq!(PromptOption::Redraw.read("redraw=10"), None);
        assert_eq!(PromptOption::Redraw.read("redraw="), None);
    }

    // upstream test: "Option.read special_key"
    #[test]
    fn option_read_special_key() {
        assert_eq!(PromptOption::SpecialKey.read("special_key=1"), Some(OptionValue::SpecialKey(true)));
        assert_eq!(PromptOption::SpecialKey.read("special_key=0"), Some(OptionValue::SpecialKey(false)));
        assert_eq!(PromptOption::SpecialKey.read("special_key=x"), None);
    }

    // upstream test: "Option.read click_events"
    #[test]
    fn option_read_click_events() {
        assert_eq!(PromptOption::ClickEvents.read("click_events=yes"), None);
        assert_eq!(PromptOption::ClickEvents.read("click_events=0"), None);
        assert_eq!(PromptOption::ClickEvents.read("click_events=1"), Some(OptionValue::ClickEvents(ClickEvents::Absolute)));
        assert_eq!(PromptOption::ClickEvents.read("click_events=2"), Some(OptionValue::ClickEvents(ClickEvents::Relative)));
    }

    // upstream test: "Option.read exit_code"
    #[test]
    fn option_read_exit_code() {
        assert_eq!(PromptOption::ExitCode.read("42"), Some(OptionValue::ExitCode(42)));
        assert_eq!(PromptOption::ExitCode.read("0"), Some(OptionValue::ExitCode(0)));
        assert_eq!(PromptOption::ExitCode.read("-1"), Some(OptionValue::ExitCode(-1)));
        assert_eq!(PromptOption::ExitCode.read("abc"), None);
        assert_eq!(PromptOption::ExitCode.read("127;aid=foo"), Some(OptionValue::ExitCode(127)));
    }

    // upstream test: "OSC 133: exit codes reject digit separators"
    #[test]
    fn osc133_exit_codes_reject_digit_separators() {
        let cmd = run("133;D;-4_2;aid=foo").unwrap();
        assert_eq!(cmd.read_exit_code(), None);
    }
}
