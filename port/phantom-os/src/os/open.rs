// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/open.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Open a URL in the default handling application.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Unknown,
    Osc8,
    Text,
    Html,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    UntrustedLink,
    Unimplemented,
    SpawnFailed,
}

/// Open a URL in the default handling application. Any stderr output is
/// logged as a warning; stdout is ignored.
pub fn open(kind: Kind, url: &str) -> Result<(), Error> {
    // On macOS untrusted kinds are rejected before any generic opener. That
    // arm is deferred on Linux; the check is retained for parity.
    if cfg!(target_os = "macos") && matches!(kind, Kind::Unknown | Kind::Osc8) {
        return Err(Error::UntrustedLink);
    }

    let mut cmd = if cfg!(target_os = "windows") {
        let mut c = Command::new("rundll32");
        c.args(["url.dll,FileProtocolHandler", url]);
        c
    } else {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };
    cmd.stdout(Stdio::null());
    cmd.stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|_| Error::SpawnFailed)?;
    let stderr = child.stderr.take();
    std::thread::Builder::new()
        .name("os-open".to_string())
        .spawn(move || {
            if let Some(stderr) = stderr {
                let reader = BufReader::new(stderr);
                for line in reader.lines() {
                    match line {
                        Ok(line) => eprintln!("open stderr={}", line),
                        Err(_) => break,
                    }
                }
            }
            let _ = child.wait();
        })
        .ok();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "macOS untrusted links have no generic opener fallback"
    // Waived on Linux (macOS-only arm). The guard itself is exercised here
    // without spawning anything.
    #[test]
    fn macos_untrusted_links_have_no_generic_opener_fallback() {
        if cfg!(target_os = "macos") {
            assert_eq!(open(Kind::Osc8, "file:///tmp/payload.command"), Err(Error::UntrustedLink));
            assert_eq!(open(Kind::Unknown, "file:///tmp/payload.command"), Err(Error::UntrustedLink));
        }
    }
}
