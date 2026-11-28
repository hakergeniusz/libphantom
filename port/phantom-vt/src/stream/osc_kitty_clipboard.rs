// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc/parsers/kitty_clipboard_protocol.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty's clipboard protocol (OSC 5522) metadata parser, T-130 backfill.

/// Mirrors upstream `Terminator.init` for the values these tests use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terminator {
    St,
    Bel,
}

impl Terminator {
    pub fn init(ch: Option<u8>) -> Terminator {
        if ch == Some(0x07) {
            Terminator::Bel
        } else {
            Terminator::St
        }
    }
}

/// Mirrors upstream `kitty_clipboard_protocol.OSC`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Osc {
    pub metadata: String,
    pub payload: Option<String>,
    pub terminator: Terminator,
}

impl Osc {
    pub fn read_option(&self, option: KittyOption) -> Option<OptionValue> {
        option.read(&self.metadata)
    }
    pub fn read_str(&self, option: KittyOption) -> Option<String> {
        match self.read_option(option) {
            Some(OptionValue::Str(v)) => Some(v),
            _ => None,
        }
    }
    pub fn read_location(&self) -> Option<Location> {
        match self.read_option(KittyOption::Loc) {
            Some(OptionValue::Location(v)) => Some(v),
            _ => None,
        }
    }
    pub fn read_status(&self) -> Option<Status> {
        match self.read_option(KittyOption::Status) {
            Some(OptionValue::Status(v)) => Some(v),
            _ => None,
        }
    }
    pub fn read_operation(&self) -> Option<Operation> {
        match self.read_option(KittyOption::Type) {
            Some(OptionValue::Operation(v)) => Some(v),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Location {
    Primary,
}

impl Location {
    fn init(value: &str) -> Option<Location> {
        match value {
            "primary" => Some(Location::Primary),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Read,
    Walias,
    Wdata,
    Write,
}

impl Operation {
    fn init(value: &str) -> Option<Operation> {
        match value {
            "read" => Some(Operation::Read),
            "walias" => Some(Operation::Walias),
            "wdata" => Some(Operation::Wdata),
            "write" => Some(Operation::Write),
            _ => None,
        }
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    DATA,
    DONE,
    EBUSY,
    EFBIG,
    EINVAL,
    EIO,
    ENOSYS,
    EPERM,
    OK,
}

impl Status {
    fn init(value: &str) -> Option<Status> {
        match value {
            "DATA" => Some(Status::DATA),
            "DONE" => Some(Status::DONE),
            "EBUSY" => Some(Status::EBUSY),
            "EFBIG" => Some(Status::EFBIG),
            "EINVAL" => Some(Status::EINVAL),
            "EIO" => Some(Status::EIO),
            "ENOSYS" => Some(Status::ENOSYS),
            "EPERM" => Some(Status::EPERM),
            "OK" => Some(Status::OK),
            _ => None,
        }
    }
}

/// Mirrors upstream `kitty_clipboard_protocol.Option` (renamed to avoid
/// shadowing `std::option::Option`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KittyOption {
    Id,
    Loc,
    Mime,
    Name,
    Password,
    Pw,
    Status,
    Type,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionValue {
    Str(String),
    Location(Location),
    Operation(Operation),
    Status(Status),
}

const VALID_IDENTIFIER_CHARACTERS: &[u8] =
    b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_+.";

fn is_valid_identifier(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| VALID_IDENTIFIER_CHARACTERS.contains(&c))
}

/// Mirrors upstream `kitty_metadata.ValueIterator(key, null)` for one value.
fn metadata_value<'a>(metadata: &'a str, key: &str) -> Option<&'a str> {
    for field in metadata.split(':') {
        let eq = match field.find('=') {
            Some(eq) => eq,
            None => continue,
        };
        if field[..eq].trim() != key {
            continue;
        }
        return Some(field[eq + 1..].trim());
    }
    None
}

impl KittyOption {
    fn key(self) -> &'static str {
        match self {
            KittyOption::Id => "id",
            KittyOption::Loc => "loc",
            KittyOption::Mime => "mime",
            KittyOption::Name => "name",
            KittyOption::Password => "password",
            KittyOption::Pw => "pw",
            KittyOption::Status => "status",
            KittyOption::Type => "type",
        }
    }

    /// Mirrors upstream `Option.read`: the first valid matching value wins.
    pub fn read(self, metadata: &str) -> Option<OptionValue> {
        let value = metadata_value(metadata, self.key())?;
        match self {
            KittyOption::Id => {
                if is_valid_identifier(value) {
                    Some(OptionValue::Str(value.to_string()))
                } else {
                    None
                }
            }
            KittyOption::Loc => Location::init(value).map(OptionValue::Location),
            KittyOption::Mime => Some(OptionValue::Str(value.to_string())),
            KittyOption::Name => Some(OptionValue::Str(value.to_string())),
            KittyOption::Password => Some(OptionValue::Str(value.to_string())),
            KittyOption::Pw => Some(OptionValue::Str(value.to_string())),
            KittyOption::Status => Status::init(value).map(OptionValue::Status),
            KittyOption::Type => Operation::init(value).map(OptionValue::Operation),
        }
    }
}

/// Mirrors upstream `parse`: payload after the `5522;` prefix and before the
/// first `;` is metadata; everything after that separator is the payload.
pub fn parse(data: &[u8], terminator_ch: Option<u8>) -> Option<Osc> {
    let (metadata, payload) = match data.iter().position(|&c| c == b';') {
        Some(start) => (
            String::from_utf8_lossy(&data[..start]).into_owned(),
            Some(String::from_utf8_lossy(&data[start + 1..]).into_owned()),
        ),
        None => (String::from_utf8_lossy(data).into_owned(), None),
    };
    Some(Osc { metadata, payload, terminator: Terminator::init(terminator_ch) })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Local mirror of upstream `osc.Parser` prefix/capture for `5522;`.
    struct Parser {
        prefix: &'static [u8],
        data: Vec<u8>,
    }
    impl Parser {
        fn init(_: Option<()>) -> Parser {
            Parser { prefix: b"5522;", data: Vec::new() }
        }
        fn next(&mut self, ch: u8) {
            if !self.prefix.is_empty() {
                self.prefix = &self.prefix[1..];
            } else {
                self.data.push(ch);
            }
        }
        fn end(&self, terminator: Option<u8>) -> Option<Osc> {
            parse(&self.data, terminator)
        }
    }
    fn run(input: &str) -> Osc {
        let mut p = Parser::init(Some(()));
        for ch in input.bytes() {
            p.next(ch);
        }
        p.end(Some(b'\x1b')).unwrap()
    }
    fn none_options(cmd: &Osc) {
        assert_eq!(cmd.read_option(KittyOption::Id), None);
        assert_eq!(cmd.read_location(), None);
        assert_eq!(cmd.read_str(KittyOption::Mime), None);
        assert_eq!(cmd.read_str(KittyOption::Name), None);
        assert_eq!(cmd.read_str(KittyOption::Password), None);
        assert_eq!(cmd.read_str(KittyOption::Pw), None);
        assert_eq!(cmd.read_status(), None);
        assert_eq!(cmd.read_operation(), None);
    }

    // upstream test: "OSC: 5522: empty metadata and missing payload"
    #[test]
    fn osc5522_empty_metadata_and_missing_payload() {
        let cmd = run("5522;");
        assert_eq!(cmd.metadata, "");
        assert_eq!(cmd.payload, None);
        none_options(&cmd);
    }

    // upstream test: "OSC: 5522: empty metadata and empty payload"
    #[test]
    fn osc5522_empty_metadata_and_empty_payload() {
        let cmd = run("5522;;");
        assert_eq!(cmd.metadata, "");
        assert_eq!(cmd.payload.as_deref(), Some(""));
        none_options(&cmd);
    }

    // upstream test: "OSC: 5522: non-empty metadata and payload"
    #[test]
    fn osc5522_non_empty_metadata_and_payload() {
        let cmd = run("5522;type=read;dGV4dC9wbGFpbg==");
        assert_eq!(cmd.metadata, "type=read");
        assert_eq!(cmd.payload.as_deref(), Some("dGV4dC9wbGFpbg=="));
        assert_eq!(cmd.read_operation(), Some(Operation::Read));
        assert_eq!(cmd.read_option(KittyOption::Id), None);
        assert_eq!(cmd.read_location(), None);
        assert_eq!(cmd.read_str(KittyOption::Mime), None);
        assert_eq!(cmd.read_status(), None);
    }

    // upstream test: "OSC: 5522: empty id"
    #[test]
    fn osc5522_empty_id() {
        let cmd = run("5522;id=");
        assert_eq!(cmd.read_option(KittyOption::Id), None);
    }

    // upstream test: "OSC: 5522: valid id"
    #[test]
    fn osc5522_valid_id() {
        let cmd = run("5522;id=5c076ad9-d36f-4705-847b-d4dbf356cc0d");
        assert_eq!(cmd.read_str(KittyOption::Id).as_deref(), Some("5c076ad9-d36f-4705-847b-d4dbf356cc0d"));
    }

    // upstream test: "OSC: 5522: invalid id"
    #[test]
    fn osc5522_invalid_id() {
        let cmd = run("5522;id=*42*");
        assert_eq!(cmd.read_option(KittyOption::Id), None);
    }

    // upstream test: "OSC: 5522: invalid status"
    #[test]
    fn osc5522_invalid_status() {
        let cmd = run("5522;status=BOBR");
        assert_eq!(cmd.read_status(), None);
    }

    // upstream test: "OSC: 5522: valid status"
    #[test]
    fn osc5522_valid_status() {
        let cmd = run("5522;status=DONE");
        assert_eq!(cmd.read_status(), Some(Status::DONE));
    }

    // upstream test: "OSC: 5522: invalid location"
    #[test]
    fn osc5522_invalid_location() {
        let cmd = run("5522;loc=bobr");
        assert_eq!(cmd.read_location(), None);
    }

    // upstream test: "OSC: 5522: valid location"
    #[test]
    fn osc5522_valid_location() {
        let cmd = run("5522;loc=primary");
        assert_eq!(cmd.read_location(), Some(Location::Primary));
    }

    // upstream test: "OSC: 5522: password 1"
    #[test]
    fn osc5522_password_1() {
        let cmd = run("5522;pw=R2hvc3R0eQ==:name=Qk9CUiBLVVJXQQ==");
        assert_eq!(cmd.read_str(KittyOption::Pw).as_deref(), Some("R2hvc3R0eQ=="));
        assert_eq!(cmd.read_str(KittyOption::Name).as_deref(), Some("Qk9CUiBLVVJXQQ=="));
    }

    // upstream test: "OSC: 5522: password 2"
    #[test]
    fn osc5522_password_2() {
        let cmd = run("5522;password=R2hvc3R0eQ==");
        assert_eq!(cmd.read_str(KittyOption::Password).as_deref(), Some("R2hvc3R0eQ=="));
    }

    // upstream test: "OSC: 5522: example 1"
    #[test]
    fn osc5522_example_1() {
        let cmd = run("5522;type=read:status=OK");
        assert_eq!(cmd.payload, None);
        assert_eq!(cmd.read_status(), Some(Status::OK));
        assert_eq!(cmd.read_operation(), Some(Operation::Read));
        assert_eq!(cmd.read_option(KittyOption::Id), None);
        assert_eq!(cmd.read_location(), None);
        assert_eq!(cmd.read_str(KittyOption::Mime), None);
        assert_eq!(cmd.read_str(KittyOption::Name), None);
        assert_eq!(cmd.read_str(KittyOption::Password), None);
        assert_eq!(cmd.read_str(KittyOption::Pw), None);
    }

    // upstream test: "OSC: 5522: example 2"
    #[test]
    fn osc5522_example_2() {
        let cmd = run("5522;type=read:mime=dGV4dC9wbGFpbg==;R2hvc3R0eQ==");
        assert_eq!(cmd.payload.as_deref(), Some("R2hvc3R0eQ=="));
        assert_eq!(cmd.read_str(KittyOption::Mime).as_deref(), Some("dGV4dC9wbGFpbg=="));
        assert_eq!(cmd.read_status(), None);
        assert_eq!(cmd.read_operation(), Some(Operation::Read));
    }

    // upstream test: "OSC: 5522: example 3"
    #[test]
    fn osc5522_example_3() {
        let cmd = run("5522;type=read:status=OK");
        assert_eq!(cmd.payload, None);
        assert_eq!(cmd.read_status(), Some(Status::OK));
        assert_eq!(cmd.read_operation(), Some(Operation::Read));
    }

    // upstream test: "OSC: 5522: example 4"
    #[test]
    fn osc5522_example_4() {
        let cmd = run("5522;type=write");
        assert_eq!(cmd.payload, None);
        assert_eq!(cmd.read_status(), None);
        assert_eq!(cmd.read_operation(), Some(Operation::Write));
    }

    // upstream test: "OSC: 5522: example 5"
    #[test]
    fn osc5522_example_5() {
        let cmd = run("5522;type=wdata:mime=dGV4dC9wbGFpbg==;R2hvc3R0eQ==");
        assert_eq!(cmd.payload.as_deref(), Some("R2hvc3R0eQ=="));
        assert_eq!(cmd.read_str(KittyOption::Mime).as_deref(), Some("dGV4dC9wbGFpbg=="));
        assert_eq!(cmd.read_operation(), Some(Operation::Wdata));
    }

    // upstream test: "OSC: 5522: example 6"
    #[test]
    fn osc5522_example_6() {
        let cmd = run("5522;type=wdata");
        assert_eq!(cmd.payload, None);
        assert_eq!(cmd.read_status(), None);
        assert_eq!(cmd.read_operation(), Some(Operation::Wdata));
    }

    // upstream test: "OSC: 5522: example 7"
    #[test]
    fn osc5522_example_7() {
        let cmd = run("5522;type=write:status=DONE");
        assert_eq!(cmd.payload, None);
        assert_eq!(cmd.read_status(), Some(Status::DONE));
        assert_eq!(cmd.read_operation(), Some(Operation::Write));
    }

    // upstream test: "OSC: 5522: example 8"
    #[test]
    fn osc5522_example_8() {
        let cmd = run("5522;type=write:status=EPERM");
        assert_eq!(cmd.payload, None);
        assert_eq!(cmd.read_status(), Some(Status::EPERM));
        assert_eq!(cmd.read_operation(), Some(Operation::Write));
    }

    // upstream test: "OSC: 5522: example 9"
    #[test]
    fn osc5522_example_9() {
        let cmd = run("5522;type=walias:mime=dGV4dC9wbGFpbg==;dGV4dC9odG1sIGFwcGxpY2F0aW9uL2pzb24=");
        assert_eq!(cmd.payload.as_deref(), Some("dGV4dC9odG1sIGFwcGxpY2F0aW9uL2pzb24="));
        assert_eq!(cmd.read_str(KittyOption::Mime).as_deref(), Some("dGV4dC9wbGFpbg=="));
        assert_eq!(cmd.read_operation(), Some(Operation::Walias));
    }

    // upstream test: "OSC: 5522: example 10"
    #[test]
    fn osc5522_example_10() {
        let cmd = run("5522;type=read:status=OK:password=R2hvc3R0eQ==");
        assert_eq!(cmd.payload, None);
        assert_eq!(cmd.read_str(KittyOption::Password).as_deref(), Some("R2hvc3R0eQ=="));
        assert_eq!(cmd.read_str(KittyOption::Pw), None);
        assert_eq!(cmd.read_status(), Some(Status::OK));
        assert_eq!(cmd.read_operation(), Some(Operation::Read));
    }

    // upstream test: "OSC: 5522: example 11"
    #[test]
    fn osc5522_example_11() {
        let cmd = run("5522;type=read:status=DATA:mime=dGV4dC9wbGFpbg==");
        assert_eq!(cmd.payload, None);
        assert_eq!(cmd.read_str(KittyOption::Mime).as_deref(), Some("dGV4dC9wbGFpbg=="));
        assert_eq!(cmd.read_status(), Some(Status::DATA));
        assert_eq!(cmd.read_operation(), Some(Operation::Read));
    }

    // upstream test: "OSC: 5522: example 12"
    #[test]
    fn osc5522_example_12() {
        let cmd = run("5522;type=read:mime=dGV4dC9wbGFpbg==:password=R2hvc3R0eQ==");
        assert_eq!(cmd.payload, None);
        assert_eq!(cmd.read_str(KittyOption::Mime).as_deref(), Some("dGV4dC9wbGFpbg=="));
        assert_eq!(cmd.read_str(KittyOption::Password).as_deref(), Some("R2hvc3R0eQ=="));
        assert_eq!(cmd.read_status(), None);
        assert_eq!(cmd.read_operation(), Some(Operation::Read));
    }

    // upstream test: "OSC: 5522: example 13"
    #[test]
    fn osc5522_example_13() {
        let cmd = run("5522;type=read:status=OK");
        assert_eq!(cmd.payload, None);
        assert_eq!(cmd.read_status(), Some(Status::OK));
        assert_eq!(cmd.read_operation(), Some(Operation::Read));
    }

    // upstream test: "OSC: 5522: example 14"
    #[test]
    fn osc5522_example_14() {
        let cmd = run("5522;type=read:status=DATA:mime=dGV4dC9wbGFpbg==;Qk9CUiBLVVJXQQ==");
        assert_eq!(cmd.payload.as_deref(), Some("Qk9CUiBLVVJXQQ=="));
        assert_eq!(cmd.read_str(KittyOption::Mime).as_deref(), Some("dGV4dC9wbGFpbg=="));
        assert_eq!(cmd.read_status(), Some(Status::DATA));
        assert_eq!(cmd.read_operation(), Some(Operation::Read));
    }

    // upstream test: "OSC: 5522: example 15"
    #[test]
    fn osc5522_example_15() {
        let cmd = run("5522;type=read:status=OK");
        assert_eq!(cmd.payload, None);
        assert_eq!(cmd.read_status(), Some(Status::OK));
        assert_eq!(cmd.read_operation(), Some(Operation::Read));
    }
}
