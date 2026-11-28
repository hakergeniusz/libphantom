// SPDX-License-Identifier: MIT
// Upstream: src/terminal/kitty/clipboard_write.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty clipboard OSC 5522 write transactions (T-130 backfill).

use crate::simd::base64::{decodeStrict, maxLen, Padding, Streaming};

pub const MAX_WRITE_SIZE: usize = 64 * 1024 * 1024;
pub const MAX_WRITE_MIMES: usize = 64;
pub const MAX_WRITE_ALIASES: usize = 64;
pub const MAX_MIME_LEN: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Write,
    Wdata,
    Walias,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Location {
    Standard,
    Primary,
}

/// Minimal mirror of upstream `clipboard_command.Metadata` for the fields
/// the write state uses. Defaults match the upstream field defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadata {
    pub op: Op,
    pub loc: Location,
    pub id: String,
    pub pw: String,
    pub name: String,
    pub mime: String,
}

impl Default for Metadata {
    fn default() -> Metadata {
        Metadata {
            op: Op::Write,
            loc: Location::Standard,
            id: String::new(),
            pw: String::new(),
            name: String::new(),
            mime: String::new(),
        }
    }
}

impl Metadata {
    pub fn write(id: &str) -> Metadata {
        Metadata { op: Op::Write, id: id.to_string(), ..Default::default() }
    }
    pub fn wdata(mime: &str) -> Metadata {
        Metadata { op: Op::Wdata, mime: mime.to_string(), ..Default::default() }
    }
    pub fn walias(mime: &str) -> Metadata {
        Metadata { op: Op::Walias, mime: mime.to_string(), ..Default::default() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    Invalid,
    TooLarge,
}

#[derive(Debug, Clone)]
struct Entry {
    mime: String,
    start: usize,
    len: usize,
}

#[derive(Debug, Clone)]
struct Alias {
    alias: String,
    target: String,
}

/// Mirrors upstream `WriteState`.
pub struct WriteState {
    pub loc: Location,
    pub id: String,
    pub pw: String,
    pub name: String,
    spool: Vec<u8>,
    entries: Vec<Entry>,
    aliases: Vec<Alias>,
    pub max_size: usize,
    current: Option<usize>,
    decoder: Streaming,
    /// Mirrors the arena capacity growth the upstream memory test observes:
    /// only a new alias name ever allocates.
    pub alias_storage_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub max_size: usize,
}

impl Default for Options {
    fn default() -> Options {
        Options { max_size: MAX_WRITE_SIZE }
    }
}

impl WriteState {
    pub fn init(_meta: &Metadata, opts: Options) -> WriteState {
        WriteState {
            loc: _meta.loc,
            id: _meta.id.clone(),
            pw: _meta.pw.clone(),
            name: _meta.name.clone(),
            spool: Vec::new(),
            entries: Vec::new(),
            aliases: Vec::new(),
            max_size: opts.max_size,
            current: None,
            decoder: Streaming::default(),
            alias_storage_bytes: 0,
        }
    }

    /// Accumulate one `wdata` chunk. The concatenated payloads of one MIME
    /// region form a single strict base64 stream.
    pub fn data(&mut self, meta: &Metadata, payload: &[u8]) -> Result<(), WriteError> {
        // Switch the receiving entry if this chunk is for another MIME type.
        let mut need_new_entry = true;
        if let Some(idx) = self.current {
            if self.entries[idx].mime == meta.mime {
                need_new_entry = false;
            } else {
                self.finish_current()?;
                let start = self.entries[idx].start;
                self.entries[idx].len = self.spool.len() - start;
            }
        }
        if need_new_entry {
            if let Some(idx) = self.entries.iter().position(|e| e.mime == meta.mime) {
                self.entries[idx].start = self.spool.len();
                self.entries[idx].len = 0;
                self.current = Some(idx);
            } else {
                if self.entries.len() >= MAX_WRITE_MIMES {
                    self.current = None;
                    return Ok(());
                }
                self.entries.push(Entry {
                    mime: meta.mime.clone(),
                    start: self.spool.len(),
                    len: 0,
                });
                self.current = Some(self.entries.len() - 1);
            }
        }

        let mut out = vec![0u8; self.decoder.maxLen(payload)];
        let decoded = self.decoder.feed(payload, &mut out).map_err(|_| WriteError::Invalid)?;
        let remaining = self.max_size.saturating_sub(self.spool.len());
        if decoded.len() > remaining {
            return Err(WriteError::TooLarge);
        }
        self.spool.extend_from_slice(decoded);
        Ok(())
    }

    fn finish_current(&mut self) -> Result<(), WriteError> {
        self.decoder.finish().map_err(|_| WriteError::Invalid)
    }

    /// Register aliases from a `walias` packet. The payload is a strict
    /// base64-encoded, whitespace-separated list of alias MIME names.
    pub fn alias(&mut self, meta: &Metadata, payload: &[u8]) -> Result<(), WriteError> {
        let mut buf = vec![0u8; maxLen(payload)];
        let decoded = decodeStrict(payload, &mut buf, Padding::Required)
            .map_err(|_| WriteError::Invalid)?;
        let text = std::str::from_utf8(decoded).map_err(|_| WriteError::Invalid)?;
        for name in text.split_ascii_whitespace() {
            if name.len() > MAX_MIME_LEN {
                continue;
            }
            if let Some(existing) = self.aliases.iter_mut().find(|a| a.alias == name) {
                existing.target = meta.mime.clone();
            } else {
                if self.aliases.len() >= MAX_WRITE_ALIASES {
                    return Ok(());
                }
                self.alias_storage_bytes += name.len();
                self.aliases.push(Alias {
                    alias: name.to_string(),
                    target: meta.mime.clone(),
                });
            }
        }
        Ok(())
    }

    /// Commit the transaction (a `wdata` packet without a MIME type).
    pub fn commit(&mut self) -> Result<Committed, WriteError> {
        if let Some(idx) = self.current {
            self.finish_current()?;
            let start = self.entries[idx].start;
            self.entries[idx].len = self.spool.len() - start;
            self.current = None;
        }

        let mut contents: Vec<Content> = Vec::with_capacity(self.entries.len() + self.aliases.len());
        for entry in &self.entries {
            contents.push(Content {
                mime: entry.mime.clone(),
                data: self.spool[entry.start..entry.start + entry.len].to_vec(),
            });
        }
        for alias in &self.aliases {
            let data = match contents.iter().find(|c| c.mime == alias.target) {
                Some(c) => c.data.clone(),
                None => continue,
            };
            if let Some(existing) = contents.iter_mut().find(|c| c.mime == alias.alias) {
                existing.data = data;
            } else {
                contents.push(Content { mime: alias.alias.clone(), data });
            }
        }
        Ok(Committed {
            loc: self.loc,
            id: self.id.clone(),
            pw: self.pw.clone(),
            name: self.name.clone(),
            contents,
        })
    }
}

/// The committed clipboard representation (upstream `WriteState.Committed`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Committed {
    pub loc: Location,
    pub id: String,
    pub pw: String,
    pub name: String,
    pub contents: Vec<Content>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    pub mime: String,
    pub data: Vec<u8>,
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "write: basic transaction"
    #[test]
    fn write_basic_transaction() {
        let mut state = WriteState::init(&Metadata::write("42"), Options::default());
        state.data(&Metadata::wdata("text/plain"), b"R2hvc3R0eQ==").unwrap();
        let committed = state.commit().unwrap();
        assert_eq!(committed.id, "42");
        assert_eq!(committed.loc, Location::Standard);
        assert_eq!(committed.contents.len(), 1);
        assert_eq!(committed.contents[0].mime, "text/plain");
        assert_eq!(committed.contents[0].data, b"Ghostty");
    }

    // upstream test: "write: chunked data accumulates"
    #[test]
    fn write_chunked_data_accumulates() {
        let mut state = WriteState::init(&Metadata::default(), Options::default());
        state.data(&Metadata::wdata("text/plain"), b"SGVsbG8=").unwrap();
        state.data(&Metadata::wdata("text/plain"), b"V29ybGQ=").unwrap();
        let committed = state.commit().unwrap();
        assert_eq!(committed.contents[0].data, b"HelloWorld");
    }

    // upstream test: "write: multiple mimes in order"
    #[test]
    fn write_multiple_mimes_in_order() {
        let mut state = WriteState::init(&Metadata::default(), Options::default());
        state.data(&Metadata::wdata("text/plain"), b"YQ==").unwrap();
        state.data(&Metadata::wdata("text/html"), b"Yg==").unwrap();
        let committed = state.commit().unwrap();
        assert_eq!(committed.contents.len(), 2);
        assert_eq!(committed.contents[0].mime, "text/plain");
        assert_eq!(committed.contents[0].data, b"a");
        assert_eq!(committed.contents[1].mime, "text/html");
        assert_eq!(committed.contents[1].data, b"b");
    }

    // upstream test: "write: reused mime overwrites"
    #[test]
    fn write_reused_mime_overwrites() {
        let mut state = WriteState::init(&Metadata::default(), Options::default());
        state.data(&Metadata::wdata("text/plain"), b"YQ==").unwrap();
        state.data(&Metadata::wdata("text/html"), b"Yg==").unwrap();
        state.data(&Metadata::wdata("text/plain"), b"Yw==").unwrap();
        let committed = state.commit().unwrap();
        assert_eq!(committed.contents.len(), 2);
        assert_eq!(committed.contents[0].mime, "text/plain");
        assert_eq!(committed.contents[0].data, b"c");
    }

    // upstream test: "write: invalid base64 chunk aborts the transaction"
    #[test]
    fn write_invalid_base64_chunk_aborts_the_transaction() {
        for payload in [&b"!!!"[..], &b"SGVs!!!bG8="[..], &b"\nZGF0YSB3aXRoIGEgbmV3bGluZQ=="[..]] {
            let mut state = WriteState::init(&Metadata::default(), Options::default());
            assert_eq!(state.data(&Metadata::wdata("text/plain"), payload), Err(WriteError::Invalid));
        }
        let mut state = WriteState::init(&Metadata::default(), Options::default());
        state.data(&Metadata::wdata("text/plain"), b"Z29vZA==").unwrap();
        assert_eq!(state.data(&Metadata::wdata("text/plain"), b"SGVs!!!bG8="), Err(WriteError::Invalid));
    }

    // upstream test: "write: chunks split one base64 stream at arbitrary boundaries"
    #[test]
    fn write_chunks_split_one_base64_stream_at_arbitrary_boundaries() {
        let encoded = b"c29tZSBkYXRh";
        let splits: [&[usize]; 2] = [&[3, 7], &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]];
        for split in splits {
            let mut state = WriteState::init(&Metadata::default(), Options::default());
            let mut prev = 0;
            for &end in split {
                state.data(&Metadata::wdata("text/plain"), &encoded[prev..end]).unwrap();
                prev = end;
            }
            state.data(&Metadata::wdata("text/plain"), &encoded[prev..]).unwrap();
            let committed = state.commit().unwrap();
            assert_eq!(committed.contents[0].data, b"some data");
        }
    }

