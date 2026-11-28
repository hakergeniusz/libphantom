// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/tmux/control.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Mirrors upstream `src/terminal/tmux/control.zig` (tmux control mode parser).
//! Zig's oniguruma `Regex` matchers are replaced by byte-slice matchers with the
//! same greedy-capture semantics; the wire behavior and all 33 upstream cases
//! are preserved. Owned `Vec<u8>` payloads replace slices that borrow the
//! parser buffer in Zig (D11 ownership accommodation), so notification data
//! stays valid after the next `put`.

/// Upstream `Parser.State`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Idle,
    Broken,
    Notification,
    Block,
}

/// Upstream `Allocator.Error` subset returned by `Parser.put`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PutError {
    OutOfMemory,
}

/// Upstream `Parser.BlockTerminator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlockTerminator {
    End,
    Err,
}

/// Upstream `Notification` tagged union. Slice payloads become owned byte
/// vectors; numeric payloads keep the upstream `usize` type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notification {
    Enter,
    Exit,
    BlockEnd(Vec<u8>),
    BlockErr(Vec<u8>),
    Output { pane_id: usize, data: Vec<u8> },
    SessionChanged { id: usize, name: Vec<u8> },
    SessionsChanged,
    LayoutChange {
        window_id: usize,
        layout: Vec<u8>,
        visible_layout: Vec<u8>,
        raw_flags: Vec<u8>,
    },
    WindowAdd { id: usize },
    WindowClose { id: usize },
    WindowRenamed { id: usize, name: Vec<u8> },
    WindowPaneChanged { window_id: usize, pane_id: usize },
    SessionWindowChanged { session_id: usize, window_id: usize },
    ClientDetached { client: Vec<u8> },
    ClientSessionChanged {
        client: Vec<u8>,
        session_id: usize,
        name: Vec<u8>,
    },
}

/// Upstream `Parser`.
pub struct Parser {
    state: State,
    buffer: Vec<u8>,
    max_bytes: usize,
}

impl Default for Parser {
    fn default() -> Self {
        Self {
            state: State::Idle,
            buffer: Vec::new(),
            max_bytes: 1024 * 1024,
        }
    }
}

impl Parser {
    /// Upstream `Parser.init` with an explicit byte limit (used by the
    /// `max_bytes` upstream cases).
    pub fn with_max_bytes(max_bytes: usize) -> Self {
        Self {
            max_bytes,
            ..Self::default()
        }
    }

    /// Upstream `Parser.deinit`: a broken parser already dropped its buffer.
    pub fn deinit(&mut self) {
        if self.state == State::Broken {
            return;
        }
        self.buffer.clear();
        self.buffer.shrink_to_fit();
    }

    /// True when the parser has entered the broken state. Mirrors the
    /// `c.state == .broken` assertions in the upstream cases.
    pub fn is_broken(&self) -> bool {
        self.state == State::Broken
    }

    /// True when the parser is idle. Mirrors `c.state == .idle`.
    pub fn is_idle(&self) -> bool {
        self.state == State::Idle
    }

