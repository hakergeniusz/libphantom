// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc/parsers/hierarchical_context.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OSC 3008 Hierarchical Context Signalling (T-130 backfill).

/// Maximum context identifier length (per spec).
const MAX_CONTEXT_ID_LEN: usize = 64;

/// Mirrors `UnescapedString`: raw bytes with `\x3b` / `\x5c` escapes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnescapedString {
    pub raw: String,
}

impl UnescapedString {
    /// Decode `\x3b` (semicolon) and `\x5c` (backslash), scalar-first.
    pub fn unescaped(&self) -> String {
        let bytes = self.raw.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'\\' && i + 3 < bytes.len() {
                let window = &bytes[i..i + 4];
                if window == b"\\x3b" {
                    out.push(b';');
                    i += 4;
                    continue;
                }
                if window == b"\\x5c" {
                    out.push(b'\\');
                    i += 4;
                    continue;
                }
            }
            out.push(bytes[i]);
            i += 1;
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    /// Mirrors upstream `eql`: compare the decoded stream to `other`.
    pub fn eql(&self, other: &str) -> bool {
        self.unescaped() == other
    }
}

/// Mirrors upstream `Command.Action`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Start,
    End,
}

/// Mirrors upstream `Command`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub action: Action,
    pub id: String,
    pub metadata: String,
}

impl Command {
    /// Mirrors `readOption`: a missing/malformed field yields None.
    pub fn read_option(&self, field: Field) -> Option<FieldValue> {
        field.read(&self.metadata)
    }
    pub fn read_str(&self, field: Field) -> Option<UnescapedString> {
        match self.read_option(field) {
            Some(FieldValue::Str(v)) => Some(v),
            _ => None,
        }
    }
    pub fn read_u64(&self, field: Field) -> Option<u64> {
        match self.read_option(field) {
            Some(FieldValue::U64(v)) => Some(v),
            _ => None,
        }
    }
    pub fn read_context_type(&self) -> Option<ContextType> {
        match self.read_option(Field::Type) {
            Some(FieldValue::ContextType(v)) => Some(v),
            _ => None,
        }
    }
    pub fn read_exit_status(&self) -> Option<ExitStatus> {
        match self.read_option(Field::Exit) {
            Some(FieldValue::ExitStatus(v)) => Some(v),
            _ => None,
        }
    }
}

/// Mirrors upstream `ContextType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextType {
    Boot,
    Container,
    Vm,
    Elevate,
    Chpriv,
    Subcontext,
    Remote,
    Shell,
    Command,
    App,
    Service,
    Session,
}

impl ContextType {
    pub fn parse(value: &str) -> Option<ContextType> {
        match value {
            "boot" => Some(ContextType::Boot),
            "container" => Some(ContextType::Container),
            "vm" => Some(ContextType::Vm),
            "elevate" => Some(ContextType::Elevate),
            "chpriv" => Some(ContextType::Chpriv),
            "subcontext" => Some(ContextType::Subcontext),
            "remote" => Some(ContextType::Remote),
            "shell" => Some(ContextType::Shell),
            "command" => Some(ContextType::Command),
            "app" => Some(ContextType::App),
            "service" => Some(ContextType::Service),
            "session" => Some(ContextType::Session),
            _ => None,
        }
    }
}

/// Mirrors upstream `ExitStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitStatus {
    Success,
    Failure,
    Crash,
    Interrupt,
}

impl ExitStatus {
    pub fn parse(value: &str) -> Option<ExitStatus> {
        match value {
            "success" => Some(ExitStatus::Success),
            "failure" => Some(ExitStatus::Failure),
            "crash" => Some(ExitStatus::Crash),
            "interrupt" => Some(ExitStatus::Interrupt),
            _ => None,
        }
    }
}

/// Mirrors upstream `Field`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Type,
    User,
    Hostname,
    Machineid,
    Bootid,
    Pid,
    Pidfdid,
    Comm,
    Cwd,
    Cmdline,
    Vm,
    Container,
    Targetuser,
    Targethost,
    Sessionid,
    Exit,
    Status,
    Signal,
}

/// The comptime-typed upstream `Field.Type()` results, collapsed into a sum
/// type (D11: tagged unions -> enums with payloads).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    Str(UnescapedString),
    U64(u64),
    ContextType(ContextType),
    ExitStatus(ExitStatus),
}