    // upstream test: "write: incorrectly padded stream aborts at commit"
    #[test]
    fn write_incorrectly_padded_stream_aborts_at_commit() {
        let mut state = WriteState::init(&Metadata::default(), Options::default());
        state.data(&Metadata::wdata("text/plain"), b"SGVsbG8").unwrap();
        assert_eq!(state.commit(), Err(WriteError::Invalid));
    }

    // upstream test: "write: incorrectly padded stream aborts at MIME switch"
    #[test]
    fn write_incorrectly_padded_stream_aborts_at_mime_switch() {
        let mut state = WriteState::init(&Metadata::default(), Options::default());
        state.data(&Metadata::wdata("text/plain"), b"SGVsbG8").unwrap();
        assert_eq!(state.data(&Metadata::wdata("text/html"), b"PGI+aGk8L2I+"), Err(WriteError::Invalid));
    }

    // upstream test: "write: independently padded chunks accumulate"
    #[test]
    fn write_independently_padded_chunks_accumulate() {
        let mut state = WriteState::init(&Metadata::default(), Options::default());
        state.data(&Metadata::wdata("text/plain"), b"Z29vZA==").unwrap();
        state.data(&Metadata::wdata("text/plain"), b"bW9yZQ==").unwrap();
        let committed = state.commit().unwrap();
        assert_eq!(committed.contents[0].data, b"goodmore");
    }

