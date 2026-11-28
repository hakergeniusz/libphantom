// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/shell.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Shell command construction and escaping.

/// Builder for constructing space-separated shell command strings.
#[derive(Debug, Clone, Default)]
pub struct ShellCommandBuilder {
    pub buffer: String,
}

impl ShellCommandBuilder {
    pub fn init() -> ShellCommandBuilder {
        Self { buffer: String::new() }
    }

    pub fn deinit(&mut self) {
        self.buffer.clear();
    }

    /// Append an argument with automatic space separation.
    pub fn append_arg(&mut self, arg: &str) {
        if arg.is_empty() {
            return;
        }
        if !self.buffer.is_empty() {
            self.buffer.push(' ');
        }
        self.buffer.push_str(arg);
    }

    /// Get the final command string, transferring ownership to the caller.
    pub fn to_owned_slice(&mut self) -> String {
        std::mem::take(&mut self.buffer)
    }
}

/// Writer that escapes characters that shells treat specially to reduce the
/// risk of injection attacks. Linefeeds are deliberately not escaped so they
/// can delineate lists of file paths.
#[derive(Debug, Clone, Default)]
pub struct ShellEscapeWriter {
    pub buffer: String,
}

impl ShellEscapeWriter {
    pub fn init() -> ShellEscapeWriter {
        Self { buffer: String::new() }
    }

    /// Append escaped bytes to the buffer (mirrors `writeEscaped`).
    pub fn write_escaped(&mut self, s: &str) {
        for byte in s.bytes() {
            match byte {
                b'\\' | b'"' | b'\'' | b'$' | b'`' | b'*' | b'?' | b' ' | b'|' | b'(' | b')' => {
                    self.buffer.push('\\');
                    self.buffer.push(byte as char);
                }
                _ => self.buffer.push(byte as char),
            }
        }
    }

    pub fn write(&mut self, s: &str) {
        self.write_escaped(s);
    }

    pub fn written(&self) -> &str {
        &self.buffer
    }
}

/// Seam helper retained from T-0006: detect the user's shell from `$SHELL`.
pub fn detect() -> String {
    std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: ShellCommandBuilder
    #[test]
    fn shell_command_builder() {
        {
            let cmd = ShellCommandBuilder::init();
            assert_eq!(cmd.buffer, "");
        }
        {
            let mut cmd = ShellCommandBuilder::init();
            cmd.append_arg("bash");
            assert_eq!(cmd.buffer, "bash");
        }
        {
            let mut cmd = ShellCommandBuilder::init();
            cmd.append_arg("bash");
            cmd.append_arg("--posix");
            cmd.append_arg("-l");
            assert_eq!(cmd.buffer, "bash --posix -l");
        }
        {
            let mut cmd = ShellCommandBuilder::init();
            cmd.append_arg("bash");
            cmd.append_arg("");
            assert_eq!(cmd.buffer, "bash");
        }
        {
            let mut cmd = ShellCommandBuilder::init();
            cmd.append_arg("bash");
            cmd.append_arg("--posix");
            let result = cmd.to_owned_slice();
            assert_eq!(result, "bash --posix");
        }
    }

    // upstream test: "shell escape 1"
    #[test]
    fn shell_escape_1() {
        let mut shell = ShellEscapeWriter::init();
        shell.write("abc");
        assert_eq!(shell.written(), "abc");
    }

    // upstream test: "shell escape 2"
    #[test]
    fn shell_escape_2() {
        let mut shell = ShellEscapeWriter::init();
        shell.write("a c");
        assert_eq!(shell.written(), "a\\ c");
    }

    // upstream test: "shell escape 3"
    #[test]
    fn shell_escape_3() {
        let mut shell = ShellEscapeWriter::init();
        shell.write("a?c");
        assert_eq!(shell.written(), "a\\?c");
    }

    // upstream test: "shell escape 4"
    #[test]
    fn shell_escape_4() {
        let mut shell = ShellEscapeWriter::init();
        shell.write("a\\c");
        assert_eq!(shell.written(), "a\\\\c");
    }

    // upstream test: "shell escape 5"
    #[test]
    fn shell_escape_5() {
        let mut shell = ShellEscapeWriter::init();
        shell.write("a|c");
        assert_eq!(shell.written(), "a\\|c");
    }

    // upstream test: "shell escape 6"
    #[test]
    fn shell_escape_6() {
        let mut shell = ShellEscapeWriter::init();
        shell.write("a\"c");
        assert_eq!(shell.written(), "a\\\"c");
    }

    // upstream test: "shell escape 7"
    #[test]
    fn shell_escape_7() {
        let mut shell = ShellEscapeWriter::init();
        shell.write("a(1)");
        assert_eq!(shell.written(), "a\\(1\\)");
    }
}
