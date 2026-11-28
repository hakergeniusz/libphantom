// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/uri.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! URI parsing with the Ghostty-specific MAC address and raw path options.

use super::string_encoding::url_percent_decode;

#[derive(Debug, Clone, Copy, Default)]
pub struct ParseOptions {
    /// Parse MAC addresses in the host component.
    pub mac_address: bool,
    /// Return the full, raw, unencoded path string, including query and fragment.
    pub raw_path: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    InvalidFormat,
    InvalidPort,
    InvalidMacAddress,
}

/// A parsed URI. The component strings point into the original text, exactly
/// as `std.Uri` slices do; byte offsets are kept so the heuristics below can
/// recover the original MAC address from the input.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Uri {
    pub scheme: String,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub path: String,
    pub query: Option<String>,
    pub fragment: Option<String>,
    host_start: usize,
    path_start: usize,
}

impl Uri {
    /// Decode the path component into a raw string.
    pub fn to_raw(&self) -> Result<String, super::string_encoding::DecodeError> {
        let mut out = Vec::with_capacity(self.path.len());
        url_percent_decode(&mut out, self.path.as_bytes())?;
        Ok(String::from_utf8_lossy(&out).into_owned())
    }

    pub fn path_is_empty(&self) -> bool {
        self.path.is_empty()
    }
}

/// Parses a URI from the given string, extending the stdlib parser with the
/// Ghostty `ParseOptions`.
pub fn parse(text: &str, options: ParseOptions) -> Result<Uri, ParseError> {
    let mut uri = match parse_std(text) {
        Ok(uri) => uri,
        Err(err) => {
            // Re-parse text with a MAC address in the host field, which trips
            // up the stdlib's port parsing:
            //   file://12:34:56:78:90:aa/path -> InvalidPort
            if err != ParseError::InvalidPort || !options.mac_address {
                return Err(err);
            }
            let scheme_end = text.find("://").ok_or(ParseError::InvalidFormat)?;
            let scheme = &text[..scheme_end];
            let host_start = scheme_end + "://".len();
            let host_end = text[host_start..]
                .find('/')
                .map(|i| host_start + i)
                .unwrap_or(text.len());
            let mac_address = &text[host_start..host_end];
            if !is_valid_mac_address(mac_address) {
                return Err(ParseError::InvalidMacAddress);
            }
            let mut uri = parse_after_scheme(scheme, &text[host_end..])?;
            uri.host = Some(mac_address.to_string());
            uri.host_start = host_start;
            uri
        }
    };

    // With MAC parsing enabled, the stdlib may have parsed the last octet as a
    // numeric port. Heuristics: 14-character host, four colons, port <= 99.
    if options.mac_address {
        if let Some(host) = &uri.host {
            if host.len() == 14 && host.matches(':').count() == 4 {
                if let Some(port) = uri.port {
                    if port <= 99 {
                        let mac_address = &text[uri.host_start..uri.path_start];
                        if !is_valid_mac_address(mac_address) {
                            return Err(ParseError::InvalidMacAddress);
                        }
                        uri.host = Some(mac_address.to_string());
                        uri.port = None;
                    }
                }
            }
        }
    }

    // `raw_path` returns everything after the authority in the path component,
    // including query and fragment values.
    if options.raw_path {
        uri.path = text[uri.path_start..].to_string();
        uri.query = None;
        uri.fragment = None;
    }

    Ok(uri)
}

