// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/desktop.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Desktop environment detection (Linux arms).

use super::EnvMap;
use std::os::raw::c_int;

extern "C" {
    fn getpid() -> c_int;
}

/// Returns true if the program was launched from a desktop environment.
/// On Linux/BSD GTK sets GIO_LAUNCHED_DESKTOP_FILE and
/// GIO_LAUNCHED_DESKTOP_FILE_PID; matching PID means a desktop-file launch.
pub fn launched_from_desktop(environ_map: &EnvMap) -> bool {
    let gio_pid_str = match environ_map.get("GIO_LAUNCHED_DESKTOP_FILE_PID") {
        Some(value) => value,
        None => return false,
    };
    let pid = unsafe { getpid() };
    let gio_pid = gio_pid_str.parse::<c_int>().ok();
    gio_pid == Some(pid)
}

/// The desktop environments that we detect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopEnvironment {
    Gnome,
    Macos,
    Other,
    Windows,
}

impl DesktopEnvironment {
    pub fn tag_name(self) -> &'static str {
        match self {
            DesktopEnvironment::Gnome => "gnome",
            DesktopEnvironment::Macos => "macos",
            DesktopEnvironment::Other => "other",
            DesktopEnvironment::Windows => "windows",
        }
    }
}

/// Detect what desktop environment we are running under.
pub fn desktop_environment(environ_map: &EnvMap) -> DesktopEnvironment {
    // Use $XDG_SESSION_DESKTOP to determine what DE we are using on Linux.
    if let Some(sd) = environ_map.get("XDG_SESSION_DESKTOP") {
        if sd.eq_ignore_ascii_case("gnome") || sd.eq_ignore_ascii_case("gnome-xorg") {
            return DesktopEnvironment::Gnome;
        }
    }

    // If $XDG_SESSION_DESKTOP is unset or unknown, check the first entry of
    // the colon-separated $XDG_CURRENT_DESKTOP list.
    if let Some(cd) = environ_map.get("XDG_CURRENT_DESKTOP") {
        let cd_first = cd.split(':').next().unwrap_or("");
        if cd_first.eq_ignore_ascii_case("gnome") {
            return DesktopEnvironment::Gnome;
        }
    }

    DesktopEnvironment::Other
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "desktop environment"
    #[test]
    fn desktop_environment_test() {
        // Always use a blank environment map so the real environment cannot
        // leak into the test.
        {
            let map = EnvMap::new();
            assert_eq!(desktop_environment(&map), DesktopEnvironment::Other);
        }
        {
            let mut map = EnvMap::new();
            map.insert("XDG_SESSION_DESKTOP".to_string(), "gnome".to_string());
            assert_eq!(desktop_environment(&map), DesktopEnvironment::Gnome);
        }
        {
            let mut map = EnvMap::new();
            map.insert("XDG_SESSION_DESKTOP".to_string(), "gnome-xorg".to_string());
            assert_eq!(desktop_environment(&map), DesktopEnvironment::Gnome);
        }
        {
            let mut map = EnvMap::new();
            map.insert("XDG_SESSION_DESKTOP".to_string(), "foobar".to_string());
            assert_eq!(desktop_environment(&map), DesktopEnvironment::Other);
        }
        {
            let mut map = EnvMap::new();
            map.insert("XDG_CURRENT_DESKTOP".to_string(), "GNOME".to_string());
            assert_eq!(desktop_environment(&map), DesktopEnvironment::Gnome);
        }
        {
            let mut map = EnvMap::new();
            map.insert("XDG_CURRENT_DESKTOP".to_string(), "FOOBAR".to_string());
            assert_eq!(desktop_environment(&map), DesktopEnvironment::Other);
        }
    }
}
