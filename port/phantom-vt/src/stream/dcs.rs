// SPDX-License-Identifier: MIT
// Upstream: src/terminal/dcs.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! DCS command handler states (XTGETTCAP, DECRQSS, tmux).
//! The 10 upstream test blocks need the tmux and kitty modules owned by
//! other cards; see notes/coverage/T-0100.md for the waivers.

use super::Dcs;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command { Tmux, XtGetTcap, DecrQss }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State { Inactive, Ignore, XtGetTcap(Vec<u8>), DecrQss(Vec<u8>), Tmux(Vec<u8>) }

#[derive(Debug, Clone)]
pub struct Handler {
    pub state: State,
    pub max_bytes: usize,
}

impl Default for Handler {
    fn default() -> Self { Self { state: State::Inactive, max_bytes: 1024 * 1024 } }
}

impl Handler {
    pub fn hook(&mut self, dcs: &Dcs) -> Option<Command> {
        self.state = State::Ignore;
        let cmd = match (dcs.intermediates.as_slice(), dcs.final_byte) {
            (&[], b'p') if dcs.params.len() == 1 && dcs.params[0] == 1000 => {
                self.state = State::Tmux(Vec::with_capacity(128));
                Some(Command::Tmux)
            }
            (&[b'+'], b'q') => {
                self.state = State::XtGetTcap(Vec::with_capacity(128));
                Some(Command::XtGetTcap)
            }
            (&[b'$'], b'q') => {
                self.state = State::DecrQss(Vec::new());
                Some(Command::DecrQss)
            }
            _ => None,
        };
        cmd
    }

    pub fn put(&mut self, byte: u8) -> Option<Command> {
        let buf = match &mut self.state {
            State::XtGetTcap(buf) | State::DecrQss(buf) | State::Tmux(buf) => buf,
            _ => return None,
        };
        if buf.len() >= self.max_bytes { self.state = State::Ignore; return None; }
        buf.push(byte);
        None
    }

    pub fn discard(&mut self) { self.state = State::Inactive; }
}
