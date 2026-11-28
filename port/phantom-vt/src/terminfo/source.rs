// SPDX-License-Identifier: MIT
// Upstream: src/terminfo/Source.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Terminfo source format. This can be used to encode terminfo files.
//! This cannot parse terminfo source files yet because it isn't something
//! I need to do but this can be added later.
//!
//! Background: https://invisible-island.net/ncurses/man/terminfo.5.html

use std::io::Write;

/// A capability in a terminfo file. This also includes any "use" capabilities
/// since they behave just like other capabilities as documented in terminfo(5).
#[derive(Debug, Clone, Copy)]
pub struct Capability {
    /// The name of capability. This is the "Cap-name" value in terminfo(5).
    pub name: &'static str,
    pub value: Value,
}

/// `Capability.Value` in upstream (`union(enum)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    /// Canceled value, i.e. suffixed with @
    Canceled,
    /// Boolean values are always true if they exist so there is no value.
    Boolean,
    /// Numeric values are always "unsigned decimal integers". The size
    /// of the integer is unspecified in terminfo(5). I chose 32-bits
    /// because it is a common integer size but this may be wrong.
    Numeric(u32),
    // Upstream `[:0]const u8`; the sentinel is not used by encode/xtgettcapMap.
    Str(&'static str),
}

/// Terminfo source: mirrors upstream `Source = @This()`.
#[derive(Debug, Clone, Copy)]
pub struct Source {
    /// The set of names for the terminal. These match the TERM environment variable
    /// and are used to look up this terminal. Historically, the final name in the
    /// list was the most common name for the terminal and contains spaces and
    /// other characters. See terminfo(5) for details.
    pub names: &'static [&'static str],

    /// The set of capabilities in this terminfo file.
    pub capabilities: &'static [Capability],
}

/// Encode as a terminfo source file. The encoding is always done in a
/// human-readable format with whitespace. Fields are always written in the
/// order of the slices on this struct; this will not do any reordering.
impl Source {
    pub fn encode(&self, writer: &mut dyn Write) -> std::io::Result<()> {
        // Encode the names in the order specified
        for (i, name) in self.names.iter().enumerate() {
            if i != 0 {
                writer.write_all(b"|")?;
            }
            writer.write_all(name.as_bytes())?;
        }
        writer.write_all(b",\n")?;

        // Encode each of the capabilities in the order specified
        for cap in self.capabilities {
            writer.write_all(b"\t")?;
            writer.write_all(cap.name.as_bytes())?;
            match cap.value {
                Value::Canceled => writer.write_all(b"@")?,
                Value::Boolean => {}
                Value::Numeric(v) => write!(writer, "#{v}")?,
                Value::Str(v) => write!(writer, "={v}")?,
            }
            writer.write_all(b",\n")?;
        }
        Ok(())
    }

    /// Returns a StaticStringMap for all of the capabilities in this terminfo.
    /// The value is the value that should be sent as a response to XTGETTCAP.
    /// Important: the value is the FULL response included the escape sequences.
    ///
    /// The responses are null-terminated so that they can be handed directly
    /// to APIs that require a sentinel (e.g. the libghostty-vt write_pty
    /// callback) without copying.
    ///
    /// Upstream computes this at comptime (`comptime self: Source`); here the
    /// map is built at call time but the entries, ordering and bytes match.
    pub fn xtgettcapMap(&self) -> StaticStringMap {
        // We have all of our capabilities plus To, TN, and RGB which aren't
        // in the capabilities list but are query-able.
        let len = self.capabilities.len() + 3;
        let mut kvs: Vec<(Vec<u8>, Vec<u8>)> = Vec::with_capacity(len);

        // We first build all of our entries with raw K=V pairs.
        kvs.push((b"TN".to_vec(), self.names[0].as_bytes().to_vec()));
        kvs.push((b"Co".to_vec(), b"256".to_vec()));
        kvs.push((b"RGB".to_vec(), b"8".to_vec()));
        for cap in self.capabilities {
            let value = match cap.value {
                Value::Canceled => panic!("canceled not handled yet"),
                Value::Boolean => Vec::new(),
                Value::Str(v) => 'string: {
                    // If a string contains parameters, then we do not escape
                    // anything within the string. I BELIEVE the history here is
                    // xterm initially only supported specific capabilities and none
                    // had parameters so it returned the tcap encoded form. Later,
                    // Kitty added support for more capabilities some of which
                    // have parameters. But Kitty returned them in terminfo source
                    // format. So we need to handle both cases.
                    if v.as_bytes().contains(&b'%') {
                        break 'string v.as_bytes().to_vec();
                    }
                    // No-parameters. Encode and return.
                    // First replace \E with the escape char (0x1B)
                    let mut result = comptimeReplace(v, "\\E", "\x1b");
                    // Replace '^' with the control char version of that char.
                    while let Some(idx) = result.as_bytes().iter().position(|&b| b == b'^') {
                        assert!(idx == 0, "handle control-char in middle of string");
                        let replacement = match result.as_bytes()[idx + 1] {
                            b'?' => 0x7f, // DEL, special cased from ncurses
                            c => c - 64,
                        };
                        let mut next = Vec::with_capacity(result.len() - 1);
                        next.push(replacement);
                        next.extend_from_slice(&result.as_bytes()[idx + 2 ..]);
                        result = String::from_utf8(next).unwrap();
                    }
                    break 'string result.into_bytes();
                }
                Value::Numeric(v) => 'numeric: {
                    break 'numeric format!("{v}").into_bytes();
                }
            };
            kvs.push((cap.name.as_bytes().to_vec(), value));
        }

        // Now go through and convert them all to hex-encoded strings.
        for entry in &mut kvs {
            // The key is just the raw hex-encoded string
            let key = hexencode(&entry.0);

            // The value is more complex. The buffer is zeroed so the byte
            // after the response is already the null terminator.
            let mut value: Vec<u8> = Vec::with_capacity(5 + key.len() + 1 + (entry.1.len() * 2) + 2 + 1);
            value.extend_from_slice(b"\x1bP1+r");
            value.extend_from_slice(&key);
            if !entry.1.is_empty() {
                value.extend_from_slice(b"=");
                value.extend_from_slice(&hexencode(&entry.1));
            }
            value.extend_from_slice(b"\x1b\\");
            value.push(0); // sentinel
            entry.0 = key;
            entry.1 = value;
        }

        StaticStringMap { entries: kvs }
    }
}

