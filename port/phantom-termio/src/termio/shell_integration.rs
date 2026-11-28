// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio/shell_integration.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Automatic shell integration (`src/termio/shell_integration.zig`). Original
//! upstream copyright: (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Zig's `std.process.Environ.Map`, represented with owned Rust strings.
pub type EnvMap = HashMap<String, String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    Bash,
    Elvish,
    Fish,
    Nushell,
    Zsh,
}

impl Shell {
    pub fn as_str(self) -> &'static str {
        match self {
            Shell::Bash => "bash",
            Shell::Elvish => "elvish",
            Shell::Fish => "fish",
            Shell::Nushell => "nushell",
            Shell::Zsh => "zsh",
        }
    }
}

/// `config.Command` subset used by this module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Shell(String),
    Direct(Vec<String>),
}

impl Command {
    /// `configpkg.Command.argIterator`: shell values are tokenized with
    /// shell-like quoting, direct values are passed through verbatim.
    pub fn arg_iterator(&self) -> Vec<String> {
        match self {
            Command::Shell(v) => shell_split(v),
            Command::Direct(v) => v.clone(),
        }
    }
}

/// `config.ShellIntegrationFeatures` fields (`shell_integration.zig:250`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShellIntegrationFeatures {
    pub cursor: bool,
    pub sudo: bool,
    pub title: bool,
    pub ssh_env: bool,
    pub ssh_terminfo: bool,
    pub path: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellIntegration {
    pub shell: Shell,
    pub command: Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OutOfMemory,
    InvalidCommand,
}

pub type Result<T> = std::result::Result<T, Error>;

/// Tokenizer mirroring `internal_os.shell` / `argIterator`: whitespace splits
/// arguments and both quote styles protect spaces.
fn shell_split(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut have_token = false;
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                } else if ch == '\\' && q == '"' {
                    if let Some(next) = chars.next() {
                        current.push(next);
                    }
                } else {
                    current.push(ch);
                }
            }
            None => match ch {
                '\'' | '"' => {
                    quote = Some(ch);
                    have_token = true;
                }
                c if c.is_whitespace() => {
                    if have_token {
                        out.push(std::mem::take(&mut current));
                        have_token = false;
                    }
                }
                '\\' => {
                    if let Some(next) = chars.next() {
                        current.push(next);
                        have_token = true;
                    }
                }
                c => {
                    current.push(c);
                    have_token = true;
                }
            },
        }
    }
    if have_token {
        out.push(current);
    }
    out
}

/// `src/termio/shell_integration.zig:43-86`.
pub fn setup(
    _alloc: &mut Vec<u8>,
    resource_dir: &str,
    command: &Command,
    env: &mut EnvMap,
    force_shell: Option<Shell>,
) -> Result<Option<ShellIntegration>> {
    let shell = match force_shell {
        Some(s) => s,
        None => match detect_shell(command) {
            Some(s) => s,
            None => return Ok(None),
        },
    };

    let new_command = match shell {
        Shell::Bash => setup_bash(resource_dir, command, env)?,
        Shell::Nushell => setup_nushell(resource_dir, command, env)?,
        Shell::Zsh => setup_zsh(resource_dir, command, env)?,
        Shell::Elvish | Shell::Fish => {
            if !setup_xdg_data_dirs(resource_dir, env)? {
                return Ok(None);
            }
            Some(command.clone())
        }
    };
    Ok(new_command.map(|command| ShellIntegration { shell, command }))
}

/// `shell_integration.zig:137-167`.
pub fn detect_shell(command: &Command) -> Option<Shell> {
    let args = command.arg_iterator();
    let arg0 = args.first()?;
    let exe = Path::new(arg0).file_name()?.to_string_lossy();

    if exe == "bash" {
        // macOS' /bin/bash is Apple's patched Bash 3.2 which disables the
        // ENV-based POSIX startup path (upstream :145-157).
        if cfg!(target_os = "macos") && arg0 == "/bin/bash" {
            return None;
        }
        return Some(Shell::Bash);
    }
    if exe == "elvish" {
        return Some(Shell::Elvish);
    }
    if exe == "fish" {
        return Some(Shell::Fish);
    }
    if exe == "nu" {
        return Some(Shell::Nushell);
    }
    if exe == "zsh" {
        return Some(Shell::Zsh);
    }
    None
}