    /// Upstream `Parser.put`: feed one byte, optionally emitting a notification.
    pub fn put(&mut self, byte: u8) -> Result<Option<Notification>, PutError> {
        // Broken check comes first: the buffer is already gone in Zig.
        if self.state == State::Broken {
            return Ok(None);
        }

        match self.state {
            State::Idle => {
                if byte != b'%' {
                    self.broken();
                    return Ok(Some(Notification::Exit));
                }
                self.buffer.clear();
                self.state = State::Notification;
            }
            State::Notification => {
                if byte == b'\n' {
                    // Upstream turns a parse error into `null` here. The Rust
                    // byte matchers cannot fail to initialize, so the only
                    // possible failure is a non-matching line.
                    return Ok(self.parse_notification());
                }
            }
            State::Block => {
                if byte == b'\n' {
                    let idx = match self.buffer.iter().rposition(|&b| b == b'\n') {
                        Some(v) => v + 1,
                        None => 0,
                    };
                    let line = &self.buffer[idx..];
                    if let Some(terminator) = parse_block_terminator(line) {
                        let mut end = idx;
                        while end > 0
                            && (self.buffer[end - 1] == b'\r' || self.buffer[end - 1] == b'\n')
                        {
                            end -= 1;
                        }
                        // Important: upstream does not clear the buffer here
                        // because the notification payload points into it.
                        let output = self.buffer[..end].to_vec();
                        self.state = State::Idle;
                        return Ok(Some(match terminator {
                            BlockTerminator::End => Notification::BlockEnd(output),
                            BlockTerminator::Err => Notification::BlockErr(output),
                        }));
                    }
                }
            }
            State::Broken => return Ok(None),
        }

        // Only enforce the limit on stored bytes, so a line filling the
        // buffer exactly can still be terminated by its '\n'.
        if self.buffer.len() >= self.max_bytes {
            self.broken();
            return Err(PutError::OutOfMemory);
        }
        self.buffer.push(byte);
        Ok(None)
    }

    fn broken(&mut self) {
        self.state = State::Broken;
        self.buffer.clear();
        self.buffer.shrink_to_fit();
    }

    /// Upstream `Parser.parseNotification`. On any non-match it clears the
    /// buffer and returns to idle (the upstream `break :cmd` fall-through).
    fn parse_notification(&mut self) -> Option<Notification> {
        let mut line: &[u8] = &self.buffer;
        if line.last() == Some(&b'\r') {
            line = &line[..line.len() - 1];
        }
        let cmd_end = line.iter().position(|&b| b == b' ').unwrap_or(line.len());
        let cmd = &line[..cmd_end];

        let notification = match cmd {
            b"%begin" => {
                self.state = State::Block;
                self.buffer.clear();
                return None;
            }
            b"%output" => parse_output(line).map(|(pane_id, data)| Notification::Output {
                pane_id,
                data: data.to_vec(),
            }),
            b"%session-changed" => {
                parse_tagged_name(line, b"%session-changed $", b' ').map(|(id, name)| {
                    Notification::SessionChanged {
                        id,
                        name: name.to_vec(),
                    }
                })
            }
            b"%sessions-changed" => {
                if line == b"%sessions-changed" {
                    Some(Notification::SessionsChanged)
                } else {
                    None
                }
            }
            b"%layout-change" => parse_layout_change(line),
            b"%window-add" => line
                .strip_prefix(b"%window-add @")
                .and_then(parse_decimal_id)
                .map(|id| Notification::WindowAdd { id }),
            b"%window-close" | b"%unlinked-window-close" => {
                let prefix = if cmd == b"%window-close" {
                    &b"%window-close @"[..]
                } else {
                    &b"%unlinked-window-close @"[..]
                };
                line.strip_prefix(prefix)
                    .and_then(parse_decimal_id)
                    .map(|id| Notification::WindowClose { id })
            }
            b"%window-renamed" => {
                parse_tagged_name(line, b"%window-renamed @", b' ').map(|(id, name)| {
                    Notification::WindowRenamed {
                        id,
                        name: name.to_vec(),
                    }
                })
            }
            b"%window-pane-changed" => parse_window_pane_changed(line),
            b"%session-window-changed" => parse_session_window_changed(line),
            b"%client-detached" => line
                .strip_prefix(b"%client-detached ")
                .filter(|client| !client.is_empty())
                .map(|client| Notification::ClientDetached {
                    client: client.to_vec(),
                }),
            b"%exit" => Some(Notification::Exit),
            b"%client-session-changed" => parse_client_session_changed(line),
            _ => None,
        };

        let clear_buffer = match &notification {
            // Upstream keeps the buffer for notifications whose payload
            // borrows it; value-only notifications clear it.
            Some(Notification::SessionChanged { .. })
            | Some(Notification::LayoutChange { .. })
            | Some(Notification::WindowRenamed { .. })
            | Some(Notification::ClientDetached { .. })
            | Some(Notification::ClientSessionChanged { .. }) => false,
            _ => true,
        };
        if clear_buffer {
            self.buffer.clear();
        }
        self.state = State::Idle;
        notification
    }
}

