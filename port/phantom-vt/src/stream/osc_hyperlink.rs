// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc/parsers/hyperlink.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OSC 8 hyperlink parser (T-141 backfill). Scalar-first 1:1 translation of
//! the key/value scan and the empty-URI end/start decision.

/// Mirrors upstream `osc.Command` hyperlink variants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hyperlink {
    Start { id: Option<String>, uri: String },
    End,
}

/// Mirrors upstream `hyperlink.parse`: split at the first `;`, scan the
/// leading key/value list for `id`, and treat an empty URI with no id as an
/// OSC 8 end command.
pub fn parse(body: &[u8]) -> Option<Hyperlink> {
    let s = body.iter().position(|&c| c == b';')?;
    let uri = String::from_utf8_lossy(&body[s + 1..]).into_owned();

    // Upstream replaces `:` with NUL in `data[0..s+1]` (the `;` itself was
    // already replaced), then walks NUL-terminated `key=value` pairs.
    let kvs: Vec<u8> = body[..s]
        .iter()
        .map(|&c| if c == b':' { 0 } else { c })
        .chain(std::iter::once(0u8))
        .collect();
    let mut id: Option<String> = None;
    let mut kv_start = 0usize;
    while kv_start < kvs.len() {
        let rel = kvs[kv_start + 1..]
            .iter()
            .position(|&c| c == 0)
            .map(|p| p + kv_start + 1);
        let kv_end = match rel {
            Some(e) => e,
            None => break,
        };
        let kv = &kvs[kv_start..kv_end];
        let v = match kv.iter().position(|&c| c == b'=') {
            Some(v) => v,
            None => break,
        };
        let key = &kv[..v];
        let value = &kv[v + 1..];
        if key == b"id" && !value.is_empty() {
            id = Some(String::from_utf8_lossy(value).into_owned());
        }
        kv_start = kv_end + 1;
    }

    if uri.is_empty() {
        if id.is_some() {
            return None;
        }
        return Some(Hyperlink::End);
    }
    Some(Hyperlink::Start { id, uri })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::osc_test_support::BodyParser;

    fn run(input: &str) -> Option<Hyperlink> {
        let p = BodyParser::feed(input);
        parse(p.body()?)
    }

    // upstream test: "OSC 8: hyperlink"
    #[test]
    fn osc8_hyperlink() {
        let cmd = run("8;;http://example.com").unwrap();
        assert_eq!(
            cmd,
            Hyperlink::Start { id: None, uri: "http://example.com".into() }
        );
    }

    // upstream test: "OSC 8: hyperlink with id set"
    #[test]
    fn osc8_hyperlink_with_id_set() {
        let cmd = run("8;id=foo;http://example.com").unwrap();
        assert_eq!(
            cmd,
            Hyperlink::Start { id: Some("foo".into()), uri: "http://example.com".into() }
        );
    }

    // upstream test: "OSC 8: hyperlink with empty id"
    #[test]
    fn osc8_hyperlink_with_empty_id() {
        let cmd = run("8;id=;http://example.com").unwrap();
        assert_eq!(
            cmd,
            Hyperlink::Start { id: None, uri: "http://example.com".into() }
        );
    }

    // upstream test: "OSC 8: hyperlink with incomplete key"
    #[test]
    fn osc8_hyperlink_with_incomplete_key() {
        let cmd = run("8;id;http://example.com").unwrap();
        assert_eq!(
            cmd,
            Hyperlink::Start { id: None, uri: "http://example.com".into() }
        );
    }

    // upstream test: "OSC 8: hyperlink with empty key"
    #[test]
    fn osc8_hyperlink_with_empty_key() {
        let cmd = run("8;=value;http://example.com").unwrap();
        assert_eq!(
            cmd,
            Hyperlink::Start { id: None, uri: "http://example.com".into() }
        );
    }

    // upstream test: "OSC 8: hyperlink with empty key and id"
    #[test]
    fn osc8_hyperlink_with_empty_key_and_id() {
        let cmd = run("8;=value:id=foo;http://example.com").unwrap();
        assert_eq!(
            cmd,
            Hyperlink::Start { id: Some("foo".into()), uri: "http://example.com".into() }
        );
    }

    // upstream test: "OSC 8: hyperlink with empty uri"
    #[test]
    fn osc8_hyperlink_with_empty_uri() {
        assert_eq!(run("8;id=foo;"), None);
    }

    // upstream test: "OSC 8: hyperlink end"
    #[test]
    fn osc8_hyperlink_end() {
        assert_eq!(run("8;;"), Some(Hyperlink::End));
    }
}
