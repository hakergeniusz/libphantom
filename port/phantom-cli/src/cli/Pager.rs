// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/Pager.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! A pager wraps output to an external pager program when stdout is a TTY.
//! Resolution order: `$GHOSTTY_PAGER` > `$PAGER` > `less`; an empty value
//! disables paging. Mirrors upstream `src/cli/Pager.zig`.

use std::io::{self, IsTerminal, Write};

pub struct Pager {
    pub child: Option<std::process::Child>,
    output: Option<Box<dyn Write>>,
}

impl Default for Pager {
    fn default() -> Self {
        Self {
            child: None,
            output: Some(Box::new(io::stdout())),
        }
    }
}

impl Pager {
    /// Initialize the pager. If stdout is a TTY, spawn the pager process;
    /// otherwise output goes directly to stdout.
    pub fn init() -> Self {
        let mut child = init_pager();
        let output: Box<dyn Write> = match child.as_mut().and_then(|c| c.stdin.take()) {
            Some(stdin) => Box::new(stdin),
            None => Box::new(io::stdout()),
        };
        Self {
            child,
            output: Some(output),
        }
    }

    /// Writes to the pager process if available, otherwise stdout.
    pub fn writer(&mut self) -> &mut dyn Write {
        self.output.as_mut().expect("pager writer").as_mut()
    }

    /// Deinitialize the pager: flush, close the pipe, and wait for exit.
    pub fn deinit(mut self) {
        drop(self.output.take());
        if let Some(mut child) = self.child.take() {
            let _ = child.wait();
        }
    }
}

fn init_pager() -> Option<std::process::Child> {
    if !io::stdout().is_terminal() {
        return None;
    }
    let ghostty = std::env::var("GHOSTTY_PAGER").ok();
    let pager = std::env::var("PAGER").ok();
    let cmd = match ghostty {
        Some(v) if !v.is_empty() => Some(v),
        Some(_) => None,
        None => match pager {
            Some(v) if !v.is_empty() => Some(v),
            Some(_) => None,
            None => Some("less".to_owned()),
        },
    }?;
    std::process::Command::new(cmd)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .spawn()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "pager: non-tty"
    #[test]
    fn pager_non_tty() {
        let pager = Pager::init();
        assert!(pager.child.is_none());
        pager.deinit();
    }

    // upstream test: "pager: default writer"
    #[test]
    fn pager_default_writer() {
        let mut pager = Pager::default();
        assert!(pager.child.is_none());
        pager.writer().write_all(b"hello").unwrap();
        pager.deinit();
    }
}