/// Upstream `parseDecimalId`: non-empty decimal run that fits in `usize`.
fn parse_decimal_id(text: &[u8]) -> Option<usize> {
    if text.is_empty() || !text.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(text).ok()?.parse::<usize>().ok()
}

/// Zig `std.fmt.parseInt(usize, s, 10)` as used by the terminator and regex
/// branches (`catch unreachable` in upstream is preserved by `expect`).
fn parse_usize_decimal(text: &[u8]) -> Option<usize> {
    std::str::from_utf8(text).ok()?.parse::<usize>().ok()
}

fn expect_usize(text: &[u8]) -> usize {
    parse_usize_decimal(text).expect("tmux control mode: numeric id overflow")
}

/// Upstream `parseBlockTerminator`: tokenize on spaces (collapsing repeats),
/// strip one trailing '\r', then require exactly four fields with the last
/// three being decimal numbers.
fn parse_block_terminator(line_raw: &[u8]) -> Option<BlockTerminator> {
    let line = if line_raw.last() == Some(&b'\r') {
        &line_raw[..line_raw.len() - 1]
    } else {
        line_raw
    };
    let mut fields = line.split(|&b| b == b' ').filter(|s| !s.is_empty());
    let cmd = fields.next()?;
    let terminator = match cmd {
        b"%end" => BlockTerminator::End,
        b"%error" => BlockTerminator::Err,
        _ => return None,
    };
    let time = fields.next()?;
    let command_id = fields.next()?;
    let flags = fields.next()?;
    if fields.next().is_some() {
        return None;
    }
    parse_usize_decimal(time)?;
    parse_usize_decimal(command_id)?;
    parse_usize_decimal(flags)?;
    Some(terminator)
}

/// `%output %<pane> <data>`: data is taken verbatim to end of line.
fn parse_output(line: &[u8]) -> Option<(usize, &[u8])> {
    let prefix = b"%output %";
    let rest = line.strip_prefix(prefix)?;
    let split = rest.iter().position(|&b| b == b' ')?;
    let id = parse_decimal_id(&rest[..split])?;
    Some((id, &rest[split + 1..]))
}

/// `^%<cmd> @<digits> (.+)$` (window-renamed) and
/// `^%session-changed \$<digits> (.+)$`: the `(.+)` capture is greedy to end.
fn parse_tagged_name<'a>(line: &'a [u8], prefix: &[u8], tag: u8) -> Option<(usize, &'a [u8])> {
    let rest = line.strip_prefix(prefix)?;
    let digits_end = rest.iter().position(|b| !b.is_ascii_digit()).unwrap_or(rest.len());
    if digits_end == 0 || rest.get(digits_end) != Some(&tag) {
        return None;
    }
    let id = expect_usize(&rest[..digits_end]);
    let name = &rest[digits_end + 1..];
    if name.is_empty() {
        return None;
    }
    Some((id, name))
}

fn join_bytes(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        out.extend_from_slice(part);
    }
    out
}

/// `^%layout-change @([0-9]+) (.+) (.+) (.*)$`. Greedy captures mean the
/// first group absorbs everything but the final two space-separated fields.
fn parse_layout_change(line: &[u8]) -> Option<Notification> {
    let rest = line.strip_prefix(b"%layout-change @")?;
    let digits_end = rest.iter().position(|b| !b.is_ascii_digit()).unwrap_or(rest.len());
    if digits_end == 0 || rest.get(digits_end) != Some(&b' ') {
        return None;
    }
    let id = expect_usize(&rest[..digits_end]);
    let tail = &rest[digits_end + 1..];
    let parts: Vec<&[u8]> = tail.split(|&b| b == b' ').collect();
    if parts.len() < 3 {
        return None;
    }
    let split_at = parts.len() - 2;
    let layout = join_bytes(&parts[..split_at]);
    let visible_layout = parts[split_at];
    let raw_flags = parts[split_at + 1];
    if layout.is_empty() || visible_layout.is_empty() {
        return None;
    }
    Some(Notification::LayoutChange {
        window_id: id,
        layout,
        visible_layout: visible_layout.to_vec(),
        raw_flags: raw_flags.to_vec(),
    })
}