/// `shell_integration.zig:189-236`. Fields are emitted in sorted order for
/// deterministic output, with `cursor` followed by `:blink` / `:steady`.
pub fn setup_features(
    env: &mut EnvMap,
    features: &ShellIntegrationFeatures,
    cursor_blink: bool,
) -> Result<()> {
    let mut names: Vec<&str> = Vec::new();
    if features.cursor {
        names.push("cursor");
    }
    if features.path {
        names.push("path");
    }
    if features.ssh_env {
        names.push("ssh-env");
    }
    if features.ssh_terminfo {
        names.push("ssh-terminfo");
    }
    if features.sudo {
        names.push("sudo");
    }
    if features.title {
        names.push("title");
    }
    names.sort_unstable_by(|a, b| a.cmp(b));

    let mut value = String::new();
    for name in names {
        if !value.is_empty() {
            value.push(',');
        }
        value.push_str(name);
        if name == "cursor" {
            value.push_str(if cursor_blink { ":blink" } else { ":steady" });
        }
    }
    if !value.is_empty() {
        env.insert("GHOSTTY_SHELL_FEATURES".into(), value);
    }
    Ok(())
}

/// `shell_integration.zig:298-411`.
fn setup_bash(resource_dir: &str, command: &Command, env: &mut EnvMap) -> Result<Option<Command>> {
    let mut iter = command.arg_iterator().into_iter();
    let mut new_args = Vec::new();
    match iter.next() {
        Some(exe) => new_args.push(exe),
        None => return Ok(None),
    }
    new_args.push("--posix".into());

    let mut inject = String::from("1");
    let mut rcfile: Option<String> = None;
    while let Some(arg) = iter.next() {
        if arg == "--posix" {
            return Ok(None);
        } else if arg == "--norc" {
            inject.push_str(" --norc");
        } else if arg == "--noprofile" {
            inject.push_str(" --noprofile");
        } else if arg == "--rcfile" || arg == "--init-file" {
            rcfile = iter.next();
        } else if arg.len() > 1 && arg.starts_with('-') && !arg.starts_with("--") {
            if arg.contains('c') {
                return Ok(None);
            }
            new_args.push(arg);
        } else if arg == "-" || arg == "--" {
            new_args.push(arg);
            new_args.extend(iter.by_ref());
            break;
        } else {
            new_args.push(arg);
        }
    }

    if let Some(v) = env.get("ENV").cloned() {
        env.insert("GHOSTTY_BASH_ENV".into(), v);
    }
    let script_path = format!("{resource_dir}/shell-integration/bash/ghostty.bash");
    if !Path::new(&script_path).is_file() {
        env.remove("GHOSTTY_BASH_ENV");
        return Ok(None);
    }
    env.insert("ENV".into(), script_path);
    env.insert("GHOSTTY_BASH_INJECT".into(), inject);
    if let Some(v) = rcfile {
        env.insert("GHOSTTY_BASH_RCFILE".into(), v);
    }

    if !env.contains_key("HISTFILE") {
        let home = env
            .get("HOME")
            .cloned()
            .or_else(|| std::env::var("HOME").ok());
        if let Some(home) = home {
            env.insert("HISTFILE".into(), format!("{home}/.bash_history"));
            env.insert("GHOSTTY_BASH_UNEXPORT_HISTFILE".into(), "1".into());
        }
    }

    Ok(Some(Command::Shell(new_args.join(" "))))
}

/// `shell_integration.zig:626-678`.
fn setup_xdg_data_dirs(resource_dir: &str, env: &mut EnvMap) -> Result<bool> {
    let integ_path = format!("{resource_dir}/shell-integration");
    if !Path::new(&integ_path).is_dir() {
        return Ok(false);
    }
    env.insert(
        "GHOSTTY_SHELL_INTEGRATION_XDG_DIR".into(),
        integ_path.clone(),
    );
    let current = env
        .get("XDG_DATA_DIRS")
        .cloned()
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    env.insert("XDG_DATA_DIRS".into(), prepend_env(&current, &integ_path));
    Ok(true)
}

/// `shell_integration.zig:682-695`.
fn prepend_env(current: &str, value: &str) -> String {
    if current.is_empty() {
        return value.to_string();
    }
    format!("{value}:{current}")
}