/// Mirror of `std.Uri.parse`: scheme://authority path?query#fragment.
fn parse_std(text: &str) -> Result<Uri, ParseError> {
    let scheme_end = text.find("://").ok_or(ParseError::InvalidFormat)?;
    let scheme = &text[..scheme_end];
    if scheme.is_empty()
        || !scheme.as_bytes()[0].is_ascii_alphabetic()
        || !scheme
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'-' | b'.'))
    {
        return Err(ParseError::InvalidFormat);
    }

    let authority_start = scheme_end + 3;
    let authority_end = text[authority_start..]
        .find(|c| c == '/' || c == '?' || c == '#')
        .map(|i| authority_start + i)
        .unwrap_or(text.len());
    let authority = &text[authority_start..authority_end];

    // Strip userinfo, if present.
    let host_start = match authority.rfind('@') {
        Some(i) => authority_start + i + 1,
        None => authority_start,
    };
    let hostport = &text[host_start..authority_end];
    let (host, port, host_offset) = if let Some(colon) = hostport.rfind(':') {
        let port_text = &hostport[colon + 1..];
        if port_text.is_empty() {
            (hostport.to_string(), None, host_start)
        } else if port_text.bytes().all(|c| c.is_ascii_digit()) {
            let port = port_text
                .parse::<u16>()
                .map_err(|_| ParseError::InvalidPort)?;
            (hostport[..colon].to_string(), Some(port), host_start)
        } else {
            return Err(ParseError::InvalidPort);
        }
    } else {
        (hostport.to_string(), None, host_start)
    };

    let (path, query, fragment, path_start) = parse_path_query_fragment(text, authority_end);
    Ok(Uri {
        scheme: scheme.to_string(),
        host: if host.is_empty() { None } else { Some(host) },
        port,
        path,
        query,
        fragment,
        host_start: host_offset,
        path_start,
    })
}

/// Mirror of `std.Uri.parseAfterScheme`: parse the path/query/fragment portion
/// that follows a scheme and an (absent) authority.
fn parse_after_scheme(scheme: &str, rest: &str) -> Result<Uri, ParseError> {
    let base = 0usize;
    let (path, query, fragment, path_start) = parse_path_query_fragment(rest, base);
    Ok(Uri {
        scheme: scheme.to_string(),
        host: None,
        port: None,
        path,
        query,
        fragment,
        host_start: 0,
        path_start,
    })
}

fn parse_path_query_fragment(
    text: &str,
    start: usize,
) -> (String, Option<String>, Option<String>, usize) {
    let tail = &text[start..];
    let query_idx = tail.find('?');
    let fragment_idx = tail.find('#');
    let path_end = match (query_idx, fragment_idx) {
        (Some(q), Some(f)) => q.min(f),
        (Some(q), None) => q,
        (None, Some(f)) => f,
        (None, None) => tail.len(),
    };
    let path = tail[..path_end].to_string();

    let query = query_idx.and_then(|q| {
        if q < path_end || fragment_idx.is_some_and(|f| q > f) {
            return None;
        }
        let q_start = q + 1;
        let q_end = tail[q_start..]
            .find('#')
            .map(|i| q_start + i)
            .unwrap_or(tail.len());
        Some(tail[q_start..q_end].to_string())
    });
    let fragment = fragment_idx.map(|f| tail[f + 1..].to_string());

    // Zig's `uri.path.percent_encoded.ptr` points at the start of the path
    // component, so callers can recover authority-relative byte ranges.
    (path, query, fragment, start)
}