    // upstream test: "write: data after padding within one chunk aborts"
    #[test]
    fn write_data_after_padding_within_one_chunk_aborts() {
        let mut state = WriteState::init(&Metadata::default(), Options::default());
        assert_eq!(state.data(&Metadata::wdata("text/plain"), b"Z29vZA==bW9yZQ=="), Err(WriteError::Invalid));
    }

    // upstream test: "write: aliases resolve at commit"
    #[test]
    fn write_aliases_resolve_at_commit() {
        let mut state = WriteState::init(&Metadata::default(), Options::default());
        state.data(&Metadata::wdata("text/plain"), b"R2hvc3R0eQ==").unwrap();
        state.alias(&Metadata::walias("text/plain"), b"VEVYVCBVVEY4X1NUUklORw==").unwrap();
        let committed = state.commit().unwrap();
        assert_eq!(committed.contents.len(), 3);
        assert_eq!(committed.contents[1].mime, "TEXT");
        assert_eq!(committed.contents[1].data, b"Ghostty");
        assert_eq!(committed.contents[2].mime, "UTF8_STRING");
        assert_eq!(committed.contents[2].data, b"Ghostty");
    }

    // upstream test: "write: repeated alias updates do not grow memory"
    #[test]
    fn write_repeated_alias_updates_do_not_grow_memory() {
        let mut state = WriteState::init(&Metadata::default(), Options { max_size: 0 });
        let target = "x".repeat(MAX_MIME_LEN);
        let alias_meta = Metadata::walias(&target);
        state.alias(&alias_meta, b"YQ==").unwrap();
        let capacity = state.alias_storage_bytes;
        for _ in 0..1000 {
            state.alias(&alias_meta, b"YQ==").unwrap();
        }
        assert_eq!(capacity, state.alias_storage_bytes);
        assert_eq!(state.aliases.len(), 1);
        assert_eq!(state.aliases[0].target, target);
    }