/// `shell_integration.zig:780-845`.
fn setup_nushell(
    resource_dir: &str,
    command: &Command,
    env: &mut EnvMap,
) -> Result<Option<Command>> {
    if !setup_xdg_data_dirs(resource_dir, env)? {
        return Ok(None);
    }
    let mut iter = command.arg_iterator().into_iter();
    let mut new_args = Vec::new();
    match iter.next() {
        Some(exe) => new_args.push(exe),
        None => return Ok(None),
    }
    new_args.push("--execute 'use ghostty *'".into());

    while let Some(arg) = iter.next() {
        if arg == "--command" || arg == "--lsp" {
            return Ok(None);
        } else if arg.len() > 1 && arg.starts_with('-') && !arg.starts_with("--") {
            if arg.contains('c') {
                return Ok(None);
            }
            new_args.push(arg);
        } else if arg == "-" || arg == "--" {
            new_args.push(arg);
            new_args.extend(iter.by_ref());
            break;
        } else {
            new_args.push(arg);
        }
    }
    Ok(Some(Command::Shell(new_args.join(" "))))
}

/// `shell_integration.zig:921-951`.
fn setup_zsh(resource_dir: &str, command: &Command, env: &mut EnvMap) -> Result<Option<Command>> {
    if let Some(old) = env.get("ZDOTDIR").cloned() {
        env.insert("GHOSTTY_ZSH_ZDOTDIR".into(), old);
    }
    let integ_path = format!("{resource_dir}/shell-integration/zsh");
    if !Path::new(&integ_path).is_dir() {
        return Ok(None);
    }
    env.insert("ZDOTDIR".into(), integ_path);
    Ok(Some(command.clone()))
}

/// Test helper equivalent to `TmpResourcesDir` (`shell_integration.zig:1013-1059`).
struct TmpResourcesDir {
    path: String,
    shell_path: String,
    dir: PathBuf,
}

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

impl TmpResourcesDir {
    fn new(shell: Shell) -> Self {
        let counter = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "phantom-termio-si-{}-{counter}",
            std::process::id()
        ));
        let shell_dir = dir.join("shell-integration").join(shell.as_str());
        std::fs::create_dir_all(&shell_dir).expect("create shell integration dir");
        if shell == Shell::Bash {
            std::fs::write(shell_dir.join("ghostty.bash"), b"").expect("write ghostty.bash");
        }
        let path = dir.to_string_lossy().into_owned();
        let shell_path = shell_dir.to_string_lossy().into_owned();
        Self {
            path,
            shell_path,
            dir,
        }
    }
}