/// Checks if a string represents a valid MAC address, e.g. 12:34:56:ab:cd:ef.
fn is_valid_mac_address(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 17 {
        return false;
    }
    for (i, &c) in b.iter().enumerate() {
        if i % 3 == 2 {
            if c != b':' {
                return false;
            }
        } else if !(c.is_ascii_digit() || (b'A'..=b'F').contains(&c) || (b'a'..=b'f').contains(&c))
        {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "parse: mac_address"
    #[test]
    fn parse_mac_address() {
        let uri1 = parse("file://00:12:34:56:78:90/path", ParseOptions { mac_address: true, raw_path: false }).unwrap();
        assert_eq!(uri1.scheme, "file");
        assert_eq!(uri1.host.as_deref(), Some("00:12:34:56:78:90"));
        assert_eq!(uri1.path, "/path");
        assert_eq!(uri1.port, None);

        let uri2 = parse("file://00:12:34:56:78:90:999/path", ParseOptions { mac_address: true, raw_path: false }).unwrap();
        assert_eq!(uri2.scheme, "file");
        assert_eq!(uri2.host.as_deref(), Some("00:12:34:56:78:90"));
        assert_eq!(uri2.path, "/path");
        assert_eq!(uri2.port, Some(999));

        let uri3 = parse("file://ab:cd:ef:ab:cd:ef/path", ParseOptions { mac_address: true, raw_path: false }).unwrap();
        assert_eq!(uri3.scheme, "file");
        assert_eq!(uri3.host.as_deref(), Some("ab:cd:ef:ab:cd:ef"));
        assert_eq!(uri3.path, "/path");
        assert_eq!(uri3.port, None);

        let uri4 = parse("file://ab:cd:ef:ab:cd:ef:999/path", ParseOptions { mac_address: true, raw_path: false }).unwrap();
        assert_eq!(uri4.scheme, "file");
        assert_eq!(uri4.host.as_deref(), Some("ab:cd:ef:ab:cd:ef"));
        assert_eq!(uri4.path, "/path");
        assert_eq!(uri4.port, Some(999));

        let uri5 = parse("file://00:12:34:56:78:90", ParseOptions { mac_address: true, raw_path: false }).unwrap();
        assert_eq!(uri5.scheme, "file");
        assert_eq!(uri5.host.as_deref(), Some("00:12:34:56:78:90"));
        assert!(uri5.path_is_empty());

        let uri6 = parse("file://ab:cd:ef:ab:cd:ef", ParseOptions { mac_address: true, raw_path: false }).unwrap();
        assert_eq!(uri6.scheme, "file");
        assert_eq!(uri6.host.as_deref(), Some("ab:cd:ef:ab:cd:ef"));
        assert!(uri6.path_is_empty());

        assert_eq!(
            parse("file://zz:zz:zz:zz:zz:00/path", ParseOptions { mac_address: true, raw_path: false }),
            Err(ParseError::InvalidMacAddress)
        );
        assert_eq!(
            parse("file://zz:zz:zz:zz:zz:zz/path", ParseOptions { mac_address: true, raw_path: false }),
            Err(ParseError::InvalidMacAddress)
        );
    }

    // upstream test: "parse: raw_path"
    #[test]
    fn parse_raw_path() {
        let text = "file://localhost/path??#fragment";

        let uri1 = parse(text, ParseOptions::default()).unwrap();
        assert_eq!(uri1.scheme, "file");
        assert_eq!(uri1.host.as_deref(), Some("localhost"));
        assert_eq!(uri1.to_raw().unwrap(), "/path");
        assert_eq!(uri1.query.as_deref(), Some("?"));
        assert_eq!(uri1.fragment.as_deref(), Some("fragment"));

        let uri2 = parse(text, ParseOptions { mac_address: false, raw_path: true }).unwrap();
        assert_eq!(uri2.scheme, "file");
        assert_eq!(uri2.host.as_deref(), Some("localhost"));
        assert_eq!(uri2.to_raw().unwrap(), "/path??#fragment");
        assert_eq!(uri2.query, None);
        assert_eq!(uri2.fragment, None);

        let uri3 = parse("file://localhost", ParseOptions { mac_address: false, raw_path: true }).unwrap();
        assert_eq!(uri3.scheme, "file");
        assert_eq!(uri3.host.as_deref(), Some("localhost"));
        assert!(uri3.path_is_empty());
        assert_eq!(uri3.query, None);
        assert_eq!(uri3.fragment, None);
    }

    // upstream test: isValidMacAddress
    #[test]
    fn is_valid_mac_address_test() {
        assert!(is_valid_mac_address("01:23:45:67:89:Aa"));
        assert!(is_valid_mac_address("Aa:Bb:Cc:Dd:Ee:Ff"));

        assert!(!is_valid_mac_address(""));
        assert!(!is_valid_mac_address("00:23:45"));
        assert!(!is_valid_mac_address("00:23:45:Xx:Yy:Zz"));
        assert!(!is_valid_mac_address("01-23-45-67-89-Aa"));
        assert!(!is_valid_mac_address("01:23:45:67:89:Aa:Bb"));
    }
}
