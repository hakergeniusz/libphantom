// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/cgroup.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/edit.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/hostname.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/i18n.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/path.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/xdg.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/shell.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/stderr.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/uri.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/TempDir.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/resourcesdir.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/open.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/file.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/homedir.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/kernel_info.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/flatpak.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/os/systemd.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Linux arms only (A11). macOS (`mach.zig`, `macos.zig`,
//! `cf_release_thread.zig`), Windows and wasm targets are deferred on Linux.
//! Root-level names mirror the T-0006 seam; the upstream-shaped APIs live in
//! the submodules below.

/// The gettext domain used by i18n (build_config.bundle_id upstream).
pub const BUNDLE_ID: &str = "com.mitchellh.ghostty";

/// Owned snapshot of `std.process.Environ.Map`; lets tests inject environments.
pub type EnvMap = std::collections::HashMap<String, String>;

/// Snapshot of the current process environment.
pub fn environ_map() -> EnvMap {
    std::env::vars().collect()
}

pub mod cgroup;
pub mod cf_release_thread;
pub mod dbus;
pub mod desktop;
pub mod edit;
pub mod file;
pub mod flatpak;
pub mod homedir;
pub mod hostname;
pub mod i18n;
pub mod i18n_locales;
pub mod kernel_info;
pub mod locale;
pub mod mach;
pub mod macos;
pub mod mouse;
pub mod open;
pub mod passwd;
pub mod path;
pub mod pipe;
pub mod resourcesdir;
pub mod shell;
pub mod stderr;
pub mod string_encoding;
pub mod systemd;
pub mod temp_dir;
pub mod uri;
pub mod wasm;
pub mod windows;
pub mod xdg;

pub use shell::ShellEscapeWriter;
pub use temp_dir::TempDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenType {
    Open,
    OpenUrl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourcesDir {
    Share,
    Locale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceLimits {
    pub max_files: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Io,
    NotFound,
    InvalidData,
}

pub fn launchedFromDesktop() -> bool {
    desktop::launched_from_desktop(&environ_map())
}

pub fn launchedByDbusActivation() -> bool {
    dbus::launched_by_dbus_activation(&environ_map())
}

pub fn launchedBySystemd() -> bool {
    systemd::launched_by_systemd(&environ_map())
}

pub fn desktopEnvironment() -> String {
    desktop::desktop_environment(&environ_map()).tag_name().to_string()
}

pub fn home() -> String {
    homedir::home_string()
}

pub fn expandHome(value: &str) -> String {
    homedir::expand_home_string(value)
}

pub fn ensureLocale() -> Result<(), Error> {
    locale::ensure_locale().map_err(|_| Error::Io)
}

pub fn clickInterval() -> std::time::Duration {
    mouse::click_interval_duration()
}

pub fn open(value: &str, kind: OpenType) -> Result<(), Error> {
    let kind = match kind {
        OpenType::Open => open::Kind::Text,
        OpenType::OpenUrl => open::Kind::Html,
    };
    open::open(kind, value).map_err(|_| Error::Io)
}

pub fn pipe() -> Result<(i32, i32), Error> {
    let [read, write] = pipe::pipe().map_err(|_| Error::Io)?;
    Ok((read, write))
}

pub fn resourcesDir(kind: ResourcesDir) -> Result<String, Error> {
    let dir = resourcesdir::resources_dir(&environ_map()).map_err(|_| Error::Io)?;
    let base = dir.app().unwrap_or("");
    match kind {
        ResourcesDir::Share => Ok(base.to_string()),
        ResourcesDir::Locale => Ok(std::path::Path::new(base).join("locale").to_string_lossy().into_owned()),
    }
}

pub fn getKernelInfo() -> String {
    kernel_info::get_kernel_info_string()
}

pub fn getConfigEditCommand() -> Option<String> {
    edit::get_config_edit_command(
        "~/.config/ghostty/config",
        &edit::Options::DEFAULT,
        &environ_map(),
    )
    .ok()
}

pub fn isFlatpak() -> bool {
    flatpak::is_flatpak()
}

pub fn randomTmpPath() -> Result<String, Error> {
    Ok(file::random_tmp_path(""))
}

pub fn rlimit() -> ResourceLimits {
    let lim = file::rlimit().unwrap_or(file::Rlimit { cur: 0, max: 0 });
    ResourceLimits { max_files: lim.max as u64 }
}

pub fn fixMaxFiles(limits: ResourceLimits) -> Result<(), Error> {
    let lim = file::Rlimit { cur: limits.max_files, max: limits.max_files };
    file::restore_max_files(lim);
    file::fix_max_files().ok_or(Error::Io)?;
    Ok(())
}

pub fn restoreMaxFiles(limits: ResourceLimits) {
    let lim = file::Rlimit { cur: limits.max_files, max: limits.max_files };
    file::restore_max_files(lim);
}

pub fn writeStderr(bytes: &[u8]) {
    stderr::write_stderr(bytes);
}

/// macOS-only (`src/os/mach.zig`, `src/os/macos.zig`) - deferred on Linux.
#[cfg(target_os = "macos")]
pub mod mach_api {
    pub fn taskSelf() -> u32 {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: anonymous refAllDecls block in main.zig:61
    #[test]
    fn os_main_ref_all_decls() {
        let _ = file::rlimit();
        let _ = stderr::write_stderr;
        let _ = edit::config_path();
        let _ = i18n::locale();
        let _ = path::is_absolute("/tmp");
        let _ = uri::parse("file://localhost/path", uri::ParseOptions::default());
        let _ = shell::detect();
        if cfg!(target_os = "linux") {
            let _ = kernel_info::get_kernel_info();
        }
        // macOS-only names (mach::task_self, macos::QosClass) are deferred.
    }
}
