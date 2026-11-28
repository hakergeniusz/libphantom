// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/xdg.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Implementation of the XDG Base Directory specification.

use super::{homedir, EnvMap};

#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Subdirectories to join to the base (commonly the application name).
    pub subdir: Option<String>,
    /// The home directory for the user, if already known.
    pub home: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    NoHomeDir,
}

const INTERNAL_CONFIG: (&str, &str) = ("XDG_CONFIG_HOME", ".config");
const INTERNAL_CACHE: (&str, &str) = ("XDG_CACHE_HOME", ".cache");
const INTERNAL_STATE: (&str, &str) = ("XDG_STATE_HOME", ".local/state");

/// Get the XDG user config directory.
pub fn config(environ_map: &EnvMap, opts: &Options) -> Result<String, Error> {
    dir(environ_map, opts, INTERNAL_CONFIG)
}

/// Get the XDG cache directory.
pub fn cache(environ_map: &EnvMap, opts: &Options) -> Result<String, Error> {
    dir(environ_map, opts, INTERNAL_CACHE)
}

/// Get the XDG state directory.
pub fn state(environ_map: &EnvMap, opts: &Options) -> Result<String, Error> {
    dir(environ_map, opts, INTERNAL_STATE)
}

/// Unified helper for XDG directories that follow a common pattern.
fn dir(environ_map: &EnvMap, opts: &Options, internal: (&str, &str)) -> Result<String, Error> {
    let (env_name, default_subdir) = internal;

    // If we have a cached home dir, use that.
    if let Some(home) = &opts.home {
        let mut parts: Vec<&str> = vec![home.as_str(), default_subdir];
        if let Some(subdir) = &opts.subdir {
            if !subdir.is_empty() {
                parts.push(subdir);
            }
        }
        return Ok(join(&parts));
    }

    // First check the env var. On Windows LOCALAPPDATA is a fallback, but
    // Windows arms are deferred on this Linux port.
    let env = environ_map.get(env_name).map(String::as_str).unwrap_or("");

    if !env.is_empty() {
        // If we have a subdir, use the env as-is.
        if let Some(subdir) = &opts.subdir {
            return Ok(join(&[env, subdir]));
        }
        return Ok(env.to_string());
    }

    // Get our home dir.
    let mut buf = [0u8; 1024];
    if let Some(home) = homedir::home(environ_map, &mut buf).ok().flatten() {
        let mut parts: Vec<&str> = vec![home.as_str(), default_subdir];
        if let Some(subdir) = &opts.subdir {
            if !subdir.is_empty() {
                parts.push(subdir);
            }
        }
        return Ok(join(&parts));
    }

    Err(Error::NoHomeDir)
}

/// Mirror of `std.fs.path.join`: empty components are skipped.
fn join(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        if part.is_empty() {
            continue;
        }
        if !out.is_empty() && !out.ends_with('/') {
            out.push('/');
        }
        out.push_str(part);
    }
    out
}

/// Parses the xdg-terminal-exec specification. argv[0] is expected to be
/// "xdg-terminal-exec".
pub fn parse_terminal_exec<'a>(argv: &'a [&'a str]) -> Option<&'a [&'a str]> {
    let first = argv.first()?.rsplit('/').next().unwrap_or("");
    if first != "xdg-terminal-exec" {
        return None;
    }
    if argv.len() < 2 {
        return Some(&[]);
    }
    let start = if argv[1] == "-e" { 2 } else { 1 };
    Some(&argv[start..])
}

/// Seam helper retained from T-0006: XDG config home for the current env.
pub fn config_home() -> String {
    config(&super::environ_map(), &Options::default()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> EnvMap {
        let mut map = super::super::environ_map();
        for (k, v) in pairs {
            map.insert((*k).to_string(), (*v).to_string());
        }
        map
    }

    // upstream test: anonymous ref/test in xdg.zig:120
    #[test]
    fn xdg_config_smoke() {
        let map = env(&[]);
        let value = config(&map, &Options::default()).unwrap();
        assert!(!value.is_empty());
    }

    // upstream test: "cache directory paths"
    #[test]
    fn cache_directory_paths() {
        let mock_home = "/Users/test";
        let map = env(&[]);

        {
            let cache_path = cache(&map, &Options { home: Some(mock_home.to_string()), subdir: None }).unwrap();
            let expected = join(&[mock_home, ".cache"]);
            assert_eq!(cache_path, expected);
        }
        {
            let cache_path = cache(&map, &Options { home: Some(mock_home.to_string()), subdir: Some("ghostty".to_string()) }).unwrap();
            let expected = join(&[mock_home, ".cache", "ghostty"]);
            assert_eq!(cache_path, expected);
        }
    }

    // upstream test: "fallback when xdg env empty"
    #[test]
    fn fallback_when_xdg_env_empty() {
        let cases: [(&str, fn(&EnvMap, &Options) -> Result<String, Error>, &str); 3] = [
            ("XDG_CONFIG_HOME", config, ".config"),
            ("XDG_CACHE_HOME", cache, ".cache"),
            ("XDG_STATE_HOME", state, ".local/state"),
        ];
        for (name, func, default_subdir) in cases {
            let temp_home = "/tmp/ghostty-test-home";
            let map = env(&[("HOME", temp_home), (name, "")]);
            let expected = join(&[temp_home, default_subdir]);
            let actual = func(&map, &Options::default()).unwrap();
            assert_eq!(actual, expected);
        }
    }

    // upstream test: "fallback when xdg env empty and subdir"
    #[test]
    fn fallback_when_xdg_env_empty_and_subdir() {
        let cases: [(&str, fn(&EnvMap, &Options) -> Result<String, Error>, &str); 3] = [
            ("XDG_CONFIG_HOME", config, ".config"),
            ("XDG_CACHE_HOME", cache, ".cache"),
            ("XDG_STATE_HOME", state, ".local/state"),
        ];
        for (name, func, default_subdir) in cases {
            let temp_home = "/tmp/ghostty-test-home";
            let map = env(&[("HOME", temp_home), (name, "")]);
            let expected = join(&[temp_home, default_subdir, "ghostty"]);
            let actual = func(&map, &Options { subdir: Some("ghostty".to_string()), home: None }).unwrap();
            assert_eq!(actual, expected);
        }
    }

    // upstream test: parseTerminalExec
    #[test]
    fn parse_terminal_exec_test() {
        assert_eq!(parse_terminal_exec(&["a", "b", "c"]), None);
        assert_eq!(parse_terminal_exec(&["xdg-terminal-exec"]), Some(&[][..]));
        assert_eq!(parse_terminal_exec(&["xdg-terminal-exec", "a", "b", "c"]), Some(&["a", "b", "c"][..]));
        assert_eq!(parse_terminal_exec(&["xdg-terminal-exec", "-e", "a", "b", "c"]), Some(&["a", "b", "c"][..]));
        assert_eq!(parse_terminal_exec(&["xdg-terminal-exec", "a", "-e", "b", "c"]), Some(&["a", "-e", "b", "c"][..]));
    }
}