/// `^%window-pane-changed @([0-9]+) %([0-9]+)$`.
fn parse_window_pane_changed(line: &[u8]) -> Option<Notification> {
    let rest = line.strip_prefix(b"%window-pane-changed @")?;
    let digits_end = rest.iter().position(|b| !b.is_ascii_digit()).unwrap_or(rest.len());
    if digits_end == 0
        || rest.get(digits_end) != Some(&b' ')
        || rest.get(digits_end + 1) != Some(&b'%')
    {
        return None;
    }
    let window_id = expect_usize(&rest[..digits_end]);
    let pane = &rest[digits_end + 2..];
    if pane.is_empty() || !pane.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let pane_id = expect_usize(pane);
    Some(Notification::WindowPaneChanged {
        window_id,
        pane_id,
    })
}

/// `%session-window-changed $<session> @<window>` (cutPrefix + find " @").
fn parse_session_window_changed(line: &[u8]) -> Option<Notification> {
    let rest = line.strip_prefix(b"%session-window-changed $")?;
    let split = rest.windows(2).position(|w| w == b" @")?;
    let session_id = parse_decimal_id(&rest[..split])?;
    let window_id = parse_decimal_id(&rest[split + 2..])?;
    Some(Notification::SessionWindowChanged {
        session_id,
        window_id,
    })
}