/// Mirrors `std.StaticStringMap([:0]const u8)`: the keys are hex-encoded
/// capability names; values are the full XTGETTCAP responses and keep the
/// trailing null sentinel byte so they can be handed to sentinel-taking APIs.
#[derive(Debug, Clone)]
pub struct StaticStringMap {
    entries: Vec<(Vec<u8>, Vec<u8>)>,
}

impl StaticStringMap {
    pub fn get(&self, key: &[u8]) -> Option<&[u8]> {
        self.entries
            .iter()
            .find(|(k, _)| k.as_slice() == key)
            .map(|(_, v)| v.as_slice())
    }
}

/// Mirrors `std.fmt.bytesToHex(input, .upper)`.
fn hexencode(input: &[u8]) -> Vec<u8> {
    const DIGITS: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = Vec::with_capacity(input.len() * 2);
    for &b in input {
        out.push(DIGITS[(b >> 4) as usize]);
        out.push(DIGITS[(b & 0xf) as usize]);
    }
    out
}

/// `std.mem.replace` at comptime in upstream; Rust's `str::replace` has the
/// same all-occurrences semantics and returns an owned string here.
fn comptimeReplace(input: &str, needle: &str, replacement: &str) -> String {
    input.replace(needle, replacement)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Upstream `[:0]const u8` equality ignores the sentinel; strip it here so
    // the expected strings stay byte-identical to the upstream test cases.
    fn value_str(value: &[u8]) -> &[u8] {
        value.strip_suffix(&[0]).expect("missing upstream sentinel")
    }

    // upstream test: "xtgettcap map" (@ c4b980bff796ec248a395241593779c5bfa08a29)
    #[test]
    fn xtgettcap_map() {
        let src: Source = Source {
            names: &["ghostty", "xterm-ghostty", "Ghostty"],

            capabilities: &[
                Capability { name: "am", value: Value::Boolean },
                Capability { name: "colors", value: Value::Numeric(256) },
                Capability { name: "kx", value: Value::Str("^?") },
                Capability { name: "kbs", value: Value::Str("^H") },
                Capability { name: "kf1", value: Value::Str("\\EOP") },
                Capability { name: "Smulx", value: Value::Str("\\E[4:%p1%dm") },
            ],
        };

        let map = src.xtgettcapMap();
        assert_eq!(
            value_str(map.get(&hexencode(b"am")).unwrap()),
            b"\x1bP1+r616D\x1b\\"
        );
        assert_eq!(
            value_str(map.get(&hexencode(b"kx")).unwrap()),
            b"\x1bP1+r6B78=7F\x1b\\"
        );
        assert_eq!(
            value_str(map.get(&hexencode(b"kbs")).unwrap()),
            b"\x1bP1+r6B6273=08\x1b\\"
        );
        assert_eq!(
            value_str(map.get(&hexencode(b"kf1")).unwrap()),
            b"\x1bP1+r6B6631=1B4F50\x1b\\"
        );
        assert_eq!(
            value_str(map.get(&hexencode(b"Smulx")).unwrap()),
            b"\x1bP1+r536D756C78=5C455B343A25703125646D\x1b\\"
        );
    }

    // upstream test: "encode" (@ c4b980bff796ec248a395241593779c5bfa08a29)
    #[test]
    fn encode() {
        let src: Source = Source {
            names: &["ghostty", "xterm-ghostty", "Ghostty"],

            capabilities: &[
                Capability { name: "am", value: Value::Boolean },
                Capability { name: "ccc", value: Value::Canceled },
                Capability { name: "colors", value: Value::Numeric(256) },
                Capability { name: "bel", value: Value::Str("^G") },
            ],
        };

        // Encode
        let mut buf = Vec::with_capacity(1024);
        src.encode(&mut buf).unwrap();

        let expected =
            "ghostty|xterm-ghostty|Ghostty,\n\
             \tam,\n\
             \tccc@,\n\
             \tcolors#256,\n\
             \tbel=^G,\n";
        assert_eq!(buf, expected.as_bytes());
    }
}
