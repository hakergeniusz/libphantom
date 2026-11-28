// SPDX-License-Identifier: MIT
// Upstream: src/font/shaper/feature.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Hand-written, error-tolerant OpenType feature string parser. Mirrors
//! `src/font/shaper/feature.zig` state machine exactly.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Feature {
    pub tag: [u8; 4],
    pub value: u32,
}

/// Byte cursor matching `std.Io.Reader` fixed-buffer semantics: a read at EOF
/// yields a comma, which is how upstream terminates feature strings.
#[derive(Debug, Clone)]
pub struct ByteCursor<'a> {
    pub data: &'a [u8],
    pub seek: usize,
}

impl<'a> ByteCursor<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, seek: 0 }
    }

    fn next_or_comma(&mut self) -> u8 {
        match self.data.get(self.seek) {
            Some(&b) => {
                self.seek += 1;
                b
            }
            None => b',',
        }
    }

    fn skip_until_delimiter_or_eof(&mut self) {
        while self.seek < self.data.len() && self.data[self.seek] != b',' {
            self.seek += 1;
        }
        if self.seek < self.data.len() {
            self.seek += 1;
        }
    }
}

impl Feature {
    pub fn fromString(str: &str) -> Option<Feature> {
        let mut reader = ByteCursor::new(str.as_bytes());
        Self::fromReader(&mut reader)
    }

    /// Parse a single font feature setting. Stops at end of stream or ','.
    pub fn fromReader(reader: &mut ByteCursor<'_>) -> Option<Feature> {
        let mut tag_buf = [0u8; 4];
        let mut tag_len: usize = 0;
        let mut value: Option<u32> = None;

        #[derive(Clone, Copy, PartialEq, Eq)]
        enum State {
            Start,
            Tag,
            Space,
            Int,
            Bool,
            Err,
            Done,
        }
        let mut state = State::Start;
        'outer: loop {
            match state {
                // If we're done then we skip whitespace until we see a ','.
                State::Done => loop {
                    match reader.next_or_comma() {
                        b' ' | b'\t' => continue,
                        b',' => break 'outer,
                        // If we see something other than whitespace or a ','
                        // then this is an error since the intent is unclear.
                        _ => {
                            state = State::Err;
                            continue 'outer;
                        }
                    }
                },
                // Fast-forwarding from an error: stop at the first boundary.
                State::Err => {
                    reader.skip_until_delimiter_or_eof();
                    return None;
                }
                State::Start => loop {
                    match reader.next_or_comma() {
                        b' ' | b'\t' => continue,
                        b',' => return None,
                        b'+' => {
                            value = Some(1);
                            state = State::Tag;
                            break;
                        }
                        b'-' => {
                            value = Some(0);
                            state = State::Tag;
                            break;
                        }
                        b'"' | b'\'' => {
                            state = State::Tag;
                            break;
                        }
                        byte => {
                            tag_len = 1;
                            tag_buf[0] = byte;
                            state = State::Tag;
                            break;
                        }
                    }
                },
                State::Tag => loop {
                    match reader.next_or_comma() {
                        b',' => return None,
                        b'"' | b'\'' => continue,
                        byte => {
                            if tag_len < 4 {
                                tag_buf[tag_len] = byte;
                            }
                            tag_len += 1;
                            if tag_len == 4 {
                                state = State::Space;
                                break;
                            }
                        }
                    }
                },
                State::Space => loop {
                    match reader.next_or_comma() {
                        b' ' | b'\t' => continue,
                        b'"' | b'\'' => continue,
                        b'=' => {
                            if value.is_some() {
                                state = State::Err;
                                break;
                            }
                        }
                        b',' => {
                            if value.is_none() {
                                value = Some(1);
                            }
                            break 'outer;
                        }
                        byte @ b'0'..=b'9' => {
                            if value.is_some() {
                                state = State::Err;
                                break;
                            }
                            value = Some((byte - b'0') as u32);
                            state = State::Int;
                            break;
                        }
                        b'o' | b'O' => {
                            if value.is_some() {
                                state = State::Err;
                                break;
                            }
                            state = State::Bool;
                            break;
                        }
                        _ => {
                            state = State::Err;
                            break;
                        }
                    }
                },
                State::Int => loop {
                    match reader.next_or_comma() {
                        b',' => break 'outer,
                        byte @ b'0'..=b'9' => {
                            let v = value?;
                            value = Some(v.checked_mul(10)?.checked_add((byte - b'0') as u32)?);
                        }
                        _ => {
                            state = State::Err;
                            break;
                        }
                    }
                },
                State::Bool => loop {
                    match reader.next_or_comma() {
                        b',' => return None,
                        b'n' | b'N' => {
                            if value.is_some() {
                                debug_assert_eq!(Some(0), value);
                                return None;
                            }
                            value = Some(1);
                            state = State::Done;
                            break;
                        }
                        b'f' | b'F' => {
                            // To make sure we consume two 'f's.
                            if value.is_none() {
                                value = Some(0);
                            } else {
                                debug_assert_eq!(Some(0), value);
                                state = State::Done;
                                break;
                            }
                        }
                        _ => {
                            state = State::Err;
                            break;
                        }
                    }
                }
            }
        }
        debug_assert!(value.is_some());
        debug_assert_eq!(4, tag_len);
        Some(Feature {
            tag: tag_buf,
            value: value?,
        })
    }
}