/// `^%client-session-changed (.+) \$([0-9]+) (.+)$` with greedy `(.+)`.
fn parse_client_session_changed(line: &[u8]) -> Option<Notification> {
    let rest = line.strip_prefix(b"%client-session-changed ")?;
    let split = rest.windows(2).rposition(|w| w == b" $")?;
    let client = &rest[..split];
    if client.is_empty() {
        return None;
    }
    let after = &rest[split + 2..];
    let digits_end = after.iter().position(|b| !b.is_ascii_digit()).unwrap_or(after.len());
    if digits_end == 0 || after.get(digits_end) != Some(&b' ') {
        return None;
    }
    let session_id = expect_usize(&after[..digits_end]);
    let name = &after[digits_end + 1..];
    if name.is_empty() {
        return None;
    }
    Some(Notification::ClientSessionChanged {
        client: client.to_vec(),
        session_id,
        name: name.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_parser() -> Parser {
        Parser::default()
    }

    fn feed(parser: &mut Parser, bytes: &[u8]) {
        for &byte in bytes {
            assert!(
                parser.put(byte).unwrap().is_none(),
                "unexpected notification while feeding {:?}",
                bytes
            );
        }
    }

    fn end(parser: &mut Parser) -> Notification {
        parser.put(b'\n').unwrap().expect("expected a notification")
    }

    // upstream test: "tmux begin/end empty"
    #[test]
    fn begin_end_empty() {
        let mut c = new_parser();
        feed(&mut c, b"%begin 1578922740 269 1\n");
        feed(&mut c, b"%end 1578922740 269 1");
        let n = end(&mut c);
        assert_eq!(Notification::BlockEnd(Vec::new()), n);
        assert!(matches!(n, Notification::BlockEnd(ref data) if data.is_empty()));
    }

    // upstream test: "tmux begin/error empty"
    #[test]
    fn begin_error_empty() {
        let mut c = new_parser();
        feed(&mut c, b"%begin 1578922740 269 1\n");
        feed(&mut c, b"%error 1578922740 269 1");
        let n = end(&mut c);
        assert!(matches!(n, Notification::BlockErr(ref data) if data.is_empty()));
    }

    // upstream test: "tmux notification exactly max_bytes"
    #[test]
    fn notification_exactly_max_bytes() {
        let line = b"%sessions-changed";
        let mut c = Parser::with_max_bytes(line.len());
        for _ in 0..2 {
            feed(&mut c, line);
            assert_eq!(Notification::SessionsChanged, end(&mut c));
        }
    }

    // upstream test: "tmux block terminator exactly max_bytes"
    #[test]
    fn block_terminator_exactly_max_bytes() {
        let block = b"hello\n%end 1578922740 269 1";
        let mut c = Parser::with_max_bytes(block.len());
        feed(&mut c, b"%begin 1578922740 269 1\n");
        feed(&mut c, block);
        let n = end(&mut c);
        assert!(matches!(n, Notification::BlockEnd(ref data) if data == b"hello"));
    }

    // upstream test: "tmux exceeding max_bytes"
    #[test]
    fn exceeding_max_bytes() {
        let line = b"%sessions-changed";
        let mut c = Parser::with_max_bytes(line.len() - 1);
        feed(&mut c, &line[..line.len() - 1]);
        assert_eq!(Err(PutError::OutOfMemory), c.put(line[line.len() - 1]));
        assert!(c.put(b'\n').unwrap().is_none());
    }

    // upstream test: "tmux begin/end data"
    #[test]
    fn begin_end_data() {
        let mut c = new_parser();
        feed(&mut c, b"%begin 1578922740 269 1\n");
        feed(&mut c, b"hello\nworld\n");
        feed(&mut c, b"%end 1578922740 269 1");
        let n = end(&mut c);
        assert!(matches!(n, Notification::BlockEnd(ref data) if data == b"hello\nworld"));
    }

    // upstream test: "tmux block payload may start with %end"
    #[test]
    fn block_payload_may_start_with_end() {
        let mut c = new_parser();
        feed(&mut c, b"%begin 1 1 1\n");
        feed(&mut c, b"%end not really\n");
        feed(&mut c, b"hello\n");
        feed(&mut c, b"%end 1 1 1");
        let n = end(&mut c);
        assert!(
            matches!(n, Notification::BlockEnd(ref data) if data == b"%end not really\nhello")
        );
    }

    // upstream test: "tmux block payload may start with %error"
    #[test]
    fn block_payload_may_start_with_error() {
        let mut c = new_parser();
        feed(&mut c, b"%begin 1 1 1\n");
        feed(&mut c, b"%error not really\n");
        feed(&mut c, b"hello\n");
        feed(&mut c, b"%end 1 1 1");
        let n = end(&mut c);
        assert!(
            matches!(n, Notification::BlockEnd(ref data) if data == b"%error not really\nhello")
        );
    }

    // upstream test: "tmux block may terminate with real %error after misleading payload"
    #[test]
    fn block_may_terminate_with_real_error_after_misleading_payload() {
        let mut c = new_parser();
        feed(&mut c, b"%begin 1 1 1\n");
        feed(&mut c, b"%error not really\n");
        feed(&mut c, b"hello\n");
        feed(&mut c, b"%error 1 1 1");
        let n = end(&mut c);
        assert!(
            matches!(n, Notification::BlockErr(ref data) if data == b"%error not really\nhello")
        );
    }

    // upstream test: "tmux block terminator requires exact token count"
    #[test]
    fn block_terminator_requires_exact_token_count() {
        let mut c = new_parser();
        feed(&mut c, b"%begin 1 1 1\n");
        feed(&mut c, b"%end 1 1 1 trailing\n");
        feed(&mut c, b"hello\n");
        feed(&mut c, b"%end 1 1 1");
        let n = end(&mut c);
        assert!(
            matches!(n, Notification::BlockEnd(ref data) if data == b"%end 1 1 1 trailing\nhello")
        );
    }

    // upstream test: "tmux block terminator requires numeric metadata"
    #[test]
    fn block_terminator_requires_numeric_metadata() {
        let mut c = new_parser();
        feed(&mut c, b"%begin 1 1 1\n");
        feed(&mut c, b"%end foo bar baz\n");
        feed(&mut c, b"hello\n");
        feed(&mut c, b"%end 1 1 1");
        let n = end(&mut c);
        assert!(
            matches!(n, Notification::BlockEnd(ref data) if data == b"%end foo bar baz\nhello")
        );
    }

    // upstream test: "tmux output"
    #[test]
    fn output() {
        let mut c = new_parser();
        feed(&mut c, b"%output %42 foo bar baz");
        let n = end(&mut c);
        assert!(matches!(
            n,
            Notification::Output { pane_id: 42, ref data } if data == b"foo bar baz"
        ));
    }

    // upstream test: "tmux output with invalid UTF-8"
    #[test]
    fn output_with_invalid_utf8() {
        let mut c = new_parser();
        // tmux does not escape bytes at or above 0x80.
        feed(&mut c, b"%output %42 a\xff\xc3b");
        let n = end(&mut c);
        assert!(matches!(
            n,
            Notification::Output { pane_id: 42, ref data } if data == b"a\xff\xc3b"
        ));
    }

    // upstream test: "tmux output with empty data"
    #[test]
    fn output_with_empty_data() {
        let mut c = new_parser();
        feed(&mut c, b"%output %42 ");
        let n = end(&mut c);
        assert!(matches!(
            n,
            Notification::Output { pane_id: 42, ref data } if data.is_empty()
        ));
    }

    // upstream test: "tmux output rejects an oversized id"
    #[test]
    fn output_rejects_an_oversized_id() {
        let mut c = new_parser();
        feed(&mut c, b"%output %1111111111111111111111 foo");
        assert!(c.put(b'\n').unwrap().is_none());
        assert!(c.is_idle());
    }

    // upstream test: "tmux output rejects malformed lines"
    #[test]
    fn output_rejects_malformed_lines() {
        let lines: [&[u8]; 5] = [
            b"%output",
            b"%output %42",
            b"%output 42 foo",
            b"%output % foo",
            b"%output %4x2 foo",
        ];
        for line in lines {
            let mut c = new_parser();
            feed(&mut c, line);
            assert!(c.put(b'\n').unwrap().is_none());
            assert!(c.is_idle());
        }
    }

    // upstream test: "tmux session-changed"
    #[test]
    fn session_changed() {
        let mut c = new_parser();
        feed(&mut c, b"%session-changed $42 foo");
        let n = end(&mut c);
        assert!(matches!(
            n,
            Notification::SessionChanged { id: 42, ref name } if name == b"foo"
        ));
    }

    // upstream test: "tmux sessions-changed"
    #[test]
    fn sessions_changed() {
        let mut c = new_parser();
        feed(&mut c, b"%sessions-changed");
        assert_eq!(Notification::SessionsChanged, end(&mut c));
    }

    // upstream test: "tmux sessions-changed carriage return"
    #[test]
    fn sessions_changed_carriage_return() {
        let mut c = new_parser();
        feed(&mut c, b"%sessions-changed\r");
        assert_eq!(Notification::SessionsChanged, end(&mut c));
    }

    // upstream test: "tmux layout-change"
    #[test]
    fn layout_change() {
        let mut c = new_parser();
        feed(
            &mut c,
            b"%layout-change @2 1234x791,0,0{617x791,0,0,0,617x791,618,0,1} 1234x791,0,0{617x791,0,0,0,617x791,618,0,1} *-",
        );
        let n = end(&mut c);
        match n {
            Notification::LayoutChange {
                window_id,
                layout,
                visible_layout,
                raw_flags,
            } => {
                assert_eq!(2, window_id);
                assert_eq!(b"1234x791,0,0{617x791,0,0,0,617x791,618,0,1}", &layout[..]);
                assert_eq!(
                    b"1234x791,0,0{617x791,0,0,0,617x791,618,0,1}",
                    &visible_layout[..]
                );
                assert_eq!(b"*-", &raw_flags[..]);
            }
            other => panic!("unexpected notification: {:?}", other),
        }
    }

    // upstream test: "tmux window-add"
    #[test]
    fn window_add() {
        let mut c = new_parser();
        feed(&mut c, b"%window-add @14");
        assert_eq!(Notification::WindowAdd { id: 14 }, end(&mut c));
    }

    // upstream test: "tmux window-close"
    #[test]
    fn window_close() {
        let mut c = new_parser();
        feed(&mut c, b"%window-close @7");
        assert_eq!(Notification::WindowClose { id: 7 }, end(&mut c));
    }

    // upstream test: "tmux unlinked-window-close"
    #[test]
    fn unlinked_window_close() {
        let mut c = new_parser();
        feed(&mut c, b"%unlinked-window-close @2");
        assert_eq!(Notification::WindowClose { id: 2 }, end(&mut c));
    }

    // upstream test: "tmux window-close rejects an oversized id"
    #[test]
    fn window_close_rejects_an_oversized_id() {
        let mut c = new_parser();
        feed(&mut c, b"%window-close @1111111111111111111111");
        assert!(c.put(b'\n').unwrap().is_none());
        assert!(c.is_idle());
    }

    // upstream test: "tmux window-close rejects trailing junk"
    #[test]
    fn window_close_rejects_trailing_junk() {
        let mut c = new_parser();
        feed(&mut c, b"%window-close @7 extra");
        assert!(c.put(b'\n').unwrap().is_none());
        assert!(c.is_idle());
    }

    // upstream test: "tmux window-renamed"
    #[test]
    fn window_renamed() {
        let mut c = new_parser();
        feed(&mut c, b"%window-renamed @42 bar");
        assert_eq!(
            Notification::WindowRenamed {
                id: 42,
                name: b"bar".to_vec()
            },
            end(&mut c)
        );
    }

    // upstream test: "tmux window-pane-changed"
    #[test]
    fn window_pane_changed() {
        let mut c = new_parser();
        feed(&mut c, b"%window-pane-changed @42 %2");
        assert_eq!(
            Notification::WindowPaneChanged {
                window_id: 42,
                pane_id: 2
            },
            end(&mut c)
        );
    }

    // upstream test: "tmux session-window-changed"
    #[test]
    fn session_window_changed() {
        let mut c = new_parser();
        feed(&mut c, b"%session-window-changed $0 @3");
        assert_eq!(
            Notification::SessionWindowChanged {
                session_id: 0,
                window_id: 3
            },
            end(&mut c)
        );
    }

    // upstream test: "tmux session-window-changed rejects an oversized id"
    #[test]
    fn session_window_changed_rejects_an_oversized_id() {
        let mut c = new_parser();
        feed(&mut c, b"%session-window-changed $1 @1111111111111111111111");
        assert!(c.put(b'\n').unwrap().is_none());
        assert!(c.is_idle());
    }

    // upstream test: "tmux exit"
    #[test]
    fn exit() {
        let mut c = new_parser();
        feed(&mut c, b"%exit");
        assert_eq!(Notification::Exit, end(&mut c));
        assert!(c.is_idle());
    }

    // upstream test: "tmux exit with reason"
    #[test]
    fn exit_with_reason() {
        let mut c = new_parser();
        // tmux reasons can contain spaces; the reason is currently dropped.
        feed(&mut c, b"%exit server exited");
        assert_eq!(Notification::Exit, end(&mut c));
        assert!(c.is_idle());
    }

    // upstream test: "tmux client-detached"
    #[test]
    fn client_detached() {
        let mut c = new_parser();
        feed(&mut c, b"%client-detached /dev/pts/1");
        assert_eq!(
            Notification::ClientDetached {
                client: b"/dev/pts/1".to_vec()
            },
            end(&mut c)
        );
    }

    // upstream test: "tmux client-session-changed"
    #[test]
    fn client_session_changed() {
        let mut c = new_parser();
        feed(&mut c, b"%client-session-changed /dev/pts/1 $2 mysession");
        assert_eq!(
            Notification::ClientSessionChanged {
                client: b"/dev/pts/1".to_vec(),
                session_id: 2,
                name: b"mysession".to_vec()
            },
            end(&mut c)
        );
    }
}
