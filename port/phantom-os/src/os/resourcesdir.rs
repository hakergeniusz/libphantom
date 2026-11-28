// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/resourcesdir.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Locate the bundled resource directory by walking up from the executable.

use std::path::PathBuf;
use super::EnvMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResourcesDir {
    pub app_path: Option<String>,
    pub host_path: Option<String>,
}

impl ResourcesDir {
    pub fn deinit(&mut self) {
        self.app_path = None;
        self.host_path = None;
    }
    pub fn app(&self) -> Option<&str> {
        self.app_path.as_deref()
    }
    pub fn host(&self) -> Option<&str> {
        self.host_path.as_deref().or_else(|| self.app_path.as_deref())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Io,
}

/// Gets the directory to the bundled resources directory, if it exists.
/// In debug builds terminfo detection is tried before the env var so a stale
/// GHOSTTY_RESOURCES_DIR inherited from an older Ghostty is not used.
pub fn resources_dir(environ_map: &EnvMap) -> Result<ResourcesDir, Error> {
    if !cfg!(debug_assertions) {
        if let Some(dir) = environ_map.get("GHOSTTY_RESOURCES_DIR") {
            if !dir.is_empty() {
                return Ok(ResourcesDir { app_path: Some(dir.clone()), host_path: None });
            }
        }
    }

    // Linux sentinels from upstream's `else` arm.
    let sentinels = ["terminfo/g/ghostty", "terminfo/x/xterm-ghostty"];
    let exe = std::env::current_exe().map_err(|_| Error::Io)?;
    let mut dir = exe.as_path();
    while let Some(parent) = dir.parent() {
        dir = parent;
        for sentinel in sentinels {
            if let Some(v) = maybe_dir(parent, "share", sentinel) {
                return Ok(ResourcesDir {
                    app_path: Some(PathBuf::from(v).join("ghostty").to_string_lossy().into_owned()),
                    host_path: None,
                });
            }
        }
        if parent == dir {
            break;
        }
    }

    if cfg!(debug_assertions) {
        if let Some(dir) = environ_map.get("GHOSTTY_RESOURCES_DIR") {
            if !dir.is_empty() {
                return Ok(ResourcesDir { app_path: Some(dir.clone()), host_path: None });
            }
        }
    }
    Ok(ResourcesDir::default())
}

/// Check if `base/sub/suffix` exists; suffix is only a sanity check.
pub fn maybe_dir(base: &std::path::Path, sub: &str, suffix: &str) -> Option<String> {
    let path = base.join(sub).join(suffix);
    std::fs::metadata(&path).ok()?;
    let full = path.to_string_lossy();
    let len = full.len().checked_sub(suffix.len() + 1)?;
    Some(full[..len].to_string())
}
