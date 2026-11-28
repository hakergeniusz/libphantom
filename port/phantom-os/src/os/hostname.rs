// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/hostname.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Local hostname checks.

use std::os::raw::{c_char, c_int};

const HOST_NAME_MAX: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalHostnameValidationError {
    PermissionDenied,
    Unexpected,
}

extern "C" {
    fn gethostname(name: *mut c_char, size: usize) -> c_int;
}

fn our_hostname(buf: &mut [u8; HOST_NAME_MAX]) -> Result<String, LocalHostnameValidationError> {
    let rc = unsafe { gethostname(buf.as_mut_ptr() as *mut c_char, buf.len()) };
    if rc != 0 {
        return Err(LocalHostnameValidationError::Unexpected);
    }
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    Ok(String::from_utf8_lossy(&buf[..len]).into_owned())
}

/// Checks if a hostname is local to the current machine. This matches both
/// "localhost" and the current hostname of the machine.
pub fn is_local(hostname: &str) -> Result<bool, LocalHostnameValidationError> {
    if hostname == "localhost" {
        return Ok(true);
    }
    let mut buf = [0u8; HOST_NAME_MAX];
    let our = our_hostname(&mut buf)?;
    Ok(hostname == our)
}

/// Seam helper retained from T-0006.
pub fn get() -> String {
    let mut buf = [0u8; HOST_NAME_MAX];
    our_hostname(&mut buf).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "isLocal returns true when provided hostname is localhost"
    #[test]
    fn is_local_returns_true_when_provided_hostname_is_localhost() {
        assert!(is_local("localhost").unwrap());
    }

    // upstream test: "isLocal returns true when hostname is local"
    #[test]
    fn is_local_returns_true_when_hostname_is_local() {
        let mut buf = [0u8; HOST_NAME_MAX];
        let local_hostname = our_hostname(&mut buf).unwrap();
        assert!(is_local(&local_hostname).unwrap());
    }

    // upstream test: "isLocal returns false when hostname is not local"
    #[test]
    fn is_local_returns_false_when_hostname_is_not_local() {
        assert_eq!(is_local("not-the-local-hostname").unwrap(), false);
    }
}