impl Drop for TmpResourcesDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "force shell" (shell_integration.zig:88).
    #[test]
    fn force_shell() {
        for shell in [
            Shell::Bash,
            Shell::Elvish,
            Shell::Fish,
            Shell::Nushell,
            Shell::Zsh,
        ] {
            let res = TmpResourcesDir::new(shell);
            let mut env = EnvMap::new();
            let mut arena = Vec::new();
            let result = setup(
                &mut arena,
                &res.path,
                &Command::Shell("sh".into()),
                &mut env,
                Some(shell),
            )
            .unwrap()
            .expect("forced shell integration");
            assert_eq!(shell, result.shell);
        }
    }

    // upstream test: "shell integration failure" (:115).
    #[test]
    fn shell_integration_failure() {
        let mut env = EnvMap::new();
        let mut arena = Vec::new();
        let result = setup(
            &mut arena,
            "/nonexistent",
            &Command::Shell("sh".into()),
            &mut env,
            None,
        )
        .unwrap();
        assert!(result.is_none());
        assert_eq!(env.len(), 0);
    }

    // upstream test: bare identifier `test detectShell` (:169).
    #[test]
    fn detect_shell() {
        assert!(super::detect_shell(&Command::Shell("sh".into())).is_none());
        assert_eq!(
            Some(Shell::Bash),
            super::detect_shell(&Command::Shell("bash".into()))
        );
        assert_eq!(
            Some(Shell::Elvish),
            super::detect_shell(&Command::Shell("elvish".into()))
        );
        assert_eq!(
            Some(Shell::Fish),
            super::detect_shell(&Command::Shell("fish".into()))
        );
        assert_eq!(
            Some(Shell::Nushell),
            super::detect_shell(&Command::Shell("nu".into()))
        );
        assert_eq!(
            Some(Shell::Zsh),
            super::detect_shell(&Command::Shell("zsh".into()))
        );
        if cfg!(target_os = "macos") {
            assert!(super::detect_shell(&Command::Shell("/bin/bash".into())).is_none());
        }
        assert_eq!(
            Some(Shell::Bash),
            super::detect_shell(&Command::Shell("bash -c 'command'".into()))
        );
        assert_eq!(
            Some(Shell::Bash),
            super::detect_shell(&Command::Shell("\"/a b/bash\"".into()))
        );
    }

    // upstream test: "setup features" (:238).
    #[test]
    fn setup_features() {
        {
            let mut env = EnvMap::new();
            super::setup_features(
                &mut env,
                &ShellIntegrationFeatures {
                    cursor: true,
                    sudo: true,
                    title: true,
                    ssh_env: true,
                    ssh_terminfo: true,
                    path: true,
                },
                true,
            )
            .unwrap();
            assert_eq!(
                "cursor:blink,path,ssh-env,ssh-terminfo,sudo,title",
                env["GHOSTTY_SHELL_FEATURES"]
            );
        }
        {
            let mut env = EnvMap::new();
            super::setup_features(&mut env, &ShellIntegrationFeatures::default(), true).unwrap();
            assert!(env.get("GHOSTTY_SHELL_FEATURES").is_none());
        }
        {
            let mut env = EnvMap::new();
            super::setup_features(
                &mut env,
                &ShellIntegrationFeatures {
                    cursor: false,
                    sudo: true,
                    title: false,
                    ssh_env: true,
                    ssh_terminfo: false,
                    path: false,
                },
                true,
            )
            .unwrap();
            assert_eq!("ssh-env,sudo", env["GHOSTTY_SHELL_FEATURES"]);
        }
        {
            let mut env = EnvMap::new();
            super::setup_features(
                &mut env,
                &ShellIntegrationFeatures {
                    cursor: true,
                    ..Default::default()
                },
                true,
            )
            .unwrap();
            assert_eq!("cursor:blink", env["GHOSTTY_SHELL_FEATURES"]);
        }
        {
            let mut env = EnvMap::new();
            super::setup_features(
                &mut env,
                &ShellIntegrationFeatures {
                    cursor: true,
                    ..Default::default()
                },
                false,
            )
            .unwrap();
            assert_eq!("cursor:steady", env["GHOSTTY_SHELL_FEATURES"]);
        }
    }

    // upstream test: "bash" (:413).
    #[test]
    fn bash() {
        let res = TmpResourcesDir::new(Shell::Bash);
        let mut env = EnvMap::new();
        let command = setup_bash(&res.path, &Command::Shell("bash".into()), &mut env)
            .unwrap()
            .unwrap();
        assert_eq!(Command::Shell("bash --posix".into()), command);
        assert_eq!("1", env["GHOSTTY_BASH_INJECT"]);
        assert_eq!(format!("{}/ghostty.bash", res.shell_path), env["ENV"]);
    }

    // upstream test: "bash: unsupported options" (:436).
    #[test]
    fn bash_unsupported_options() {
        let res = TmpResourcesDir::new(Shell::Bash);
        for cmdline in [
            "bash --posix",
            "bash --rcfile script.sh --posix",
            "bash --init-file script.sh --posix",
            "bash -c script.sh",
            "bash -ic script.sh",
        ] {
            let mut env = EnvMap::new();
            assert!(
                setup_bash(&res.path, &Command::Shell(cmdline.into()), &mut env)
                    .unwrap()
                    .is_none()
            );
            assert_eq!(env.len(), 0);
        }
    }

    // upstream test: "bash: inject flags" (:462).
    #[test]
    fn bash_inject_flags() {
        let res = TmpResourcesDir::new(Shell::Bash);
        {
            let mut env = EnvMap::new();
            let command = setup_bash(&res.path, &Command::Shell("bash --norc".into()), &mut env)
                .unwrap()
                .unwrap();
            assert_eq!(Command::Shell("bash --posix".into()), command);
            assert_eq!("1 --norc", env["GHOSTTY_BASH_INJECT"]);
        }
        {
            let mut env = EnvMap::new();
            let command = setup_bash(
                &res.path,
                &Command::Shell("bash --noprofile".into()),
                &mut env,
            )
            .unwrap()
            .unwrap();
            assert_eq!(Command::Shell("bash --posix".into()), command);
            assert_eq!("1 --noprofile", env["GHOSTTY_BASH_INJECT"]);
        }
    }

    // upstream test: "bash: rcfile" (:492).
    #[test]
    fn bash_rcfile() {
        let res = TmpResourcesDir::new(Shell::Bash);
        let mut env = EnvMap::new();
        let command = setup_bash(
            &res.path,
            &Command::Shell("bash --rcfile profile.sh".into()),
            &mut env,
        )
        .unwrap()
        .unwrap();
        assert_eq!(Command::Shell("bash --posix".into()), command);
        assert_eq!("profile.sh", env["GHOSTTY_BASH_RCFILE"]);
        let mut env = EnvMap::new();
        let command = setup_bash(
            &res.path,
            &Command::Shell("bash --init-file profile.sh".into()),
            &mut env,
        )
        .unwrap()
        .unwrap();
        assert_eq!(Command::Shell("bash --posix".into()), command);
        assert_eq!("profile.sh", env["GHOSTTY_BASH_RCFILE"]);
    }

    // upstream test: "bash: HISTFILE" (:519). HOME is supplied in the child
    // env map; upstream reads the process env (equivalent on Linux).
    #[test]
    fn bash_histfile() {
        let res = TmpResourcesDir::new(Shell::Bash);
        {
            let mut env = EnvMap::new();
            env.insert("HOME".into(), "/home/ghostty".into());
            let _ = setup_bash(&res.path, &Command::Shell("bash".into()), &mut env).unwrap();
            assert!(env["HISTFILE"].ends_with(".bash_history"));
            assert_eq!("1", env["GHOSTTY_BASH_UNEXPORT_HISTFILE"]);
        }
        {
            let mut env = EnvMap::new();
            env.insert("HOME".into(), "/home/ghostty".into());
            env.insert("HISTFILE".into(), "my_history".into());
            let _ = setup_bash(&res.path, &Command::Shell("bash".into()), &mut env).unwrap();
            assert_eq!("my_history", env["HISTFILE"]);
            assert!(env.get("GHOSTTY_BASH_UNEXPORT_HISTFILE").is_none());
        }
    }

    // upstream test: "bash: ENV" (:551).
    #[test]
    fn bash_env() {
        let res = TmpResourcesDir::new(Shell::Bash);
        let mut env = EnvMap::new();
        env.insert("ENV".into(), "env.sh".into());
        let _ = setup_bash(&res.path, &Command::Shell("bash".into()), &mut env).unwrap();
        assert_eq!("env.sh", env["GHOSTTY_BASH_ENV"]);
        assert_eq!(format!("{}/ghostty.bash", res.shell_path), env["ENV"]);
    }

    // upstream test: "bash: additional arguments" (:575).
    #[test]
    fn bash_additional_arguments() {
        let res = TmpResourcesDir::new(Shell::Bash);
        let mut env = EnvMap::new();
        let command = setup_bash(
            &res.path,
            &Command::Shell("bash - --arg file1 file2".into()),
            &mut env,
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            Command::Shell("bash --posix - --arg file1 file2".into()),
            command
        );
        let mut env = EnvMap::new();
        let command = setup_bash(
            &res.path,
            &Command::Shell("bash -- --arg file1 file2".into()),
            &mut env,
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            Command::Shell("bash --posix -- --arg file1 file2".into()),
            command
        );
    }

    // upstream test: "bash: missing resources" (:600).
    #[test]
    fn bash_missing_resources() {
        let dir = std::env::temp_dir().join(format!(
            "phantom-termio-missing-{}-{}",
            std::process::id(),
            TMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let resources_dir = dir.to_string_lossy().into_owned();
        let mut env = EnvMap::new();
        assert!(
            setup_bash(&resources_dir, &Command::Shell("bash".into()), &mut env)
                .unwrap()
                .is_none()
        );
        assert_eq!(env.len(), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // upstream test: "xdg: empty XDG_DATA_DIRS" (:697).
    #[test]
    fn xdg_empty_xdg_data_dirs() {
        let res = TmpResourcesDir::new(Shell::Fish);
        let mut env = EnvMap::new();
        assert!(setup_xdg_data_dirs(&res.path, &mut env).unwrap());
        assert_eq!(
            format!("{}/shell-integration", res.path),
            env["GHOSTTY_SHELL_INTEGRATION_XDG_DIR"]
        );
        assert_eq!(
            format!("{}/shell-integration:/usr/local/share:/usr/share", res.path),
            env["XDG_DATA_DIRS"]
        );
    }

    // upstream test: "xdg: existing XDG_DATA_DIRS" (:725).
    #[test]
    fn xdg_existing_xdg_data_dirs() {
        let res = TmpResourcesDir::new(Shell::Fish);
        let mut env = EnvMap::new();
        env.insert("XDG_DATA_DIRS".into(), "/opt/share".into());
        assert!(setup_xdg_data_dirs(&res.path, &mut env).unwrap());
        assert_eq!(
            format!("{}/shell-integration", res.path),
            env["GHOSTTY_SHELL_INTEGRATION_XDG_DIR"]
        );
        assert_eq!(
            format!("{}/shell-integration:/opt/share", res.path),
            env["XDG_DATA_DIRS"]
        );
    }

    // upstream test: "xdg: missing resources" (:755).
    #[test]
    fn xdg_missing_resources() {
        let dir = std::env::temp_dir().join(format!(
            "phantom-termio-missing-{}-{}",
            std::process::id(),
            TMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let resources_dir = dir.to_string_lossy().into_owned();
        let mut env = EnvMap::new();
        assert!(!setup_xdg_data_dirs(&resources_dir, &mut env).unwrap());
        assert_eq!(env.len(), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // upstream test: "nushell" (:847).
    #[test]
    fn nushell() {
        let res = TmpResourcesDir::new(Shell::Nushell);
        let mut env = EnvMap::new();
        let command = setup_nushell(&res.path, &Command::Shell("nu".into()), &mut env)
            .unwrap()
            .unwrap();
        assert_eq!(
            Command::Shell("nu --execute 'use ghostty *'".into()),
            command
        );
        assert_eq!(
            format!("{}/shell-integration", res.path),
            env["GHOSTTY_SHELL_INTEGRATION_XDG_DIR"]
        );
        assert!(env["XDG_DATA_DIRS"].starts_with(&format!("{}/shell-integration", res.path)));
    }

    // upstream test: "nushell: unsupported options" (:873).
    #[test]
    fn nushell_unsupported_options() {
        let res = TmpResourcesDir::new(Shell::Nushell);
        for cmdline in [
            "nu --command exit",
            "nu --lsp",
            "nu -c script.sh",
            "nu -ic script.sh",
        ] {
            let mut env = EnvMap::new();
            assert!(
                setup_nushell(&res.path, &Command::Shell(cmdline.into()), &mut env)
                    .unwrap()
                    .is_none()
            );
            assert!(env.contains_key("XDG_DATA_DIRS"));
            assert!(env.contains_key("GHOSTTY_SHELL_INTEGRATION_XDG_DIR"));
        }
    }

    // upstream test: "nushell: missing resources" (:899).
    #[test]
    fn nushell_missing_resources() {
        let dir = std::env::temp_dir().join(format!(
            "phantom-termio-missing-{}-{}",
            std::process::id(),
            TMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let resources_dir = dir.to_string_lossy().into_owned();
        let mut env = EnvMap::new();
        assert!(
            setup_nushell(&resources_dir, &Command::Shell("nu".into()), &mut env)
                .unwrap()
                .is_none()
        );
        assert_eq!(env.len(), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }

    // upstream test: "zsh" (:953).
    #[test]
    fn zsh() {
        let res = TmpResourcesDir::new(Shell::Zsh);
        let mut env = EnvMap::new();
        let command = setup_zsh(&res.path, &Command::Shell("zsh".into()), &mut env)
            .unwrap()
            .unwrap();
        assert_eq!(Command::Shell("zsh".into()), command);
        assert_eq!(res.shell_path, env["ZDOTDIR"]);
        assert!(env.get("GHOSTTY_ZSH_ZDOTDIR").is_none());
    }

    // upstream test: "zsh: ZDOTDIR" (:972).
    #[test]
    fn zsh_zdotdir() {
        let res = TmpResourcesDir::new(Shell::Zsh);
        let mut env = EnvMap::new();
        env.insert("ZDOTDIR".into(), "$HOME/.config/zsh".into());
        let command = setup_zsh(&res.path, &Command::Shell("zsh".into()), &mut env)
            .unwrap()
            .unwrap();
        assert_eq!(Command::Shell("zsh".into()), command);
        assert_eq!(res.shell_path, env["ZDOTDIR"]);
        assert_eq!("$HOME/.config/zsh", env["GHOSTTY_ZSH_ZDOTDIR"]);
    }

    // upstream test: "zsh: missing resources" (:993).
    #[test]
    fn zsh_missing_resources() {
        let dir = std::env::temp_dir().join(format!(
            "phantom-termio-missing-{}-{}",
            std::process::id(),
            TMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let resources_dir = dir.to_string_lossy().into_owned();
        let mut env = EnvMap::new();
        assert!(
            setup_zsh(&resources_dir, &Command::Shell("zsh".into()), &mut env)
                .unwrap()
                .is_none()
        );
        assert_eq!(env.len(), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