    // upstream test: "write: alias payload must be valid utf8"
    #[test]
    fn write_alias_payload_must_be_valid_utf8() {
        let mut state = WriteState::init(&Metadata::default(), Options::default());
        assert_eq!(state.alias(&Metadata::walias("text/plain"), b"/w=="), Err(WriteError::Invalid));
    }

    // upstream test: "write: default limit when unset"
    #[test]
    fn write_default_limit_when_unset() {
        let state = WriteState::init(&Metadata::default(), Options::default());
        assert_eq!(state.max_size, MAX_WRITE_SIZE);
    }

    // upstream test: "write: text over limit rejects transaction"
    #[test]
    fn write_text_over_limit_rejects_transaction() {
        let mut state = WriteState::init(&Metadata::default(), Options { max_size: 8 });
        assert_eq!(state.data(&Metadata::wdata("text/plain"), b"SGVsbG9Xb3JsZA=="), Err(WriteError::TooLarge));
    }

    // upstream test: "write: text crossing limit across chunks rejects transaction"
    #[test]
    fn write_text_crossing_limit_across_chunks_rejects_transaction() {
        let mut state = WriteState::init(&Metadata::default(), Options { max_size: 8 });
        state.data(&Metadata::wdata("text/plain"), b"SGVsbG8=").unwrap();
        assert_eq!(state.data(&Metadata::wdata("text/plain"), b"V29ybGQ="), Err(WriteError::TooLarge));
    }

    // upstream test: "write: data exactly at limit is accepted"
    #[test]
    fn write_data_exactly_at_limit_is_accepted() {
        let mut state = WriteState::init(&Metadata::default(), Options { max_size: 5 });
        state.data(&Metadata::wdata("text/plain"), b"SGVsbG8=").unwrap();
        let committed = state.commit().unwrap();
        assert_eq!(committed.contents[0].data, b"Hello");
    }

    // upstream test: "write: non-text under limit is unaffected"
    #[test]
    fn write_non_text_under_limit_is_unaffected() {
        let mut state = WriteState::init(&Metadata::default(), Options { max_size: 8 });
        state.data(&Metadata::wdata("image/png"), b"iVBORw==").unwrap();
        let committed = state.commit().unwrap();
        assert_eq!(committed.contents[0].data, b"\x89PNG");
    }

    // upstream test: "write: non-text over limit rejects transaction"
    #[test]
    fn write_non_text_over_limit_rejects_transaction() {
        let mut state = WriteState::init(&Metadata::default(), Options { max_size: 8 });
        assert_eq!(state.data(&Metadata::wdata("image/png"), b"SGVsbG9Xb3JsZA=="), Err(WriteError::TooLarge));
    }

    // upstream test: "write: total data across MIME types is limited"
    #[test]
    fn write_total_data_across_mime_types_is_limited() {
        let mut state = WriteState::init(&Metadata::default(), Options { max_size: 8 });
        state.data(&Metadata::wdata("text/plain"), b"SGVsbG8=").unwrap();
        assert_eq!(state.data(&Metadata::wdata("image/png"), b"V29ybGQ="), Err(WriteError::TooLarge));
    }

    // upstream test: "write: alias without data target is dropped"
    #[test]
    fn write_alias_without_data_target_is_dropped() {
        let mut state = WriteState::init(&Metadata::default(), Options::default());
        state.alias(&Metadata::walias("text/plain"), b"VEVYVA==").unwrap();
        let committed = state.commit().unwrap();
        assert_eq!(committed.contents.len(), 0);
    }
}