#[derive(Debug, Clone)]
pub struct FeatureList {
    pub features: Vec<Feature>,
}

impl FeatureList {
    pub fn fromString(str: &str) -> Self {
        let mut self_ = Self {
            features: Vec::new(),
        };
        self_.appendFromString(str);
        self_
    }

    pub fn appendFromString(&mut self, str: &str) {
        let mut reader = ByteCursor::new(str.as_bytes());
        while reader.seek < reader.data.len() {
            if let Some(feature) = Feature::fromReader(&mut reader) {
                self.features.push(feature);
            }
        }
    }
}

/// These features are hardcoded to always be on by default.
pub const default_features: [Feature; 1] = [Feature {
    tag: *b"liga",
    value: 1,
}];

#[cfg(test)]
mod tests {
    use super::*;

    // upstream: test "Feature.fromString"
    #[test]
    fn Feature_fromString() {
        let kern_on = Feature {
            tag: *b"kern",
            value: 1,
        };
        for s in [
            "kern",
            "kern, ",
            "kern on",
            "kern on, ",
            "+kern",
            "+kern, ",
            "\"kern\" = 1",
            "\"kern\" = 1, ",
        ] {
            assert_eq!(Some(kern_on), Feature::fromString(s));
        }
        let kern_off = Feature {
            tag: *b"kern",
            value: 0,
        };
        for s in [
            "kern off",
            "kern off, ",
            "-'kern'",
            "-'kern', ",
            "\"kern\" = 0",
            "\"kern\" = 0, ",
        ] {
            assert_eq!(Some(kern_off), Feature::fromString(s));
        }
        let aalt_2 = Feature {
            tag: *b"aalt",
            value: 2,
        };
        for s in ["aalt=2", "aalt=2, ", "'aalt' 2", "'aalt' 2, "] {
            assert_eq!(Some(aalt_2), Feature::fromString(s));
        }
        for s in [
            "aalt=2x",
            "toolong",
            "sht",
            "-kern 1",
            "-kern on",
            "aalt=o,",
            "aalt=ofn,",
        ] {
            assert_eq!(None, Feature::fromString(s));
        }
    }

    // upstream: test "FeatureList.fromString"
    #[test]
    fn FeatureList_fromString() {
        let str = "  kern, kern on , +kern, \"kern\"  = 1,"
            .to_owned()
            + "kern    off, -'kern' , \"kern\"=0,"
            + "aalt=2,  'aalt'\t2,"
            + "aalt=2x, toolong, sht, -kern 1, -kern on, aalt=o, aalt=ofn,"
            + "last";
        let feats = FeatureList::fromString(&str);
        let expected = [
            Feature { tag: *b"kern", value: 1 },
            Feature { tag: *b"kern", value: 1 },
            Feature { tag: *b"kern", value: 1 },
            Feature { tag: *b"kern", value: 1 },
            Feature { tag: *b"kern", value: 0 },
            Feature { tag: *b"kern", value: 0 },
            Feature { tag: *b"kern", value: 0 },
            Feature { tag: *b"aalt", value: 2 },
            Feature { tag: *b"aalt", value: 2 },
            Feature { tag: *b"last", value: 1 },
        ];
        assert_eq!(expected.to_vec(), feats.features);
    }
}