impl Field {
    fn key(self) -> &'static str {
        match self {
            Field::Type => "type",
            Field::User => "user",
            Field::Hostname => "hostname",
            Field::Machineid => "machineid",
            Field::Bootid => "bootid",
            Field::Pid => "pid",
            Field::Pidfdid => "pidfdid",
            Field::Comm => "comm",
            Field::Cwd => "cwd",
            Field::Cmdline => "cmdline",
            Field::Vm => "vm",
            Field::Container => "container",
            Field::Targetuser => "targetuser",
            Field::Targethost => "targethost",
            Field::Sessionid => "sessionid",
            Field::Exit => "exit",
            Field::Status => "status",
            Field::Signal => "signal",
        }
    }

    /// Mirrors `Field.read`: unknown or malformed fields are ignored.
    pub fn read(self, raw: &str) -> Option<FieldValue> {
        for full in raw.split(';') {
            let value = match full.find('=') {
                Some(eq) if &full[..eq] == self.key() => &full[eq + 1..],
                _ => continue,
            };
            return match self {
                Field::Type => ContextType::parse(value).map(FieldValue::ContextType),
                Field::Exit => ExitStatus::parse(value).map(FieldValue::ExitStatus),
                Field::Pid | Field::Pidfdid | Field::Status => {
                    parse_u64(value).map(FieldValue::U64)
                }
                Field::User
                | Field::Hostname
                | Field::Machineid
                | Field::Bootid
                | Field::Comm
                | Field::Cwd
                | Field::Cmdline
                | Field::Vm
                | Field::Container
                | Field::Targetuser
                | Field::Targethost
                | Field::Sessionid
                | Field::Signal => {
                    if value.is_empty() {
                        None
                    } else {
                        Some(FieldValue::Str(UnescapedString { raw: value.to_string() }))
                    }
                }
            };
        }
        None
    }
}

/// Mirrors upstream `lib.parseInt(u64, value, 10)`: digits only, no signs or
/// Zig digit separators.
fn parse_u64(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

/// Mirrors upstream `parse` (payload after the `3008;` prefix).
pub fn parse(data: &[u8]) -> Option<Command> {
    if data.is_empty() {
        return None;
    }
    let (action, prefix_len) = if data.starts_with(b"start=") {
        (Action::Start, "start=".len())
    } else if data.starts_with(b"end=") {
        (Action::End, "end=".len())
    } else {
        return None;
    };

    let rest = &data[prefix_len..];
    if rest.is_empty() {
        return None;
    }
    let id_end = rest.iter().position(|&c| c == b';').unwrap_or(rest.len());
    let id = &rest[..id_end];
    if id.is_empty() || id.len() > MAX_CONTEXT_ID_LEN {
        return None;
    }
    if id.iter().any(|&c| c < 0x20 || c > 0x7e) {
        return None;
    }
    let metadata = if id_end < rest.len() { &rest[id_end + 1..] } else { &[] };
    Some(Command {
        action,
        id: String::from_utf8_lossy(id).into_owned(),
        metadata: String::from_utf8_lossy(metadata).into_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Local mirror of upstream `osc.Parser` prefix/capture for `3008;`.
    struct Parser {
        prefix: &'static [u8],
        data: Vec<u8>,
    }
    impl Parser {
        fn init(_: Option<()>) -> Parser {
            Parser { prefix: b"3008;", data: Vec::new() }
        }
        fn next(&mut self, ch: u8) {
            if !self.prefix.is_empty() {
                self.prefix = &self.prefix[1..];
            } else {
                self.data.push(ch);
            }
        }
        fn end(&self, _: Option<u8>) -> Option<Command> {
            parse(&self.data)
        }
    }
    fn run(input: &str) -> Option<Command> {
        let mut p = Parser::init(None);
        for ch in input.bytes() {
            p.next(ch);
        }
        p.end(None)
    }

    // upstream test: "OSC 3008: basic start command"
    #[test]
    fn osc3008_basic_start_command() {
        let cmd = run("3008;start=abc123").unwrap();
        assert_eq!(cmd.action, Action::Start);
        assert_eq!(cmd.id, "abc123");
        assert_eq!(cmd.metadata, "");
    }

    // upstream test: "OSC 3008: basic end command"
    #[test]
    fn osc3008_basic_end_command() {
        let cmd = run("3008;end=abc123").unwrap();
        assert_eq!(cmd.action, Action::End);
        assert_eq!(cmd.id, "abc123");
        assert_eq!(cmd.metadata, "");
    }

    // upstream test: "OSC 3008: start with metadata fields"
    #[test]
    fn osc3008_start_with_metadata_fields() {
        let cmd = run("3008;start=bed86fab93af4328bbed0a1224af6d40;type=container;user=lennart;hostname=zeta").unwrap();
        assert_eq!(cmd.action, Action::Start);
        assert_eq!(cmd.id, "bed86fab93af4328bbed0a1224af6d40");
        assert_eq!(cmd.read_context_type(), Some(ContextType::Container));
        assert!(cmd.read_str(Field::User).unwrap().eql("lennart"));
        assert!(cmd.read_str(Field::Hostname).unwrap().eql("zeta"));
    }

    // upstream test: "OSC 3008: start with all common fields"
    #[test]
    fn osc3008_start_with_all_common_fields() {
        let cmd = run("3008;start=myctx;type=shell;user=root;hostname=myhost;machineid=3deb5353d3ba43d08201c136a47ead7b;bootid=d4a3d0fdf2e24fdea6d971ce73f4fbf2;pid=1062862;pidfdid=1063162;comm=bash").unwrap();
        assert_eq!(cmd.read_context_type(), Some(ContextType::Shell));
        assert!(cmd.read_str(Field::User).unwrap().eql("root"));
        assert!(cmd.read_str(Field::Hostname).unwrap().eql("myhost"));
        assert!(cmd.read_str(Field::Machineid).unwrap().eql("3deb5353d3ba43d08201c136a47ead7b"));
        assert!(cmd.read_str(Field::Bootid).unwrap().eql("d4a3d0fdf2e24fdea6d971ce73f4fbf2"));
        assert_eq!(cmd.read_u64(Field::Pid), Some(1062862));
        assert_eq!(cmd.read_u64(Field::Pidfdid), Some(1063162));
        assert!(cmd.read_str(Field::Comm).unwrap().eql("bash"));
    }

    // upstream test: "OSC 3008: end with exit metadata"
    #[test]
    fn osc3008_end_with_exit_metadata() {
        let cmd = run("3008;end=myctx;exit=success;status=0").unwrap();
        assert_eq!(cmd.action, Action::End);
        assert_eq!(cmd.id, "myctx");
        assert_eq!(cmd.read_exit_status(), Some(ExitStatus::Success));
        assert_eq!(cmd.read_u64(Field::Status), Some(0));
    }

    // upstream test: "OSC 3008: end with failure exit"
    #[test]
    fn osc3008_end_with_failure_exit() {
        let cmd = run("3008;end=myctx;exit=failure;status=1;signal=SIGKILL").unwrap();
        assert_eq!(cmd.read_exit_status(), Some(ExitStatus::Failure));
        assert_eq!(cmd.read_u64(Field::Status), Some(1));
        assert!(cmd.read_str(Field::Signal).unwrap().eql("SIGKILL"));
    }

    // upstream test: "OSC 3008: numeric fields reject non-digits"
    #[test]
    fn osc3008_numeric_fields_reject_non_digits() {
        let cmd = run("3008;start=myctx;pid=4_2;pidfdid=+42;status=-1").unwrap();
        assert_eq!(cmd.read_u64(Field::Pid), None);
        assert_eq!(cmd.read_u64(Field::Pidfdid), None);
        assert_eq!(cmd.read_u64(Field::Status), None);
    }

    // upstream test: "OSC 3008: unknown fields are ignored"
    #[test]
    fn osc3008_unknown_fields_are_ignored() {
        let cmd = run("3008;start=myctx;type=shell;unknownfield=value;user=root").unwrap();
        assert_eq!(cmd.read_context_type(), Some(ContextType::Shell));
        assert!(cmd.read_str(Field::User).unwrap().eql("root"));
    }

    // upstream test: "OSC 3008: missing field returns null"
    #[test]
    fn osc3008_missing_field_returns_null() {
        let cmd = run("3008;start=myctx;user=lennart").unwrap();
        assert_eq!(cmd.read_context_type(), None);
        assert_eq!(cmd.read_str(Field::Hostname), None);
        assert_eq!(cmd.read_u64(Field::Pid), None);
    }

    // upstream test: "OSC 3008: invalid prefix"
    #[test]
    fn osc3008_invalid_prefix() {
        assert_eq!(run("3008;bogus=abc123"), None);
    }

    // upstream test: "OSC 3008: empty data"
    #[test]
    fn osc3008_empty_data() {
        assert_eq!(run("3008;start="), None);
    }

    // upstream test: "OSC 3008: max length context ID"
    #[test]
    fn osc3008_max_length_context_id() {
        let id = "a".repeat(64);
        let cmd = run(&format!("3008;start={id}")).unwrap();
        assert_eq!(cmd.id, id);
    }

    // upstream test: "OSC 3008: over-length context ID"
    #[test]
    fn osc3008_over_length_context_id() {
        let id = "a".repeat(65);
        assert_eq!(run(&format!("3008;start={id}")), None);
    }

    // upstream test: "OSC 3008: context type enum coverage"
    #[test]
    fn osc3008_context_type_enum_coverage() {
        let types = [
            ("boot", ContextType::Boot),
            ("container", ContextType::Container),
            ("vm", ContextType::Vm),
            ("elevate", ContextType::Elevate),
            ("chpriv", ContextType::Chpriv),
            ("subcontext", ContextType::Subcontext),
            ("remote", ContextType::Remote),
            ("shell", ContextType::Shell),
            ("command", ContextType::Command),
            ("app", ContextType::App),
            ("service", ContextType::Service),
            ("session", ContextType::Session),
        ];
        for (str, expected) in types {
            assert_eq!(ContextType::parse(str), Some(expected));
        }
        assert_eq!(ContextType::parse("invalid"), None);
    }

    // upstream test: "OSC 3008: exit status enum coverage"
    #[test]
    fn osc3008_exit_status_enum_coverage() {
        assert_eq!(ExitStatus::parse("success"), Some(ExitStatus::Success));
        assert_eq!(ExitStatus::parse("failure"), Some(ExitStatus::Failure));
        assert_eq!(ExitStatus::parse("crash"), Some(ExitStatus::Crash));
        assert_eq!(ExitStatus::parse("interrupt"), Some(ExitStatus::Interrupt));
        assert_eq!(ExitStatus::parse("invalid"), None);
    }

    // upstream test: "OSC 3008: spec example - container start"
    #[test]
    fn osc3008_spec_example_container_start() {
        let cmd = run("3008;start=bed86fab93af4328bbed0a1224af6d40;type=container;user=lennart;hostname=zeta;machineid=3deb5353d3ba43d08201c136a47ead7b;bootid=d4a3d0fdf2e24fdea6d971ce73f4fbf2;pid=1062862;pidfdid=1063162;comm=systemd-nspawn;container=foobar").unwrap();
        assert_eq!(cmd.action, Action::Start);
        assert_eq!(cmd.id, "bed86fab93af4328bbed0a1224af6d40");
        assert_eq!(cmd.read_context_type(), Some(ContextType::Container));
        assert!(cmd.read_str(Field::User).unwrap().eql("lennart"));
        assert!(cmd.read_str(Field::Hostname).unwrap().eql("zeta"));
        assert!(cmd.read_str(Field::Comm).unwrap().eql("systemd-nspawn"));
        assert!(cmd.read_str(Field::Container).unwrap().eql("foobar"));
        assert_eq!(cmd.read_u64(Field::Pid), Some(1062862));
    }

    // upstream test: "OSC 3008: spec example - context end"
    #[test]
    fn osc3008_spec_example_context_end() {
        let cmd = run("3008;end=bed86fab93af4328bbed0a1224af6d40").unwrap();
        assert_eq!(cmd.action, Action::End);
        assert_eq!(cmd.id, "bed86fab93af4328bbed0a1224af6d40");
    }

    // upstream test: "OSC 3008: cwd and cmdline fields"
    #[test]
    fn osc3008_cwd_and_cmdline_fields() {
        let cmd = run("3008;start=myctx;type=command;cwd=/home/user;cmdline=ls -la").unwrap();
        assert!(cmd.read_str(Field::Cwd).unwrap().eql("/home/user"));
        assert!(cmd.read_str(Field::Cmdline).unwrap().eql("ls -la"));
    }

    // upstream test: "OSC 3008: start command with no fields"
    #[test]
    fn osc3008_start_command_with_no_fields() {
        let cmd = run("3008;start=simpleid").unwrap();
        assert_eq!(cmd.action, Action::Start);
        assert_eq!(cmd.id, "simpleid");
        assert_eq!(cmd.read_context_type(), None);
        assert_eq!(cmd.read_str(Field::User), None);
        assert_eq!(cmd.read_exit_status(), None);
    }

    // upstream test: "OSC 3008: string unescaping"
    #[test]
    fn osc3008_string_unescaping() {
        let cmd = run(r"3008;start=myctx;cmdline=echo \x3b \x5c;cwd=\x5csystem07\x5cC$\x5c").unwrap();
        assert!(cmd.read_str(Field::Cmdline).unwrap().eql("echo ; \\"));
        assert!(cmd.read_str(Field::Cwd).unwrap().eql("\\system07\\C$\\"));
    }
}
